//! Managing the folders the library is made of, and the files in them
//! (SPEC §15, M13). What it does lives in `onsa_core::folders`.

use onsa_core::folders as core;
use tauri::{AppHandle, Manager, State};
#[cfg(desktop)]
use tauri_plugin_dialog::DialogExt;

pub use onsa_core::folders::{DeleteDto, ExclusionDto, KeptDto, MissingDto};

use crate::error::ErrorCode;
use crate::library::LibraryService;

/// Stops using a library folder. The files on disk are not touched.
#[tauri::command]
pub fn library_remove_folder(
    library: State<'_, LibraryService>,
    path: String,
) -> Result<bool, ErrorCode> {
    core::remove(&library, &path)
}

/// Follows a library folder to where it is now, keeping its songs.
#[tauri::command]
pub fn library_move_folder(
    library: State<'_, LibraryService>,
    from: String,
    to: String,
) -> Result<u64, ErrorCode> {
    core::relocate(&library, &from, &to)
}

/// The songs whose files are gone.
#[tauri::command]
pub fn library_missing(library: State<'_, LibraryService>) -> Result<Vec<MissingDto>, ErrorCode> {
    core::missing(&library)
}

/// Takes missing songs out of the library. Files are never touched.
#[tauri::command]
pub fn library_forget_missing(
    library: State<'_, LibraryService>,
    ids: Vec<i64>,
) -> Result<u64, ErrorCode> {
    core::forget_missing(&library, &ids)
}

/// The subfolders left out of scanning.
#[tauri::command]
pub fn library_exclusions(
    library: State<'_, LibraryService>,
) -> Result<Vec<ExclusionDto>, ErrorCode> {
    core::exclusions(&library)
}

/// Leaves a subfolder out of scanning.
#[tauri::command]
pub fn library_exclude(library: State<'_, LibraryService>, path: String) -> Result<u64, ErrorCode> {
    core::exclude(&library, &path)
}

/// Looks in a subfolder again, and scans it back in.
#[tauri::command]
pub fn library_include(
    library: State<'_, LibraryService>,
    path: String,
) -> Result<bool, ErrorCode> {
    core::include(&library, &path)
}

/// Asks for a folder, for the screens that manage them.
#[cfg(desktop)]
#[tauri::command]
pub async fn folders_pick(app: AppHandle, title: String) -> Result<Option<String>, ErrorCode> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog().file().set_title(title).blocking_pick_folder()
    })
    .await
    .map_err(|_| ErrorCode::Dialog)?;
    Ok(picked
        .and_then(|file| file.into_path().ok())
        .map(|path| path.display().to_string()))
}

/// Whether deleting a file in this folder would go to the Recycle Bin or the
/// Trash, asked before there is a button to press.
#[tauri::command]
pub async fn files_delete_allowed(folder: String) -> Result<KeptDto, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || core::delete_allowed(folder))
        .await
        .map_err(|_| ErrorCode::Library)
}

/// Sends these files to the Recycle Bin or the Trash.
#[tauri::command]
pub async fn files_delete(app: AppHandle, tracks: Vec<i64>) -> Result<DeleteDto, ErrorCode> {
    // Asking the shell to delete a hundred files is not work for the thread
    // that answers the interface.
    tauri::async_runtime::spawn_blocking(move || {
        core::delete(&app.state::<LibraryService>(), &tracks)
    })
    .await
    .map_err(|_| ErrorCode::Library)?
}
