//! The lyrics commands. What they do lives in `onsa_core::lyrics`; the shell
//! hands it the library and the lookups going on.

use std::sync::Arc;

use onsa_library::Library;
use tauri::{AppHandle, Manager, State};

pub use onsa_core::lyrics::batch::LyricsBatch;
use onsa_core::lyrics::batch::{BatchItem, BatchScope, BatchStatus};
use onsa_core::lyrics::{self as core};
pub use onsa_core::lyrics::{Lookups, LyricsDto};

use crate::error::ErrorCode;
use crate::events::{Shell, ToWindow};
use crate::library::LibraryService;
use crate::settings::LyricsPrefs;
use onsa_core::events::Events;

impl core::Host for Shell {
    fn read<T>(
        &self,
        query: impl FnOnce(&Library) -> onsa_library::Result<T>,
    ) -> Result<T, ErrorCode> {
        self.0.state::<LibraryService>().read(query)
    }

    fn write<T>(
        &self,
        change: impl FnOnce(&mut Library) -> onsa_library::Result<T>,
    ) -> Result<T, ErrorCode> {
        self.0.state::<LibraryService>().write(change)
    }

    fn lookups(&self) -> Arc<Lookups> {
        self.0.state::<Arc<Lookups>>().inner().clone()
    }
}

/// A song's words, and a lookup started if one is worth starting.
#[tauri::command]
pub fn lyrics_for(app: AppHandle, track_id: i64) -> Result<LyricsDto, ErrorCode> {
    core::assemble(&Shell(app), track_id, true)
}

/// The same, without starting anything: what the interface asks for after
/// being told a lookup finished.
#[tauri::command]
pub fn lyrics_state(app: AppHandle, track_id: i64) -> Result<LyricsDto, ErrorCode> {
    core::assemble(&Shell(app), track_id, false)
}

/// Asks the service again, forgetting what it said last time.
#[tauri::command]
pub fn lyrics_look_again(app: AppHandle, track_id: i64) -> Result<LyricsDto, ErrorCode> {
    core::look_again(&Shell(app), track_id)
}

/// Moves the words against the song, and remembers it.
#[tauri::command]
pub fn lyrics_offset(
    app: AppHandle,
    track_id: i64,
    offset_ms: i64,
) -> Result<LyricsDto, ErrorCode> {
    core::set_offset(&Shell(app), track_id, offset_ms)
}

/// Writes the words beside the song as a `.lrc` (SPEC §10).
#[tauri::command]
pub fn lyrics_write_beside(app: AppHandle, track_id: i64) -> Result<LyricsDto, ErrorCode> {
    core::write_beside(&Shell(app), track_id)
}

/// Pasted words, tidied (SPEC M17).
#[tauri::command]
pub fn lyrics_tidy(text: String) -> String {
    core::paste::tidy(&text)
}

/// Plain lines and the times tapped for them, as a timed text (SPEC M17).
#[tauri::command]
pub fn lyrics_from_taps(lines: Vec<String>, times: Vec<Option<i64>>) -> String {
    core::paste::from_taps(&lines, &times)
}

/// Keeps the listener's own words; asks first before replacing others.
#[tauri::command]
pub fn lyrics_save(
    app: AppHandle,
    track_id: i64,
    note: String,
    text: String,
    replace: bool,
) -> Result<LyricsDto, ErrorCode> {
    let answer = core::save_words(&Shell(app.clone()), track_id, &note, &text, replace)?;
    // The lists showing this song are showing what it used to say.
    let _ = ToWindow(&app).emit(crate::library::CHANGED_EVENT, ());
    Ok(answer)
}

/// The lyrics settings, as the interface shows them.
#[tauri::command]
pub fn lyrics_settings(library: State<'_, LibraryService>) -> Result<LyricsPrefs, ErrorCode> {
    library.read(|library| Ok(core::stored_prefs(library)))
}

/// Turns the lyrics service on or off, and says whether to keep a `.lrc`.
#[tauri::command]
pub fn lyrics_set_settings(
    app: AppHandle,
    online: bool,
    write_beside: bool,
) -> Result<LyricsPrefs, ErrorCode> {
    core::set_settings(&Shell(app), online, write_beside)
}

/// Adds songs to the lyrics run and sets it going (SPEC M17).
#[tauri::command]
pub fn lyrics_batch_start(
    app: AppHandle,
    batch: State<'_, LyricsBatch>,
    scope: BatchScope,
) -> Result<BatchStatus, ErrorCode> {
    batch.start(&Shell(app), scope)
}

/// Sets the lyrics run going again over the songs it has left.
#[tauri::command]
pub fn lyrics_batch_resume(
    app: AppHandle,
    batch: State<'_, LyricsBatch>,
) -> Result<BatchStatus, ErrorCode> {
    batch.resume(&Shell(app))
}

/// Stops the lyrics run after the song it is on.
#[tauri::command]
pub fn lyrics_batch_stop(batch: State<'_, LyricsBatch>) {
    batch.stop();
}

/// Where the lyrics run stands.
#[tauri::command]
pub fn lyrics_batch_status(
    app: AppHandle,
    batch: State<'_, LyricsBatch>,
) -> Result<BatchStatus, ErrorCode> {
    batch.status(&Shell(app))
}

/// The songs the lyrics run has done, for its report.
#[tauri::command]
pub fn lyrics_batch_report(
    app: AppHandle,
    batch: State<'_, LyricsBatch>,
) -> Result<Vec<BatchItem>, ErrorCode> {
    batch.report(&Shell(app))
}

/// Forgets a lyrics run that is not going, and its report.
#[tauri::command]
pub fn lyrics_batch_clear(
    app: AppHandle,
    batch: State<'_, LyricsBatch>,
) -> Result<BatchStatus, ErrorCode> {
    batch.clear(&Shell(app))
}
