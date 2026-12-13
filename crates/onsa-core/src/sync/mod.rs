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
    /// When the code came from the QR code: [`onsa_sync::sign::phone_proof`]
    /// of its secret. The key is then made from the secret on both sides
    /// rather than sent (decision 2026-12-12). Empty for a typed code.
    #[serde(default)]
    pub proof: String,
}

/// What the laptop answers when the code was right.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairAnswer {
    /// The id the phone signs as.
    pub device: String,
    /// The shared key, hex. Empty when pairing by QR code.
    pub key: String,
    /// The laptop's name.
    pub laptop: String,
    /// When pairing by QR code: the laptop's [`onsa_sync::sign::laptop_proof`].
    #[serde(default)]
    pub proof: String,
}

/// What the laptop's QR code holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrPairing {
    /// Where to reach the laptop, with the port.
    pub address: String,
    /// The pairing code.
    pub code: String,
    /// The one-time secret, 32 bytes.
    pub secret: Vec<u8>,
}

/// How a QR code for pairing begins.
const QR_START: &str = "onsa://pair?v=1&";

impl QrPairing {
    /// The text in the QR code.
    pub fn text(&self) -> String {
        format!(
            "{QR_START}a={}&c={}&s={}",
            self.address,
            self.code,
            onsa_sync::sign::hex(&self.secret)
        )
    }

    /// Reads a scanned QR code; `None` for anything that is not Onsa's.
    pub fn read(text: &str) -> Option<Self> {
        let rest = text.trim().strip_prefix(QR_START)?;
        let (mut address, mut code, mut secret) = (None, None, None);
        for part in rest.split('&') {
            match part.split_once('=')? {
                ("a", value) => address = Some(value.to_string()),
                ("c", value) => code = Some(value.to_string()),
                ("s", value) => secret = onsa_sync::sign::unhex(value),
                _ => {}
            }
        }
        let address = address.filter(|address| address.parse::<std::net::SocketAddr>().is_ok())?;
        let code =
            code.filter(|code| code.len() == 6 && code.chars().all(|ch| ch.is_ascii_digit()))?;
        let secret = secret.filter(|secret| secret.len() == 32)?;
        Some(Self {
            address,
            code,
            secret,
        })
    }
}

#[cfg(test)]
mod qr_tests {
    use super::QrPairing;

    #[test]
    fn a_qr_code_reads_back_and_strangers_are_refused() {
        let pairing = QrPairing {
            address: "192.168.1.20:52741".into(),
            code: "042137".into(),
            secret: vec![0xab; 32],
        };
        assert_eq!(QrPairing::read(&pairing.text()), Some(pairing.clone()));
        assert_eq!(QrPairing::read("https://example.com/?a=1"), None);
        let short = pairing.text().replace(&"ab".repeat(32), "abab");
        assert_eq!(QrPairing::read(&short), None);
        let host = pairing
            .text()
            .replace("192.168.1.20:52741", "evil.example:80");
        assert_eq!(QrPairing::read(&host), None);
    }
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
