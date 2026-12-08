//! Moving a library from a laptop to a phone over the local network, with
//! no server in between (SPEC §15 A4, §17.3).
//!
//! This crate is the transport only: a small HTTP server and client over
//! `std::net`, requests signed with a key both sides got when they were
//! paired, downloads that carry on where they stopped, and finding the
//! laptop on the network. What is sent (the library's manifest, statistics)
//! is bytes to it; `onsa-library` decides what they mean, and `onsa-core`
//! puts the two together.
//!
//! The connection is not encrypted (decision 2026-12-08): someone on the
//! same Wi-Fi can read what passes, but cannot ask the laptop for anything
//! without the key.

#![warn(missing_docs)]

pub mod client;
pub mod discover;
pub mod http;
pub mod sign;

pub use client::Client;
pub use http::{Body, Request, Response};

/// The port the laptop listens on, for HTTP (TCP) and for being found (UDP).
pub const PORT: u16 = 52741;

/// What can go wrong moving things between the two devices.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The network or a file failed.
    #[error("{0}")]
    Io(#[from] std::io::Error),
    /// The HTTP client failed.
    #[error("{0}")]
    Http(#[from] reqwest::Error),
    /// The other side answered with an error status.
    #[error("the laptop answered {0}")]
    Status(u16),
    /// The file changed on the laptop since the list was made.
    #[error("the file changed on the laptop")]
    Changed,
    /// Fewer bytes arrived than the file has.
    #[error("the file arrived incomplete")]
    Short,
    /// The system's random source failed.
    #[error("no randomness: {0}")]
    Random(String),
}

/// Results of this crate.
pub type Result<T> = std::result::Result<T, Error>;
