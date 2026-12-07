//! What the application picks up again when it opens (SPEC §13).
//!
//! The queue, the track and position it was on, and the window's size and
//! place are kept in the library database alongside the settings. Playback
//! comes back paused: opening Onsa never starts making noise on its own.
//! The window's half lives in `desktop::window`.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::library::LibraryService;

#[cfg(desktop)]
pub use onsa_core::session::load;

/// Label of the one window Onsa opens.
pub const MAIN_WINDOW: &str = "main";

/// Stores a session value, once the library is open.
pub fn save<T: Serialize>(app: &AppHandle, key: &str, value: &T) {
    if let Some(library) = app.try_state::<LibraryService>() {
        onsa_core::session::save(&library, key, value);
    }
}
