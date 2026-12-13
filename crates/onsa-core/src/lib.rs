//! Onsa core.
//!
//! What the application does, apart from the window it does it in: the
//! queue, settings, the network rules, the themes and the rest that both the
//! desktop shell and the Android one need (SPEC §2, §17; docs/RENCANA-INTI.md).
//!
//! This crate may use `onsa-audio`, `onsa-library`, `onsa-lyrics` and `onsa-sync`, never
//! `onsa-downloader` and never Tauri. Code that only one platform needs stays
//! in `src-tauri`.

#![warn(missing_docs)]

pub mod acoustid;
pub mod dto;
pub mod editor;
pub mod error;
pub mod events;
pub mod folders;
pub mod keys;
pub mod library;
pub mod listening;
pub mod lyrics;
pub mod matching;
pub mod musicbrainz;
pub mod net;
pub mod online;
pub mod paths;
pub mod player;
pub mod proposal;
pub mod queue;
pub mod session;
pub mod settings;
pub mod sleep;
pub mod sync;
pub mod taste;
pub mod theme;
pub mod tidy;
