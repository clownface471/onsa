//! The phone's media notification, lock screen and headset controls
//! (SPEC §15 A3), through the `onsa-phone` plugin's Kotlin half.
//!
//! Two threads, so the player never waits on the phone: one shows what is
//! playing (and the line being sung, SPEC §17.4) and one waits for presses
//! and hands them to the player like any other command. The webview is
//! paused while the screen is off, so none of this goes through it.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_onsa_phone::{Action, NowPlaying, Phone};

use onsa_core::lyrics::LyricsDto;

use crate::events::Shell;
use crate::player::{Player, Snapshot};

/// How often the line being sung is looked at while playing.
const TICK: Duration = Duration::from_millis(250);
/// How often a song without words is asked about again, in ticks: a lookup
/// the window started may have found some.
const ASK_AGAIN: u32 = 20;
/// How long to rest after the phone could not be reached.
const REST: Duration = Duration::from_secs(1);

static UPDATES: OnceLock<Sender<Snapshot>> = OnceLock::new();

/// Starts both threads. A failure only means the phone's controls stay
/// quiet, never that the player stops.
pub fn start(app: &AppHandle) {
    let (sender, updates) = mpsc::channel();
    if UPDATES.set(sender).is_err() {
        return;
    }
    let shown = app.clone();
    if let Err(error) = thread::Builder::new()
        .name("phone-media".into())
        .spawn(move || show(&shown, &updates))
    {
        tracing::warn!("the media notification cannot start: {error}");
    }
    let pressed = app.clone();
    if let Err(error) = thread::Builder::new()
        .name("phone-buttons".into())
        .spawn(move || listen(&pressed))
    {
        tracing::warn!("the media buttons cannot start: {error}");
    }
}

/// Tells the phone what is playing. Never waits.
pub fn update(snapshot: &Snapshot) {
    if let Some(sender) = UPDATES.get() {
        let _ = sender.send(snapshot.clone());
    }
}

/// Keeps the notification in step with the player.
fn show(app: &AppHandle, updates: &Receiver<Snapshot>) {
    let mut current: Option<Snapshot> = None;
    let mut words: Option<LyricsDto> = None;
    let mut since_asked = 0;
    let mut shown: Option<NowPlaying> = None;
    loop {
        let fresh = match updates.recv_timeout(TICK) {
            Ok(snapshot) => {
                current = Some(snapshot);
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let Some(snapshot) = current.as_mut() else {
            continue;
        };
        if snapshot.state == "playing" {
            if let Some(player) = app.try_state::<Player>() {
                snapshot.position = player.snapshot().position;
            }
        }

        let track_id = snapshot.track.as_ref().map(|track| track.id);
        since_asked += 1;
        let stale = words.as_ref().map(|words| words.track_id) != track_id
            || (words.as_ref().is_some_and(|words| words.lines.is_empty())
                && since_asked >= ASK_AGAIN);
        if stale {
            since_asked = 0;
            words = track_id
                .and_then(|id| onsa_core::lyrics::assemble(&Shell(app.clone()), id, false).ok());
        }

        let now = now_playing(app, snapshot, words.as_ref());
        // Position alone moves on by itself on the phone's side; it is sent
        // again only with a change from the player (a seek, a new track).
        let changed = shown.as_ref().is_none_or(|before| {
            fresh
                || NowPlaying {
                    position_ms: before.position_ms,
                    ..now.clone()
                } != *before
        });
        if !changed {
            continue;
        }
        let Some(phone) = app.try_state::<Phone<Wry>>() else {
            continue;
        };
        match phone.update(&now) {
            Ok(()) => shown = Some(now),
            Err(error) => tracing::debug!("media notification not updated: {error}"),
        }
    }
}

/// What the notification shows for a moment of the player.
fn now_playing(app: &AppHandle, snapshot: &Snapshot, words: Option<&LyricsDto>) -> NowPlaying {
    let track = snapshot.track.as_ref();
    let position_ms = (snapshot.position.max(0.0) * 1000.0) as i64;
    NowPlaying {
        title: track
            .map(|track| {
                track
                    .title
                    .clone()
                    .unwrap_or_else(|| file_name(&track.path))
            })
            .unwrap_or_default(),
        artist: track.and_then(|track| track.artist.clone()),
        album: track.and_then(|track| track.album.clone()),
        cover: track
            .and_then(|track| track.cover_id)
            .and_then(|id| cover_file(app, id)),
        duration_ms: snapshot.duration.map(|seconds| (seconds * 1000.0) as i64),
        position_ms,
        state: snapshot.state.to_string(),
        line: words.and_then(|words| line_at(words, position_ms)),
    }
}

/// The line being sung, by the same rule as `onsa_lyrics::Lyrics::line_at`.
fn line_at(words: &LyricsDto, at_ms: i64) -> Option<String> {
    if !words.synced {
        return None;
    }
    let want = at_ms - words.offset_ms;
    let mut found = None;
    for line in &words.lines {
        match line.at_ms {
            Some(time) if time <= want => found = Some(line),
            Some(_) => break,
            None => {}
        }
    }
    found
        .map(|line| line.text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn cover_file(app: &AppHandle, cover_id: i64) -> Option<String> {
    let library = app.try_state::<crate::library::LibraryService>()?;
    let file = library
        .read(|library| library.cover_file(cover_id, 512))
        .ok()??;
    file.to_str().map(str::to_string)
}

fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

/// Hands every press to the player.
fn listen(app: &AppHandle) {
    loop {
        let Some(phone) = app.try_state::<Phone<Wry>>() else {
            thread::sleep(REST);
            continue;
        };
        match phone.next_action() {
            Ok(action) => press(app, &action),
            Err(error) => {
                tracing::debug!("media buttons not reached: {error}");
                thread::sleep(REST);
            }
        }
    }
}

fn press(app: &AppHandle, action: &Action) {
    let Some(player) = app.try_state::<Player>() else {
        return;
    };
    let result = match action.kind.as_str() {
        "play" => player.resume(),
        "pause" => player.pause(),
        "toggle" => player.toggle(),
        "next" => player.next(),
        "previous" => player.previous(),
        "stop" => player.stop(),
        "seek" => match action.position_ms {
            Some(at) => player.seek(at as f64 / 1000.0),
            None => Ok(()),
        },
        other => {
            tracing::debug!("unknown media button: {other}");
            Ok(())
        }
    };
    if let Err(code) = result {
        tracing::debug!("media button ignored: {code:?}");
    }
}
