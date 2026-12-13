//! A thumbnail for a music video on the phone (decision 2026-12-12): one
//! frame, 30% in, taken with Android's own frame retriever and kept in the
//! cover cache, since the phone's own folders are only read. The scanner
//! picks it up from there (`Library::frame_thumb`).
//!
//! It runs in a thread of its own after the library changes, one video at
//! a time, and never twice at once. A video whose frame cannot be taken is
//! not tried again until Onsa starts again.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use onsa_core::library::CHANGED_EVENT;
use tauri::{AppHandle, Listener, Manager};
use tauri_plugin_onsa_phone::Phone;

use crate::library::LibraryService;

/// Videos looked at in one pass.
const BATCH: usize = 200;

#[derive(Default)]
struct Thumbs {
    going: AtomicBool,
    failed: Mutex<HashSet<i64>>,
}

/// Starts a pass now and after every change to the library.
pub fn start(app: &AppHandle) {
    let thumbs = Arc::new(Thumbs::default());
    let handle = app.clone();
    let listening = thumbs.clone();
    app.listen(CHANGED_EVENT, move |_| pass(&handle, &listening));
    pass(app, &thumbs);
}

fn pass(app: &AppHandle, thumbs: &Arc<Thumbs>) {
    if thumbs.going.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    let thumbs = thumbs.clone();
    let started = std::thread::Builder::new()
        .name("onsa-thumbs".into())
        .spawn(move || {
            work(&app, &thumbs);
            thumbs.going.store(false, Ordering::SeqCst);
        });
    if let Err(error) = started {
        tracing::warn!("the thumbnail thread cannot start: {error}");
    }
}

fn work(app: &AppHandle, thumbs: &Thumbs) {
    let (Some(phone), Some(library)) = (
        app.try_state::<Phone<tauri::Wry>>(),
        app.try_state::<LibraryService>(),
    ) else {
        return;
    };
    let Ok(todo) = library.read(|library| library.videos_without_thumb(BATCH)) else {
        return;
    };
    for id in todo {
        let failed = || thumbs.failed.lock().unwrap_or_else(|e| e.into_inner());
        if failed().contains(&id) {
            continue;
        }
        let found = library.read(|library| {
            let track = library.track(id)?;
            let video = library.video_file(id)?;
            let target = match &track {
                Some(track) => Some(library.frame_thumb(&PathBuf::from(&track.path))?),
                None => None,
            };
            Ok((track, video, target))
        });
        let Ok((Some(track), Some(video), Some(target))) = found else {
            continue;
        };
        let at_ms = track.duration_ms.map_or(0, |ms| ms * 3 / 10);
        let made = phone
            .video_frame(&video.to_string_lossy(), at_ms, &target.to_string_lossy())
            .map_err(|error| error.to_string())
            .and_then(|()| {
                library
                    .write(|library| library.refresh_beside(&PathBuf::from(&track.path)))
                    .map_err(|code| format!("{code:?}"))
            });
        match made {
            Ok(true) => {}
            Ok(false) | Err(_) => {
                if let Err(why) = &made {
                    tracing::warn!(video = %video.display(), "no thumbnail could be taken from the video: {why}");
                }
                failed().insert(id);
            }
        }
    }
}
