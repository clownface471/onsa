//! Scanning folders into the library (SPEC §5.2).
//!
//! The first scan reads every file; later scans skip files whose size and
//! modification time did not change, so an unchanged library rescans in a
//! fraction of the time. Writes go in batched transactions. A file that is
//! gone is marked missing rather than deleted, so its statistics and
//! playlist entries survive a drive that is only unplugged; the user clears
//! missing files explicitly.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::{params, OptionalExtension, Transaction};

use crate::cover;
use crate::db::Library;
use crate::error::{Error, Result};
use crate::tags::{self, TrackMeta};

/// File extensions the scanner picks up: the formats the engine plays
/// (SPEC §3.2), music videos among them (M18). WebM and Matroska tags are
/// read through symphonia, since lofty does not know them.
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "flac", "mp3", "m4a", "m4b", "mp4", "aac", "ogg", "oga", "opus", "wav", "wave", "aif", "aiff",
    "aifc", "webm", "mkv", "m4v",
];

/// Containers whose file is the music video itself: the song's own file is
/// played as its picture (SPEC M18). One without a picture simply shows the
/// cover, as the webview reports nothing to draw.
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "m4v", "webm", "mkv"];

/// Extensions a video beside a song may have, in the order they are looked
/// for: VP9 first, the format Onsa downloads, then H.264 (SPEC M18).
pub const VIDEO_BESIDE_EXTENSIONS: &[&str] = &["webm", "mp4"];

/// `<name>.<what>.<extension>` beside `song`, for the files that go with it.
pub fn beside_song(song: &Path, what: &str, extension: &str) -> PathBuf {
    let mut name = song.file_stem().unwrap_or_default().to_os_string();
    name.push(format!(".{what}.{extension}"));
    song.with_file_name(name)
}

/// The 16:9 thumbnail that goes with `song` (SPEC M18).
pub fn thumb_beside(song: &Path) -> PathBuf {
    beside_song(song, "thumb", "jpg")
}

/// Where the frame taken from a song's video is kept when nothing may be
/// written beside the song: the phone's own music (decision 2026-12-12).
fn frame_in(covers_dir: &Path, song: &str) -> PathBuf {
    covers_dir
        .join("frames")
        .join(format!("{}.jpg", cover::sha256_hex(song.as_bytes())))
}

/// The song a file beside it goes with, by name: the stem of
/// `<name>.video.webm` or `<name>.thumb.jpg`, when the file is one.
fn owner_stem(path: &Path) -> Option<&std::ffi::OsStr> {
    let stem = Path::new(path.file_stem()?);
    let what = stem.extension()?.to_str()?;
    let extension = path.extension()?.to_str()?;
    let known = (what.eq_ignore_ascii_case("video")
        && VIDEO_BESIDE_EXTENSIONS
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known)))
        || (what.eq_ignore_ascii_case("thumb") && extension.eq_ignore_ascii_case("jpg"));
    known.then(|| stem.file_stem()).flatten()
}

/// Files written per transaction.
const BATCH_FILES: usize = 200;

/// Where a scan stands, reported after every batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScanProgress {
    /// Audio files found so far.
    pub seen: u64,
    /// Files whose tags were read.
    pub read: u64,
    /// Files skipped because they did not change.
    pub unchanged: u64,
    /// Files that could not be read.
    pub failed: u64,
}

/// The outcome of a scan.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScanReport {
    /// Audio files found.
    pub seen: u64,
    /// Files whose tags were read.
    pub read: u64,
    /// Files skipped because they did not change.
    pub unchanged: u64,
    /// Files that could not be read, recorded as failed.
    pub failed: u64,
    /// Tracks newly marked missing.
    pub missing: u64,
    /// How long the scan took.
    pub elapsed: Duration,
}

/// A song whose file is gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingTrack {
    /// The song.
    pub id: i64,
    /// Where its file was, in full.
    pub path: String,
    /// Its title, if it has one.
    pub title: Option<String>,
    /// Its artist, if it has one.
    pub artist: Option<String>,
    /// Not to be cleared out now: its library folder is not there (an
    /// unplugged drive), the nearest folder above it that is there cannot
    /// be read, or the file is back. Gone is not the same as out of sight.
    pub held: bool,
}

/// Whether the missing file at `file`, in the library folder `root`, is
/// [held back](MissingTrack::held). Whatever cannot be told counts as held.
fn held_back(root: &Path, file: &Path) -> bool {
    if !matches!(file.try_exists(), Ok(false)) || !root.is_dir() {
        return true;
    }
    for dir in file.ancestors().skip(1) {
        match dir.try_exists() {
            Ok(true) => return std::fs::read_dir(dir).is_err(),
            Ok(false) if dir != root => {}
            _ => return true,
        }
    }
    true
}

/// Whether the file is one that goes beside a song: `<name>.video.webm`,
/// `<name>.video.mp4` or `<name>.thumb.jpg` (SPEC M18).
pub fn is_beside(path: &Path) -> bool {
    owner_stem(path).is_some()
}

/// Whether the scanner handles this file, by extension. A video beside a
/// song is not a song of its own, and neither is the copy a tag write works
/// on (`.onsa-<stamp>-<name>`): taken in, it stays behind as a missing twin.
pub fn is_supported(path: &Path) -> bool {
    owner_stem(path).is_none()
        && !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(".onsa-"))
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                SUPPORTED_EXTENSIONS
                    .iter()
                    .any(|known| extension.eq_ignore_ascii_case(known))
            })
}

pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

pub(crate) fn mtime_ms(metadata: &std::fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis() as i64)
}

pub(crate) fn path_text(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::NonUnicodePath(path.to_path_buf()))
}

/// A LIKE pattern matching everything below `dir`.
pub(crate) fn below(dir: &str) -> String {
    let mut pattern = String::with_capacity(dir.len() + 2);
    for c in dir.trim_end_matches(['/', '\\']).chars() {
        if matches!(c, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    if std::path::MAIN_SEPARATOR == '\\' {
        pattern.push_str("\\\\");
    } else {
        pattern.push(std::path::MAIN_SEPARATOR);
    }
    pattern.push('%');
    pattern
}

/// Supported files under `dir`, sorted. Hidden and symlinked directories
/// are skipped (a symlink loop must not hang a scan).
/// Where a listed library folder takes its files from.
pub(crate) type Lister = Box<dyn Fn() -> Vec<PathBuf> + Send>;

/// A query for a song the laptop sent that `copy` (a table with `path`,
/// `title`, `artist`, `album` and `duration_ms`) is a copy of: the same
/// artist, title and album, or, untagged, the same file name, and a length
/// within two seconds (SPEC §15 A5).
fn sent_twin(copy: &str) -> String {
    format!(
        "SELECT 1 FROM tracks sent JOIN sync_files f ON f.local_path = sent.path
         WHERE sent.status != 'missing'
           AND abs(IFNULL(sent.duration_ms, 0) - IFNULL({copy}.duration_ms, 0)) <= 2000
           AND CASE
               WHEN {copy}.title IS NULL OR sent.title IS NULL
                   THEN onsa_stem(sent.path) = onsa_stem({copy}.path) COLLATE NOCASE
               ELSE sent.title = {copy}.title COLLATE NOCASE
                   AND IFNULL(sent.artist, '') = IFNULL({copy}.artist, '') COLLATE NOCASE
                   AND IFNULL(sent.album, '') = IFNULL({copy}.album, '') COLLATE NOCASE
           END"
    )
}

/// Leaves out of the library the tracks of a listed folder that are copies
/// of songs the laptop sent: the laptop's copy is the one shown, with its
/// edits, lyrics and statistics. The file is never touched.
fn hide_synced_copies(tx: &Transaction<'_>, folder_id: i64) -> Result<usize> {
    tx.execute(
        &format!(
            "INSERT OR REPLACE INTO hidden_copies
                 (path, folder_id, mtime, size, title, artist, album, duration_ms)
             SELECT path, folder_id, mtime, size, title, artist, album, duration_ms
             FROM tracks WHERE folder_id = ?1 AND EXISTS ({})",
            sent_twin("tracks")
        ),
        [folder_id],
    )?;
    Ok(tx.execute(
        "DELETE FROM tracks WHERE folder_id = ?1
         AND path IN (SELECT path FROM hidden_copies WHERE folder_id = ?1)",
        [folder_id],
    )?)
}

fn audio_files(dir: &Path) -> Vec<PathBuf> {
    audio_files_apart_from(dir, &[])
}

/// The same, with subfolders the listener asked Onsa to leave alone pruned
/// from the walk (SPEC §15, M13). A pruned folder is never read at all, so
/// a sample library of ten thousand one-second files costs nothing.
fn audio_files_apart_from(dir: &Path, excluded: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        if excluded.iter().any(|one| dir.starts_with(one)) {
            continue;
        }
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                tracing::warn!(dir = %dir.display(), "cannot read folder: {error}");
                continue;
            }
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            let hidden = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with('.'));
            if kind.is_dir() {
                if !hidden {
                    pending.push(path);
                }
            } else if (kind.is_file() || kind.is_symlink()) && is_supported(&path) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Writes tracks, albums and covers within one transaction.
pub(crate) struct Indexer {
    covers_dir: PathBuf,
    /// Cover of each folder already looked at in this run.
    folder_covers: HashMap<PathBuf, Option<i64>>,
    /// Hashes of covers that could not be decoded, so each is tried once.
    broken_covers: HashSet<String>,
}

impl Indexer {
    pub(crate) fn new(covers_dir: &Path) -> Self {
        Self {
            covers_dir: covers_dir.to_path_buf(),
            folder_covers: HashMap::new(),
            broken_covers: HashSet::new(),
        }
    }

    /// Reads a file and stores it. Returns whether it could be read.
    pub(crate) fn index(
        &mut self,
        tx: &Transaction<'_>,
        folder_id: i64,
        path: &Path,
        text: &str,
        mtime: i64,
        size: i64,
    ) -> Result<bool> {
        match tags::read(path) {
            Ok(meta) => {
                let cover_id = self.cover_for(tx, path, meta.picture.as_deref())?;
                let album_id = album_for(tx, &meta, cover_id)?;
                upsert(
                    tx, folder_id, text, mtime, size, &meta, album_id, cover_id, "ok",
                )?;
                // A cover the listener chose or took away in Onsa outlasts
                // reading the file again, as every other override does.
                tx.execute(
                    "UPDATE tracks
                        SET cover_id = (SELECT c.id FROM covers c WHERE c.hash = o.value)
                       FROM overrides o
                      WHERE o.track_id = tracks.id AND o.field = 'cover' AND tracks.path = ?1",
                    [text],
                )?;
                self.attach_beside(tx, path, text)?;
                Ok(true)
            }
            Err(reason) => {
                tracing::warn!(path = %path.display(), "cannot read the file, recorded as failed: {reason}");
                upsert(
                    tx,
                    folder_id,
                    text,
                    mtime,
                    size,
                    &TrackMeta::default(),
                    None,
                    None,
                    "failed",
                )?;
                Ok(false)
            }
        }
    }

    /// Points the song at its video and its 16:9 thumbnail (SPEC M18): the
    /// song's own file when it is a music video, else a video beside it,
    /// and `<name>.thumb.jpg` beside it.
    pub(crate) fn attach_beside(
        &mut self,
        tx: &Transaction<'_>,
        path: &Path,
        text: &str,
    ) -> Result<()> {
        let own = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                VIDEO_EXTENSIONS
                    .iter()
                    .any(|known| extension.eq_ignore_ascii_case(known))
            });
        let video = if own {
            Some(path.to_path_buf())
        } else {
            VIDEO_BESIDE_EXTENSIONS
                .iter()
                .map(|extension| beside_song(path, "video", extension))
                .find(|candidate| candidate.is_file())
        };
        let video = video.and_then(|video| video.file_name()?.to_str().map(str::to_owned));
        // A video in a folder Onsa only reads keeps its frame in the cache.
        let beside = thumb_beside(path);
        let thumb = if beside.is_file() {
            beside
        } else {
            frame_in(&self.covers_dir, text)
        };
        let thumb_id = match std::fs::read(&thumb) {
            Ok(bytes) => self.cover_from_bytes(tx, &bytes, &thumb)?,
            Err(_) => None,
        };
        tx.execute(
            "UPDATE tracks SET video = ?2, thumb_id = ?3 WHERE path = ?1",
            params![text, video, thumb_id],
        )?;
        Ok(())
    }

    fn cover_for(
        &mut self,
        tx: &Transaction<'_>,
        track: &Path,
        embedded: Option<&[u8]>,
    ) -> Result<Option<i64>> {
        if let Some(bytes) = embedded {
            if let Some(id) = self.cover_from_bytes(tx, bytes, track)? {
                return Ok(Some(id));
            }
        }
        let Some(dir) = track.parent() else {
            return Ok(None);
        };
        if let Some(known) = self.folder_covers.get(dir) {
            return Ok(*known);
        }
        let id = match cover::folder_image(dir) {
            Some(image) => match std::fs::read(&image) {
                Ok(bytes) => self.cover_from_bytes(tx, &bytes, &image)?,
                Err(error) => {
                    tracing::warn!(image = %image.display(), "cannot read the cover: {error}");
                    None
                }
            },
            None => None,
        };
        self.folder_covers.insert(dir.to_path_buf(), id);
        Ok(id)
    }

    fn cover_from_bytes(
        &mut self,
        tx: &Transaction<'_>,
        bytes: &[u8],
        origin: &Path,
    ) -> Result<Option<i64>> {
        let hash = cover::sha256_hex(bytes);
        if self.broken_covers.contains(&hash) {
            return Ok(None);
        }
        let known = tx
            .query_row("SELECT id FROM covers WHERE hash = ?1", [&hash], |row| {
                row.get(0)
            })
            .optional()?;
        if known.is_some() {
            return Ok(known);
        }
        let Some(thumbnails) = cover::make_thumbnails(bytes, &self.covers_dir, origin) else {
            self.broken_covers.insert(hash);
            return Ok(None);
        };
        tx.execute(
            "INSERT INTO covers (hash, width, height, thumb_128, thumb_512)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                thumbnails.hash,
                thumbnails.width,
                thumbnails.height,
                thumbnails.thumb_128,
                thumbnails.thumb_512
            ],
        )?;
        Ok(Some(tx.last_insert_rowid()))
    }
}

/// The album a track belongs to, created on first sight. An album is its
/// title plus its album artist (or, lacking one, the track artist).
fn album_for(tx: &Transaction<'_>, meta: &TrackMeta, cover_id: Option<i64>) -> Result<Option<i64>> {
    let Some(title) = meta.album.as_deref() else {
        return Ok(None);
    };
    let artist = meta
        .album_artist
        .as_deref()
        .or(meta.artist.as_deref())
        .unwrap_or("");
    tx.prepare_cached(
        "INSERT INTO albums (title, album_artist, year, cover_id) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(title, album_artist) DO UPDATE SET
             year = COALESCE(albums.year, excluded.year),
             cover_id = COALESCE(albums.cover_id, excluded.cover_id)",
    )?
    .execute(params![title, artist, meta.year, cover_id])?;
    Ok(Some(tx.query_row(
        "SELECT id FROM albums WHERE title = ?1 AND album_artist = ?2",
        params![title, artist],
        |row| row.get(0),
    )?))
}

#[allow(clippy::too_many_arguments)]
fn upsert(
    tx: &Transaction<'_>,
    folder_id: i64,
    path: &str,
    mtime: i64,
    size: i64,
    meta: &TrackMeta,
    album_id: Option<i64>,
    cover_id: Option<i64>,
    status: &str,
) -> Result<()> {
    let source_id = crate::downloads::video_id_in_name(path);
    if let Some(source) = source_id {
        claim_by_source(tx, folder_id, path, source)?;
    }
    tx.prepare_cached(
        "INSERT INTO tracks (
             path, folder_id, mtime, size, duration_ms, codec, sample_rate, bit_depth,
             channels, bitrate, title, artist, album, album_artist, track_number,
             track_total, disc_number, disc_total, year, genre, composer,
             rg_track_gain, rg_track_peak, rg_album_gain, rg_album_peak,
             album_id, cover_id, status, added_at, source_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                 ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30)
         ON CONFLICT(path) DO UPDATE SET
             folder_id = excluded.folder_id, mtime = excluded.mtime, size = excluded.size,
             duration_ms = excluded.duration_ms, codec = excluded.codec,
             sample_rate = excluded.sample_rate, bit_depth = excluded.bit_depth,
             channels = excluded.channels, bitrate = excluded.bitrate,
             title = excluded.title, artist = excluded.artist, album = excluded.album,
             album_artist = excluded.album_artist, track_number = excluded.track_number,
             track_total = excluded.track_total, disc_number = excluded.disc_number,
             disc_total = excluded.disc_total, year = excluded.year, genre = excluded.genre,
             composer = excluded.composer, rg_track_gain = excluded.rg_track_gain,
             rg_track_peak = excluded.rg_track_peak, rg_album_gain = excluded.rg_album_gain,
             rg_album_peak = excluded.rg_album_peak, album_id = excluded.album_id,
             cover_id = excluded.cover_id, status = excluded.status,
             source_id = COALESCE(excluded.source_id, tracks.source_id)",
    )?
    .execute(params![
        path,
        folder_id,
        mtime,
        size,
        meta.duration_ms,
        meta.codec,
        meta.sample_rate,
        meta.bit_depth,
        meta.channels,
        meta.bitrate,
        meta.title,
        meta.artist,
        meta.album,
        meta.album_artist,
        meta.track_number,
        meta.track_total,
        meta.disc_number,
        meta.disc_total,
        meta.year,
        meta.genre,
        meta.composer,
        meta.rg_track_gain,
        meta.rg_track_peak,
        meta.rg_album_gain,
        meta.rg_album_peak,
        album_id,
        cover_id,
        status,
        now_ms(),
        source_id
    ])?;
    Ok(())
}

/// Gives a file that came from `source` the row of the song it is again: a
/// song whose file is gone (missing, or no longer on disk) and that came
/// from the same video. Its play history, ratings and playlist places come
/// with it, as when the listener downloads a missing song once more.
///
/// A file that already has its row at `path` is left alone, and so is a song
/// whose own file is still there: two copies of one video are two songs.
fn claim_by_source(tx: &Transaction<'_>, folder_id: i64, path: &str, source: &str) -> Result<()> {
    let here: Option<i64> = tx
        .query_row("SELECT id FROM tracks WHERE path = ?1", [path], |row| {
            row.get(0)
        })
        .optional()?;
    if here.is_some() {
        return Ok(());
    }
    let candidates: Vec<(i64, String, String)> = tx
        .prepare_cached(
            "SELECT id, path, status FROM tracks WHERE source_id = ?1 ORDER BY status = 'missing' DESC, id",
        )?
        .query_map([source], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let gone = candidates
        .into_iter()
        .find(|(_, old, status)| status == "missing" || !Path::new(old).exists());
    if let Some((id, old, _)) = gone {
        tx.execute(
            "UPDATE tracks SET path = ?2, folder_id = ?3, status = 'ok' WHERE id = ?1",
            params![id, path, folder_id],
        )?;
        tracing::info!(track = id, from = %old, to = %path, "a song fetched again keeps its row");
    }
    Ok(())
}

/// What the watcher's changes did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChangeReport {
    /// Files added or re-read.
    pub updated: u64,
    /// Tracks marked missing.
    pub missing: u64,
    /// Tracks that moved to a new path, keeping their identity.
    pub moved: u64,
}

impl Library {
    /// Adds a folder to watch and scan. Returns its id; adding it twice is
    /// harmless.
    pub fn add_folder(&mut self, path: &Path) -> Result<i64> {
        let absolute = std::path::absolute(path).map_err(|source| Error::io(path, source))?;
        let text = path_text(&absolute)?;
        self.conn.execute(
            "INSERT INTO folders (path, added_at) VALUES (?1, ?2) ON CONFLICT(path) DO NOTHING",
            params![text, now_ms()],
        )?;
        Ok(self
            .conn
            .query_row("SELECT id FROM folders WHERE path = ?1", [&text], |row| {
                row.get(0)
            })?)
    }

    /// Forgets a folder and every track in it, with their statistics.
    pub fn remove_folder(&mut self, path: &Path) -> Result<bool> {
        let absolute = std::path::absolute(path).map_err(|source| Error::io(path, source))?;
        let removed = self.conn.execute(
            "DELETE FROM folders WHERE path = ?1",
            [path_text(&absolute)?],
        )?;
        self.remove_orphans()?;
        Ok(removed > 0)
    }

    /// The watched folders.
    pub fn folder_paths(&self) -> Result<Vec<PathBuf>> {
        let mut statement = self
            .conn
            .prepare_cached("SELECT path FROM folders ORDER BY path")?;
        let paths = statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(paths.into_iter().map(PathBuf::from).collect())
    }

    /// The songs marked missing, by path, each saying whether it may be
    /// cleared out now.
    pub fn missing_tracks(&self) -> Result<Vec<MissingTrack>> {
        let mut statement = self.conn.prepare(
            "SELECT v.id, v.path, v.title, v.artist, f.path
             FROM track_view v JOIN folders f ON f.id = v.folder_id
             WHERE v.status = 'missing'
             ORDER BY v.path",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows
            .into_iter()
            .map(|(id, path, title, artist, root)| MissingTrack {
                held: held_back(Path::new(&root), Path::new(&path)),
                id,
                path,
                title,
                artist,
            })
            .collect())
    }

    /// Takes the given missing songs out of the library, with their
    /// history, rating, playlist places and marks (SPEC §5.2: only when the
    /// listener asks). Files are never touched. A song that is not missing,
    /// or that is [held back](MissingTrack::held), stays: the question is
    /// asked of the disk again here, not taken from the list on screen.
    /// Returns how many went.
    pub fn forget_missing(&mut self, ids: &[i64]) -> Result<u64> {
        let wanted: HashSet<i64> = ids.iter().copied().collect();
        let gone: Vec<i64> = self
            .missing_tracks()?
            .into_iter()
            .filter(|track| !track.held && wanted.contains(&track.id))
            .map(|track| track.id)
            .collect();
        let tx = self.conn.transaction()?;
        for id in &gone {
            tx.execute(
                "DELETE FROM tracks WHERE id = ?1 AND status = 'missing'",
                [id],
            )?;
        }
        tx.commit()?;
        self.remove_orphans()?;
        tracing::info!(tracks = gone.len(), "missing songs cleared out");
        Ok(gone.len() as u64)
    }

    /// [`Self::forget_missing`] for every missing song that may go.
    pub fn purge_missing(&mut self) -> Result<u64> {
        let ids: Vec<i64> = self
            .missing_tracks()?
            .iter()
            .map(|track| track.id)
            .collect();
        self.forget_missing(&ids)
    }

    fn remove_orphans(&self) -> Result<()> {
        self.conn.execute(
            "DELETE FROM albums WHERE id NOT IN (SELECT album_id FROM tracks WHERE album_id IS NOT NULL)",
            [],
        )?;
        Ok(())
    }

    /// Takes the files of the library folder at `root` from `list` instead
    /// of walking it (SPEC §15 A5: all music on a phone, as MediaStore knows
    /// it, under `/storage`). Tracks of that folder that are copies of songs
    /// the laptop sent are hidden while the laptop's copy is there.
    pub fn list_folder(&mut self, root: PathBuf, list: impl Fn() -> Vec<PathBuf> + Send + 'static) {
        self.listers.insert(root, Box::new(list));
    }

    /// Whether the folder at `root` is listed rather than walked (and so
    /// not watched either: its list is read again at each scan).
    pub fn is_listed(&self, root: &Path) -> bool {
        self.listers.contains_key(root)
    }

    /// Scans every folder. `progress` hears about every batch.
    pub fn scan(&mut self, mut progress: impl FnMut(&ScanProgress)) -> Result<ScanReport> {
        let started = Instant::now();
        let folders: Vec<(i64, String)> = {
            let mut statement = self.conn.prepare_cached("SELECT id, path FROM folders")?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        let mut report = ScanReport::default();
        let mut indexer = Indexer::new(&self.covers_dir);
        for (folder_id, root) in folders {
            self.scan_folder(
                folder_id,
                Path::new(&root),
                &mut indexer,
                &mut report,
                &mut progress,
            )?;
        }
        report.elapsed = started.elapsed();
        tracing::info!(
            seen = report.seen,
            read = report.read,
            unchanged = report.unchanged,
            failed = report.failed,
            missing = report.missing,
            ms = report.elapsed.as_millis() as u64,
            "scan finished"
        );
        Ok(report)
    }

    fn scan_folder(
        &mut self,
        folder_id: i64,
        root: &Path,
        indexer: &mut Indexer,
        report: &mut ScanReport,
        progress: &mut dyn FnMut(&ScanProgress),
    ) -> Result<()> {
        let known: HashMap<String, (i64, i64, String)> = {
            let mut statement = self.conn.prepare_cached(
                "SELECT path, mtime, size, status FROM tracks WHERE folder_id = ?1",
            )?;
            let rows = statement
                .query_map([folder_id], |row| {
                    Ok((row.get(0)?, (row.get(1)?, row.get(2)?, row.get(3)?)))
                })?
                .collect::<std::result::Result<HashMap<_, _>, _>>()?;
            rows
        };

        // An unreachable folder (an unplugged drive) leaves everything in it
        // missing, never deleted.
        let excluded = self.exclusions()?;
        let listed = self.listers.get(root).map(|list| list());
        let is_listed = listed.is_some();
        let files = if let Some(files) = listed {
            files
                .into_iter()
                .filter(|path| {
                    path.starts_with(root)
                        && is_supported(path)
                        && !excluded.iter().any(|one| path.starts_with(one))
                })
                .collect()
        } else if root.is_dir() {
            audio_files_apart_from(root, &excluded)
        } else {
            tracing::warn!(folder = %root.display(), "library folder is not reachable");
            Vec::new()
        };

        // Copies whose laptop twin is gone come back: they are read again.
        let hidden: HashMap<String, (i64, i64)> = if is_listed {
            self.conn.execute(
                &format!(
                    "DELETE FROM hidden_copies WHERE folder_id = ?1 AND NOT EXISTS ({})",
                    sent_twin("hidden_copies")
                ),
                [folder_id],
            )?;
            let mut statement = self.conn.prepare_cached(
                "SELECT path, mtime, size FROM hidden_copies WHERE folder_id = ?1",
            )?;
            let rows = statement
                .query_map([folder_id], |row| {
                    Ok((row.get(0)?, (row.get(1)?, row.get(2)?)))
                })?
                .collect::<std::result::Result<HashMap<_, _>, _>>()?;
            rows
        } else {
            HashMap::new()
        };

        let mut seen: HashSet<String> = HashSet::with_capacity(files.len());
        for batch in files.chunks(BATCH_FILES) {
            let tx = self.conn.transaction()?;
            for path in batch {
                let Ok(text) = path_text(path) else {
                    tracing::warn!(path = %path.display(), "path is not valid Unicode, skipped");
                    continue;
                };
                let Ok(metadata) = std::fs::metadata(path) else {
                    continue;
                };
                let (mtime, size) = (mtime_ms(&metadata), metadata.len() as i64);
                report.seen += 1;
                let unchanged =
                    known
                        .get(&text)
                        .is_some_and(|(known_mtime, known_size, status)| {
                            *known_mtime == mtime && *known_size == size && status != "missing"
                        });
                // A copy left out for the laptop's needs no second reading.
                if hidden.get(&text) == Some(&(mtime, size)) {
                    seen.insert(text);
                    continue;
                }
                if unchanged {
                    report.unchanged += 1;
                } else if indexer.index(&tx, folder_id, path, &text, mtime, size)? {
                    report.read += 1;
                } else {
                    report.failed += 1;
                }
                seen.insert(text);
            }
            tx.commit()?;
            progress(&ScanProgress {
                seen: report.seen,
                read: report.read,
                unchanged: report.unchanged,
                failed: report.failed,
            });
        }

        let tx = self.conn.transaction()?;
        {
            let mut mark = tx.prepare_cached(
                "UPDATE tracks SET status = 'missing' WHERE path = ?1 AND status != 'missing'",
            )?;
            for path in known.keys().filter(|path| !seen.contains(*path)) {
                report.missing += mark.execute([path])? as u64;
            }
        }
        if is_listed {
            {
                let mut gone = tx.prepare_cached("DELETE FROM hidden_copies WHERE path = ?1")?;
                for path in hidden.keys().filter(|path| !seen.contains(*path)) {
                    gone.execute([path])?;
                }
            }
            hide_synced_copies(&tx, folder_id)?;
        }
        tx.commit()?;
        if is_listed {
            self.remove_orphans()?;
        }
        Ok(())
    }

    /// Whether a file at `path` would be part of the library: inside one of
    /// its folders, and not in a subfolder left out of it.
    pub fn holds(&self, path: &Path) -> Result<bool> {
        Ok(self.folder_for(path)?.is_some())
    }

    /// The watched folder that holds `path`, as id and path.
    fn folder_for(&self, path: &Path) -> Result<Option<i64>> {
        // A path inside a subfolder that is left out belongs to no library
        // folder as far as everything downstream is concerned: the watcher
        // ignores it, and nothing there is ever indexed.
        if self.is_excluded(path)? {
            return Ok(None);
        }
        let mut best: Option<(usize, i64)> = None;
        let mut statement = self.conn.prepare_cached("SELECT id, path FROM folders")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (id, folder) = row?;
            let folder = Path::new(&folder);
            if path.starts_with(folder) {
                let depth = folder.components().count();
                if best.is_none_or(|(best_depth, _)| depth > best_depth) {
                    best = Some((depth, id));
                }
            }
        }
        Ok(best.map(|(_, id)| id))
    }

    /// Whether `to`, new to the library, is what used to be at `from`: the
    /// same size and modification time (a move keeps both). For a folder,
    /// one of its known files is compared at its new place.
    pub(crate) fn same_file_moved(&self, from: &Path, to: &Path) -> Result<bool> {
        let Ok(from_text) = path_text(from) else {
            return Ok(false);
        };
        if self.folder_for(to)?.is_none() {
            return Ok(false);
        }
        let (old, new) = if to.is_file() {
            let old: Option<(String, i64, i64)> = self
                .conn
                .query_row(
                    "SELECT path, mtime, size FROM tracks WHERE path = ?1 AND status != 'missing'",
                    [&from_text],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            (old, to.to_path_buf())
        } else if to.is_dir() {
            let old: Option<(String, i64, i64)> = self
                .conn
                .query_row(
                    "SELECT path, mtime, size FROM tracks
                     WHERE path LIKE ?1 ESCAPE '\\' AND status != 'missing' LIMIT 1",
                    [below(&from_text)],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            let new = old
                .as_ref()
                .and_then(|(path, _, _)| Path::new(path).strip_prefix(from).ok())
                .map(|relative| to.join(relative));
            match new {
                Some(new) => (old, new),
                None => return Ok(false),
            }
        } else {
            return Ok(false);
        };
        let Some((_, mtime, size)) = old else {
            return Ok(false);
        };
        if self.track_id(&new)?.is_some() {
            return Ok(false);
        }
        Ok(std::fs::metadata(&new)
            .is_ok_and(|metadata| mtime_ms(&metadata) == mtime && metadata.len() as i64 == size))
    }

    /// A file (or folder) appeared or changed.
    pub(crate) fn file_changed(&mut self, path: &Path, report: &mut ChangeReport) -> Result<()> {
        if owner_stem(path).is_some() {
            return self.beside_changed(path, report);
        }
        let Some(folder_id) = self.folder_for(path)? else {
            return Ok(());
        };
        let files = if path.is_dir() {
            audio_files(path)
        } else if path.is_file() && is_supported(path) {
            vec![path.to_path_buf()]
        } else {
            return Ok(());
        };
        let mut indexer = Indexer::new(&self.covers_dir);
        let tx = self.conn.transaction()?;
        for file in files {
            let Ok(text) = path_text(&file) else {
                continue;
            };
            let Ok(metadata) = std::fs::metadata(&file) else {
                continue;
            };
            let (mtime, size) = (mtime_ms(&metadata), metadata.len() as i64);
            let same: bool = tx
                .query_row(
                    "SELECT 1 FROM tracks WHERE path = ?1 AND mtime = ?2 AND size = ?3 AND status != 'missing'",
                    params![text, mtime, size],
                    |_| Ok(true),
                )
                .optional()?
                .unwrap_or(false);
            if !same {
                // A file Onsa has not seen at this path may still be one it
                // knows: claiming it first means the row keeps its id, and
                // with it the play count, the playlists it is on and the
                // edits not yet written to it.
                Self::claim_moved(&tx, folder_id, &text, mtime, size)?;
                indexer.index(&tx, folder_id, &file, &text, mtime, size)?;
                report.updated += 1;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Re-points a track that went missing and has turned up here.
    ///
    /// Within one batch of watcher events a removal and an addition are
    /// already paired into a move ([`Library::same_file_moved`]). Between
    /// batches nothing paired them: the track was marked missing, and the
    /// file arriving at its new place looked like a stranger. On a busy
    /// machine that is simply a matter of which side of the debounce window
    /// the two events fall, so a listener's play count survived a move or
    /// did not by luck.
    ///
    /// The same rule decides it here as there: the same size and the same
    /// modification time, and the old file really gone. Two files that match
    /// each other are left alone rather than guessed between.
    ///
    /// The track need not have been marked missing first. A watcher can
    /// report the arrival and never the departure — the operating system is
    /// free to coalesce the two, and under load it does — so what counts is
    /// not what the database was told, but whether the old file is still
    /// there. Disk has the last word.
    fn claim_moved(
        tx: &Transaction<'_>,
        folder_id: i64,
        text: &str,
        mtime: i64,
        size: i64,
    ) -> Result<bool> {
        // A path that already has its row is a change to that song, not a
        // move into it: claiming another row here would collide with it.
        let known: bool = tx
            .query_row("SELECT 1 FROM tracks WHERE path = ?1", [text], |_| Ok(true))
            .optional()?
            .unwrap_or(false);
        if known {
            return Ok(false);
        }
        let mut statement = tx.prepare_cached(
            "SELECT id, path FROM tracks WHERE path != ?3 AND mtime = ?1 AND size = ?2",
        )?;
        let candidates: Vec<(i64, String)> = statement
            .query_map(params![mtime, size, text], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut gone = candidates
            .into_iter()
            .filter(|(_, path)| !Path::new(path).exists());
        let Some((id, _)) = gone.next() else {
            return Ok(false);
        };
        if gone.next().is_some() {
            // More than one track fits. Which one this is, is not something
            // to guess at with somebody's listening history.
            return Ok(false);
        }
        drop(statement);
        tx.execute(
            "UPDATE tracks SET path = ?2, folder_id = ?3, status = 'ok' WHERE id = ?1",
            params![id, text, folder_id],
        )?;
        Ok(true)
    }

    /// Marks one track missing, by id.
    ///
    /// The scanner marks tracks missing when it walks the folders, but
    /// playing one is the other moment the truth shows up: the file the
    /// engine went to open was not there. Saying so at once means the list
    /// stops offering it as if nothing had happened.
    pub fn mark_missing(&mut self, track_id: i64) -> Result<bool> {
        let changed = self.conn.execute(
            "UPDATE tracks SET status = 'missing' WHERE id = ?1 AND status != 'missing'",
            [track_id],
        )?;
        Ok(changed > 0)
    }

    /// A file (or folder) went away: its tracks are marked missing.
    /// A video or thumbnail beside a song appeared, changed or went: the
    /// songs with that name in that folder look again at what is beside them.
    fn beside_changed(&mut self, path: &Path, report: &mut ChangeReport) -> Result<()> {
        let (Some(stem), Some(dir)) = (owner_stem(path), path.parent()) else {
            return Ok(());
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Ok(());
        };
        let songs: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|song| song.file_stem() == Some(stem) && is_supported(song))
            .collect();
        for song in songs {
            if self.refresh_beside(&song)? {
                report.updated += 1;
            }
        }
        Ok(())
    }

    /// Where a frame of the song's video goes when nothing may be written
    /// beside the song; [`Self::refresh_beside`] then picks it up.
    pub fn frame_thumb(&self, song: &Path) -> Result<PathBuf> {
        Ok(frame_in(&self.covers_dir, &path_text(song)?))
    }

    /// Reads again the video and thumbnail beside a song the library holds,
    /// for when Onsa itself has just written one (SPEC M18). Returns whether
    /// the song is in the library.
    pub fn refresh_beside(&mut self, song: &Path) -> Result<bool> {
        let text = path_text(song)?;
        let tx = self.conn.transaction()?;
        let known = tx
            .query_row("SELECT 1 FROM tracks WHERE path = ?1", [&text], |_| Ok(()))
            .optional()?
            .is_some();
        if known {
            Indexer::new(&self.covers_dir).attach_beside(&tx, song, &text)?;
        }
        tx.commit()?;
        Ok(known)
    }

    pub(crate) fn file_removed(&mut self, path: &Path, report: &mut ChangeReport) -> Result<()> {
        if owner_stem(path).is_some() {
            return self.beside_changed(path, report);
        }
        let Ok(text) = path_text(path) else {
            return Ok(());
        };
        let exact = self.conn.execute(
            "UPDATE tracks SET status = 'missing' WHERE path = ?1 AND status != 'missing'",
            [&text],
        )?;
        let below = if exact == 0 {
            self.conn.execute(
                "UPDATE tracks SET status = 'missing' WHERE path LIKE ?1 ESCAPE '\\' AND status != 'missing'",
                [below(&text)],
            )?
        } else {
            0
        };
        report.missing += (exact + below) as u64;
        Ok(())
    }

    /// A file (or folder) moved. Its tracks keep their identity, and so
    /// their statistics and playlist entries; only the path changes.
    pub(crate) fn file_renamed(
        &mut self,
        from: &Path,
        to: &Path,
        report: &mut ChangeReport,
    ) -> Result<()> {
        let (Ok(from_text), Ok(to_text)) = (path_text(from), path_text(to)) else {
            return Ok(());
        };
        let Some(folder_id) = self.folder_for(to)? else {
            // Moved out of the library.
            return self.file_removed(from, report);
        };
        // Nothing known under the old name: a copy renamed over a song (the
        // last step of a tag write) is a change to that song, which keeps
        // its row, its plays and its playlists.
        let known: bool = self
            .conn
            .query_row(
                "SELECT 1 FROM tracks WHERE path = ?1 OR path LIKE ?2 ESCAPE '\\' LIMIT 1",
                params![from_text, below(&from_text)],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        if !known {
            return self.file_changed(to, report);
        }
        let tx = self.conn.transaction()?;
        // A file replaced by the move loses its old row.
        tx.execute("DELETE FROM tracks WHERE path = ?1", [&to_text])?;
        let mut moved = tx.execute(
            "UPDATE tracks SET path = ?2, folder_id = ?3, status = 'ok' WHERE path = ?1",
            params![from_text, to_text, folder_id],
        )?;
        if moved == 0 {
            let offset = from_text.trim_end_matches(['/', '\\']).chars().count() as i64 + 1;
            moved = tx.execute(
                "UPDATE tracks SET path = ?2 || substr(path, ?3), folder_id = ?4
                 WHERE path LIKE ?1 ESCAPE '\\'",
                params![
                    below(&from_text),
                    to_text.trim_end_matches(['/', '\\']),
                    offset,
                    folder_id
                ],
            )?;
        }
        tx.commit()?;
        report.moved += moved as u64;
        if moved == 0 {
            // Nothing known under the old name: it is simply new here.
            self.file_changed(to, report)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_supported_formats() {
        assert!(is_supported(Path::new("a/b.FLAC")));
        assert!(is_supported(Path::new("夜明け.m4a")));
        assert!(!is_supported(Path::new("cover.jpg")));
        assert!(is_supported(Path::new("song.opus")), "Opus since M11");
        assert!(!is_supported(Path::new("noextension")));
    }

    #[test]
    fn like_patterns_escape_wildcards() {
        let pattern = below("C:\\Music\\100%_mix");
        assert!(pattern.starts_with("C:\\\\Music\\\\100\\%\\_mix"));
        assert!(pattern.ends_with('%'));
    }
}
