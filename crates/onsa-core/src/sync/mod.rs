//! Sync between a laptop and a phone over the local network (SPEC §15 A4,
//! §17.3): the laptop serves its library, the phone fetches it.
//!
//! `onsa-sync` carries the bytes and `onsa-library` knows what they mean;
//! this is where the two meet. The laptop half is [`laptop`], the phone
//! half [`phone`]. Both open a connection of their own to the library
//! database, so a sync never waits for the window and the window never
//! waits for a sync.

pub mod laptop;
pub mod phone;

use serde::{Deserialize, Serialize};

/// The devices paired or the pairing state changed.
pub const LAPTOP_EVENT: &str = "sync://laptop";
/// How a sync on the phone is going.
pub const PROGRESS_EVENT: &str = "sync://progress";

/// What the phone sends to pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairAsk {
    /// The code the laptop shows.
    pub code: String,
    /// The phone's name, for the laptop's list.
    pub name: String,
}

/// What the laptop answers when the code was right.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairAnswer {
    /// The id the phone signs as.
    pub device: String,
    /// The shared key, hex.
    pub key: String,
    /// The laptop's name.
    pub laptop: String,
}

/// What the laptop says when a phone looks for it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beacon {
    /// The laptop's name.
    pub name: String,
    /// The port its HTTP listens on.
    pub port: u16,
}

/// The phone asking for one file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAsk {
    /// The file, as the manifest named it.
    pub path: String,
    /// Its size in the manifest.
    pub size: u64,
    /// Its modification time in the manifest.
    pub mtime: i64,
}

/// The phone asking for a cover.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverAsk {
    /// The cover's hash.
    pub hash: String,
}

/// This machine's name, for the other device to show.
pub fn machine_name() -> String {
    let from_env = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok();
    from_env
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Onsa".to_string())
}
