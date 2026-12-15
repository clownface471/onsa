//! A song's words, from wherever they can be had (SPEC §10).
//!
//! Four places are looked at, in this order, and the first one that has
//! anything wins:
//!
//! 1. what the listener typed themselves, which is a tag edit like any other;
//! 2. the `.lrc` beside the song;
//! 3. the words in the song's own tags;
//! 4. LRCLIB, and only when the listener has allowed it.
//!
//! The first three cost a small file read and happen every time the song
//! comes round. The fourth is the only one that leaves this machine, so it
//! is off until it is turned on, is remembered once it has answered — a
//! "there are none" included, so a song is not asked about forever — and
//! never happens on the thread the interface is waiting on. A service that
//! is slow costs a thread of its own and nothing else: the words that are
//! already here are shown at once, and the ones from away arrive when they
//! arrive.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use onsa_library::edits::{Change, Scope};
use onsa_library::lyrics::NOTHING;
use onsa_library::{Field, Library};
use onsa_lyrics::{beside, lrc, lrclib};
use serde::Serialize;

use crate::error::ErrorCode;
use crate::events::Events;
use crate::net::{self, Service, Verdict};
use crate::settings::{self, LyricsPrefs};

pub mod batch;
pub mod paste;

/// What the interface listens for when words arrive from away.
pub const LYRICS_EVENT: &str = "lyrics://arrived";

/// Where a song's words came from.
///
/// A fixed word rather than a sentence: the interface says it in the
/// listener's own language (SPEC §9.6).
const EDITED: &str = "edited";
const FILE: &str = "file";
const TAG: &str = "tag";
const LRCLIB: &str = "lrclib";

/// What the lyrics need from the shell they run in, besides somewhere to
/// send their events: the library, and the lookups going on.
pub trait Host: Events + Clone + Send + 'static {
    /// Runs a query on the library.
    fn read<T>(
        &self,
        query: impl FnOnce(&Library) -> onsa_library::Result<T>,
    ) -> Result<T, ErrorCode>;
    /// Runs a change on the library.
    fn write<T>(
        &self,
        change: impl FnOnce(&mut Library) -> onsa_library::Result<T>,
    ) -> Result<T, ErrorCode>;
    /// The lookups going on.
    fn lookups(&self) -> Arc<Lookups>;
}

/// One line, as the interface draws it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineDto {
    /// When it is sung, or `None` for a line with no time of its own.
    pub at_ms: Option<i64>,
    /// The words.
    pub text: String,
}

/// A song's words, and everything the interface needs to show them.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsDto {
    /// Which track these belong to, so a late answer can be matched up.
    pub track_id: i64,
    /// Where they came from, or `none` when there are none.
    pub source: String,
    /// Whether they follow the song.
    pub synced: bool,
    /// The lines.
    pub lines: Vec<LineDto>,
    /// What the listener tuned, in milliseconds. Positive holds them back.
    pub offset_ms: i64,
    /// Whether a service is being asked about this song right now.
    pub looking: bool,
    /// Whether asking a service is allowed at all.
    pub online: bool,
    /// Whether a service could still be asked about this song.
    pub can_ask: bool,
    /// Whether there is already a `.lrc` beside the song.
    pub beside: bool,
    /// Whether the last look for this song could not reach the service.
    ///
    /// Kept apart from "there are none": a song with no words is a fact
    /// worth remembering, while a service that was down is worth nothing
    /// except saying so, so that nobody concludes the song has no words.
    pub unreachable: bool,
}

impl LyricsDto {
    /// Nothing at all, for a track the library does not know.
    fn nothing(track_id: i64) -> Self {
        Self {
            track_id,
            source: NOTHING.to_string(),
            synced: false,
            lines: Vec::new(),
            offset_ms: 0,
            looking: false,
            online: false,
            can_ask: false,
            beside: false,
            unreachable: false,
        }
    }
}

/// The lookups going on, and the right to abandon them.
///
/// Turning the internet off stops the lookups that are already under way,
/// in the only sense that matters: whatever they come back with is dropped
/// rather than stored or shown. The thread itself ends when its request
/// times out, and holds nothing up in the meantime.
#[derive(Default)]
pub struct Lookups {
    going: Mutex<HashSet<i64>>,
    /// Songs whose last look could not reach the service. Nothing is
    /// written to the library about them; this lives only as long as Onsa
    /// is running, and clears the moment an answer arrives.
    unreachable: Mutex<HashSet<i64>>,
    era: AtomicU64,
}

impl Lookups {
    /// Whether this track is already being asked about, and takes it on if
    /// it is not.
    fn take(&self, track_id: i64) -> bool {
        let mut going = lock(&self.going);
        going.insert(track_id)
    }

    /// Gives the track back, whatever came of it.
    fn give_back(&self, track_id: i64) {
        lock(&self.going).remove(&track_id);
    }

    /// Whether this track is being asked about.
    fn busy_with(&self, track_id: i64) -> bool {
        lock(&self.going).contains(&track_id)
    }

    /// Remembers that the service could not be reached about this song.
    fn note_unreachable(&self, track_id: i64) {
        lock(&self.unreachable).insert(track_id);
    }

    /// Forgets that, because something was heard back.
    fn heard_back(&self, track_id: i64) {
        lock(&self.unreachable).remove(&track_id);
    }

    /// Whether the last look for this song ended without an answer.
    fn was_unreachable(&self, track_id: i64) -> bool {
        lock(&self.unreachable).contains(&track_id)
    }

    /// The era a lookup belongs to.
    fn era(&self) -> u64 {
        self.era.load(Ordering::SeqCst)
    }

    /// Ends the era: everything going on now is abandoned.
    pub fn abandon(&self) {
        self.era.fetch_add(1, Ordering::SeqCst);
        lock(&self.going).clear();
        lock(&self.unreachable).clear();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What the library knows about a song, as far as lyrics care.
struct Song {
    path: PathBuf,
    ask: lrclib::Ask,
}

/// The words themselves, and where they were found.
struct Found {
    source: String,
    text: Option<String>,
}

/// The lyrics settings as they stand.
pub fn prefs(library: &impl Host) -> Result<LyricsPrefs, ErrorCode> {
    library.read(|library| Ok(stored_prefs(library)))
}

/// The lyrics settings as the library holds them.
pub fn stored_prefs(library: &Library) -> LyricsPrefs {
    settings::load::<LyricsPrefs>(library, settings::LYRICS_KEY)
}

/// Everything about a song that the four sources need.
fn song_of(library: &impl Host, track_id: i64) -> Result<Option<Song>, ErrorCode> {
    let Some(track) = library.read(|library| library.track(track_id))? else {
        return Ok(None);
    };
    Ok(Some(Song {
        path: PathBuf::from(&track.path),
        ask: lrclib::Ask {
            artist: track.artist.clone().unwrap_or_default(),
            title: track.title.clone().unwrap_or_default(),
            album: track.album.clone(),
            duration_s: track.duration_ms.map(|ms| ms / 1_000),
        },
    }))
}

/// Looks in every place that costs nothing, nearest first.
fn look_nearby(library: &impl Host, track_id: i64, path: &Path) -> Result<Found, ErrorCode> {
    // What the listener typed themselves comes before anything a file or a
    // service says: it is their correction, and the point of a correction.
    let edited = library.read(|library| library.override_value(track_id, Field::Lyrics))?;
    if let Some(words) = edited.filter(|words| !words.trim().is_empty()) {
        return Ok(Found {
            source: EDITED.to_string(),
            text: Some(words),
        });
    }
    if let Some(words) = beside::read_beside(path) {
        if !words.trim().is_empty() {
            return Ok(Found {
                source: FILE.to_string(),
                text: Some(words),
            });
        }
    }
    if let Some(words) = beside::read_embedded(path) {
        return Ok(Found {
            source: TAG.to_string(),
            text: Some(words),
        });
    }
    Ok(Found {
        source: NOTHING.to_string(),
        text: None,
    })
}

/// Builds the answer for one track, and starts a lookup when `start_looking`
/// says so and one is worth starting. Nothing here waits for the network.
pub fn assemble<H: Host>(
    library: &H,
    track_id: i64,
    start_looking: bool,
) -> Result<LyricsDto, ErrorCode> {
    let Some(song) = song_of(library, track_id)? else {
        return Ok(LyricsDto::nothing(track_id));
    };
    let prefs = prefs(library)?;
    let lookups = library.lookups();
    let kept = library.read(|library| library.lyrics(track_id))?;
    let offset_ms = kept.as_ref().map(|kept| kept.offset_ms).unwrap_or(0);
    let asked = kept.as_ref().is_some_and(|kept| kept.was_asked());

    let mut found = look_nearby(library, track_id, &song.path)?;
    if found.text.is_none() {
        if let Some(words) = kept.as_ref().and_then(|kept| kept.words()) {
            found = Found {
                source: kept
                    .as_ref()
                    .and_then(|kept| kept.source.clone())
                    .unwrap_or_else(|| LRCLIB.to_string()),
                text: Some(words.to_string()),
            };
        }
    }

    // A service is worth asking only when there is nothing here, the
    // listener has allowed it, it has not answered before, and the song
    // says enough about itself to ask a sensible question.
    let worth_asking = found.text.is_none() && prefs.online && !asked && song.ask.is_enough();
    let looking = lookups.busy_with(track_id);
    if worth_asking && start_looking && !looking {
        ask_away(library.clone(), track_id, song.ask.clone());
    }

    // Doubled karaoke lines are taken out for showing only; the file stays.
    let parsed = found
        .text
        .as_deref()
        .map(|text| lrc::parse(text).without_doubles())
        .unwrap_or_default();
    Ok(LyricsDto {
        track_id,
        source: found.source,
        synced: parsed.synced(),
        lines: parsed
            .lines
            .iter()
            .map(|line| LineDto {
                at_ms: line.at_ms,
                text: line.text.clone(),
            })
            .collect(),
        offset_ms,
        looking: looking || (worth_asking && start_looking),
        online: prefs.online,
        can_ask: found.text.is_none() && song.ask.is_enough(),
        beside: beside::beside_exists(&song.path),
        unreachable: found.text.is_none() && lookups.was_unreachable(track_id),
    })
}

/// What came of asking a service.
///
/// The difference that matters is between "it knows of no words for this
/// song" and "it could not be asked". The first is worth remembering, so a
/// song is not asked about every time it plays. The second is worth
/// nothing: an outage is not an answer, and a song must not be marked as
/// wordless because the network was down for a minute.
enum Answer {
    /// It answered: these words, or none it knows of.
    Said(Option<lrclib::Found>),
    /// It turned the question down as asked. Asking the same way again
    /// gets the same, so this is about the question, not the weather.
    Refused,
    /// It could not be asked now.
    Unreachable(Busy),
}

/// A question that got no answer about the song.
enum NoAnswer {
    Refused,
    Busy(Busy),
}

impl From<NoAnswer> for Answer {
    fn from(no: NoAnswer) -> Self {
        match no {
            NoAnswer::Refused => Answer::Refused,
            NoAnswer::Busy(busy) => Answer::Unreachable(busy),
        }
    }
}

/// Why LRCLIB could not be asked, for whoever decides when to try again.
struct Busy {
    /// It said it was asked too often.
    limited: bool,
    /// How long it asked to be left alone, when it said.
    retry_after: Option<std::time::Duration>,
    /// What happened, for the log.
    why: String,
}

/// Asks LRCLIB, on a thread of its own.
fn ask_away<H: Host>(app: H, track_id: i64, ask: lrclib::Ask) {
    let lookups = app.lookups();
    if !lookups.take(track_id) {
        return;
    }
    let era = lookups.era();
    let giving_back = lookups.clone();
    let unstarted = lookups.clone();
    let spawned = std::thread::Builder::new()
        .name("onsa-lyrics".into())
        .spawn(move || {
            let answer = fetch(&ask);
            lookups.give_back(track_id);
            // The listener may have turned the internet off while this was
            // in the air. Then it never happened: nothing is stored and
            // nothing is shown.
            if lookups.era() != era {
                tracing::debug!(track_id, "a lyrics lookup was abandoned");
                return;
            }
            let library = &app;
            let still_allowed = prefs(library).map(|prefs| prefs.online).unwrap_or(false);
            if !still_allowed {
                return;
            }
            let said = match answer {
                Answer::Said(said) => said,
                Answer::Refused => {
                    // Nothing to remember: the song was never really asked
                    // about. The window shows what it has, which is none.
                    tracing::info!(track_id, "LRCLIB turned the question down");
                    giving_back.heard_back(track_id);
                    let _ = app.emit(LYRICS_EVENT, track_id);
                    return;
                }
                Answer::Unreachable(busy) => {
                    // Nothing is written down about the song itself, so it
                    // can be asked about again once the service is back —
                    // but the window is told, so it does not say the song
                    // has no words.
                    tracing::info!(track_id, why = %busy.why, "a lyrics service could not be reached");
                    giving_back.note_unreachable(track_id);
                    let _ = app.emit(LYRICS_EVENT, track_id);
                    return;
                }
            };
            giving_back.heard_back(track_id);
            let (text, synced) = match &said {
                Some(found) => (found.best().map(str::to_string), found.synced.is_some()),
                None => (None, false),
            };
            let source = if text.is_some() { LRCLIB } else { NOTHING };
            if let Err(error) = library
                .write(|library| library.remember_lyrics(track_id, source, text.as_deref(), synced))
            {
                tracing::warn!(track_id, "the words could not be kept: {error:?}");
            }
            if let Some(words) = text.as_deref() {
                keep_beside(library, track_id, words);
            }
            tracing::info!(track_id, found = text.is_some(), "a lyrics lookup finished");
            let _ = app.emit(LYRICS_EVENT, track_id);
        });
    if let Err(error) = spawned {
        tracing::warn!("a lyrics lookup could not be started: {error}");
        unstarted.give_back(track_id);
    }
}

/// Asks the service, the exact question first and the broad one after.
fn fetch(ask: &lrclib::Ask) -> Answer {
    match ask_lrclib(lrclib::GET, &ask.get_query()) {
        Ok(body) => {
            if let Some(found) = lrclib::read_get(&body) {
                return Answer::Said(Some(found));
            }
        }
        Err(no) => return no.into(),
    }
    match ask_lrclib(lrclib::SEARCH, &ask.search_query()) {
        Ok(body) => Answer::Said(lrclib::read_search(&body, ask)),
        Err(no) => no.into(),
    }
}

/// One question to LRCLIB: its answer, or what kept it from answering.
fn ask_lrclib(path: &str, query: &[(String, String)]) -> Result<serde_json::Value, NoAnswer> {
    let query: Vec<(&str, &str)> = query
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    match net::ask_json_or_refusal(Service::LrcLib, path, &query) {
        Ok(answer) => match answer.verdict() {
            Verdict::Answer => Ok(answer.body),
            // A service that refuses — too busy, fallen over, asked too
            // often — has said nothing about the song. Remembering that as
            // "this one has no words" would be remembering the weather.
            Verdict::NotNow => Err(NoAnswer::Busy(Busy {
                limited: answer.status == 429,
                retry_after: answer.retry_after,
                why: format!("LRCLIB answered {}", answer.status),
            })),
            Verdict::BadQuestion => {
                tracing::info!(
                    status = answer.status,
                    said = %answer.body,
                    "LRCLIB turned a question down"
                );
                Err(NoAnswer::Refused)
            }
        },
        Err(error) => Err(NoAnswer::Busy(Busy {
            limited: false,
            retry_after: None,
            why: error.to_string(),
        })),
    }
}

/// Whether the song's folder may be written to (SPEC §15 A5).
fn may_write(library: &impl Host, path: &std::path::Path) -> bool {
    library
        .read(|library| Ok(library.may_write(path)))
        .unwrap_or(false)
}

/// Writes the words beside the song, when the listener asked for that.
fn keep_beside(library: &impl Host, track_id: i64, words: &str) {
    let wanted = prefs(library)
        .map(|prefs| prefs.write_beside)
        .unwrap_or(false);
    if !wanted {
        return;
    }
    let Ok(Some(song)) = song_of(library, track_id) else {
        return;
    };
    if !may_write(library, &song.path) {
        return;
    }
    match beside::write_beside(&song.path, words) {
        Ok(path) => tracing::info!("the words were written beside the song at {path:?}"),
        Err(error) => tracing::warn!("the words could not be written beside the song: {error}"),
    }
}

/// Asks the service again, forgetting what it said last time.
///
/// The listener's own doing, so it is allowed even for a song that has been
/// asked about before — but not when the internet is off.
pub fn look_again<H: Host>(library: &H, track_id: i64) -> Result<LyricsDto, ErrorCode> {
    if !prefs(library)?.online {
        return Err(ErrorCode::Offline);
    }
    library.write(|library| library.forget_lyrics(track_id))?;
    assemble(library, track_id, true)
}

/// Moves the words against the song, and remembers it.
pub fn set_offset<H: Host>(
    library: &H,
    track_id: i64,
    offset_ms: i64,
) -> Result<LyricsDto, ErrorCode> {
    // Half a minute either way is more than any lyrics file is out by, and
    // stops a stuck button from writing nonsense.
    let offset_ms = offset_ms.clamp(-30_000, 30_000);
    library.write(|library| library.set_lyrics_offset(track_id, offset_ms))?;
    assemble(library, track_id, false)
}

/// Writes the words beside the song as a `.lrc` (SPEC §10).
pub fn write_beside<H: Host>(library: &H, track_id: i64) -> Result<LyricsDto, ErrorCode> {
    let Some(song) = song_of(library, track_id)? else {
        return Err(ErrorCode::Library);
    };
    if !may_write(library, &song.path) {
        return Err(ErrorCode::ReadOnly);
    }
    let found = look_nearby(library, track_id, &song.path)?;
    let words = match found.text {
        Some(words) => words,
        None => library
            .read(|library| library.lyrics(track_id))?
            .and_then(|kept| kept.words().map(str::to_string))
            .ok_or(ErrorCode::Io)?,
    };
    beside::write_beside(&song.path, &words).map_err(|error| {
        tracing::warn!("the words could not be written beside the song: {error}");
        ErrorCode::Io
    })?;
    assemble(library, track_id, false)
}

/// Keeps the listener's own words for a song (SPEC M17): pasted and tidied,
/// or timed by tapping. They are kept the way a typed edit is kept, so the
/// edit history can take them back.
///
/// Words the song already has, from anywhere, are not replaced unless
/// `replace` says the listener agreed to it: without it the answer is
/// [`ErrorCode::WouldReplace`] and nothing changes. The `.lrc` and the tags
/// are never touched; the listener's words only come before them.
pub fn save_words<H: Host>(
    library: &H,
    track_id: i64,
    note: &str,
    text: &str,
    replace: bool,
) -> Result<LyricsDto, ErrorCode> {
    let Some(song) = song_of(library, track_id)? else {
        return Err(ErrorCode::Library);
    };
    let text = text.trim();
    let mut there = look_nearby(library, track_id, &song.path)?.text;
    if there.is_none() {
        there = library
            .read(|library| library.lyrics(track_id))?
            .and_then(|kept| kept.words().map(str::to_string));
    }
    let there = there.filter(|words| !words.trim().is_empty());
    // Nothing to keep, or nothing new: nothing changes.
    if text.is_empty() || there.as_deref().map(str::trim) == Some(text) {
        return assemble(library, track_id, false);
    }
    if there.is_some() && !replace {
        return Err(ErrorCode::WouldReplace);
    }
    let folder = Path::new(&song.path)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(&song.path));
    let change = Change {
        track_id,
        field: Field::Lyrics,
        value: Some(text.to_string()),
    };
    library
        .write(|library| library.apply_edits(note, &Scope::folder(folder).take(1), &[change]))?;
    // Timed against the song as it plays now: a shift tuned for other words
    // would only move these out of step.
    let shifted = library
        .read(|library| library.lyrics(track_id))?
        .is_some_and(|kept| kept.offset_ms != 0);
    if shifted && lrc::parse(text).synced() {
        library.write(|library| library.set_lyrics_offset(track_id, 0))?;
    }
    tracing::info!(
        track_id,
        replaced = there.is_some(),
        "the listener's own words were kept"
    );
    assemble(library, track_id, false)
}

/// Turns the lyrics service on or off, and says whether to keep a `.lrc`.
pub fn set_settings<H: Host>(
    library: &H,
    online: bool,
    write_beside: bool,
) -> Result<LyricsPrefs, ErrorCode> {
    if !online {
        // Off means off, including the lookups in the air at this moment.
        library.lookups().abandon();
    }
    let prefs = LyricsPrefs {
        online,
        write_beside,
    };
    library.read(|library| settings::save(library, settings::LYRICS_KEY, &prefs))?;
    tracing::info!(online, write_beside, "the lyrics settings changed");
    Ok(prefs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::EmitError;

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

    #[test]
    fn the_nearest_words_win() {
        let dir = std::env::temp_dir().join(format!("onsa lyrics 歌詞 {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let song = dir.join("一曲 目.flac");
        let shell = Shell(
            Arc::new(Mutex::new(Library::open_in_memory(&dir).unwrap())),
            Arc::default(),
        );
        let source = || look_nearby(&shell, 1, &song).unwrap().source;

        // Nothing anywhere, and a song that is not even audio has no tags.
        assert_eq!(source(), NOTHING);
        // A blank .lrc is no words.
        std::fs::write(dir.join("一曲 目.lrc"), "  \n").unwrap();
        assert_eq!(source(), NOTHING);
        std::fs::write(dir.join("一曲 目.lrc"), "[00:01.00]la").unwrap();
        assert_eq!(source(), FILE);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_listener_s_own_words_beat_the_file_and_the_tags() {
        use lofty::config::WriteOptions;
        use lofty::prelude::{ItemKey, TagExt};
        use lofty::tag::{ItemValue, Tag, TagItem, TagType};
        use onsa_audio::wav::{write_wav, WavFormat};
        use onsa_library::Scope;

        let dir = std::env::temp_dir().join(format!("onsa lyrics 上書き {}", std::process::id()));
        let music = dir.join("musik");
        std::fs::create_dir_all(&music).unwrap();
        let song = music.join("二曲 目.wav");
        write_wav(&song, 44_100, 2, WavFormat::Int16, &vec![0.0; 44_100]).unwrap();
        let mut tag = Tag::new(TagType::Id3v2);
        tag.insert(TagItem::new(
            ItemKey::UnsyncLyrics,
            ItemValue::Text("[00:01.00]dari tag".into()),
        ));
        tag.save_to_path(&song, WriteOptions::default()).unwrap();
        let lrc = music.join("二曲 目.lrc");
        std::fs::write(&lrc, "[00:01.00]dari berkas").unwrap();

        let mut library = Library::open_in_memory(&dir).unwrap();
        library.add_folder(&music).unwrap();
        library.scan(|_| {}).unwrap();
        let track = library.tracks_in_scope(&Scope::default(), 10).unwrap()[0].id;
        let shell = Shell(Arc::new(Mutex::new(library)), Arc::default());
        let found = || look_nearby(&shell, track, &song).unwrap();

        assert_eq!(found().source, FILE);
        std::fs::remove_file(&lrc).unwrap();
        assert_eq!(found().source, TAG);

        // Typed or pasted by the listener: first, with the file back too.
        std::fs::write(&lrc, "[00:01.00]dari berkas").unwrap();
        shell
            .write(|library| library.set_override(track, Field::Lyrics, Some("kata saya")))
            .unwrap();
        let mine = found();
        assert_eq!(mine.source, EDITED);
        assert_eq!(mine.text.as_deref(), Some("kata saya"));
        let answer = assemble(&shell, track, false).unwrap();
        assert_eq!(answer.source, EDITED);

        // Blank words are no correction: the file speaks again.
        shell
            .write(|library| library.set_override(track, Field::Lyrics, Some("  ")))
            .unwrap();
        assert_eq!(found().source, FILE);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tapped_words_replace_others_only_when_the_listener_agrees() {
        use onsa_audio::wav::{write_wav, WavFormat};
        use onsa_library::Scope;

        let dir = std::env::temp_dir().join(format!("onsa lyrics ketuk {}", std::process::id()));
        let music = dir.join("musik 歌");
        std::fs::create_dir_all(&music).unwrap();
        let song = music.join("satu.wav");
        write_wav(&song, 44_100, 2, WavFormat::Int16, &vec![0.0; 44_100]).unwrap();
        let mut library = Library::open_in_memory(&dir).unwrap();
        library.add_folder(&music).unwrap();
        library.scan(|_| {}).unwrap();
        let track = library.tracks_in_scope(&Scope::default(), 10).unwrap()[0].id;
        let shell = Shell(Arc::new(Mutex::new(library)), Arc::default());

        // Nothing there yet: kept at once, as the listener's own words.
        let plain = paste::tidy("[Chorus]\nSatu\n\n\nDua");
        let kept = save_words(&shell, track, "tempel", &plain, false).unwrap();
        assert_eq!((kept.source.as_str(), kept.synced), (EDITED, false));

        // Timed by tapping: that would replace them, so it asks first.
        let lines: Vec<String> = plain.lines().map(str::to_string).collect();
        let timed = paste::from_taps(&lines, &[Some(500), None, Some(2_000)]);
        assert_eq!(
            save_words(&shell, track, "ketuk", &timed, false).unwrap_err(),
            ErrorCode::WouldReplace
        );
        assert!(!assemble(&shell, track, false).unwrap().synced);

        set_offset(&shell, track, 750).unwrap();
        let synced = save_words(&shell, track, "ketuk", &timed, true).unwrap();
        assert_eq!(synced.offset_ms, 0, "the old shift does not move new taps");
        assert!(synced.synced);
        let times: Vec<Option<i64>> = synced.lines.iter().map(|line| line.at_ms).collect();
        assert_eq!(times, [Some(500), Some(2_000)]);

        // A .lrc beside the song is words too, and is never written to.
        std::fs::write(music.join("satu.lrc"), "[00:01.00]berkas").unwrap();
        shell
            .write(|library| library.set_override(track, Field::Lyrics, None))
            .unwrap();
        assert_eq!(
            save_words(&shell, track, "tempel", "lain", false).unwrap_err(),
            ErrorCode::WouldReplace
        );
        // The same words again are no change and need no asking.
        assert!(save_words(&shell, track, "tempel", "[00:01.00]berkas", false).is_ok());

        // What replaced the words can be taken back from the history.
        save_words(&shell, track, "tempel", "lain", true).unwrap();
        let batch = shell.read(|library| library.last_batch()).unwrap().unwrap();
        shell.write(|library| library.undo_batch(batch.id)).unwrap();
        assert_eq!(assemble(&shell, track, false).unwrap().source, FILE);
        assert_eq!(
            std::fs::read_to_string(music.join("satu.lrc")).unwrap(),
            "[00:01.00]berkas"
        );

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
