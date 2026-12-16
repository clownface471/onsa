//! Finds where the library's songs came from, in the background (v1.14.0):
//! the site's id each downloaded song was fetched from, read from its file's
//! name or the address in its tags, so a playlist offered for download can
//! say what is already there.
//!
//! One thread, a few songs at a time. The library is held only to read
//! which songs are next and to write what was found; the files are read
//! without it. How far it got is kept in the library, so a run cut short by
//! Onsa closing carries on where it stopped, and songs added later are
//! looked at in their turn.

use std::thread::{self, Thread};
use std::time::Duration;

use onsa_core::library::CHANGED_EVENT;
use onsa_library::source::source_of;
use tauri::{AppHandle, Listener, Manager};

use crate::library::LibraryService;

/// Songs looked at between two writes.
const ROUND: usize = 50;
/// A breath between rounds, so a large library does not keep a core busy.
const BETWEEN: Duration = Duration::from_millis(200);
/// How long the thread waits once everything is looked at; a change to the
/// library wakes it sooner.
const IDLE: Duration = Duration::from_secs(600);

/// Starts the thread; a change to the library wakes it.
pub fn start(app: &AppHandle) {
    let app_for_thread = app.clone();
    let started = thread::Builder::new()
        .name("onsa-origins".into())
        .spawn(move || run(&app_for_thread));
    match started {
        Ok(handle) => {
            let waker: Thread = handle.thread().clone();
            app.listen(CHANGED_EVENT, move |_| waker.unpark());
        }
        Err(error) => tracing::warn!("the thread finding song sources cannot start: {error}"),
    }
}

fn run(app: &AppHandle) {
    let mut found_in_all = 0usize;
    loop {
        let Some(library) = app.try_state::<LibraryService>() else {
            thread::park_timeout(IDLE);
            continue;
        };
        let round = library
            .read(|library| library.source_id_round(ROUND))
            .unwrap_or_default();
        let Some(last) = round.last().map(|(id, _, _)| *id) else {
            if found_in_all > 0 {
                tracing::info!(found = found_in_all, "song sources looked for");
                found_in_all = 0;
            }
            thread::park_timeout(IDLE);
            continue;
        };
        let found: Vec<(i64, String)> = round
            .iter()
            .filter(|(_, _, known)| !known)
            .filter_map(|(id, path, _)| source_of(path).map(|source| (*id, source)))
            .collect();
        found_in_all += found.len();
        if let Err(code) = library.write(|library| library.record_source_ids(&found, last)) {
            tracing::warn!("song sources could not be written down: {code:?}");
            thread::park_timeout(IDLE);
            continue;
        }
        thread::sleep(BETWEEN);
    }
}
