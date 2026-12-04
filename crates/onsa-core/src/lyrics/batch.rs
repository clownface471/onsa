//! Looking for the words of many songs at once (SPEC M17).
//!
//! The listener hands over a few songs, a folder or the whole library, and
//! the run goes through them one by one on a thread of its own, in the same
//! order of sources a single song uses: the listener's own words, the
//! `.lrc` beside the song, the words in its tags, and only then LRCLIB, and
//! only when the internet is allowed.
//!
//! A song that already has words is left exactly as it is: the run only
//! adds, it never replaces. What LRCLIB answers is kept the way a single
//! lookup keeps it. The list of songs lives in the library, so a run cut
//! short — stopped, or Onsa closed — carries on where it was, and adding
//! the same songs again does none of them twice.
//!
//! LRCLIB is a free service run by volunteers, so the run asks it at most
//! once every [`GAP`], and stops at the first sign the service cannot be
//! reached rather than going through the rest as failures.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use onsa_library::lyrics::NOTHING;
use onsa_library::{BatchEntry, Scope};
use onsa_lyrics::lrc;
use serde::{Deserialize, Serialize};

use super::{fetch, keep_beside, lock, look_nearby, prefs, song_of, Answer, Host, LRCLIB};
use crate::error::ErrorCode;

/// What the interface listens for while a run goes on.
pub const BATCH_EVENT: &str = "lyrics://batch";

/// The least time between two questions to LRCLIB.
pub const GAP: Duration = Duration::from_millis(1500);

/// How long a stop may take to be noticed while waiting out the gap.
const STEP: Duration = Duration::from_millis(100);

/// Most songs a folder or the whole library adds in one go.
const MOST: usize = 200_000;

/// Why a song has no words after the run, when it has none.
const OFFLINE: &str = "offline";
/// The song says too little about itself to ask about it.
const UNKNOWN: &str = "unknown";
/// The file is gone from the library.
const GONE: &str = "gone";

/// Which songs to go through.
#[derive(Debug, Clone, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BatchScope {
    /// These tracks.
    Tracks {
        /// The tracks, in the order they should be done.
        ids: Vec<i64>,
    },
    /// Every track under this folder.
    Folder {
        /// The folder.
        path: String,
    },
    /// The whole library.
    Library,
}

/// Where a run stands, sent whenever that changes.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchStatus {
    /// Whether the run is going through songs right now.
    pub running: bool,
    /// Songs on the run.
    pub total: usize,
    /// Songs done.
    pub done: usize,
    /// Done, with words that follow the song.
    pub synced: usize,
    /// Done, with words but no timing.
    pub plain: usize,
    /// Done, with no words found.
    pub missing: usize,
    /// The song being looked at.
    pub current: Option<String>,
    /// Why the run stopped by itself: `unreachable` when LRCLIB could not
    /// be asked. The songs left stay on the run.
    pub halted: Option<String>,
}

/// One song in the report.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchItem {
    /// The track.
    pub track_id: i64,
    /// Its title, or the file's name.
    pub title: String,
    /// Its artist.
    pub artist: Option<String>,
    /// `synced`, `plain` or `none`.
    pub kind: String,
    /// Where the words were, or why there are none.
    pub source: String,
    /// Whether it had the words before the run.
    pub had: bool,
}

/// The run in the application state. A clone is the same run.
#[derive(Default, Clone)]
pub struct LyricsBatch {
    inner: Arc<Inner>,
}

#[derive(Default)]
struct Inner {
    /// Set to ask the running thread to stop; `None` when none is running.
    stop: Mutex<Option<Arc<AtomicBool>>>,
    current: Mutex<Option<String>>,
    halted: Mutex<Option<String>>,
}

impl LyricsBatch {
    /// Adds songs to the run and sets it going.
    pub fn start<H: Host>(&self, host: &H, scope: BatchScope) -> Result<BatchStatus, ErrorCode> {
        let ids = match scope {
            BatchScope::Tracks { ids } => ids,
            BatchScope::Folder { path } => in_scope(host, Some(PathBuf::from(path)))?,
            BatchScope::Library => in_scope(host, None)?,
        };
        let added = host.write(|library| library.add_to_lyrics_batch(&ids))?;
        tracing::info!(asked = ids.len(), added, "songs added to the lyrics run");
        self.resume(host)
    }

    /// Sets the run going again over the songs it has left.
    pub fn resume<H: Host>(&self, host: &H) -> Result<BatchStatus, ErrorCode> {
        {
            let mut stop = lock(&self.inner.stop);
            if stop.is_none() {
                let flag = Arc::new(AtomicBool::new(false));
                *stop = Some(flag.clone());
                *lock(&self.inner.halted) = None;
                let run = self.clone();
                let app = host.clone();
                let spawned = std::thread::Builder::new()
                    .name("onsa-lyrics-batch".into())
                    .spawn(move || run.go(app, flag));
                if let Err(error) = spawned {
                    tracing::warn!("the lyrics run could not start: {error}");
                    *stop = None;
                    return Err(ErrorCode::Io);
                }
            }
        }
        self.status(host)
    }

    /// Asks the run to stop after the song it is on. The songs left stay on
    /// the run.
    pub fn stop(&self) {
        if let Some(flag) = lock(&self.inner.stop).as_ref() {
            flag.store(true, Ordering::Relaxed);
        }
    }

    /// Forgets a run that is not going, and its report.
    pub fn clear<H: Host>(&self, host: &H) -> Result<BatchStatus, ErrorCode> {
        if lock(&self.inner.stop).is_some() {
            return Err(ErrorCode::Busy);
        }
        host.write(|library| library.clear_lyrics_batch())?;
        *lock(&self.inner.halted) = None;
        self.status(host)
    }

    /// Where the run stands.
    pub fn status<H: Host>(&self, host: &H) -> Result<BatchStatus, ErrorCode> {
        let entries = host.read(|library| library.lyrics_batch())?;
        let count = |kind: &str| {
            entries
                .iter()
                .filter(|entry| entry.kind.as_deref() == Some(kind))
                .count()
        };
        Ok(BatchStatus {
            running: lock(&self.inner.stop).is_some(),
            total: entries.len(),
            done: entries.iter().filter(|entry| entry.kind.is_some()).count(),
            synced: count("synced"),
            plain: count("plain"),
            missing: count("none"),
            current: lock(&self.inner.current).clone(),
            halted: lock(&self.inner.halted).clone(),
        })
    }

    /// Every song done so far, in order, for the report.
    pub fn report<H: Host>(&self, host: &H) -> Result<Vec<BatchItem>, ErrorCode> {
        let entries = host.read(|library| library.lyrics_batch())?;
        Ok(entries.into_iter().filter_map(item).collect())
    }

    fn publish<H: Host>(&self, host: &H) {
        let status: BatchStatus = match self.status(host) {
            Ok(status) => status,
            Err(code) => {
                tracing::debug!("lyrics run state unreadable: {code:?}");
                return;
            }
        };
        if let Err(error) = host.emit(BATCH_EVENT, status) {
            tracing::debug!("lyrics run state not delivered: {error}");
        }
    }

    /// The thread: one song after another until none are left, or it is
    /// asked to stop.
    fn go<H: Host>(&self, host: H, stop: Arc<AtomicBool>) {
        let mut last_ask: Option<Instant> = None;
        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let next = match host.read(|library| library.next_in_lyrics_batch()) {
                Ok(next) => next,
                Err(code) => {
                    tracing::warn!("the lyrics run cannot read its list: {code:?}");
                    break;
                }
            };
            let Some(track_id) = next else {
                break;
            };
            *lock(&self.inner.current) = title_of(&host, track_id);
            self.publish(&host);
            match one(&host, track_id, &mut last_ask, &stop) {
                Done::Found(kind, source, had) => {
                    if let Err(code) = host
                        .write(|library| library.mark_in_lyrics_batch(track_id, kind, &source, had))
                    {
                        tracing::warn!(track_id, "the lyrics run could not note a song: {code:?}");
                        break;
                    }
                }
                Done::Stopped => break,
                Done::Unreachable => {
                    tracing::info!("the lyrics run stopped: LRCLIB cannot be reached");
                    *lock(&self.inner.halted) = Some("unreachable".to_string());
                    break;
                }
            }
        }
        *lock(&self.inner.current) = None;
        *lock(&self.inner.stop) = None;
        tracing::info!("the lyrics run is over for now");
        self.publish(&host);
    }
}

/// What came of one song.
enum Done {
    /// `synced`, `plain` or `none`; where; whether it had words already.
    Found(&'static str, String, bool),
    /// The run was asked to stop before the song was done.
    Stopped,
    /// LRCLIB could not be asked, twice.
    Unreachable,
}

/// The kind of words a text is.
fn kind_of(text: &str) -> &'static str {
    if lrc::parse(text).synced() {
        "synced"
    } else {
        "plain"
    }
}

/// Goes through the sources for one song, nearest first.
fn one<H: Host>(
    host: &H,
    track_id: i64,
    last_ask: &mut Option<Instant>,
    stop: &AtomicBool,
) -> Done {
    let song = match song_of(host, track_id) {
        Ok(Some(song)) => song,
        Ok(None) | Err(_) => return Done::Found("none", GONE.to_string(), false),
    };
    // Words already here, from anywhere: the run leaves them alone.
    if let Ok(found) = look_nearby(host, track_id, &song.path) {
        if let Some(text) = found.text {
            return Done::Found(kind_of(&text), found.source, true);
        }
    }
    let kept = host.read(|library| library.lyrics(track_id)).ok().flatten();
    if let Some(kept) = &kept {
        if let Some(words) = kept.words() {
            let source = kept.source.clone().unwrap_or_else(|| LRCLIB.to_string());
            return Done::Found(kind_of(words), source, true);
        }
        if kept.was_asked() {
            // LRCLIB already said it has none; asking again says the same.
            return Done::Found("none", NOTHING.to_string(), false);
        }
    }
    let online = prefs(host).map(|prefs| prefs.online).unwrap_or(false);
    if !online {
        return Done::Found("none", OFFLINE.to_string(), false);
    }
    if !song.ask.is_enough() {
        return Done::Found("none", UNKNOWN.to_string(), false);
    }

    for attempt in 0..2 {
        if !wait_turn(last_ask, attempt, stop) {
            return Done::Stopped;
        }
        let answer = fetch(&song.ask);
        *last_ask = Some(Instant::now());
        // The internet turned off while the question was out: it never
        // happened.
        if !prefs(host).map(|prefs| prefs.online).unwrap_or(false) {
            return Done::Found("none", OFFLINE.to_string(), false);
        }
        let said = match answer {
            Answer::Said(said) => said,
            Answer::Unreachable => continue,
        };
        let text = said
            .as_ref()
            .and_then(|found| found.best())
            .map(str::to_string);
        let synced = text.as_deref().map(kind_of) == Some("synced");
        let source = if text.is_some() { LRCLIB } else { NOTHING };
        if let Err(code) =
            host.write(|library| library.remember_lyrics(track_id, source, text.as_deref(), synced))
        {
            tracing::warn!(track_id, "the words could not be kept: {code:?}");
        }
        return match text {
            Some(words) => {
                keep_beside(host, track_id, &words);
                Done::Found(kind_of(&words), LRCLIB.to_string(), false)
            }
            None => Done::Found("none", NOTHING.to_string(), false),
        };
    }
    Done::Unreachable
}

/// Waits until LRCLIB may be asked again: [`GAP`] after the last question,
/// twice that before a second try. False when the run was stopped meanwhile.
fn wait_turn(last_ask: &Option<Instant>, attempt: u32, stop: &AtomicBool) -> bool {
    let gap = GAP * (attempt + 1);
    if let Some(at) = last_ask {
        while at.elapsed() < gap {
            if stop.load(Ordering::Relaxed) {
                return false;
            }
            std::thread::sleep(STEP.min(gap.saturating_sub(at.elapsed())));
        }
    }
    !stop.load(Ordering::Relaxed)
}

/// The tracks under a folder, or in the whole library, in path order.
fn in_scope<H: Host>(host: &H, folder: Option<PathBuf>) -> Result<Vec<i64>, ErrorCode> {
    let scope = Scope {
        folder,
        limit: MOST,
    };
    let rows = host.read(|library| library.tracks_in_scope(&scope, MOST))?;
    Ok(rows.into_iter().map(|row| row.id).collect())
}

/// What the interface calls a song while it is being looked at.
fn title_of<H: Host>(host: &H, track_id: i64) -> Option<String> {
    let track = host.read(|library| library.track(track_id)).ok()??;
    Some(match (track.artist, track.title) {
        (Some(artist), Some(title)) => format!("{artist} — {title}"),
        (None, Some(title)) => title,
        _ => file_name(&track.path),
    })
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

/// A finished entry as the report shows it.
fn item(entry: BatchEntry) -> Option<BatchItem> {
    Some(BatchItem {
        track_id: entry.track_id,
        title: entry
            .title
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| file_name(&entry.path)),
        artist: entry.artist,
        kind: entry.kind?,
        source: entry.source.unwrap_or_default(),
        had: entry.had,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use lofty::config::WriteOptions;
    use lofty::prelude::{ItemKey, TagExt};
    use lofty::tag::{ItemValue, Tag, TagItem, TagType};
    use onsa_audio::wav::{write_wav, WavFormat};
    use onsa_library::{Field, Library};
    use serde::Serialize;

    use super::*;
    use crate::events::{EmitError, Events};
    use crate::lyrics::Lookups;

    /// A shell with nothing but a library.
    #[derive(Clone)]
    struct Shell(Arc<Mutex<Library>>, Arc<Lookups>);

    impl Events for Shell {
        fn emit<T: Serialize + Clone>(&self, _: &str, _: T) -> Result<(), EmitError> {
            Ok(())
        }
    }

    impl Host for Shell {
        fn read<T>(
            &self,
            query: impl FnOnce(&Library) -> onsa_library::Result<T>,
        ) -> Result<T, ErrorCode> {
            Ok(query(&lock(&self.0))?)
        }
        fn write<T>(
            &self,
            change: impl FnOnce(&mut Library) -> onsa_library::Result<T>,
        ) -> Result<T, ErrorCode> {
            Ok(change(&mut lock(&self.0))?)
        }
        fn lookups(&self) -> Arc<Lookups> {
            self.1.clone()
        }
    }

    fn song(path: &Path, words_in_tag: Option<&str>) {
        write_wav(path, 44_100, 2, WavFormat::Int16, &vec![0.0; 8_820]).unwrap();
        if let Some(words) = words_in_tag {
            let mut tag = Tag::new(TagType::Id3v2);
            tag.insert(TagItem::new(
                ItemKey::UnsyncLyrics,
                ItemValue::Text(words.into()),
            ));
            tag.save_to_path(path, WriteOptions::default()).unwrap();
        }
    }

    fn finish(batch: &LyricsBatch, shell: &Shell) -> BatchStatus {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = batch.status(shell).unwrap();
            if !status.running {
                return status;
            }
            assert!(Instant::now() < deadline, "the run never finished");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_run_adds_words_and_never_replaces_any() {
        let dir = std::env::temp_dir().join(format!("onsa batch 歌詞 {}", std::process::id()));
        let music = dir.join("musik");
        std::fs::create_dir_all(&music).unwrap();
        song(&music.join("a lrc.wav"), None);
        std::fs::write(music.join("a lrc.lrc"), "[00:01.00]satu").unwrap();
        song(&music.join("b ketik.wav"), None);
        std::fs::write(music.join("b ketik.lrc"), "[00:01.00]dari berkas").unwrap();
        song(&music.join("c kosong.wav"), None);
        song(&music.join("d tag.wav"), Some("kata di tag"));

        let mut library = Library::open_in_memory(&dir).unwrap();
        library.add_folder(&music).unwrap();
        library.scan(|_| {}).unwrap();
        let ids: Vec<i64> = library
            .tracks_in_scope(&Scope::default(), 10)
            .unwrap()
            .iter()
            .map(|row| row.id)
            .collect();
        // The listener typed their own words for b, over its .lrc.
        library
            .set_override(ids[1], Field::Lyrics, Some("kata saya"))
            .unwrap();
        let shell = Shell(Arc::new(Mutex::new(library)), Arc::default());
        let batch = LyricsBatch::default();

        batch
            .start(
                &shell,
                BatchScope::Folder {
                    path: music.to_string_lossy().to_string(),
                },
            )
            .unwrap();
        let status = finish(&batch, &shell);
        assert_eq!((status.total, status.done), (4, 4));
        assert_eq!((status.synced, status.plain, status.missing), (1, 2, 1));

        let report = batch.report(&shell).unwrap();
        let seen: Vec<(&str, &str, bool)> = report
            .iter()
            .map(|item| (item.kind.as_str(), item.source.as_str(), item.had))
            .collect();
        assert_eq!(
            seen,
            [
                ("synced", "file", true),
                ("plain", "edited", true),
                // The internet is off: nothing was asked, nothing kept.
                ("none", "offline", false),
                ("plain", "tag", true),
            ]
        );
        let typed = shell
            .read(|library| library.override_value(ids[1], Field::Lyrics))
            .unwrap();
        assert_eq!(typed.as_deref(), Some("kata saya"));
        assert_eq!(
            std::fs::read_to_string(music.join("b ketik.lrc")).unwrap(),
            "[00:01.00]dari berkas"
        );
        assert!(!music.join("c kosong.lrc").exists());
        assert_eq!(shell.read(|library| library.lyrics(ids[2])).unwrap(), None);

        // The same folder again: a fresh run, each song once.
        batch.start(&shell, BatchScope::Library).unwrap();
        assert_eq!(finish(&batch, &shell).total, 4);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_run_cut_short_carries_on_with_what_is_left() {
        let dir = std::env::temp_dir().join(format!("onsa batch 続き {}", std::process::id()));
        let music = dir.join("musik");
        std::fs::create_dir_all(&music).unwrap();
        for name in ["1.wav", "2.wav", "3.wav"] {
            song(&music.join(name), Some("kata"));
        }
        let mut library = Library::open_in_memory(&dir).unwrap();
        library.add_folder(&music).unwrap();
        library.scan(|_| {}).unwrap();
        let ids: Vec<i64> = library
            .tracks_in_scope(&Scope::default(), 10)
            .unwrap()
            .iter()
            .map(|row| row.id)
            .collect();
        // What a run closed after its first song leaves in the library.
        library.add_to_lyrics_batch(&ids).unwrap();
        library
            .mark_in_lyrics_batch(ids[0], "synced", "earlier", false)
            .unwrap();
        let shell = Shell(Arc::new(Mutex::new(library)), Arc::default());

        // Opened again: a fresh LyricsBatch, the list from the library.
        let batch = LyricsBatch::default();
        let before = batch.status(&shell).unwrap();
        assert_eq!((before.running, before.total, before.done), (false, 3, 1));
        // Added again on top: nothing twice.
        batch
            .start(&shell, BatchScope::Tracks { ids: ids.clone() })
            .unwrap();
        let after = finish(&batch, &shell);
        assert_eq!((after.total, after.done), (3, 3));
        let report = batch.report(&shell).unwrap();
        assert_eq!(report[0].source, "earlier", "a done song is not done again");
        assert!(report[1..].iter().all(|item| item.source == "tag"));

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn lrclib_is_given_its_gap_and_a_stop_cuts_the_wait_short() {
        let stop = AtomicBool::new(false);
        assert!(
            wait_turn(&None, 0, &stop),
            "the first question goes at once"
        );
        let started = Instant::now();
        assert!(wait_turn(&Some(Instant::now()), 0, &stop));
        assert!(started.elapsed() >= GAP);

        stop.store(true, Ordering::Relaxed);
        let started = Instant::now();
        assert!(!wait_turn(&Some(Instant::now()), 1, &stop));
        assert!(started.elapsed() < GAP);
    }
}
