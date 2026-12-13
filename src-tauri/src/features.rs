//! Measures what each song sounds like, in the background (SPEC §15 M19,
//! decision 2026-12-12, 3B and 6C).
//!
//! One thread, one song at a time, working about a quarter of the time and
//! resting the rest, so playback never feels it. It stops while power is
//! being saved. On the phone it measures only the phone's own songs, and
//! only while charging: songs from the laptop bring their measures along.
//! Stopping mid-song costs only that song, which is measured again later.

use std::path::PathBuf;
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

use onsa_audio::FEATURES_VERSION;
use onsa_core::library::CHANGED_EVENT;
use onsa_library::Features;
use tauri::{AppHandle, Listener, Manager};

use crate::library::LibraryService;
use crate::player::Player;

/// Songs fetched from the library at a time.
const BATCH: usize = 20;
/// How long the thread waits before looking again when it may not work or
/// has nothing to do; a change to the library wakes it sooner.
const IDLE: Duration = Duration::from_secs(60);
/// Work this long, then rest three times as long.
const WORK_SLICE: Duration = Duration::from_millis(20);
const REST_FACTOR: u32 = 3;

/// Starts the thread; a change to the library wakes it.
pub fn start(app: &AppHandle) {
    let app_for_thread = app.clone();
    let started = thread::Builder::new()
        .name("onsa-features".into())
        .spawn(move || run(&app_for_thread));
    match started {
        Ok(handle) => {
            let waker: Thread = handle.thread().clone();
            app.listen(CHANGED_EVENT, move |_| waker.unpark());
        }
        Err(error) => tracing::warn!("the sound-measuring thread cannot start: {error}"),
    }
}

/// Whether the thread may work now.
fn may_work(app: &AppHandle) -> bool {
    let saving = app
        .try_state::<Player>()
        .is_some_and(|player| player.saving_power());
    !saving && charging(app)
}

#[cfg(target_os = "android")]
fn charging(app: &AppHandle) -> bool {
    app.try_state::<tauri_plugin_onsa_phone::Phone<tauri::Wry>>()
        .and_then(|phone| phone.charging().ok())
        .unwrap_or(false)
}

#[cfg(not(target_os = "android"))]
fn charging(_app: &AppHandle) -> bool {
    true
}

fn run(app: &AppHandle) {
    let own_only = cfg!(target_os = "android");
    loop {
        let todo = match app.try_state::<LibraryService>() {
            Some(library) if may_work(app) => library
                .read(|library| library.tracks_to_measure(FEATURES_VERSION, own_only, BATCH))
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        if todo.is_empty() {
            thread::park_timeout(IDLE);
            continue;
        }
        for (id, path) in todo {
            if !measure(app, id, PathBuf::from(path)) {
                break;
            }
        }
    }
}

/// Measures one song and keeps the result. False when the work had to stop.
fn measure(app: &AppHandle, id: i64, path: PathBuf) -> bool {
    let mut slice = Instant::now();
    let mut checked = Instant::now();
    let mut allowed = true;
    let mut go_on = || {
        let worked = slice.elapsed();
        if worked >= WORK_SLICE {
            thread::sleep(worked * REST_FACTOR);
            slice = Instant::now();
        }
        if checked.elapsed() >= Duration::from_secs(5) {
            allowed = may_work(app);
            checked = Instant::now();
        }
        allowed
    };
    let found = match onsa_audio::analyze_file(&path, &mut go_on) {
        Ok(Some(features)) => Some(Features {
            tempo_bpm: features.tempo_bpm.map(f64::from),
            loudness_db: f64::from(features.loudness_db),
            brightness_hz: f64::from(features.brightness_hz),
            dynamics_db: f64::from(features.dynamics_db),
        }),
        // Stopped, or silent from end to end.
        Ok(None) if !allowed => return false,
        Ok(None) => None,
        Err(error) => {
            tracing::debug!(path = %path.display(), "a song could not be measured: {error}");
            None
        }
    };
    let Some(library) = app.try_state::<LibraryService>() else {
        return false;
    };
    if let Err(code) = library.write(|library| library.save_features(id, FEATURES_VERSION, found)) {
        tracing::warn!(?code, "a song's measures could not be kept");
        return false;
    }
    true
}

/// How far the measuring has come, for the interface.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeaturesProgressDto {
    done: usize,
    total: usize,
}

/// How many songs have been measured so far.
#[tauri::command]
pub fn features_progress(
    library: tauri::State<'_, LibraryService>,
) -> Result<FeaturesProgressDto, crate::error::ErrorCode> {
    let progress = library.read(|library| library.features_progress(FEATURES_VERSION))?;
    Ok(FeaturesProgressDto {
        done: progress.done,
        total: progress.total,
    })
}
