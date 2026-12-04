//! The shell's side of `onsa_core::events`: the window, reached through Tauri.

use onsa_core::events::{EmitError, Events};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// The window, as the core's code sends to it.
pub struct ToWindow<'a>(pub &'a AppHandle);

impl Events for ToWindow<'_> {
    fn emit<T: Serialize + Clone>(&self, event: &str, payload: T) -> Result<(), EmitError> {
        Emitter::emit(self.0, event, payload).map_err(|error| EmitError(error.to_string()))
    }
}

/// The application itself, owned, for the parts of the core that keep it:
/// the player, which outlives any one command. It sends to the window as
/// [`ToWindow`] does, and the core's other `Host` traits are filled in
/// beside the modules that need them.
#[derive(Clone)]
pub struct Shell(pub AppHandle);

impl Events for Shell {
    fn emit<T: Serialize + Clone>(&self, event: &str, payload: T) -> Result<(), EmitError> {
        Emitter::emit(&self.0, event, payload).map_err(|error| EmitError(error.to_string()))
    }
}
