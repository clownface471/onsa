//! Signing requests with the key from pairing (HMAC-SHA256), and the random
//! values pairing is made of.

use sha2::{Digest, Sha256};

use crate::{Error, Result};

/// Header naming the device that sent a request.
pub const DEVICE: &str = "x-onsa-device";
/// Header with the time the request was signed, in seconds since 1970.
pub const TIME: &str = "x-onsa-time";
/// Header with the signature.
pub const SIGNATURE: &str = "x-onsa-sign";

/// How far the two clocks may be apart, in seconds.
pub const CLOCK_SLACK: u64 = 300;

/// HMAC-SHA256 (RFC 2104).
pub fn hmac(key: &[u8], message: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut block = [0u8; BLOCK];
    if key.len() > BLOCK {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner_pad: Vec<u8> = block.iter().map(|b| b ^ 0x36).collect();
    let outer_pad: Vec<u8> = block.iter().map(|b| b ^ 0x5c).collect();
    let inner = Sha256::new()
        .chain_update(&inner_pad)
        .chain_update(message)
        .finalize();
    Sha256::new()
        .chain_update(&outer_pad)
        .chain_update(inner)
        .finalize()
        .into()
}

/// Lowercase hex of some bytes.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes a lowercase or uppercase hex string stands for.
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

/// The signature of one request.
pub fn signature(key: &[u8], method: &str, path: &str, time: u64, body: &[u8]) -> String {
    let message = format!("{method}\n{path}\n{time}\n{}", hex(&Sha256::digest(body)));
    hex(&hmac(key, message.as_bytes()))
}

/// Seconds since 1970.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Whether a request carries a good signature from a known device, and
/// which device. `key_for` finds a paired device's key.
pub fn check(
    request: &crate::Request,
    key_for: impl FnOnce(&str) -> Option<Vec<u8>>,
) -> Option<String> {
    let device = request.header(DEVICE)?;
    let time: u64 = request.header(TIME)?.parse().ok()?;
    if now().abs_diff(time) > CLOCK_SLACK {
        return None;
    }
    let key = key_for(device)?;
    let expected = signature(&key, &request.method, &request.path, time, &request.body);
    let given = request.header(SIGNATURE)?;
    // Compared without stopping at the first difference.
    let same = expected.len() == given.len()
        && expected
            .bytes()
            .zip(given.bytes())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0;
    same.then(|| device.to_string())
}

/// Random bytes from the system.
pub fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|error| Error::Random(error.to_string()))?;
    Ok(bytes)
}

/// The key a phone paired by QR code shares with the laptop: made on both
/// sides from the one-time secret in the code and the phone's id, so it
/// never crosses the network (decision 2026-12-12).
pub fn pair_key(secret: &[u8], device: &str) -> [u8; 32] {
    hmac(secret, format!("onsa pair key {device}").as_bytes())
}

/// What the laptop answers to show it knows the secret too: a phone that
/// reached some other machine finds this wrong and pairs with nothing.
pub fn laptop_proof(key: &[u8]) -> String {
    hex(&hmac(key, b"onsa laptop"))
}

/// What a phone sends to show it read the secret from the QR code, so the
/// laptop pairs nothing for a phone that only guessed or saw the code.
pub fn phone_proof(secret: &[u8]) -> String {
    hex(&hmac(secret, b"onsa phone"))
}

/// A six-digit pairing code, as text.
pub fn pairing_code() -> Result<String> {
    let value = u32::from_le_bytes(random::<4>()?) % 1_000_000;
    Ok(format!("{value:06}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_qr_pairing_key_depends_on_the_secret_and_the_device() {
        let key = pair_key(&[7; 32], "phone");
        assert_eq!(key, pair_key(&[7; 32], "phone"));
        assert_ne!(key, pair_key(&[8; 32], "phone"));
        assert_ne!(key, pair_key(&[7; 32], "other"));
        assert_ne!(
            laptop_proof(&key),
            laptop_proof(&pair_key(&[8; 32], "phone"))
        );
    }

    #[test]
    fn hmac_matches_rfc_4231() {
        // Test case 2.
        assert_eq!(
            hex(&hmac(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        // Test case 6: a key longer than the block.
        assert_eq!(
            hex(&hmac(
                &[0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(unhex(&hex(&[0, 1, 254, 255])), Some(vec![0, 1, 254, 255]));
        assert_eq!(unhex("abc"), None);
        assert_eq!(unhex("zz"), None);
    }

    fn signed(key: &[u8], time: u64) -> crate::Request {
        let body = b"{}".to_vec();
        crate::Request {
            method: "POST".into(),
            path: "/stats".into(),
            headers: vec![
                (DEVICE.into(), "phone".into()),
                (TIME.into(), time.to_string()),
                (
                    SIGNATURE.into(),
                    signature(key, "POST", "/stats", time, &body),
                ),
            ],
            body,
        }
    }

    #[test]
    fn checks_the_key_and_the_clock() {
        let key = b"0123456789abcdef".to_vec();
        let known = |_: &str| Some(key.clone());
        assert_eq!(check(&signed(&key, now()), known), Some("phone".into()));
        assert_eq!(check(&signed(b"another key", now()), known), None);
        assert_eq!(check(&signed(&key, now() - 3600), known), None);
        assert_eq!(check(&signed(&key, now()), |_| None), None);
        let mut altered = signed(&key, now());
        altered.body = b"{\"more\":1}".to_vec();
        assert_eq!(check(&altered, known), None);
    }

    #[test]
    fn codes_have_six_digits() {
        let code = pairing_code().unwrap();
        assert_eq!(code.len(), 6);
        assert!(code.bytes().all(|b| b.is_ascii_digit()));
    }
}
