//! How the core tells the window that something changed.
//!
//! The core never holds a Tauri handle (SPEC §2). The shell hands it
//! something that can send an event, and on the desktop that is
//! `AppHandle::emit` underneath. The payload goes through unchanged, so what
//! the window receives is exactly what Tauri would have sent on its own.

use serde::Serialize;

/// Sending an event did not work, usually because the window is going away.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct EmitError(pub String);

/// Something that can deliver an event to the window.
pub trait Events {
    /// Sends `payload` as the event named `event` (one of the `*_EVENT`
    /// names). Failing to deliver is not an error for the caller to act
    /// on, only to mention in the log if it wants.
    fn emit<T: Serialize + Clone>(&self, event: &str, payload: T) -> Result<(), EmitError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Keeps what it was asked to send, as JSON text.
    #[derive(Default)]
    struct Recorder(RefCell<Vec<(String, String)>>);

    impl Events for Recorder {
        fn emit<T: Serialize + Clone>(&self, event: &str, payload: T) -> Result<(), EmitError> {
            let json = serde_json::to_string(&payload).map_err(|e| EmitError(e.to_string()))?;
            self.0.borrow_mut().push((event.to_string(), json));
            Ok(())
        }
    }

    #[test]
    fn the_payload_arrives_as_it_was_given() {
        #[derive(Clone, Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Level {
            peak_db: f32,
        }
        let recorder = Recorder::default();
        recorder
            .emit("player://meter", Level { peak_db: 0.1 })
            .unwrap();
        recorder.emit("player://queue", ()).unwrap();
        assert_eq!(
            *recorder.0.borrow(),
            vec![
                (
                    "player://meter".to_string(),
                    r#"{"peakDb":0.1}"#.to_string()
                ),
                ("player://queue".to_string(), "null".to_string()),
            ]
        );
    }
}
