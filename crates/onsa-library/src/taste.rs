//! What taste and mood suggestions are made from (SPEC §15 M19): every
//! song with its counters and measures, when songs were heard or skipped,
//! and what the listener told the suggestions. Scoring happens elsewhere.

use rusqlite::{params, Row};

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
