//! What only the desktop has (RENCANA-INTI I5): built only under
//! `cfg(desktop)`, which `tauri-build` sets for Windows and Linux. A phone
//! build of the shell leaves all of this out.

pub mod acoustid;
pub mod downloads;
pub mod inspection;
pub mod media;
pub mod mix;
pub mod open;
pub mod origins;
pub mod programs;
pub mod sources;
pub mod thumbs;
pub mod tray;
pub mod window;
pub mod ytdlp;
