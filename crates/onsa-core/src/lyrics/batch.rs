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
//! once every [`GAP`], longer once it says it is asked too often. When it
//! cannot be asked, the run waits and asks the same song again, longer each
//! time ([`BACKOFF`], or what the service's `Retry-After` says), and only
//! then stops, leaving that song and the rest on the list. A song LRCLIB
//! cannot be asked about is never written down as one it has no words for.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use onsa_library::lyrics::NOTHING;
use onsa_library::{BatchEntry, Scope};
use onsa_lyrics::{lrc, lrclib};
use serde::{Deserialize, Serialize};

use super::{fetch, keep_beside, lock, look_nearby, prefs, song_of, Answer, Host, LRCLIB};
use crate::error::ErrorCode;

/// What the interface listens for while a run goes on.
pub const BATCH_EVENT: &str = "lyrics://batch";

/// The least time between two questions to LRCLIB.
pub const GAP: Duration = Duration::from_millis(1500);

/// The most the gap grows to once LRCLIB says it is asked too often.
const SLOWEST: Duration = Duration::from_secs(12);

/// How long to wait before asking again when LRCLIB could not be asked, one
/// wait per try. After the last the run stops by itself.
const BACKOFF: [Duration; 4] = [
    Duration::from_secs(5),
    Duration::from_secs(15),
    Duration::from_secs(60),
    Duration::from_secs(300),
];

/// The longest a `Retry-After` is waited out in one go.
const LONGEST_WAIT: Duration = Duration::from_secs(15 * 60);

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
/// LRCLIB turned the question about this song down.
const REFUSED: &str = "refused";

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
    /// While LRCLIB cannot be asked: in how many seconds it is asked again.
    pub retry_in: Option<u64>,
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
    retry_in: Mutex<Option<u64>>,
    rules: Rules,
}

/// How the run asks LRCLIB, and how patient it is. Always the real thing
/// outside tests.
struct Rules {
    ask: Arc<dyn Fn(&lrclib::Ask) -> Answer + Send + Sync>,
    gap: Duration,
    slowest: Duration,
    backoff: Vec<Duration>,
    longest_wait: Duration,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            ask: Arc::new(fetch),
            gap: GAP,
            slowest: SLOWEST,
            backoff: BACKOFF.to_vec(),
            longest_wait: LONGEST_WAIT,
        }
    }
}

/// When LRCLIB was last asked, and how far apart questions are now.
struct Pace {
    last_ask: Option<Instant>,
    gap: Duration,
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

    /// Sets the run going again over the songs it has left. A thread still
    /// winding down is told to carry on instead: it looks at the list once
    /// more before it ends, under the same lock, so songs added or a stop
    /// taken back at the last moment are never left waiting.
    pub fn resume<H: Host>(&self, host: &H) -> Result<BatchStatus, ErrorCode> {
        // Songs passed over because the internet was off are asked about
        // now that it is on.
        if prefs(host).map(|prefs| prefs.online).unwrap_or(false) {
            let reopened = host.write(|library| library.reopen_in_lyrics_batch(OFFLINE))?;
            if reopened > 0 {
                tracing::info!(
                    reopened,
                    "songs passed over offline are back on the lyrics run"
                );
            }
        }
        {
            let mut stop = lock(&self.inner.stop);
            *lock(&self.inner.halted) = None;
            if let Some(flag) = stop.as_ref() {
                flag.store(false, Ordering::Relaxed);
            } else {
                let flag = Arc::new(AtomicBool::new(false));
                *stop = Some(flag.clone());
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

    /// A run that asks LRCLIB through `ask`, with these waits.
    #[cfg(test)]
    fn with_rules(
        ask: impl Fn(&lrclib::Ask) -> Answer + Send + Sync + 'static,
        gap: Duration,
        backoff: &[Duration],
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                rules: Rules {
                    ask: Arc::new(ask),
                    gap,
                    slowest: gap * 4,
                    backoff: backoff.to_vec(),
                    longest_wait: Duration::from_secs(5),
                },
                ..Inner::default()
            }),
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

    /// Where the run stands: counted, never the songs themselves, since it
    /// is sent once per song.
    pub fn status<H: Host>(&self, host: &H) -> Result<BatchStatus, ErrorCode> {
        let counts = host.read(|library| library.lyrics_batch_counts())?;
        Ok(BatchStatus {
            running: lock(&self.inner.stop).is_some(),
            total: counts.total,
            done: counts.done,
            synced: counts.synced,
            plain: counts.plain,
            missing: counts.missing,
            current: lock(&self.inner.current).clone(),
            halted: lock(&self.inner.halted).clone(),
            retry_in: *lock(&self.inner.retry_in),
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
    /// asked to stop. Before it ends it looks once more, under the lock
    /// [`resume`](Self::resume) takes, so a resume that found it still
    /// going is never lost.
    fn go<H: Host>(&self, host: H, stop: Arc<AtomicBool>) {
        let mut pace = Pace {
            last_ask: None,
            gap: self.inner.rules.gap,
        };
        loop {
            let ended = self.songs(&host, &stop, &mut pace);
            let mut slot = lock(&self.inner.stop);
            let more = ended == Ended::Asked
                && !stop.load(Ordering::Relaxed)
                && matches!(
                    host.read(|library| library.next_in_lyrics_batch()),
                    Ok(Some(_))
                );
            if !more {
                *slot = None;
                break;
            }
        }
        *lock(&self.inner.current) = None;
        tracing::info!("the lyrics run is over for now");
        self.publish(&host);
    }

    /// Goes through the songs left until there are none, or the run is
    /// stopped or cannot go on.
    fn songs<H: Host>(&self, host: &H, stop: &AtomicBool, pace: &mut Pace) -> Ended {
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ended::Asked;
            }
            let next = match host.read(|library| library.next_in_lyrics_batch()) {
                Ok(next) => next,
                Err(code) => {
                    tracing::warn!("the lyrics run cannot read its list: {code:?}");
                    return Ended::Failed;
                }
            };
            let Some(track_id) = next else {
                return Ended::Asked;
            };
            *lock(&self.inner.current) = title_of(host, track_id);
            self.publish(host);
            match self.one(host, track_id, pace, stop) {
                Done::Found(kind, source, had) => {
                    if let Err(code) = host
                        .write(|library| library.mark_in_lyrics_batch(track_id, kind, &source, had))
                    {
                        tracing::warn!(track_id, "the lyrics run could not note a song: {code:?}");
                        return Ended::Failed;
                    }
                }
                Done::Stopped => return Ended::Asked,
                Done::Unreachable => {
                    *lock(&self.inner.halted) = Some("unreachable".to_string());
                    return Ended::Failed;
                }
            }
        }
    }
}

/// Why the songs stopped coming.
#[derive(PartialEq, Eq)]
enum Ended {
    /// None were left, or a stop was asked for: both can be taken back by
    /// what comes in before the thread ends.
    Asked,
    /// The list could not be read or written, or LRCLIB could not be
    /// reached: going on would only fail again.
    Failed,
}

/// What came of one song.
enum Done {
    /// `synced`, `plain` or `none`; where; whether it had words already.
    Found(&'static str, String, bool),
    /// The run was asked to stop before the song was done.
    Stopped,
    /// LRCLIB could not be asked, however long the run waited.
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

impl LyricsBatch {
    /// Goes through the sources for one song, nearest first.
    fn one<H: Host>(&self, host: &H, track_id: i64, pace: &mut Pace, stop: &AtomicBool) -> Done {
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
        let online = |host: &H| prefs(host).map(|prefs| prefs.online).unwrap_or(false);
        if !online(host) {
            return Done::Found("none", OFFLINE.to_string(), false);
        }
        if !song.ask.is_enough() {
            return Done::Found("none", UNKNOWN.to_string(), false);
        }

        let rules = &self.inner.rules;
        let mut tries = 0;
        loop {
            let turn = pace.last_ask.map(|at| at + pace.gap);
            if !wait_until(turn, stop) {
                return Done::Stopped;
            }
            let answer = (rules.ask)(&song.ask);
            pace.last_ask = Some(Instant::now());
            // The internet turned off while the question was out: it never
            // happened.
            if !online(host) {
                return Done::Found("none", OFFLINE.to_string(), false);
            }
            let said = match answer {
                Answer::Said(said) => said,
                Answer::Refused => return Done::Found("none", REFUSED.to_string(), false),
                Answer::Unreachable(busy) => {
                    if busy.limited {
                        let slower = (pace.gap * 2).min(rules.slowest);
                        if slower > pace.gap {
                            pace.gap = slower;
                            tracing::info!(
                                gap_ms = pace.gap.as_millis() as u64,
                                "LRCLIB is asked too often; the lyrics run slows down"
                            );
                        }
                    }
                    let Some(&planned) = rules.backoff.get(tries) else {
                        tracing::info!(
                            why = %busy.why,
                            tries,
                            "the lyrics run stopped: LRCLIB cannot be reached"
                        );
                        return Done::Unreachable;
                    };
                    // Never shorter than the gap: that is when it is really asked,
                    // and what the listener is told.
                    let wait = busy
                        .retry_after
                        .map_or(planned, |asked| asked.min(rules.longest_wait))
                        .max(pace.gap);
                    tries += 1;
                    tracing::info!(
                        why = %busy.why,
                        tries,
                        wait_s = wait.as_secs(),
                        "LRCLIB could not be asked; the same song is asked again"
                    );
                    *lock(&self.inner.retry_in) = Some(wait.as_secs());
                    self.publish(host);
                    let waited = wait_until(Some(Instant::now() + wait), stop);
                    *lock(&self.inner.retry_in) = None;
                    if !waited {
                        return Done::Stopped;
                    }
                    continue;
                }
            };
            let text = said
                .as_ref()
                .and_then(|found| found.best())
                .map(str::to_string);
            let synced = text.as_deref().map(kind_of) == Some("synced");
            let source = if text.is_some() { LRCLIB } else { NOTHING };
            if let Err(code) = host
                .write(|library| library.remember_lyrics(track_id, source, text.as_deref(), synced))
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
    }
}

/// Waits until a moment, if there is one. False when the run was stopped
/// meanwhile.
fn wait_until(moment: Option<Instant>, stop: &AtomicBool) -> bool {
    if let Some(moment) = moment {
        loop {
            let now = Instant::now();
            if now >= moment {
                break;
            }
            if stop.load(Ordering::Relaxed) {
                return false;
            }
            std::thread::sleep(STEP.min(moment - now));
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
    use crate::lyrics::{Busy, Lookups};
    use crate::settings::{self, LyricsPrefs};

    /// A shell with nothing but a library, and a gate that can hold the
    /// run's thread at a chosen moment.
    #[derive(Clone)]
    struct Shell(Arc<Mutex<Library>>, Arc<Lookups>, Arc<Gate>);

    fn shell(library: Library) -> Shell {
        Shell(
            Arc::new(Mutex::new(library)),
            Arc::default(),
            Arc::default(),
        )
    }

    /// Where the run's thread is held.
    #[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
    enum Hold {
        /// Never.
        #[default]
        Open,
        /// Before its first look at the library.
        Before,
        /// Just after it has seen that no song is left.
        WhenEmpty,
        /// It is held now.
        Held,
    }

    #[derive(Default)]
    struct Gate {
        hold: Mutex<Hold>,
        turn: std::sync::Condvar,
    }

    impl Gate {
        fn set(&self, hold: Hold) {
            *lock(&self.hold) = hold;
            self.turn.notify_all();
        }

        /// Called by the run's thread: waits here if this is the moment.
        fn pass(&self, at: Hold) {
            let mut hold = lock(&self.hold);
            if *hold != at {
                return;
            }
            *hold = Hold::Held;
            self.turn.notify_all();
            while *hold == Hold::Held {
                hold = self.turn.wait(hold).unwrap();
            }
        }

        /// Waits until the run's thread is held.
        fn held(&self) {
            let deadline = Instant::now() + Duration::from_secs(10);
            let mut hold = lock(&self.hold);
            while *hold != Hold::Held {
                assert!(Instant::now() < deadline, "the run never got there");
                hold = self
                    .turn
                    .wait_timeout(hold, Duration::from_millis(50))
                    .unwrap()
                    .0;
            }
        }
    }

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
            let on_run = std::thread::current().name() == Some("onsa-lyrics-batch");
            if on_run {
                self.2.pass(Hold::Before);
            }
            let (answer, empty) = {
                let library = lock(&self.0);
                let answer = query(&library);
                let left = library.next_in_lyrics_batch().ok().flatten();
                (answer, left.is_none())
            };
            if on_run && empty {
                self.2.pass(Hold::WhenEmpty);
            }
            Ok(answer?)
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
        let shell = shell(library);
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
        let shell = shell(library);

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

    /// A library over these folders, each song with words in its tags.
    fn tagged(dir: &Path, folders: &[(&str, &[&str])]) -> Library {
        let mut library = Library::open_in_memory(dir).unwrap();
        for (folder, names) in folders {
            let music = dir.join(folder);
            std::fs::create_dir_all(&music).unwrap();
            for name in *names {
                song(&music.join(name), Some("kata"));
            }
            library.add_folder(&music).unwrap();
        }
        library.scan(|_| {}).unwrap();
        library
    }

    #[test]
    fn a_stop_taken_back_at_once_does_not_stop_the_run() {
        let dir = std::env::temp_dir().join(format!("onsa batch berhenti {}", std::process::id()));
        let mut library = tagged(&dir, &[("musik", &["1.wav", "2.wav", "3.wav"])]);
        let ids: Vec<i64> = library
            .tracks_in_scope(&Scope::default(), 10)
            .unwrap()
            .iter()
            .map(|row| row.id)
            .collect();
        library.add_to_lyrics_batch(&ids).unwrap();
        let shell = shell(library);
        let batch = LyricsBatch::default();

        shell.2.set(Hold::Before);
        batch.resume(&shell).unwrap();
        shell.2.held();
        // Stop, then carry on, while the thread is still about.
        batch.stop();
        assert!(batch.resume(&shell).unwrap().running);
        shell.2.set(Hold::Open);

        let status = finish(&batch, &shell);
        assert_eq!((status.total, status.done), (3, 3));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn songs_added_as_a_run_runs_out_are_done_too() {
        let dir = std::env::temp_dir().join(format!("onsa batch habis {}", std::process::id()));
        let library = tagged(
            &dir,
            &[("satu", &["a.wav"]), ("dua 二", &["b.wav", "c.wav"])],
        );
        let shell = shell(library);
        let batch = LyricsBatch::default();
        let folder = |name: &str| BatchScope::Folder {
            path: dir.join(name).to_string_lossy().to_string(),
        };

        shell.2.set(Hold::WhenEmpty);
        batch.start(&shell, folder("satu")).unwrap();
        // The thread has just found nothing left, and has not ended yet.
        shell.2.held();
        batch.start(&shell, folder("dua 二")).unwrap();
        shell.2.set(Hold::Open);

        let status = finish(&batch, &shell);
        // The finished run made way; the new folder is done, all of it.
        assert_eq!((status.total, status.done), (2, 2));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn lrclib_is_given_its_gap_and_a_stop_cuts_the_wait_short() {
        let stop = AtomicBool::new(false);
        assert!(wait_until(None, &stop), "the first question goes at once");
        let started = Instant::now();
        assert!(wait_until(Some(started + GAP), &stop));
        assert!(started.elapsed() >= GAP);

        stop.store(true, Ordering::Relaxed);
        let started = Instant::now();
        assert!(!wait_until(Some(started + GAP), &stop));
        assert!(started.elapsed() < GAP);
    }

    /// Songs by an artist with a title each, and the internet allowed.
    fn named(dir: &Path, titles: &[&str]) -> (Shell, Vec<i64>) {
        let music = dir.join("musik");
        std::fs::create_dir_all(&music).unwrap();
        for title in titles {
            let path = music.join(format!("{title}.wav"));
            write_wav(&path, 44_100, 2, WavFormat::Int16, &vec![0.0; 8_820]).unwrap();
            let mut tag = Tag::new(TagType::Id3v2);
            tag.insert_text(ItemKey::TrackArtist, "Mili".into());
            tag.insert_text(ItemKey::TrackTitle, (*title).into());
            tag.save_to_path(&path, WriteOptions::default()).unwrap();
        }
        let mut library = Library::open_in_memory(dir).unwrap();
        library.add_folder(&music).unwrap();
        library.scan(|_| {}).unwrap();
        let prefs = LyricsPrefs {
            online: true,
            write_beside: false,
        };
        settings::save(&library, settings::LYRICS_KEY, &prefs).unwrap();
        let ids = library
            .tracks_in_scope(&Scope::default(), 10)
            .unwrap()
            .iter()
            .map(|row| row.id)
            .collect();
        (shell(library), ids)
    }

    fn words() -> Answer {
        Answer::Said(Some(lrclib::Found {
            synced: Some("[00:01.00]kata".to_string()),
            ..lrclib::Found::default()
        }))
    }

    fn busy(limited: bool, retry_after: Option<Duration>) -> Answer {
        Answer::Unreachable(Busy {
            limited,
            retry_after,
            why: if limited {
                "LRCLIB answered 429"
            } else {
                "timed out"
            }
            .to_string(),
        })
    }

    /// When each question was asked, and about which song.
    type Asked = Arc<Mutex<Vec<(Instant, String)>>>;

    /// An LRCLIB that gives these answers in turn, then `after` for ever.
    fn scripted(
        answers: Vec<Answer>,
        after: impl Fn() -> Answer + Send + Sync + 'static,
    ) -> (
        impl Fn(&lrclib::Ask) -> Answer + Send + Sync + 'static,
        Asked,
    ) {
        let asked: Asked = Arc::default();
        let log = asked.clone();
        let answers = Mutex::new(std::collections::VecDeque::from(answers));
        let ask = move |song: &lrclib::Ask| {
            lock(&log).push((Instant::now(), song.title.clone()));
            lock(&answers).pop_front().unwrap_or_else(&after)
        };
        (ask, asked)
    }

    fn between(asked: &Asked, from: usize) -> Duration {
        let asked = lock(asked);
        asked[from + 1].0 - asked[from].0
    }

    fn seen(batch: &LyricsBatch, shell: &Shell) -> Vec<(String, String)> {
        batch
            .report(shell)
            .unwrap()
            .into_iter()
            .map(|item| (item.kind, item.source))
            .collect()
    }

    #[test]
    fn too_many_requests_waits_as_asked_and_slows_the_run_down() {
        let dir = std::env::temp_dir().join(format!("onsa batch 429 {}", std::process::id()));
        let (shell, ids) = named(&dir, &["a", "b"]);
        let (ask, asked) = scripted(
            vec![busy(true, Some(Duration::from_millis(150))), words()],
            || Answer::Said(None),
        );
        let gap = Duration::from_millis(30);
        // A backoff far longer than the test: only Retry-After can be it.
        let batch = LyricsBatch::with_rules(ask, gap, &[Duration::from_secs(60)]);

        batch.start(&shell, BatchScope::Tracks { ids }).unwrap();
        let status = finish(&batch, &shell);
        assert_eq!((status.done, status.halted), (2, None));
        assert_eq!(
            seen(&batch, &shell),
            [
                ("synced".to_string(), "lrclib".to_string()),
                ("none".to_string(), "none".to_string())
            ]
        );
        assert_eq!(lock(&asked).len(), 3, "a asked twice, b once");
        assert!(
            between(&asked, 0) >= Duration::from_millis(150),
            "Retry-After kept"
        );
        assert!(between(&asked, 0) < Duration::from_secs(5));
        // After the 429 the questions stand further apart than before.
        assert!(between(&asked, 1) >= gap * 2, "{:?}", between(&asked, 1));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_timeout_is_asked_again_after_a_longer_wait_each_time() {
        let dir = std::env::temp_dir().join(format!("onsa batch timeout {}", std::process::id()));
        let (shell, ids) = named(&dir, &["a"]);
        let (ask, asked) = scripted(vec![busy(false, None), busy(false, None)], words);
        let backoff = [Duration::from_millis(60), Duration::from_millis(180)];
        let batch = LyricsBatch::with_rules(ask, Duration::from_millis(1), &backoff);

        batch.start(&shell, BatchScope::Tracks { ids }).unwrap();
        let status = finish(&batch, &shell);
        assert_eq!((status.done, status.synced, status.halted), (1, 1, None));
        assert_eq!(lock(&asked).len(), 3);
        assert!(between(&asked, 0) >= backoff[0]);
        assert!(between(&asked, 1) >= backoff[1]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_service_that_stays_down_stops_the_run_and_carry_on_starts_at_that_song() {
        let dir = std::env::temp_dir().join(format!("onsa batch mati {}", std::process::id()));
        let (shell, ids) = named(&dir, &["a", "b"]);
        let up = Arc::new(AtomicBool::new(false));
        let is_up = up.clone();
        let (ask, asked) = scripted(Vec::new(), move || {
            if is_up.load(Ordering::Relaxed) {
                words()
            } else {
                busy(false, None)
            }
        });
        let backoff = [Duration::from_millis(5), Duration::from_millis(10)];
        let batch = LyricsBatch::with_rules(ask, Duration::from_millis(1), &backoff);

        batch
            .start(&shell, BatchScope::Tracks { ids: ids.clone() })
            .unwrap();
        let status = finish(&batch, &shell);
        // Asked once and twice more, then it said so, and wrote nothing down.
        assert_eq!(status.halted.as_deref(), Some("unreachable"));
        assert_eq!((status.done, status.missing, status.retry_in), (0, 0, None));
        assert_eq!(lock(&asked).len(), 3);
        assert!(lock(&asked).iter().all(|(_, title)| title == "a"));
        assert!(seen(&batch, &shell).is_empty(), "nothing is \"not found\"");
        assert_eq!(shell.read(|library| library.lyrics(ids[0])).unwrap(), None);

        // The service is back: carrying on starts with the song that failed.
        up.store(true, Ordering::Relaxed);
        let resumed = batch.resume(&shell).unwrap();
        assert_eq!(resumed.halted, None);
        let status = finish(&batch, &shell);
        assert_eq!((status.done, status.synced), (2, 2));
        assert_eq!(lock(&asked)[3].1, "a");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_question_turned_down_is_noted_and_the_run_goes_on() {
        let dir = std::env::temp_dir().join(format!("onsa batch tolak {}", std::process::id()));
        let (shell, ids) = named(&dir, &["a", "b"]);
        let (ask, _) = scripted(vec![Answer::Refused], words);
        let batch = LyricsBatch::with_rules(ask, Duration::from_millis(1), &[]);

        batch
            .start(&shell, BatchScope::Tracks { ids: ids.clone() })
            .unwrap();
        let status = finish(&batch, &shell);
        assert_eq!((status.done, status.halted), (2, None));
        assert_eq!(
            seen(&batch, &shell)[0],
            ("none".to_string(), "refused".to_string())
        );
        // Not remembered as a song LRCLIB has nothing for.
        assert_eq!(shell.read(|library| library.lyrics(ids[0])).unwrap(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn songs_passed_over_offline_are_asked_about_on_carrying_on() {
        let dir = std::env::temp_dir().join(format!("onsa batch luring {}", std::process::id()));
        let (shell, ids) = named(&dir, &["a", "b"]);
        shell
            .write(|library| {
                library.add_to_lyrics_batch(&ids)?;
                library.mark_in_lyrics_batch(ids[0], "none", OFFLINE, false)?;
                library.mark_in_lyrics_batch(ids[1], "none", NOTHING, false)
            })
            .unwrap();
        let (ask, asked) = scripted(Vec::new(), words);
        let batch = LyricsBatch::with_rules(ask, Duration::from_millis(1), &[]);

        batch.resume(&shell).unwrap();
        let status = finish(&batch, &shell);
        assert_eq!((status.done, status.synced, status.missing), (2, 1, 1));
        // Only the one passed over was asked; LRCLIB's own "none" stands.
        assert_eq!(lock(&asked).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
