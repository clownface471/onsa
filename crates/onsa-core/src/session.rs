//! What the player writes down so that it comes back when Onsa opens again
//! (SPEC §13): the queue and the playhead, kept in the library database
//! alongside the settings.

use serde::{Deserialize, Serialize};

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
