//! What taste and mood suggestions are made from (SPEC §15 M19): every
//! song with its counters and measures, when songs were heard or skipped,
//! and what the listener told the suggestions. Scoring happens elsewhere.

use rusqlite::{params, Connection, Row};

use crate::db::Library;
use crate::error::Result;
use crate::features::Features;
use crate::search::{track_columns, track_row, TrackRow};
use crate::stats::TrackStats;

/// One song, with everything a suggestion looks at.
#[derive(Debug, Clone)]
pub struct TasteTrack {
    /// The song.
    pub row: TrackRow,
    /// When it came into the library, milliseconds since 1970.
    pub added_at: i64,
    /// Plays, skips, last played and rating.
    pub stats: TrackStats,
    /// What it sounds like, once measured.
    pub features: Option<Features>,
}

/// A play or a skip, whichever device heard it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heard {
    /// The song.
    pub track_id: i64,
    /// When, milliseconds since 1970.
    pub at: i64,
    /// How long it was heard; zero for a skip.
    pub listened_ms: i64,
}

/// What kind of correction a mark is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarkKind {
    /// "Don't suggest this song"; the subject is a track id.
    Track,
    /// "Don't suggest this artist"; the subject is the artist, folded.
    Artist,
    /// "Not this mood"; the subject is `<track id>:<mood>`.
    NotMood,
    /// A mood's own name; the subject is the mood, the value the name.
    MoodName,
}

impl MarkKind {
    /// The name kept in the database and sent in a sync.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Track => "track",
            Self::Artist => "artist",
            Self::NotMood => "notMood",
            Self::MoodName => "moodName",
        }
    }

    /// The kind a stored name stands for.
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "track" => Self::Track,
            "artist" => Self::Artist,
            "notMood" => Self::NotMood,
            "moodName" => Self::MoodName,
            _ => return None,
        })
    }
}

/// One correction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// What kind.
    pub kind: MarkKind,
    /// What it is about.
    pub subject: String,
    /// A mood's name.
    pub value: Option<String>,
    /// False once taken back.
    pub active: bool,
    /// When it last changed, milliseconds since 1970.
    pub changed_at: i64,
}

/// An artist as marks name it: trimmed and in lower case.
pub fn fold_artist(artist: &str) -> String {
    artist.trim().to_lowercase()
}

fn read_mark(row: &Row<'_>) -> rusqlite::Result<Option<Mark>> {
    let kind: String = row.get(0)?;
    Ok(MarkKind::parse(&kind).map(|kind| Mark {
        kind,
        subject: row.get(1).unwrap_or_default(),
        value: row.get(2).unwrap_or_default(),
        active: row.get(3).unwrap_or_default(),
        changed_at: row.get(4).unwrap_or_default(),
    }))
}

impl Library {
    /// Every playable song, with its counters and measures.
    pub fn taste_tracks(&self) -> Result<Vec<TasteTrack>> {
        let columns = track_columns("v.");
        let mut statement = self.conn.prepare(&format!(
            "SELECT {columns}, v.added_at,
                    COALESCE(s.play_count, 0), COALESCE(s.skip_count, 0), s.last_played,
                    COALESCE(s.rating, 0),
                    f.tempo_bpm, f.loudness_db, f.brightness_hz, f.dynamics_db
             FROM track_view v
             LEFT JOIN stats s ON s.track_id = v.id
             LEFT JOIN features f ON f.track_id = v.id
             WHERE v.status = 'ok'"
        ))?;
        let rows = statement
            .query_map([], |row| {
                let loudness: Option<f64> = row.get(26)?;
                let features = match (loudness, row.get(27)?, row.get(28)?) {
                    (Some(loudness_db), Some(brightness_hz), Some(dynamics_db)) => Some(Features {
                        tempo_bpm: row.get(25)?,
                        loudness_db,
                        brightness_hz,
                        dynamics_db,
                    }),
                    _ => None,
                };
                Ok(TasteTrack {
                    row: track_row(row)?,
                    added_at: row.get(20)?,
                    stats: TrackStats {
                        play_count: row.get(21)?,
                        skip_count: row.get(22)?,
                        last_played: row.get(23)?,
                        rating: row.get(24)?,
                    },
                    features,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Plays since `since`, oldest first, whichever device heard them.
    pub fn plays_since(&self, since: i64) -> Result<Vec<Heard>> {
        self.heard(
            "SELECT track_id, started_at, listened_ms FROM plays
             WHERE started_at >= ?1 ORDER BY started_at",
            since,
        )
    }

    /// Skips since `since`, oldest first, whichever device heard them.
    pub fn skips_since(&self, since: i64) -> Result<Vec<Heard>> {
        self.heard(
            "SELECT track_id, at, 0 FROM skips WHERE at >= ?1 ORDER BY at",
            since,
        )
    }

    fn heard(&self, sql: &str, since: i64) -> Result<Vec<Heard>> {
        let mut statement = self.conn.prepare_cached(sql)?;
        let rows = statement
            .query_map([since], |row| {
                Ok(Heard {
                    track_id: row.get(0)?,
                    at: row.get(1)?,
                    listened_ms: row.get(2)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Every correction, taken back or not.
    pub fn taste_marks(&self) -> Result<Vec<Mark>> {
        let mut statement = self.conn.prepare_cached(
            "SELECT kind, subject, value, active, changed_at FROM taste_marks
             ORDER BY changed_at DESC",
        )?;
        let rows = statement
            .query_map([], read_mark)?
            .filter_map(|row| row.transpose())
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Makes or takes back a correction, now.
    pub fn set_taste_mark(
        &self,
        kind: MarkKind,
        subject: &str,
        value: Option<&str>,
        active: bool,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO taste_marks (kind, subject, value, active, changed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(kind, subject) DO UPDATE SET value = excluded.value,
                 active = excluded.active, changed_at = excluded.changed_at",
            params![
                kind.as_str(),
                subject,
                value,
                active,
                crate::edits::now_ms()
            ],
        )?;
        Ok(())
    }
}

// ---- Sync (decision 2026-12-12, 6C and 7B) ---------------------------------

/// A play or skip as a sync carries it, by the laptop's track id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SyncHeard {
    /// The song's id on the laptop.
    pub id: i64,
    /// When, milliseconds since 1970.
    pub at: i64,
    /// How long it was heard; zero for a skip.
    #[serde(default)]
    pub ms: i64,
}

/// Plays and skips heard on the sending device.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct SyncHistory {
    /// Plays.
    pub plays: Vec<SyncHeard>,
    /// Skips.
    pub skips: Vec<SyncHeard>,
}

/// A correction as a sync carries it, songs named by the laptop's ids.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncMark {
    /// `track`, `artist`, `notMood` or `moodName`.
    pub kind: String,
    /// What it is about.
    pub subject: String,
    /// A mood's name.
    pub value: Option<String>,
    /// False once taken back.
    pub active: bool,
    /// When it last changed; the newer change wins.
    pub changed_at: i64,
}

/// A mark's subject with its song's id passed through `map`; `None` when
/// the song has no counterpart on the other side.
fn map_subject(kind: MarkKind, subject: &str, map: &dyn Fn(i64) -> Option<i64>) -> Option<String> {
    match kind {
        MarkKind::Track => Some(map(subject.parse().ok()?)?.to_string()),
        MarkKind::NotMood => {
            let (id, mood) = subject.split_once(':')?;
            Some(format!("{}:{mood}", map(id.parse().ok()?)?))
        }
        MarkKind::Artist | MarkKind::MoodName => Some(subject.to_owned()),
    }
}

/// Every correction, its songs named through `map`.
pub(crate) fn export_marks(
    conn: &Connection,
    map: &dyn Fn(i64) -> Option<i64>,
) -> Result<Vec<SyncMark>> {
    let mut statement =
        conn.prepare("SELECT kind, subject, value, active, changed_at FROM taste_marks")?;
    let marks = statement
        .query_map([], read_mark)?
        .filter_map(|row| row.transpose())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(marks
        .into_iter()
        .filter_map(|mark| {
            Some(SyncMark {
                kind: mark.kind.as_str().to_owned(),
                subject: map_subject(mark.kind, &mark.subject, map)?,
                value: mark.value,
                active: mark.active,
                changed_at: mark.changed_at,
            })
        })
        .collect())
}

/// Takes over corrections from the other side, the newer change winning.
pub(crate) fn import_marks(
    conn: &Connection,
    marks: &[SyncMark],
    map: &dyn Fn(i64) -> Option<i64>,
) -> Result<()> {
    let mut statement = conn.prepare_cached(
        "INSERT INTO taste_marks (kind, subject, value, active, changed_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(kind, subject) DO UPDATE SET value = excluded.value,
             active = excluded.active, changed_at = excluded.changed_at
         WHERE excluded.changed_at > taste_marks.changed_at",
    )?;
    for mark in marks {
        let Some(kind) = MarkKind::parse(&mark.kind) else {
            continue;
        };
        let Some(subject) = map_subject(kind, &mark.subject, map) else {
            continue;
        };
        statement.execute(params![
            kind.as_str(),
            subject,
            mark.value,
            mark.active,
            mark.changed_at
        ])?;
    }
    Ok(())
}

/// Plays and skips heard here (not ones that came by sync), newer than the
/// row ids given, their songs named through `map`; with the highest row
/// ids seen, for next time.
pub(crate) fn export_history(
    conn: &Connection,
    since: i64,
    after_play: i64,
    after_skip: i64,
    map: &dyn Fn(i64) -> Option<i64>,
) -> Result<(SyncHistory, i64, i64)> {
    let read = |sql: &str, after: i64| -> Result<(Vec<SyncHeard>, i64)> {
        let mut statement = conn.prepare(sql)?;
        let mut last = after;
        let mut heard = Vec::new();
        let rows = statement.query_map(params![after, since], |row| {
            Ok((row.get::<_, i64>(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        for row in rows {
            let (rowid, track, at, ms): (i64, i64, i64, i64) = row?;
            last = last.max(rowid);
            if let Some(id) = map(track) {
                heard.push(SyncHeard { id, at, ms });
            }
        }
        Ok((heard, last))
    };
    let (plays, last_play) = read(
        "SELECT id, track_id, started_at, listened_ms FROM plays
         WHERE origin IS NULL AND id > ?1 AND started_at >= ?2 ORDER BY id",
        after_play,
    )?;
    let (skips, last_skip) = read(
        "SELECT id, track_id, at, 0 FROM skips
         WHERE origin IS NULL AND id > ?1 AND at >= ?2 ORDER BY id",
        after_skip,
    )?;
    Ok((SyncHistory { plays, skips }, last_play, last_skip))
}

/// Keeps plays and skips from `origin`, once each, without touching the
/// counters (those come over as differences of their own).
pub(crate) fn import_history(
    conn: &Connection,
    history: &SyncHistory,
    origin: &str,
    map: &dyn Fn(i64) -> Option<i64>,
) -> Result<()> {
    let mut plays = conn.prepare_cached(
        "INSERT OR IGNORE INTO plays (track_id, started_at, listened_ms, origin)
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for heard in &history.plays {
        if let Some(id) = map(heard.id) {
            plays.execute(params![id, heard.at, heard.ms.max(0), origin])?;
        }
    }
    let mut skips = conn
        .prepare_cached("INSERT OR IGNORE INTO skips (track_id, at, origin) VALUES (?1, ?2, ?3)")?;
    for heard in &history.skips {
        if let Some(id) = map(heard.id) {
            skips.execute(params![id, heard.at, origin])?;
        }
    }
    Ok(())
}
