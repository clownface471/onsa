//! What the library sends and receives in a laptop–phone sync (SPEC §15
//! A4). The laptop describes its library in a [`Manifest`]; the phone works
//! out a [`Plan`] from it, fetches what the plan names, and then takes over
//! the rest (edits, lyrics, statistics, playlists) with [`Library::sync_finish`].
//!
//! The laptop is the source: what is gone from it goes from the phone too,
//! unless that is so much that the phone asks first (decision 2026-12-08).
//! Statistics go both ways. The phone sends how many plays it added since
//! the last sync, never its totals, so a play is counted once; the newer
//! rating wins, and the later "last played".

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use rusqlite::{params, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};

use crate::cover;
use crate::db::Library;
use crate::edits::now_ms;
use crate::error::Result;
use crate::features::Features;
use crate::scan::{mtime_ms, path_text};
use crate::taste::{
    export_history, export_marks, import_history, import_marks, SyncHistory, SyncMark,
};

/// When a sync would remove more than this many songs, the phone asks.
pub const ASK_ABOVE_COUNT: usize = 20;
/// The same, as a share of the songs that came from the laptop (10 %).
pub const ASK_ABOVE_SHARE: f64 = 0.10;

/// The setting holding a statistics batch the laptop has not confirmed.
const PENDING_KEY: &str = "sync.pending";
/// Phone side: the last play and skip row already put into a batch (M19).
const PLAYS_SENT_KEY: &str = "sync.plays_sent";
const SKIPS_SENT_KEY: &str = "sync.skips_sent";
/// How far back the laptop sends its own plays and skips.
const HISTORY_DAYS: i64 = 400;

/// One file, as the laptop has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncFile {
    /// Below the sync folder, parts separated by `/`.
    pub path: String,
    /// Bytes.
    pub size: u64,
    /// Last change, in milliseconds since 1970.
    pub mtime: i64,
}

/// An edit kept in Onsa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncOverride {
    /// The field, as the `overrides` table names it.
    pub field: String,
    /// The value; `None` when the field was emptied.
    pub value: Option<String>,
    /// Whether the file still says something else.
    pub unwritten: bool,
}

/// Lyrics found on the internet, and the listener's offset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncLyrics {
    /// Where they came from (`lrclib`, `none`).
    pub source: Option<String>,
    /// The words.
    pub text: Option<String>,
    /// Whether they carry times.
    pub synced: bool,
    /// The listener's offset.
    pub offset_ms: i64,
    /// When the source was asked.
    pub fetched_at: Option<i64>,
}

/// Listening statistics of one song.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyncStats {
    /// Plays.
    pub plays: u32,
    /// Skips.
    pub skips: u32,
    /// Last played, milliseconds since 1970.
    pub last_played: Option<i64>,
    /// Rating, 0 to 5.
    pub rating: u8,
    /// When the rating was given.
    pub rating_at: Option<i64>,
}

/// What a song sounds like, as the laptop measured it (M19, 6C).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SyncFeatures {
    /// The measures' version.
    pub version: u32,
    /// The measures; `None` when the file could not be read.
    pub measures: Option<Features>,
}

/// One song on the laptop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncTrack {
    /// The track's id on the laptop.
    pub id: i64,
    /// Its file.
    pub file: SyncFile,
    /// Edits kept in Onsa.
    pub overrides: Vec<SyncOverride>,
    /// Lyrics from the internet.
    pub lyrics: Option<SyncLyrics>,
    /// Statistics, the laptop's totals.
    pub stats: SyncStats,
    /// What it sounds like, once measured. Absent from laptops older than M19.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<SyncFeatures>,
}

/// One playlist on the laptop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncPlaylist {
    /// Its id on the laptop.
    pub id: i64,
    /// Its name.
    pub name: String,
    /// `manual` or `smart`.
    pub kind: String,
    /// Smart rules, as stored.
    pub rules: Option<String>,
    /// The songs of a manual playlist, by laptop id, in order.
    pub tracks: Vec<i64>,
}

/// Everything the laptop has for the phone.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Manifest {
    /// The songs.
    pub tracks: Vec<SyncTrack>,
    /// Files beside the songs: folder covers, `.lrc` lyrics and 16:9 thumbnails.
    pub files: Vec<SyncFile>,
    /// The playlists.
    pub playlists: Vec<SyncPlaylist>,
    /// Videos beside the songs (SPEC M18), fetched only when the phone asks
    /// for them. Absent from the lists of laptops older than that.
    #[serde(default)]
    pub videos: Vec<SyncFile>,
    /// The laptop's own plays and skips of the last 400 days (M19).
    #[serde(default)]
    pub history: SyncHistory,
    /// The listener's corrections to suggestions (M19).
    #[serde(default)]
    pub marks: Vec<SyncMark>,
}

/// The folder part of a path below the sync folder.
fn parent_of(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(parent, _)| parent)
}

/// The tallest video sent to the phone (M20 5).
pub const PHONE_VIDEO_TALLEST: u32 = 1080;

/// Whether a path below the sync folder is a video beside a song.
pub fn is_video(rel: &str) -> bool {
    crate::scan::VIDEO_BESIDE_EXTENSIONS
        .iter()
        .any(|ext| rel.ends_with(&format!(".video.{ext}")))
}

/// What the phone adds to one song's statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsDelta {
    /// The song's id on the laptop.
    pub id: i64,
    /// Where the song is below the sync folder, so plays are never added to
    /// another song that has the id now.
    pub path: String,
    /// Plays since the last sync.
    pub plays: u32,
    /// Skips since the last sync.
    pub skips: u32,
    /// Last played on the phone.
    pub last_played: Option<i64>,
    /// Rating on the phone.
    pub rating: u8,
    /// When it was given on the phone.
    pub rating_at: Option<i64>,
}

/// One sending of the phone's statistics. Sending the same batch twice
/// counts it once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsBatch {
    /// Chosen by the phone, unique per batch.
    pub batch: String,
    /// The songs with something to add.
    pub tracks: Vec<StatsDelta>,
    /// Plays and skips heard on the phone since the last batch (M19).
    #[serde(default)]
    pub history: SyncHistory,
    /// The listener's corrections made on the phone (M19).
    #[serde(default)]
    pub marks: Vec<SyncMark>,
}

/// A phone paired with this laptop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncDevice {
    /// Its id.
    pub id: String,
    /// The name it gave.
    pub name: String,
    /// When it was paired.
    pub paired_at: i64,
    /// When it last synced.
    pub last_sync: Option<i64>,
}

/// One file to fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetch {
    /// The file.
    pub file: SyncFile,
    /// The song's laptop id; `None` for a file beside songs.
    pub remote_id: Option<i64>,
}

/// What a sync will do on the phone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// Files to download.
    pub fetch: Vec<Fetch>,
    /// Files already here whose song the laptop now calls by another id.
    pub adopt: Vec<Fetch>,
    /// Songs that moved on the laptop: (from, to), both below the sync folder.
    pub moves: Vec<(String, String)>,
    /// Files to remove, below the sync folder.
    pub remove: Vec<String>,
    /// How many of those are songs.
    pub removed_songs: usize,
    /// How many songs came from the laptop before this sync.
    pub synced_songs: usize,
    /// Paths the laptop sent that may not be written (outside the folder).
    pub refused: usize,
}

impl Plan {
    /// Whether removing that much needs the listener's yes first: more
    /// than 20 songs, or more than 10 % of them. A library folder the
    /// laptop could not read looks exactly like that.
    pub fn removal_needs_asking(&self) -> bool {
        self.removed_songs > ASK_ABOVE_COUNT
            || self.removed_songs as f64 > self.synced_songs as f64 * ASK_ABOVE_SHARE
    }

    /// Bytes to download.
    pub fn bytes(&self) -> u64 {
        self.fetch.iter().map(|fetch| fetch.file.size).sum()
    }
}

/// Where a path from the laptop goes below `root`, or `None` when it would
/// leave it (`..`, an absolute path, a drive) or is empty.
pub fn local_path(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    let mut any = false;
    for part in relative.split('/') {
        let piece = Path::new(part);
        let mut components = piece.components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(name)), None) => path.push(name),
            _ => return None,
        }
        any = true;
    }
    any.then_some(path)
}

/// Whether the file at `path` is still the one a manifest described: the
/// same size and the same modification time.
pub fn file_matches(path: &Path, file: &SyncFile) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| {
        meta.is_file() && meta.len() == file.size && mtime_ms(&meta) == file.mtime
    })
}

/// A file beside a song, as the laptop has it.
fn beside(path: &Path, relative: &str) -> Option<(SyncFile, PathBuf)> {
    let meta = std::fs::metadata(path).ok().filter(|meta| meta.is_file())?;
    Some((
        SyncFile {
            path: relative.to_string(),
            size: meta.len(),
            mtime: mtime_ms(&meta),
        },
        path.to_path_buf(),
    ))
}

/// The name each library folder has below the phone's sync folder: its own
/// name, and a number after it when two folders share one.
fn folder_names(folders: &[(i64, String)]) -> HashMap<i64, String> {
    let mut used = HashSet::new();
    let mut names = HashMap::new();
    for (id, path) in folders {
        let base = Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("Music")
            .to_string();
        let mut name = base.clone();
        let mut n = 2;
        while !used.insert(name.to_lowercase()) {
            name = format!("{base} ({n})");
            n += 1;
        }
        names.insert(*id, name);
    }
    names
}

/// The relative path of `file` below `folder`, `/` between the parts.
fn relative_to(folder: &Path, file: &Path) -> Option<String> {
    let rest = file.strip_prefix(folder).ok()?;
    let parts: Option<Vec<&str>> = rest
        .components()
        .map(|component| match component {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    Some(parts?.join("/"))
}

impl Library {
    // ---- The laptop ------------------------------------------------------

    /// Describes the library for a phone, and where each file named in it
    /// is on this machine (the only files a phone may ask for).
    pub fn sync_manifest(&self) -> Result<(Manifest, HashMap<String, PathBuf>)> {
        let folders: Vec<(i64, String)> = {
            let mut statement = self
                .conn
                .prepare("SELECT id, path FROM folders ORDER BY id")?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        let names = folder_names(&folders);
        let roots: HashMap<i64, PathBuf> = folders
            .iter()
            .map(|(id, path)| (*id, PathBuf::from(path)))
            .collect();

        let mut overrides: HashMap<i64, Vec<SyncOverride>> = HashMap::new();
        {
            let mut statement = self.conn.prepare(
                "SELECT track_id, field, value, unwritten FROM overrides ORDER BY field",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    SyncOverride {
                        field: row.get(1)?,
                        value: row.get(2)?,
                        unwritten: row.get(3)?,
                    },
                ))
            })?;
            for row in rows {
                let (track, edit) = row?;
                overrides.entry(track).or_default().push(edit);
            }
        }
        let mut lyrics: HashMap<i64, SyncLyrics> = HashMap::new();
        {
            let mut statement = self.conn.prepare(
                "SELECT track_id, source, text, synced, offset_ms, fetched_at FROM lyrics",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    SyncLyrics {
                        source: row.get(1)?,
                        text: row.get(2)?,
                        synced: row.get(3)?,
                        offset_ms: row.get(4)?,
                        fetched_at: row.get(5)?,
                    },
                ))
            })?;
            for row in rows {
                let (track, words) = row?;
                lyrics.insert(track, words);
            }
        }
        let mut stats: HashMap<i64, SyncStats> = HashMap::new();
        {
            let mut statement = self.conn.prepare(
                "SELECT track_id, play_count, skip_count, last_played, rating, rating_at FROM stats",
            )?;
            let rows = statement.query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    SyncStats {
                        plays: row.get(1)?,
                        skips: row.get(2)?,
                        last_played: row.get(3)?,
                        rating: row.get(4)?,
                        rating_at: row.get(5)?,
                    },
                ))
            })?;
            for row in rows {
                let (track, counts) = row?;
                stats.insert(track, counts);
            }
        }

        let mut measured = crate::features::every(&self.conn)?;

        let mut manifest = Manifest::default();
        let mut sources: HashMap<String, PathBuf> = HashMap::new();
        let mut dirs_seen: HashSet<PathBuf> = HashSet::new();
        let mut statement = self.conn.prepare(
            "SELECT id, path, folder_id, size, mtime, video FROM tracks WHERE status = 'ok' ORDER BY id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, Option<String>>(5)?,
            ))
        })?;
        for row in rows {
            let (id, path, folder, size, mtime, video) = row?;
            let (Some(root), Some(name)) = (roots.get(&folder), names.get(&folder)) else {
                continue;
            };
            let path = PathBuf::from(path);
            let Some(inner) = relative_to(root, &path) else {
                continue;
            };
            let relative = format!("{name}/{inner}");
            // The lyrics file beside the song, and the folder's cover.
            let lrc = path.with_extension("lrc");
            if let Some((file, source)) = beside(
                &lrc,
                &format!(
                    "{relative_stem}.lrc",
                    relative_stem = strip_extension(&relative)
                ),
            ) {
                sources.insert(file.path.clone(), source);
                manifest.files.push(file);
            }
            // The video beside a song is listed apart: the phone fetches it
            // only when asked to (SPEC M18, decision 7C). A music video that
            // is the song's own file goes as the song. One taller than 1080p
            // stays on the laptop: a 4K video is ±450 MB (M20 5).
            if let Some(video) = video.filter(|video| {
                is_video(video)
                    && crate::video_height::height(&path.with_file_name(video))
                        .is_none_or(|tall| tall <= PHONE_VIDEO_TALLEST)
            }) {
                if let Some((file, source)) = beside(
                    &path.with_file_name(&video),
                    &format!("{}/{video}", parent_of(&relative)),
                ) {
                    sources.insert(file.path.clone(), source);
                    manifest.videos.push(file);
                }
            }
            // The 16:9 thumbnail goes along (SPEC M18).
            let thumb = crate::scan::thumb_beside(&path);
            if let Some((file, source)) = beside(
                &thumb,
                &format!(
                    "{relative_stem}.thumb.jpg",
                    relative_stem = strip_extension(&relative)
                ),
            ) {
                sources.insert(file.path.clone(), source);
                manifest.files.push(file);
            }
            if let Some(dir) = path.parent() {
                if dirs_seen.insert(dir.to_path_buf()) {
                    if let Some(image) = cover::folder_image(dir) {
                        if let Some(inner) = relative_to(root, &image) {
                            if let Some((file, source)) = beside(&image, &format!("{name}/{inner}"))
                            {
                                sources.insert(file.path.clone(), source);
                                manifest.files.push(file);
                            }
                        }
                    }
                }
            }
            sources.insert(relative.clone(), path);
            manifest.tracks.push(SyncTrack {
                id,
                file: SyncFile {
                    path: relative,
                    size: size.max(0) as u64,
                    mtime,
                },
                overrides: overrides.remove(&id).unwrap_or_default(),
                lyrics: lyrics.remove(&id),
                stats: stats.remove(&id).unwrap_or_default(),
                features: measured
                    .remove(&id)
                    .map(|(version, measures)| SyncFeatures { version, measures }),
            });
        }
        drop(statement);

        let sent: HashSet<i64> = manifest.tracks.iter().map(|track| track.id).collect();
        let mut statement = self
            .conn
            .prepare("SELECT id, name, kind, rules FROM playlists ORDER BY id")?;
        let playlists = statement
            .query_map([], |row| {
                Ok(SyncPlaylist {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    rules: row.get(3)?,
                    tracks: Vec::new(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        drop(statement);
        let mut items = self.conn.prepare(
            "SELECT track_id FROM playlist_items WHERE playlist_id = ?1 ORDER BY position",
        )?;
        for mut playlist in playlists {
            playlist.tracks = items
                .query_map([playlist.id], |row| row.get::<_, i64>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?
                .into_iter()
                .filter(|id| sent.contains(id))
                .collect();
            manifest.playlists.push(playlist);
        }
        // The laptop's own listening and corrections, by its own ids (M19).
        let same = |id: i64| Some(id);
        manifest.history = export_history(
            &self.conn,
            now_ms() - HISTORY_DAYS * 86_400_000,
            0,
            0,
            &same,
        )?
        .0;
        manifest.marks = export_marks(&self.conn, &same)?;
        Ok((manifest, sources))
    }

    /// Where a cover's picture is on this machine: the picture itself when
    /// it is kept, otherwise the large thumbnail.
    pub fn sync_cover_file(&self, hash: &str) -> Result<Option<PathBuf>> {
        let original = self.covers_dir.join(cover::original_name(hash));
        if original.is_file() {
            return Ok(Some(original));
        }
        let thumb: Option<String> = self
            .conn
            .query_row(
                "SELECT thumb_512 FROM covers WHERE hash = ?1",
                [hash],
                |row| row.get(0),
            )
            .optional()?;
        Ok(thumb.map(|name| self.covers_dir.join(name)))
    }

    /// Pairs a phone.
    pub fn sync_add_device(&self, id: &str, name: &str, key_hex: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO sync_devices (id, name, key, paired_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, name, key_hex, now_ms()],
        )?;
        Ok(())
    }

    /// Forgets a phone; it can no longer sync.
    pub fn sync_remove_device(&self, id: &str) -> Result<bool> {
        Ok(self
            .conn
            .execute("DELETE FROM sync_devices WHERE id = ?1", [id])?
            > 0)
    }

    /// The paired phones.
    pub fn sync_devices(&self) -> Result<Vec<SyncDevice>> {
        let mut statement = self.conn.prepare(
            "SELECT id, name, paired_at, last_sync FROM sync_devices ORDER BY paired_at",
        )?;
        let devices = statement
            .query_map([], |row| {
                Ok(SyncDevice {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    paired_at: row.get(2)?,
                    last_sync: row.get(3)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(devices)
    }

    /// A paired phone's key, hex.
    pub fn sync_device_key(&self, id: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT key FROM sync_devices WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()?)
    }

    /// Notes that a phone synced just now.
    pub fn sync_device_seen(&self, id: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE sync_devices SET last_sync = ?2 WHERE id = ?1",
            params![id, now_ms()],
        )?;
        Ok(())
    }

    /// Adds a phone's statistics. A batch already added is not added again.
    /// The phone names songs by the ids the laptop gave at the last sync,
    /// and an id can belong to another song since (a folder let go of and
    /// added again), so every song is found by the path the phone has for
    /// it (`paths`, from the current manifest), and its plays, skips and
    /// marks go to the id at that path. A song the phone gives no path for
    /// is passed over.
    pub fn sync_apply_stats(
        &mut self,
        device: &str,
        batch: &StatsBatch,
        paths: &HashMap<i64, String>,
    ) -> Result<()> {
        let tx = self.conn.transaction()?;
        let last: Option<String> = tx
            .query_row(
                "SELECT last_batch FROM sync_devices WHERE id = ?1",
                [device],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        if last.as_deref() == Some(batch.batch.as_str()) {
            return Ok(());
        }
        let by_path: HashMap<&str, i64> = paths
            .iter()
            .map(|(id, path)| (path.as_str(), *id))
            .collect();
        let current: HashMap<i64, i64> = batch
            .tracks
            .iter()
            .filter_map(|delta| Some((delta.id, *by_path.get(delta.path.as_str())?)))
            .collect();
        for delta in &batch.tracks {
            let Some(&id) = current.get(&delta.id) else {
                continue;
            };
            let delta = StatsDelta {
                id,
                ..delta.clone()
            };
            if delta.plays == 0 && delta.skips == 0 && delta.rating_at.is_none() {
                // Sent only for its path.
                continue;
            }
            tx.execute(
                "INSERT INTO stats (track_id) VALUES (?1) ON CONFLICT(track_id) DO NOTHING",
                [delta.id],
            )?;
            tx.execute(
                "UPDATE stats SET
                     play_count = play_count + ?2,
                     skip_count = skip_count + ?3,
                     last_played = CASE WHEN ?4 IS NULL THEN last_played
                                        ELSE MAX(COALESCE(last_played, 0), ?4) END
                 WHERE track_id = ?1",
                params![delta.id, delta.plays, delta.skips, delta.last_played],
            )?;
            if let Some(at) = delta.rating_at {
                tx.execute(
                    "UPDATE stats SET rating = ?2, rating_at = ?3
                     WHERE track_id = ?1 AND COALESCE(rating_at, -1) < ?3",
                    params![delta.id, delta.rating.min(5), at],
                )?;
            }
        }
        let known = |id: i64| current.get(&id).copied();
        import_history(&tx, &batch.history, device, &known)?;
        import_marks(&tx, &batch.marks, &known)?;
        tx.execute(
            "UPDATE sync_devices SET last_batch = ?2 WHERE id = ?1",
            params![device, batch.batch],
        )?;
        tx.commit()?;
        Ok(())
    }

    // ---- The phone -------------------------------------------------------

    /// The statistics to send: a batch the laptop has not confirmed yet,
    /// or a new one with what was played since the last sync, under the
    /// name `batch`. What goes into a new batch stops counting as "since
    /// the last sync" at once, in the same transaction, so a batch lost on
    /// the way is sent again rather than counted again.
    pub fn sync_stats_batch(&mut self, batch: &str) -> Result<StatsBatch> {
        if let Some(pending) = self.setting(PENDING_KEY)? {
            if let Ok(pending) = serde_json::from_str::<StatsBatch>(&pending) {
                return Ok(pending);
            }
        }
        let tx = self.conn.transaction()?;
        let tracks = {
            let mut statement = tx.prepare(
                // Every song from the laptop, played or not: its path is how
                // the laptop finds it when the id has gone to another song.
                "SELECT f.remote_id, f.rel_path,
                        COALESCE(s.play_count, 0) - f.plays_base,
                        COALESCE(s.skip_count, 0) - f.skips_base,
                        s.last_played, COALESCE(s.rating, 0), s.rating_at
                 FROM sync_files f
                 JOIN tracks t ON t.path = f.local_path
                 LEFT JOIN stats s ON s.track_id = t.id
                 WHERE f.remote_id IS NOT NULL",
            )?;
            let rows = statement
                .query_map([], |row| {
                    Ok(StatsDelta {
                        id: row.get(0)?,
                        path: row.get(1)?,
                        plays: row.get::<_, i64>(2)?.max(0) as u32,
                        skips: row.get::<_, i64>(3)?.max(0) as u32,
                        last_played: row.get(4)?,
                        rating: row.get(5)?,
                        rating_at: row.get(6)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        tx.execute(
            "UPDATE sync_files SET
                 plays_base = (SELECT s.play_count FROM tracks t JOIN stats s ON s.track_id = t.id
                               WHERE t.path = sync_files.local_path),
                 skips_base = (SELECT s.skip_count FROM tracks t JOIN stats s ON s.track_id = t.id
                               WHERE t.path = sync_files.local_path)
             WHERE remote_id IS NOT NULL AND EXISTS
                 (SELECT 1 FROM tracks t JOIN stats s ON s.track_id = t.id
                  WHERE t.path = sync_files.local_path)",
            [],
        )?;
        // Songs named by the laptop's ids; the phone's own songs stay here.
        let remote: HashMap<i64, i64> = {
            let mut statement = tx.prepare(
                "SELECT t.id, f.remote_id FROM sync_files f JOIN tracks t ON t.path = f.local_path
                 WHERE f.remote_id IS NOT NULL",
            )?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<std::result::Result<HashMap<_, _>, _>>()?;
            rows
        };
        let to_laptop = |id: i64| remote.get(&id).copied();
        let sent = |key: &str| -> Result<i64> {
            Ok(tx
                .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                    row.get::<_, String>(0)
                })
                .optional()?
                .and_then(|value| value.parse().ok())
                .unwrap_or(0))
        };
        let (history, last_play, last_skip) = export_history(
            &tx,
            i64::MIN,
            sent(PLAYS_SENT_KEY)?,
            sent(SKIPS_SENT_KEY)?,
            &to_laptop,
        )?;
        for (key, last) in [(PLAYS_SENT_KEY, last_play), (SKIPS_SENT_KEY, last_skip)] {
            tx.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, last.to_string()],
            )?;
        }
        let marks = export_marks(&tx, &to_laptop)?;
        let batch = StatsBatch {
            batch: batch.to_string(),
            tracks,
            history,
            marks,
        };
        let json = serde_json::to_string(&batch)?;
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![PENDING_KEY, json],
        )?;
        tx.commit()?;
        Ok(batch)
    }

    /// The laptop has the batch: it need not be sent again.
    pub fn sync_stats_sent(&self) -> Result<()> {
        self.conn
            .execute("DELETE FROM settings WHERE key = ?1", [PENDING_KEY])?;
        Ok(())
    }

    /// What a sync from `manifest` into `root` has to do. Videos beside the
    /// songs are fetched only `with_videos`; without, the ones already here
    /// stay (taking them away is asked for apart, [`Library::sync_videos_here`]).
    pub fn sync_plan(&self, manifest: &Manifest, root: &Path, with_videos: bool) -> Result<Plan> {
        struct Known {
            rel: String,
            size: i64,
            mtime: i64,
            remote: Option<i64>,
        }
        let known: Vec<Known> = {
            let mut statement = self
                .conn
                .prepare("SELECT rel_path, size, mtime, remote_id FROM sync_files")?;
            let rows = statement
                .query_map([], |row| {
                    Ok(Known {
                        rel: row.get(0)?,
                        size: row.get(1)?,
                        mtime: row.get(2)?,
                        remote: row.get(3)?,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        let by_rel: HashMap<&str, &Known> = known.iter().map(|k| (k.rel.as_str(), k)).collect();
        let by_remote: HashMap<i64, &Known> =
            known.iter().filter_map(|k| Some((k.remote?, k))).collect();
        let mut plan = Plan {
            synced_songs: by_remote.len(),
            ..Plan::default()
        };
        // Everything the laptop names, so a move never lands on a path that
        // is in use and a removal never takes a path still wanted.
        let mut wanted: HashSet<&str> = HashSet::new();
        let videos: &[SyncFile] = if with_videos { &manifest.videos } else { &[] };
        for file in manifest
            .tracks
            .iter()
            .map(|track| &track.file)
            .chain(&manifest.files)
            .chain(videos)
        {
            if local_path(root, &file.path).is_some() {
                wanted.insert(&file.path);
            } else {
                plan.refused += 1;
            }
        }
        let unchanged = |k: &Known, file: &SyncFile| {
            k.size == file.size as i64
                && k.mtime == file.mtime
                && local_path(root, &file.path).is_some_and(|path| path.is_file())
        };
        let mut moved_from: HashSet<&str> = HashSet::new();
        for track in &manifest.tracks {
            if !wanted.contains(track.file.path.as_str()) {
                continue;
            }
            let fetch = Fetch {
                file: track.file.clone(),
                remote_id: Some(track.id),
            };
            // The same file at the same place is the same song, whatever id
            // the laptop gives it now (its ids change when a folder is let
            // go of and added again).
            if let Some(k) = by_rel.get(track.file.path.as_str()) {
                if unchanged(k, &track.file) {
                    if k.remote != Some(track.id) {
                        plan.adopt.push(fetch);
                    }
                    continue;
                }
                plan.fetch.push(fetch);
                continue;
            }
            // A new place: the song may have moved there.
            let moved = by_remote.get(&track.id).filter(|k| {
                k.size == track.file.size as i64
                    && k.mtime == track.file.mtime
                    && !wanted.contains(k.rel.as_str())
                    && !moved_from.contains(k.rel.as_str())
                    && local_path(root, &k.rel).is_some_and(|path| path.is_file())
            });
            match moved {
                Some(k) => {
                    moved_from.insert(&k.rel);
                    plan.moves.push((k.rel.clone(), track.file.path.clone()));
                }
                None => plan.fetch.push(fetch),
            }
        }
        for file in manifest.files.iter().chain(videos) {
            if !wanted.contains(file.path.as_str()) {
                continue;
            }
            match by_rel.get(file.path.as_str()) {
                Some(k) if unchanged(k, file) => {}
                _ => plan.fetch.push(Fetch {
                    file: file.clone(),
                    remote_id: None,
                }),
            }
        }
        // Covers and lyrics files first: a song read before its folder's
        // cover arrives keeps no cover until it changes again.
        plan.fetch.sort_by_key(|fetch| fetch.remote_id.is_some());
        for k in &known {
            if wanted.contains(k.rel.as_str())
                || moved_from.contains(k.rel.as_str())
                || (!with_videos && is_video(&k.rel))
            {
                continue;
            }
            plan.remove.push(k.rel.clone());
            if k.remote.is_some() {
                plan.removed_songs += 1;
            }
        }
        Ok(plan)
    }

    /// The videos beside songs that came from the laptop, with their sizes.
    pub fn sync_videos_here(&self) -> Result<Vec<(String, u64)>> {
        let mut statement = self
            .conn
            .prepare("SELECT rel_path, size FROM sync_files WHERE remote_id IS NULL")?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows
            .into_iter()
            .filter(|(rel, _)| is_video(rel))
            .map(|(rel, size)| (rel, size.max(0) as u64))
            .collect())
    }

    /// Notes a file that arrived complete at `local`.
    pub fn sync_record(&self, fetched: &Fetch, local: &Path) -> Result<()> {
        let local = path_text(local)?;
        // A song that got a new path keeps what the laptop knows of its plays.
        if let Some(id) = fetched.remote_id {
            self.conn.execute(
                "UPDATE sync_files SET remote_id = NULL WHERE remote_id = ?1 AND rel_path != ?2",
                params![id, fetched.file.path],
            )?;
        }
        self.conn.execute(
            "INSERT INTO sync_files (rel_path, local_path, size, mtime, remote_id)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(rel_path) DO UPDATE SET local_path = excluded.local_path,
                 size = excluded.size, mtime = excluded.mtime, remote_id = excluded.remote_id",
            params![
                fetched.file.path,
                local,
                fetched.file.size as i64,
                fetched.file.mtime,
                fetched.remote_id
            ],
        )?;
        Ok(())
    }

    /// Notes that a song moved from one path to another below the sync folder.
    pub fn sync_moved(&self, from: &str, to: &str, local: &Path) -> Result<()> {
        self.conn.execute(
            "UPDATE sync_files SET rel_path = ?2, local_path = ?3 WHERE rel_path = ?1",
            params![from, to, path_text(local)?],
        )?;
        Ok(())
    }

    /// Forgets a file that was removed: its row, and the song made of it.
    pub fn sync_forget(&self, rel: &str) -> Result<()> {
        let local: Option<String> = self
            .conn
            .query_row(
                "SELECT local_path FROM sync_files WHERE rel_path = ?1",
                [rel],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(local) = local {
            self.conn
                .execute("DELETE FROM tracks WHERE path = ?1", [&local])?;
        }
        self.conn
            .execute("DELETE FROM sync_files WHERE rel_path = ?1", [rel])?;
        self.conn.execute(
            "DELETE FROM albums WHERE id NOT IN (SELECT album_id FROM tracks WHERE album_id IS NOT NULL)",
            [],
        )?;
        Ok(())
    }

    /// Covers chosen in Onsa on the laptop that this phone does not have.
    pub fn sync_missing_covers(&self, manifest: &Manifest) -> Result<Vec<String>> {
        let mut missing = Vec::new();
        let mut seen = HashSet::new();
        for edit in manifest
            .tracks
            .iter()
            .flat_map(|track| &track.overrides)
            .filter(|edit| edit.field == crate::write::COVER)
        {
            let Some(hash) = edit.value.as_deref() else {
                continue;
            };
            if !seen.insert(hash) {
                continue;
            }
            let known = self
                .conn
                .query_row("SELECT 1 FROM covers WHERE hash = ?1", [hash], |_| Ok(()))
                .optional()?
                .is_some();
            if !known {
                missing.push(hash.to_string());
            }
        }
        Ok(missing)
    }

    /// Keeps a cover that came from the laptop, under the laptop's name for
    /// it (`hash`), so the laptop's edits find it. Answers whether the
    /// picture could be read.
    pub fn sync_add_cover(&self, hash: &str, bytes: &[u8]) -> Result<bool> {
        let Some(thumbnails) = cover::make_thumbnails(bytes, &self.covers_dir, Path::new("sync"))
        else {
            return Ok(false);
        };
        self.conn.execute(
            "INSERT INTO covers (hash, width, height, thumb_128, thumb_512)
             VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(hash) DO NOTHING",
            params![
                hash,
                thumbnails.width,
                thumbnails.height,
                thumbnails.thumb_128,
                thumbnails.thumb_512
            ],
        )?;
        Ok(true)
    }

    /// Takes over the laptop's edits, lyrics, statistics and playlists,
    /// once the files are in place and in the library. All or nothing.
    pub fn sync_finish(&mut self, manifest: &Manifest) -> Result<()> {
        let tx = self.conn.transaction()?;
        let mut local_ids: HashMap<i64, i64> = HashMap::new();
        {
            let mut statement = tx.prepare(
                "SELECT f.remote_id, t.id FROM sync_files f JOIN tracks t ON t.path = f.local_path
                 WHERE f.remote_id IS NOT NULL",
            )?;
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            for row in rows {
                let (remote, local) = row?;
                local_ids.insert(remote, local);
            }
        }
        for track in &manifest.tracks {
            let Some(&id) = local_ids.get(&track.id) else {
                continue;
            };
            finish_track(&tx, id, track)?;
        }
        finish_playlists(&tx, manifest, &local_ids)?;
        let to_phone = |id: i64| local_ids.get(&id).copied();
        import_history(&tx, &manifest.history, "laptop", &to_phone)?;
        import_marks(&tx, &manifest.marks, &to_phone)?;
        tx.commit()?;
        Ok(())
    }
}

/// `a/b/song.flac` → `a/b/song`.
fn strip_extension(relative: &str) -> &str {
    let name_start = relative.rfind('/').map_or(0, |slash| slash + 1);
    match relative[name_start..].rfind('.') {
        Some(dot) if dot > 0 => &relative[..name_start + dot],
        _ => relative,
    }
}

fn finish_track(tx: &Transaction<'_>, id: i64, track: &SyncTrack) -> Result<()> {
    // Edits: the laptop's set, as it is.
    let current: Vec<SyncOverride> = {
        let mut statement = tx.prepare_cached(
            "SELECT field, value, unwritten FROM overrides WHERE track_id = ?1 ORDER BY field",
        )?;
        let rows = statement
            .query_map([id], |row| {
                Ok(SyncOverride {
                    field: row.get(0)?,
                    value: row.get(1)?,
                    unwritten: row.get(2)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows
    };
    if current != track.overrides {
        tx.execute("DELETE FROM overrides WHERE track_id = ?1", [id])?;
        for edit in &track.overrides {
            tx.execute(
                "INSERT INTO overrides (track_id, field, value, unwritten) VALUES (?1, ?2, ?3, ?4)",
                params![id, edit.field, edit.value, edit.unwritten],
            )?;
        }
        if let Some(edit) = track
            .overrides
            .iter()
            .find(|edit| edit.field == crate::write::COVER)
        {
            tx.execute(
                "UPDATE tracks SET cover_id = (SELECT id FROM covers WHERE hash = ?2) WHERE id = ?1",
                params![id, edit.value],
            )?;
        }
        // shortcut: a cover edit the laptop took back leaves the phone's
        // cover as it was until the file is read again; rare enough for now.
        tx.execute("DELETE FROM tracks_fts WHERE rowid = ?1", [id])?;
        tx.execute(
            "INSERT INTO tracks_fts (rowid, title, artist, album, album_artist, genre)
             SELECT id, title, artist, album, album_artist, genre FROM track_view WHERE id = ?1",
            [id],
        )?;
    }

    // Lyrics from the internet, and the offset.
    match &track.lyrics {
        Some(words) => {
            tx.execute(
                "INSERT INTO lyrics (track_id, source, text, synced, offset_ms, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(track_id) DO UPDATE SET source = excluded.source,
                     text = excluded.text, synced = excluded.synced,
                     offset_ms = excluded.offset_ms, fetched_at = excluded.fetched_at",
                params![
                    id,
                    words.source,
                    words.text,
                    words.synced,
                    words.offset_ms,
                    words.fetched_at
                ],
            )?;
        }
        None => {
            tx.execute("DELETE FROM lyrics WHERE track_id = ?1", [id])?;
        }
    }

    // Statistics: the laptop's totals, plus what was played here since the
    // batch was made.
    let laptop = track.stats;
    tx.execute(
        "INSERT INTO stats (track_id) VALUES (?1) ON CONFLICT(track_id) DO NOTHING",
        [id],
    )?;
    tx.execute(
        "UPDATE stats SET
             play_count = ?2 + MAX(0, play_count - (SELECT plays_base FROM sync_files f
                 JOIN tracks t ON t.path = f.local_path WHERE t.id = ?1)),
             skip_count = ?3 + MAX(0, skip_count - (SELECT skips_base FROM sync_files f
                 JOIN tracks t ON t.path = f.local_path WHERE t.id = ?1)),
             last_played = CASE WHEN ?4 IS NULL THEN last_played
                                ELSE MAX(COALESCE(last_played, 0), ?4) END
         WHERE track_id = ?1",
        params![id, laptop.plays, laptop.skips, laptop.last_played],
    )?;
    tx.execute(
        "UPDATE sync_files SET plays_base = ?2, skips_base = ?3
         WHERE local_path = (SELECT path FROM tracks WHERE id = ?1)",
        params![id, laptop.plays, laptop.skips],
    )?;
    if let Some(at) = laptop.rating_at {
        tx.execute(
            "UPDATE stats SET rating = ?2, rating_at = ?3
             WHERE track_id = ?1 AND COALESCE(rating_at, -1) <= ?3",
            params![id, laptop.rating.min(5), at],
        )?;
    }

    // What it sounds like, as the laptop measured it.
    if let Some(features) = track.features {
        crate::features::store(tx, id, features.version, features.measures)?;
    }
    Ok(())
}

fn finish_playlists(
    tx: &Transaction<'_>,
    manifest: &Manifest,
    local_ids: &HashMap<i64, i64>,
) -> Result<()> {
    let now = now_ms();
    let mut kept = HashSet::new();
    for playlist in &manifest.playlists {
        if playlist.kind != "manual" && playlist.kind != "smart" {
            continue;
        }
        kept.insert(playlist.id);
        let existing: Option<i64> = tx
            .query_row(
                "SELECT playlist_id FROM sync_playlists WHERE remote_id = ?1",
                [playlist.id],
                |row| row.get(0),
            )
            .optional()?;
        let id = match existing {
            Some(id) => {
                tx.execute(
                    "UPDATE playlists SET name = ?2, kind = ?3, rules = ?4, updated_at = ?5
                     WHERE id = ?1 AND (name != ?2 OR kind != ?3 OR rules IS NOT ?4)",
                    params![id, playlist.name, playlist.kind, playlist.rules, now],
                )?;
                id
            }
            None => {
                tx.execute(
                    "INSERT INTO playlists (name, kind, rules, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?4)",
                    params![playlist.name, playlist.kind, playlist.rules, now],
                )?;
                let id = tx.last_insert_rowid();
                tx.execute(
                    "INSERT INTO sync_playlists (remote_id, playlist_id) VALUES (?1, ?2)",
                    params![playlist.id, id],
                )?;
                id
            }
        };
        let wanted: Vec<i64> = playlist
            .tracks
            .iter()
            .filter_map(|remote| local_ids.get(remote).copied())
            .collect();
        let current: Vec<i64> = {
            let mut statement = tx.prepare_cached(
                "SELECT track_id FROM playlist_items WHERE playlist_id = ?1 ORDER BY position",
            )?;
            let rows = statement
                .query_map([id], |row| row.get(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        if current != wanted {
            tx.execute("DELETE FROM playlist_items WHERE playlist_id = ?1", [id])?;
            for (position, track) in wanted.iter().enumerate() {
                tx.execute(
                    "INSERT INTO playlist_items (playlist_id, position, track_id) VALUES (?1, ?2, ?3)",
                    params![id, position as i64, track],
                )?;
            }
            tx.execute(
                "UPDATE playlists SET updated_at = ?2 WHERE id = ?1",
                params![id, now],
            )?;
        }
    }
    // Playlists the laptop no longer has.
    let gone: Vec<(i64, i64)> = {
        let mut statement = tx.prepare("SELECT remote_id, playlist_id FROM sync_playlists")?;
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows.into_iter()
            .filter(|(remote, _)| !kept.contains(remote))
            .collect()
    };
    for (_, playlist) in gone {
        tx.execute("DELETE FROM playlists WHERE id = ?1", [playlist])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_inside_the_folder() {
        let root = Path::new("sync");
        assert_eq!(
            local_path(root, "Music/A/b.flac"),
            Some(root.join("Music").join("A").join("b.flac"))
        );
        for bad in ["", "../x", "a/../../x", "/etc/passwd", "a//b", "a/./b"] {
            assert_eq!(local_path(root, bad), None, "{bad}");
        }
        // A drive is only a drive on Windows; elsewhere `C:` is a name.
        #[cfg(windows)]
        assert_eq!(local_path(root, "C:/x"), None);
    }

    #[test]
    fn folder_names_do_not_collide() {
        let names = folder_names(&[
            (1, "/home/a/Music".into()),
            (2, "/mnt/b/music".into()),
            (3, "/".into()),
        ]);
        assert_eq!(names[&1], "Music");
        assert_eq!(names[&2], "music (2)");
        assert_eq!(names[&3], "Music (3)");
    }

    #[test]
    fn extensions_come_off_the_name_only() {
        assert_eq!(strip_extension("a.b/song.flac"), "a.b/song");
        assert_eq!(strip_extension("a.b/song"), "a.b/song");
        assert_eq!(strip_extension("a/.hidden"), "a/.hidden");
    }

    #[test]
    fn large_removals_are_asked_about() {
        let plan = |removed, synced| Plan {
            removed_songs: removed,
            synced_songs: synced,
            ..Plan::default()
        };
        assert!(!plan(0, 0).removal_needs_asking());
        assert!(!plan(10, 100).removal_needs_asking());
        assert!(plan(11, 100).removal_needs_asking());
        assert!(!plan(20, 1000).removal_needs_asking());
        assert!(plan(21, 1000).removal_needs_asking());
        assert!(plan(1, 5).removal_needs_asking());
    }
}
