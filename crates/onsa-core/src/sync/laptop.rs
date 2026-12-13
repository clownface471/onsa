//! The laptop's half: a server on the local network that pairs phones and
//! hands a paired phone the library.

use std::collections::HashMap;
use std::net::{TcpListener, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use onsa_library::sync::{file_matches, StatsBatch, SyncFile};
use onsa_library::Library;
use onsa_sync::{sign, Body, Request, Response};
use serde::Serialize;

use super::{Beacon, CoverAsk, FileAsk, PairAnswer, PairAsk, LAPTOP_EVENT};
use crate::events::Events;

/// How long a pairing code stays good.
pub const PAIRING_TIME: Duration = Duration::from_secs(5 * 60);
/// Wrong codes before the pairing ends.
const PAIRING_TRIES: u32 = 5;

/// Why the server did not start.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// The library could not be opened.
    #[error("the library cannot be opened: {0}")]
    Library(onsa_library::Error),
    /// The port could not be used.
    #[error("the port cannot be used: {0}")]
    Io(std::io::Error),
}

/// A pairing in progress: the code the laptop shows.
struct Pairing {
    code: String,
    secret: [u8; 32],
    until: Instant,
    tries: u32,
}

/// What the laptop's sync is doing, for the window.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Pairable {
    /// The code to type on the phone.
    pub code: String,
    /// The one-time secret for the QR code, hex.
    pub secret: String,
    /// Seconds it stays good.
    pub seconds_left: u64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Shared {
    library: Mutex<Library>,
    pairing: Mutex<Option<Pairing>>,
    /// Per phone, the files its last manifest named: the only ones it may ask for.
    sources: Mutex<HashMap<String, HashMap<String, PathBuf>>>,
    name: String,
}

/// The running server. Dropping it stops it.
pub struct Laptop {
    shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
    port: u16,
}

impl Drop for Laptop {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Laptop {
    /// Starts serving on `bind` (`0.0.0.0` for the network, `127.0.0.1` in
    /// tests) at `port` (0 for any), with a connection of its own to the
    /// library at `database`. Answers phones looking for it on UDP at the
    /// same port, unless `port` is 0.
    pub fn start<E: Events + Clone + Send + Sync + 'static>(
        events: E,
        database: &Path,
        cache: &Path,
        bind: &str,
        port: u16,
    ) -> Result<Self, StartError> {
        let library = Library::open(database, cache).map_err(StartError::Library)?;
        let listener = TcpListener::bind((bind, port)).map_err(StartError::Io)?;
        listener.set_nonblocking(true).map_err(StartError::Io)?;
        let port = listener.local_addr().map_err(StartError::Io)?.port();
        let shared = Arc::new(Shared {
            library: Mutex::new(library),
            pairing: Mutex::new(None),
            sources: Mutex::new(HashMap::new()),
            name: super::machine_name(),
        });
        let stop = Arc::new(AtomicBool::new(false));

        let handler_shared = shared.clone();
        let handler = move |request: Request| handle(&handler_shared, &events, request);
        let flag = stop.clone();
        std::thread::Builder::new()
            .name("sync-server".into())
            .spawn(move || onsa_sync::http::serve(listener, Arc::new(handler), flag))
            .map_err(StartError::Io)?;

        match UdpSocket::bind((bind, port)) {
            Ok(socket) => {
                let beacon = serde_json::to_vec(&Beacon {
                    name: shared.name.clone(),
                    port,
                })
                .unwrap_or_default();
                let flag = stop.clone();
                let spawned = std::thread::Builder::new()
                    .name("sync-beacon".into())
                    .spawn(move || onsa_sync::discover::answer(socket, beacon, flag));
                if let Err(error) = spawned {
                    tracing::warn!("sync: no thread to be found with: {error}");
                }
            }
            Err(error) => tracing::warn!("sync: phones cannot find this laptop: {error}"),
        }
        tracing::info!(port, "sync: serving the library to paired phones");
        Ok(Self { shared, stop, port })
    }

    /// The port it serves on.
    pub fn port(&self) -> u16 {
        self.port
    }

    /// The laptop's name, as phones see it.
    pub fn name(&self) -> &str {
        &self.shared.name
    }

    /// Shows a new pairing code, good for [`PAIRING_TIME`].
    pub fn start_pairing(&self) -> onsa_sync::Result<Pairable> {
        let code = sign::pairing_code()?;
        let secret = sign::random::<32>()?;
        *lock(&self.shared.pairing) = Some(Pairing {
            code: code.clone(),
            secret,
            until: Instant::now() + PAIRING_TIME,
            tries: 0,
        });
        Ok(Pairable {
            code,
            secret: sign::hex(&secret),
            seconds_left: PAIRING_TIME.as_secs(),
        })
    }

    /// Ends pairing.
    pub fn stop_pairing(&self) {
        *lock(&self.shared.pairing) = None;
    }

    /// The code being shown, if any.
    pub fn pairing(&self) -> Option<Pairable> {
        let mut pairing = lock(&self.shared.pairing);
        let left = pairing
            .as_ref()?
            .until
            .checked_duration_since(Instant::now());
        match left {
            Some(left) if !left.is_zero() => Some(Pairable {
                code: pairing.as_ref()?.code.clone(),
                secret: sign::hex(&pairing.as_ref()?.secret),
                seconds_left: left.as_secs(),
            }),
            _ => {
                *pairing = None;
                None
            }
        }
    }
}

/// This laptop's address on the local network, as phones would type it:
/// the address of the interface the system would use to reach elsewhere.
/// Nothing is sent; connecting a UDP socket only picks the route.
pub fn local_address() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then(|| ip.to_string())
}

fn json<T: Serialize>(value: &T) -> Response {
    match serde_json::to_vec(value) {
        Ok(bytes) => Response::json(bytes),
        Err(_) => Response::status(500),
    }
}

fn handle<E: Events>(shared: &Shared, events: &E, request: Request) -> Response {
    if request.method != "POST" {
        return Response::status(404);
    }
    if request.path == "/pair" {
        return pair(shared, events, &request);
    }
    let device = sign::check(&request, |device| {
        let key = lock(&shared.library).sync_device_key(device).ok()??;
        sign::unhex(&key)
    });
    let Some(device) = device else {
        return Response::status(401);
    };
    match request.path.as_str() {
        "/stats" => {
            let Ok(batch) = serde_json::from_slice::<StatsBatch>(&request.body) else {
                return Response::status(400);
            };
            let mut library = lock(&shared.library);
            let applied = library.sync_manifest().and_then(|(manifest, _)| {
                let paths = manifest
                    .tracks
                    .into_iter()
                    .map(|track| (track.id, track.file.path))
                    .collect();
                library.sync_apply_stats(&device, &batch, &paths)
            });
            match applied {
                Ok(()) => Response::json(b"{}".to_vec()),
                Err(error) => {
                    tracing::error!("sync: the phone's statistics cannot be added: {error}");
                    Response::status(500)
                }
            }
        }
        "/manifest" => {
            let library = lock(&shared.library);
            match library.sync_manifest() {
                Ok((manifest, sources)) => {
                    let _ = library.sync_device_seen(&device);
                    drop(library);
                    lock(&shared.sources).insert(device, sources);
                    let _ = events.emit(LAPTOP_EVENT, ());
                    json(&manifest)
                }
                Err(error) => {
                    tracing::error!("sync: the library cannot be listed: {error}");
                    Response::status(500)
                }
            }
        }
        "/file" => {
            let Ok(ask) = serde_json::from_slice::<FileAsk>(&request.body) else {
                return Response::status(400);
            };
            let path = lock(&shared.sources)
                .get(&device)
                .and_then(|sources| sources.get(&ask.path))
                .cloned();
            let Some(path) = path else {
                return Response::status(404);
            };
            let described = SyncFile {
                path: ask.path,
                size: ask.size,
                mtime: ask.mtime,
            };
            if !file_matches(&path, &described) {
                return Response::status(409);
            }
            Response {
                status: 200,
                body: Body::File {
                    path,
                    from: request.range_start(),
                },
            }
        }
        "/cover" => {
            let Ok(ask) = serde_json::from_slice::<CoverAsk>(&request.body) else {
                return Response::status(400);
            };
            match lock(&shared.library).sync_cover_file(&ask.hash) {
                Ok(Some(path)) => Response {
                    status: 200,
                    body: Body::File { path, from: 0 },
                },
                _ => Response::status(404),
            }
        }
        _ => Response::status(404),
    }
}

fn pair<E: Events>(shared: &Shared, events: &E, request: &Request) -> Response {
    let Ok(ask) = serde_json::from_slice::<PairAsk>(&request.body) else {
        return Response::status(400);
    };
    let mut pairing = lock(&shared.pairing);
    let Some(current) = pairing.as_mut().filter(|p| p.until > Instant::now()) else {
        *pairing = None;
        return Response::status(403);
    };
    let qr = !ask.proof.is_empty();
    let wrong_proof = qr && ask.proof != sign::phone_proof(&current.secret);
    if current.code != ask.code.trim() || wrong_proof {
        current.tries += 1;
        if current.tries >= PAIRING_TRIES {
            *pairing = None;
            let _ = events.emit(LAPTOP_EVENT, ());
            return Response::status(429);
        }
        return Response::status(403);
    }
    let (Ok(device), Ok(random_key)) = (sign::random::<16>(), sign::random::<32>()) else {
        return Response::status(500);
    };
    let device = sign::hex(&device);
    // By QR code the key is made from the code's secret on both sides and
    // never sent; by typed code it is sent this once (decision 2026-12-08).
    let (key, answer) = if qr {
        let key = sign::pair_key(&current.secret, &device);
        let answer = PairAnswer {
            device,
            key: String::new(),
            laptop: shared.name.clone(),
            proof: sign::laptop_proof(&key),
        };
        (sign::hex(&key), answer)
    } else {
        let key = sign::hex(&random_key);
        let answer = PairAnswer {
            device,
            key: key.clone(),
            laptop: shared.name.clone(),
            proof: String::new(),
        };
        (key, answer)
    };
    let name: String = ask.name.chars().take(80).collect();
    if let Err(error) = lock(&shared.library).sync_add_device(&answer.device, &name, &key) {
        tracing::error!("sync: the phone cannot be paired: {error}");
        return Response::status(500);
    }
    *pairing = None;
    drop(pairing);
    tracing::info!("sync: paired with a phone");
    let _ = events.emit(LAPTOP_EVENT, ());
    json(&answer)
}
