//! Where the engine's audio goes: a real device through cpal, or the offline
//! sink the tests render into (SPEC §3.1). Both drive the same
//! [`stage::OutputStage`].

#[cfg(target_os = "android")]
pub mod aaudio;
pub mod device;
pub mod offline;
#[cfg(any(windows, target_os = "android", test))]
mod pcm;
pub mod stage;
#[cfg(windows)]
pub mod wasapi;
