//! Onsa music library.
//!
//! Owns the SQLite database and its versioned migrations, the folder scanner
//! and watcher, tag reading, the cover cache, statistics and play history,
//! and full-text search (SPEC §5).
//!
//! This crate does not depend on the other feature crates; `src-tauri` is the
//! only place where they meet (see SPEC §2).

#![warn(missing_docs)]

pub mod auto;
pub mod clean;
pub mod cover;
mod db;
pub mod delete;
pub mod downloads;
pub mod edits;
mod error;
pub mod features;
pub mod folders;
pub mod lyrics;
pub mod lyrics_batch;
pub mod m3u;
pub mod overrides;
pub mod playlist;
pub mod rename;
pub mod scan;
pub mod schema;
pub mod search;
mod separators;
pub mod smart;
pub mod source;
pub mod stats;
pub mod sync;
pub mod tags;
pub mod taste;
mod video_height;
pub mod watch;
pub mod write;

pub use auto::{Reason, Suggestion};
pub use db::Library;
pub use delete::{DeleteReport, Refusal};
pub use downloads::{MixSeed, QueuedDownload};
pub use edits::{Batch, BatchReport, Scope, Skipped, Summary, UndoReport};
pub use error::{Error, Result};
pub use features::{Features, FeaturesProgress};
pub use lyrics::Cached;
pub use lyrics_batch::{BatchCounts, BatchEntry};
pub use m3u::{ImportReport, PathStyle};
pub use overrides::{Edited, Field, ReplayGain};
pub use playlist::{PlaylistKind, PlaylistRow};
pub use rename::{Move, RenamePlan};
pub use scan::{
    beside_song, thumb_beside, ChangeReport, MissingTrack, ScanProgress, ScanReport,
    SUPPORTED_EXTENSIONS, VIDEO_BESIDE_EXTENSIONS,
};
pub use search::{AlbumRow, NameCount, SearchResults, TrackRow, TrackSort};
pub use smart::{Match, Rule, Rules, Sort, SortField};
pub use source::{FillProgress, Offered, Verdict};
pub use stats::{Play, TrackStats};
pub use taste::{fold_artist, Heard, Mark, MarkKind, SyncHeard, SyncHistory, SyncMark, TasteTrack};
pub use watch::{Change, FolderWatcher};
