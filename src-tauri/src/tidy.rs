//! The Tidy page's commands (SPEC §8). What they do lives in
//! `onsa_core::tidy`; the shell asks for the folder and keeps file work off
//! the thread that answers the window.

use onsa_core::tidy as core;
use tauri::{AppHandle, Manager, State};
#[cfg(desktop)]
use tauri_plugin_dialog::DialogExt;

pub use onsa_core::tidy::{
    BatchDto, ChangeDto, PlanDto, ReportDto, ScopeDto, SuggestionDto, SummaryDto, UndoDto,
};

use crate::dto::TrackDto;
use crate::error::ErrorCode;
use crate::library::LibraryService;

/// Runs file work on a blocking thread, with the library at hand.
async fn off_the_window<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&LibraryService) -> Result<T, ErrorCode> + Send + 'static,
) -> Result<T, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<LibraryService>()))
        .await
        .map_err(|_| ErrorCode::Library)?
}

/// The folder a run is held to, and how many tracks are inside it.
#[tauri::command]
pub fn tidy_scope(library: State<'_, LibraryService>) -> Result<ScopeDto, ErrorCode> {
    core::scope(&library)
}

/// Holds runs to a folder, or lets them loose on the whole library.
#[tauri::command]
pub fn tidy_set_scope(
    library: State<'_, LibraryService>,
    folder: Option<String>,
    limit: usize,
) -> Result<ScopeDto, ErrorCode> {
    core::set_scope(&library, folder, limit)
}

/// Asks for the folder a run should be held to.
#[cfg(desktop)]
#[tauri::command]
pub async fn tidy_pick_folder(app: AppHandle, title: String) -> Result<Option<String>, ErrorCode> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog().file().set_title(title).blocking_pick_folder()
    })
    .await
    .map_err(|_| ErrorCode::Dialog)?;
    Ok(picked
        .and_then(|file| file.into_path().ok())
        .map(|path| path.display().to_string()))
}

/// What Onsa would tidy up about the tracks in the folder (SPEC §8).
#[tauri::command]
pub fn tidy_auto(library: State<'_, LibraryService>) -> Result<Vec<SuggestionDto>, ErrorCode> {
    core::auto(&library)
}

/// The tracks a run would be allowed to look at.
#[tauri::command]
pub fn tidy_tracks(library: State<'_, LibraryService>) -> Result<Vec<TrackDto>, ErrorCode> {
    core::tracks(&library)
}

/// What these edits would do, without doing any of it.
#[tauri::command]
pub fn tidy_preview_edits(
    library: State<'_, LibraryService>,
    changes: Vec<ChangeDto>,
) -> Result<SummaryDto, ErrorCode> {
    core::preview_edits(&library, changes)
}

/// Applies the edits, as one run that can be taken back.
#[tauri::command]
pub fn tidy_apply_edits(
    library: State<'_, LibraryService>,
    note: String,
    changes: Vec<ChangeDto>,
) -> Result<ReportDto, ErrorCode> {
    core::apply_edits(&library, note, changes)
}

/// What writing the waiting edits into the files would do.
#[tauri::command]
pub fn tidy_preview_writes(
    library: State<'_, LibraryService>,
    tracks: Vec<i64>,
) -> Result<SummaryDto, ErrorCode> {
    core::preview_writes(&library, tracks)
}

/// Writes the waiting edits into the files themselves.
#[tauri::command]
pub async fn tidy_write(
    app: AppHandle,
    note: String,
    tracks: Vec<i64>,
) -> Result<ReportDto, ErrorCode> {
    off_the_window(app, move |library| core::write(library, &note, &tracks)).await
}

/// Where a pattern would put each file, without moving anything.
#[tauri::command]
pub fn tidy_rename_plan(
    library: State<'_, LibraryService>,
    root: String,
    pattern: String,
    tracks: Vec<i64>,
) -> Result<PlanDto, ErrorCode> {
    core::rename_plan(&library, root, pattern, tracks)
}

/// Carries out a rename, working the plan out again first.
#[tauri::command]
pub async fn tidy_rename_apply(
    app: AppHandle,
    note: String,
    root: String,
    pattern: String,
    tracks: Vec<i64>,
) -> Result<ReportDto, ErrorCode> {
    off_the_window(app, move |library| {
        core::rename_apply(library, &note, &root, &pattern, &tracks)
    })
    .await
}

/// Where moving these files into a folder would put them (SPEC §15, M13).
#[tauri::command]
pub fn tidy_move_plan(
    library: State<'_, LibraryService>,
    root: String,
    tracks: Vec<i64>,
) -> Result<PlanDto, ErrorCode> {
    core::move_plan(&library, root, tracks)
}

/// Moves the files, as one run the history can take back.
#[tauri::command]
pub async fn tidy_move_apply(
    app: AppHandle,
    note: String,
    root: String,
    tracks: Vec<i64>,
) -> Result<ReportDto, ErrorCode> {
    off_the_window(app, move |library| {
        core::move_apply(library, &note, &root, &tracks)
    })
    .await
}

/// The runs Onsa has made, newest first.
#[tauri::command]
pub fn edit_history(
    library: State<'_, LibraryService>,
    limit: usize,
) -> Result<Vec<BatchDto>, ErrorCode> {
    core::history(&library, limit)
}

/// Takes a whole run back.
#[tauri::command]
pub async fn edit_undo(app: AppHandle, batch: i64) -> Result<UndoDto, ErrorCode> {
    off_the_window(app, move |library| core::undo(library, batch)).await
}
