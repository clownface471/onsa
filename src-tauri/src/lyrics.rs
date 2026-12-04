//! The lyrics commands. What they do lives in `onsa_core::lyrics`; the shell
//! hands it the library and the lookups going on.

use std::sync::Arc;

use onsa_library::Library;
use tauri::{AppHandle, Manager, State};

use onsa_core::lyrics::{self as core};
pub use onsa_core::lyrics::{Lookups, LyricsDto};

use crate::error::ErrorCode;
use crate::events::Shell;
use crate::library::LibraryService;
use crate::settings::LyricsPrefs;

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
