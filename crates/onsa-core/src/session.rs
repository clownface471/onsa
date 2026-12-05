//! What the player writes down so that it comes back when Onsa opens again
//! (SPEC §13): the queue and the playhead, kept in the library database
//! alongside the settings.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::library::LibraryService;
use crate::player::{self, Player};
use crate::settings;

/// The queue and where it was.
pub const QUEUE_KEY: &str = "queue";
/// Seconds into the track that was playing. Kept apart from the queue so
/// the playhead can be stored often without rewriting the whole queue.
pub const POSITION_KEY: &str = "position";

/// The queue as it was left.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct QueueState {
    /// Track ids in queue order.
    pub ids: Vec<i64>,
    /// Which entry was playing.
    pub current: usize,
    /// Whether the queue was shuffled.
    pub shuffle: bool,
}

/// Reads a stored session value, or its default.
pub fn load<T: DeserializeOwned + Default, E>(library: &LibraryService<E>, key: &str) -> T {
    library
        .read(|library| Ok(settings::load::<T>(library, key)))
        .unwrap_or_default()
}

/// Stores a session value. A failure is logged, never fatal: losing the
/// place in a queue must not stop anything.
pub fn save<T: Serialize, E>(library: &LibraryService<E>, key: &str, value: &T) {
    if let Err(error) = library.read(|library| settings::save(library, key, value)) {
        tracing::warn!(key, "session state not stored: {error:?}");
    }
}

/// Puts the queue back as it was left, paused, at the place it was. Tracks
/// that have left the library since are passed over.
pub fn restore_queue<E, H: player::Host>(library: &LibraryService<E>, player: &Player<H>) {
    let stored: QueueState = load(library, QUEUE_KEY);
    let position: f64 = load(library, POSITION_KEY);
    if stored.ids.is_empty() {
        return;
    }
    match library.read(|library| {
        let mut rows = Vec::with_capacity(stored.ids.len());
        for id in &stored.ids {
            if let Some(row) = library.track(*id)? {
                rows.push(row);
            }
        }
        Ok(rows)
    }) {
        Ok(rows) => {
            tracing::info!(tracks = rows.len(), "queue restored, paused");
            let _ = player.restore(rows, stored.current, position, stored.shuffle);
        }
        Err(code) => tracing::warn!("the queue cannot be restored: {code:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{EmitError, Events};
    use onsa_library::Library;

    #[derive(Clone)]
    struct Quiet;

    impl Events for Quiet {
        fn emit<T: Serialize + Clone>(&self, _: &str, _: T) -> Result<(), EmitError> {
            Ok(())
        }
    }

    #[test]
    fn the_queue_and_the_playhead_come_back_as_stored() {
        let root = std::env::temp_dir().join(format!("onsa-core-session-{}", std::process::id()));
        let db = root.join("library.db");
        let cache = root.join("cache");
        std::fs::create_dir_all(&cache).unwrap();
        let open = || Library::open(&db, &cache).unwrap();
        let library = LibraryService::start(Quiet, open(), open()).unwrap();

        assert!(load::<QueueState, _>(&library, QUEUE_KEY).ids.is_empty());
        let queue = QueueState {
            ids: vec![3, 1, 2],
            current: 1,
            shuffle: true,
        };
        save(&library, QUEUE_KEY, &queue);
        save(&library, POSITION_KEY, &42.5_f64);
        let back: QueueState = load(&library, QUEUE_KEY);
        assert_eq!(
            (back.ids, back.current, back.shuffle),
            (vec![3, 1, 2], 1, true)
        );
        assert_eq!(load::<f64, _>(&library, POSITION_KEY), 42.5);
        drop(library);
        let _ = std::fs::remove_dir_all(&root);
    }
}
