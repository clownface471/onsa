//! Finding the laptop on the local network: the phone shouts on UDP
//! broadcast, and every laptop with sync turned on answers with its name.
//!
//! Plain broadcast rather than mDNS (decision 2026-12-08): no crate, and a
//! phone may send a broadcast without the multicast lock Android asks for
//! before it lets multicast in. Where broadcast does not get through (some
//! guest networks, the emulator's own network), the address is typed.

use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What the phone sends.
const ASK: &[u8] = b"ONSA-SYNC?";

/// Answers the phones looking for this laptop with `answer` (the laptop's
/// name and port, as bytes) until `stop` is set. Runs on the caller's
/// thread.
pub fn answer(socket: UdpSocket, answer: Vec<u8>, stop: Arc<AtomicBool>) {
    let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
    let mut buffer = [0u8; 64];
    while !stop.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buffer) {
            Ok((read, from)) if &buffer[..read] == ASK => {
                if let Err(error) = socket.send_to(&answer, from) {
                    tracing::debug!("sync: cannot answer {from}: {error}");
                }
            }
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(error) => {
                tracing::warn!("sync: the finder's socket failed: {error}");
                return;
            }
        }
    }
}

/// Asks the network who is there, for `wait`. Answers each laptop's
/// address and what it said.
pub fn find(port: u16, wait: Duration) -> std::io::Result<Vec<(SocketAddr, Vec<u8>)>> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_broadcast(true)?;
    socket.send_to(ASK, ("255.255.255.255", port))?;
    // Some networks only pass broadcast to the local subnet's address; the
    // loopback one finds a laptop on the same machine.
    let _ = socket.send_to(ASK, ("127.0.0.1", port));
    let mut found: Vec<(SocketAddr, Vec<u8>)> = Vec::new();
    let mut buffer = [0u8; 1024];
    let end = Instant::now() + wait;
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        if left.is_zero() {
            break;
        }
        socket.set_read_timeout(Some(left))?;
        match socket.recv_from(&mut buffer) {
            Ok((read, from)) => {
                if !found.iter().any(|(seen, _)| seen.ip() == from.ip()) {
                    found.push((from, buffer[..read].to_vec()));
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                break
            }
            Err(error) => return Err(error),
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laptop_on_the_same_machine_is_found() {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = socket.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::spawn(move || answer(socket, b"laptop".to_vec(), flag));
        let found = find(port, Duration::from_millis(800)).unwrap();
        stop.store(true, Ordering::Relaxed);
        thread.join().unwrap();
        assert!(found.iter().any(|(_, said)| said == b"laptop"), "{found:?}");
    }
}
