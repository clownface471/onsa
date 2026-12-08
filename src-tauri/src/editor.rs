//! Editing one song's tags (SPEC §8). What it does lives in
//! `onsa_core::editor`.

use onsa_core::editor as core;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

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

/// Rates a song, 0 (none) to 5.
#[tauri::command]
pub fn track_rate(
    library: State<'_, LibraryService>,
    track_id: i64,
    rating: u8,
) -> Result<(), ErrorCode> {
    core::rate(&library, track_id, rating)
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

/// Takes the song's cover away in Onsa (SPEC §8).
#[tauri::command]
pub fn track_cover_remove(
    library: State<'_, LibraryService>,
    note: String,
    track_id: i64,
) -> Result<ReportDto, ErrorCode> {
    core::remove_cover(&library, &note, track_id)
}

/// Saves the song's cover, whole, wherever the listener says (SPEC §8).
/// `false` when the listener closed the dialog without choosing.
#[tauri::command]
pub async fn track_cover_export(
    app: AppHandle,
    track_id: i64,
    title: String,
    filter_name: String,
) -> Result<bool, ErrorCode> {
    let Some((bytes, extension)) = core::cover_picture(&app.state::<LibraryService>(), track_id)?
    else {
        return Err(ErrorCode::Io);
    };
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(title)
            .set_file_name(format!("cover.{extension}"))
            .add_filter(filter_name, &[extension])
            .blocking_save_file()
    })
    .await
    .map_err(|_| ErrorCode::Dialog)?;
    let Some(path) = picked.and_then(|file| file.into_path().ok()) else {
        return Ok(false);
    };
    std::fs::write(&path, bytes).map_err(|error| {
        tracing::warn!(file = %path.display(), "the cover cannot be saved: {error}");
        ErrorCode::Io
    })?;
    tracing::info!(file = %path.display(), "cover exported");
    Ok(true)
}
