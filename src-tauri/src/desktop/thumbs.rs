//! A thumbnail for a song whose video came without one (SPEC M18): one
//! frame, about 30% in, taken with ffmpeg and put beside the song as
//! `<name>.thumb.jpg`, where the scanner finds it and the phone sync carries
//! it along.
//!
//! It runs in a thread of its own after the library changes, one song at a
//! time, and never twice at once. A song whose frame cannot be taken is not
//! tried again until Onsa starts again.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use onsa_downloader::Program;
use tauri::{AppHandle, Listener, Manager};

use crate::library::{LibraryService, CHANGED_EVENT};
use crate::programs;

/// Songs looked at in one pass.
const BATCH: usize = 200;

/// Whether a pass is going, and the songs that could not be done.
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
    let Ok(programs) = programs::programs(app) else {
        return;
    };
    let Some(ffmpeg) = programs.reachable(Program::Ffmpeg) else {
        return;
    };
    let library = app.state::<LibraryService>();
    let Ok(todo) = library.read(|library| library.videos_without_thumb(BATCH)) else {
        return;
    };
    let work = app.state::<crate::Folders>().cache.join("thumbs");
    for id in todo {
        if thumbs
            .failed
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&id)
        {
            continue;
        }
        let found = library.read(|library| Ok((library.track(id)?, library.video_file(id)?)));
        let Ok((Some(track), Some(video))) = found else {
            continue;
        };
        let song = PathBuf::from(&track.path);
        let duration_ms = track.duration_ms;
        let made = frame(&ffmpeg.path, &video, duration_ms, &work, &song).and_then(|made| {
            let dir = song.parent().ok_or("a song with no folder")?;
            crate::ytdlp::hand_over(&work, dir, &made, &[]).map_err(|error| error.to_string())?;
            library
                .write(|library| library.refresh_beside(&song))
                .map_err(|code| format!("{code:?}"))?;
            Ok(())
        });
        if let Err(why) = made {
            tracing::warn!(video = %video.display(), "no thumbnail could be taken from the video: {why}");
            thumbs
                .failed
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(id);
        }
    }
    let _ = std::fs::remove_dir_all(&work);
}

/// Takes one frame of `video`, about 30% in, as `<song name>.thumb.jpg`
/// in `work`.
fn frame(
    ffmpeg: &Path,
    video: &Path,
    duration_ms: Option<i64>,
    work: &Path,
    song: &Path,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(work).map_err(|error| error.to_string())?;
    let target = onsa_library::thumb_beside(&work.join(song.file_name().ok_or("no name")?));
    let at = duration_ms.map_or(0.0, |ms| ms as f64 * 0.3 / 1000.0);
    let args: Vec<std::ffi::OsString> = vec![
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-y".into(),
        "-ss".into(),
        format!("{at:.2}").into(),
        "-i".into(),
        video.as_os_str().to_os_string(),
        "-frames:v".into(),
        "1".into(),
        "-vf".into(),
        "scale='min(1280,iw)':-2".into(),
        "-q:v".into(),
        "3".into(),
        target.as_os_str().to_os_string(),
    ];
    let finished =
        onsa_downloader::runner::stream(ffmpeg, &args, Arc::new(AtomicBool::new(false)), |_| {})
            .map_err(|error| error.to_string())?;
    if !finished.ok || !target.is_file() {
        return Err(finished.reason());
    }
    Ok(target)
}
