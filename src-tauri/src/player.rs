//! The shell's half of the player, which lives in `onsa_core::player`: the
//! system's media display, the stored session, and the library.

use std::path::Path;

use serde::Serialize;
use tauri::Manager;

use onsa_core::events::Events;
pub use onsa_core::player::{Snapshot, Watching};

use crate::events::{Shell, ToWindow};

/// The player kept in the application state.
pub type Player = onsa_core::player::Player<Shell>;

impl onsa_core::player::Host for Shell {
    fn now_playing(&self, snapshot: &Snapshot) {
        #[cfg(desktop)]
        crate::media::update(&self.0, snapshot);
        #[cfg(target_os = "android")]
        crate::android::media::update(snapshot);
        #[cfg(not(any(desktop, target_os = "android")))]
        let _ = snapshot;
    }

    fn remember<T: Serialize>(&self, key: &str, value: &T) {
        crate::session::save(&self.0, key, value);
    }

    /// Only the file being gone is recorded this way. A file that is there
    /// but unreadable is already marked when the scanner reads it, and a
    /// file the engine refuses for some other reason is not the library's
    /// business to guess about.
    fn track_gone(&self, path: &Path) {
        let Some(library) = self.0.try_state::<crate::library::LibraryService>() else {
            return;
        };
        let outcome = library.write(|library: &mut onsa_library::Library| {
            let Some(id) = library.track_id(path)? else {
                return Ok(false);
            };
            library.mark_missing(id)
        });
        match outcome {
            Ok(true) => {
                tracing::info!(path = %path.display(), "marked missing: the file is not there");
                let _ = ToWindow(&self.0).emit(crate::library::CHANGED_EVENT, ());
            }
            Ok(false) => {}
            Err(code) => tracing::warn!("the library could not be told: {code:?}"),
        }
    }

    fn track_played(&self, track_id: i64, started_at: i64, listened_ms: i64) {
        let Some(library) = self.0.try_state::<crate::library::LibraryService>() else {
            return;
        };
        let recorded = library.write(|library: &mut onsa_library::Library| {
            library.record_play(track_id, started_at, listened_ms)
        });
        if let Err(code) = recorded {
            tracing::warn!(track_id, "a play could not be recorded: {code:?}");
        }
    }

    fn track_skipped(&self, track_id: i64) {
        let Some(library) = self.0.try_state::<crate::library::LibraryService>() else {
            return;
        };
        let recorded =
            library.write(|library: &mut onsa_library::Library| library.record_skip(track_id));
        if let Err(code) = recorded {
            tracing::warn!(track_id, "a skip could not be recorded: {code:?}");
        }
    }
}
