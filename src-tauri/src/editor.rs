//! Editing one song's tags (SPEC §8). What it does lives in
//! `onsa_core::editor`.

use onsa_core::editor as core;
use tauri::{AppHandle, Manager, State};

pub use onsa_core::editor::{TrackFieldsDto, TypedDto};

use crate::error::ErrorCode;
use crate::library::LibraryService;
use crate::tidy::{ReportDto, SummaryDto};

/// Everything the editor shows about one song.
#[tauri::command]
pub fn track_fields(
    library: State<'_, LibraryService>,
    track_id: i64,
) -> Result<TrackFieldsDto, ErrorCode> {
    core::fields(&library, track_id)
}

/// Puts what was typed into the database, as a run that can be taken back.
#[tauri::command]
pub fn track_apply(
    library: State<'_, LibraryService>,
    note: String,
    track_id: i64,
    fields: Vec<TypedDto>,
) -> Result<ReportDto, ErrorCode> {
    core::apply(&library, &note, track_id, fields)
}

/// What applying those values would do, before there is a button to press.
#[tauri::command]
pub fn track_preview(
    library: State<'_, LibraryService>,
    track_id: i64,
    fields: Vec<TypedDto>,
) -> Result<SummaryDto, ErrorCode> {
    core::preview(&library, track_id, fields)
}

/// Writes what Onsa holds into the file itself (SPEC §8).
#[tauri::command]
pub async fn track_write(
    app: AppHandle,
    note: String,
    track_id: i64,
) -> Result<ReportDto, ErrorCode> {
    // Rewriting a file is not work for the thread that answers the window.
    tauri::async_runtime::spawn_blocking(move || {
        core::write(&app.state::<LibraryService>(), &note, track_id)
    })
    .await
    .map_err(|_| ErrorCode::Library)?
}
