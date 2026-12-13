//! The phone's half: find the laptop, pair with it, and fetch the library.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use onsa_library::sync::{local_path, Manifest, Plan};
use onsa_library::{Change, Library};
use onsa_sync::{sign, Client};
use serde::{Deserialize, Serialize};

use super::{Beacon, CoverAsk, FileAsk, PairAnswer, PairAsk};

/// The setting holding the paired laptop.
pub const LINK_KEY: &str = "sync.laptop";

/// The setting saying whether the videos beside songs come too (decision 7C).
pub const VIDEOS_KEY: &str = "sync.videos";

/// The laptop this phone is paired with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    /// Where to reach it, as typed or found.
    pub address: String,
    /// Its name.
    pub laptop: String,
    /// The id this phone signs as.
    pub device: String,
    /// The shared key, hex.
    pub key: String,
    /// When the last sync finished, milliseconds since 1970.
    pub last_sync: Option<i64>,
}

/// A laptop found on the network.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// Its address with the port.
    pub address: String,
    /// Its name.
    pub name: String,
}

/// What went wrong.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The network or the laptop failed.
    #[error("{0}")]
    Sync(#[from] onsa_sync::Error),
    /// The library failed.
    #[error("{0}")]
    Library(#[from] onsa_library::Error),
    /// The laptop sent something that is not what it should be.
    #[error("the laptop's answer cannot be read: {0}")]
    Answer(#[from] serde_json::Error),
    /// A file could not be written.
    #[error("{0}")]
    Io(#[from] std::io::Error),
    /// The sync was stopped.
    #[error("stopped")]
    Stopped,
    /// The scanned code is not Onsa's, or the laptop that answered does not
    /// know its secret.
    #[error("not an Onsa pairing code")]
    NotOnsa,
}

/// Results of the phone's half.
pub type Result<T> = std::result::Result<T, Error>;

/// Looks for laptops for `wait`.
pub fn find(wait: Duration) -> Vec<Found> {
    let found = match onsa_sync::discover::find(onsa_sync::PORT, wait) {
        Ok(found) => found,
        Err(error) => {
            tracing::warn!("sync: cannot look for laptops: {error}");
            return Vec::new();
        }
    };
    found
        .into_iter()
        .filter_map(|(from, said): (SocketAddr, Vec<u8>)| {
            let beacon: Beacon = serde_json::from_slice(&said).ok()?;
            Some(Found {
                address: SocketAddr::new(from.ip(), beacon.port).to_string(),
                name: beacon.name,
            })
        })
        .collect()
}

/// Pairs with the laptop at `address` using the code it shows.
pub fn pair(address: &str, code: &str, name: &str) -> Result<Link> {
    let ask = serde_json::to_vec(&PairAsk {
        code: code.trim().to_string(),
        name: name.to_string(),
        proof: String::new(),
    })?;
    let answer: PairAnswer =
        serde_json::from_slice(&onsa_sync::client::post_unsigned(address, "/pair", ask)?)?;
    Ok(Link {
        address: address.trim().to_string(),
        laptop: answer.laptop,
        device: answer.device,
        key: answer.key,
        last_sync: None,
    })
}

/// Pairs with the laptop whose QR code was scanned. The key is made here
/// from the code's secret and never crosses the network.
pub fn pair_qr(scanned: &str, name: &str) -> Result<Link> {
    let qr = super::QrPairing::read(scanned).ok_or(Error::NotOnsa)?;
    let ask = serde_json::to_vec(&PairAsk {
        code: qr.code.clone(),
        name: name.to_string(),
        proof: sign::phone_proof(&qr.secret),
    })?;
    let answer: PairAnswer = serde_json::from_slice(&onsa_sync::client::post_unsigned(
        &qr.address,
        "/pair",
        ask,
    )?)?;
    let key = sign::pair_key(&qr.secret, &answer.device);
    if answer.proof != sign::laptop_proof(&key) {
        return Err(Error::NotOnsa);
    }
    Ok(Link {
        address: qr.address,
        laptop: answer.laptop,
        device: answer.device,
        key: sign::hex(&key),
        last_sync: None,
    })
}

/// What to do when the laptop no longer has many songs the phone has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Removal {
    /// Ask first when it is a lot (decision 2026-12-08).
    Ask,
    /// The listener said yes.
    Allow,
    /// The listener said no: keep them this time.
    Keep,
}

/// How far a sync is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// Files fetched so far.
    pub files_done: usize,
    /// Files to fetch.
    pub files: usize,
    /// Bytes fetched so far.
    pub bytes_done: u64,
    /// Bytes to fetch.
    pub bytes: u64,
}

/// How a sync ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Outcome {
    /// Everything is as the laptop has it.
    Done {
        /// Files fetched.
        fetched: usize,
        /// Songs moved.
        moved: usize,
        /// Files removed.
        removed: usize,
        /// Files that changed on the laptop while fetching; the next sync
        /// fetches them.
        changed: usize,
    },
    /// The laptop is missing many songs; nothing was done until the
    /// listener says what to do.
    AskRemoval {
        /// Songs that would go.
        songs: usize,
        /// Songs from the laptop on the phone now.
        of: usize,
    },
}

/// The name of a download in progress beside its final place.
fn part_path(local: &Path) -> PathBuf {
    let mut name = local.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    local.with_file_name(name)
}

/// Fetches the library from the paired laptop into `root`, using a
/// connection of its own to the database at `database`.
pub fn run(
    database: &Path,
    cache: &Path,
    root: &Path,
    link: &Link,
    removal: Removal,
    stop: &AtomicBool,
    mut progress: impl FnMut(Progress),
) -> Result<Outcome> {
    let mut library = Library::open(database, cache)?;
    let key = sign::unhex(&link.key).unwrap_or_default();
    let client = Client::new(&link.address, &link.device, key)?;

    // The phone's plays go first, so the totals that come back include them.
    let batch = library.sync_stats_batch(&sign::hex(&sign::random::<16>()?))?;
    client.post("/stats", serde_json::to_vec(&batch)?)?;
    library.sync_stats_sent()?;

    let manifest: Manifest = serde_json::from_slice(&client.post("/manifest", Vec::new())?)?;
    let with_videos = crate::settings::load::<bool>(&library, VIDEOS_KEY);
    let plan = library.sync_plan(&manifest, root, with_videos)?;
    if plan.refused > 0 {
        tracing::warn!(
            count = plan.refused,
            "sync: paths outside the sync folder were refused"
        );
    }
    if removal == Removal::Ask && plan.removal_needs_asking() {
        return Ok(Outcome::AskRemoval {
            songs: plan.removed_songs,
            of: plan.synced_songs,
        });
    }
    for adopted in &plan.adopt {
        if let Some(local) = local_path(root, &adopted.file.path) {
            library.sync_record(adopted, &local)?;
        }
    }
    let mut changes = Vec::new();
    let moved = move_files(&library, root, &plan, &mut changes)?;
    let (fetched, changed) = fetch_files(
        &library,
        &client,
        root,
        &plan,
        stop,
        &mut progress,
        &mut changes,
    )?;
    let removed = if removal == Removal::Keep {
        0
    } else {
        remove_files(&library, root, &plan)?
    };

    library.apply_changes(&changes)?;
    for hash in library.sync_missing_covers(&manifest)? {
        let ask = serde_json::to_vec(&CoverAsk { hash: hash.clone() })?;
        match client.post("/cover", ask) {
            Ok(bytes) => {
                if !library.sync_add_cover(&hash, &bytes)? {
                    tracing::warn!("sync: a cover from the laptop cannot be read");
                }
            }
            Err(error) => tracing::warn!("sync: a cover cannot be fetched: {error}"),
        }
    }
    library.sync_finish(&manifest)?;
    Ok(Outcome::Done {
        fetched,
        moved,
        removed,
        changed,
    })
}

/// What turning the videos on would fetch: how many, and how many bytes.
pub fn video_estimate(
    database: &Path,
    cache: &Path,
    root: &Path,
    link: &Link,
) -> Result<(usize, u64)> {
    let library = Library::open(database, cache)?;
    let key = sign::unhex(&link.key).unwrap_or_default();
    let client = Client::new(&link.address, &link.device, key)?;
    let manifest: Manifest = serde_json::from_slice(&client.post("/manifest", Vec::new())?)?;
    // Only the videos: what else the next sync brings is not this question.
    let plan = library.sync_plan(&manifest, root, true)?;
    let videos: Vec<_> = plan
        .fetch
        .iter()
        .filter(|fetch| onsa_library::sync::is_video(&fetch.file.path))
        .collect();
    Ok((
        videos.len(),
        videos.iter().map(|fetch| fetch.file.size).sum(),
    ))
}

/// Takes the videos that came from the laptop off the phone; answers how
/// many went.
pub fn remove_videos(database: &Path, cache: &Path, root: &Path) -> Result<usize> {
    let mut library = Library::open(database, cache)?;
    let plan = Plan {
        remove: library
            .sync_videos_here()?
            .into_iter()
            .map(|(rel, _)| rel)
            .collect(),
        ..Plan::default()
    };
    let removed = remove_files(&library, root, &plan)?;
    // The songs let go of their pictures at once rather than at the next scan.
    let changes: Vec<Change> = plan
        .remove
        .iter()
        .filter_map(|rel| local_path(root, rel))
        .map(Change::Removed)
        .collect();
    library.apply_changes(&changes)?;
    Ok(removed)
}

fn move_files(
    library: &Library,
    root: &Path,
    plan: &Plan,
    changes: &mut Vec<Change>,
) -> Result<usize> {
    let mut moved = 0;
    for (from, to) in &plan.moves {
        let (Some(old), Some(new)) = (local_path(root, from), local_path(root, to)) else {
            continue;
        };
        if let Some(parent) = new.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&old, &new)?;
        library.sync_moved(from, to, &new)?;
        changes.push(Change::Renamed { from: old, to: new });
        moved += 1;
    }
    Ok(moved)
}

fn fetch_files(
    library: &Library,
    client: &Client,
    root: &Path,
    plan: &Plan,
    stop: &AtomicBool,
    progress: &mut impl FnMut(Progress),
    changes: &mut Vec<Change>,
) -> Result<(usize, usize)> {
    let mut state = Progress {
        files: plan.fetch.len(),
        bytes: plan.bytes(),
        ..Progress::default()
    };
    progress(state);
    let (mut fetched, mut changed) = (0, 0);
    for fetch in &plan.fetch {
        if stop.load(Ordering::Relaxed) {
            return Err(Error::Stopped);
        }
        let Some(local) = local_path(root, &fetch.file.path) else {
            continue;
        };
        if let Some(parent) = local.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let part = part_path(&local);
        let ask = serde_json::to_vec(&FileAsk {
            path: fetch.file.path.clone(),
            size: fetch.file.size,
            mtime: fetch.file.mtime,
        })?;
        let before = state.bytes_done;
        let result = client.download(ask, &part, fetch.file.size, |have| {
            state.bytes_done = before + have;
            progress(state);
        });
        match result {
            Ok(()) => {}
            Err(onsa_sync::Error::Changed) => {
                // The laptop's copy changed after the list was made; what
                // was fetched of the old one is of no use.
                let _ = std::fs::remove_file(&part);
                changed += 1;
                continue;
            }
            Err(error) => return Err(error.into()),
        }
        std::fs::rename(&part, &local)?;
        library.sync_record(fetch, &local)?;
        changes.push(Change::Changed(local));
        fetched += 1;
        state.files_done += 1;
        state.bytes_done = before + fetch.file.size;
        progress(state);
    }
    Ok((fetched, changed))
}

fn remove_files(library: &Library, root: &Path, plan: &Plan) -> Result<usize> {
    let mut removed = 0;
    for rel in &plan.remove {
        if let Some(local) = local_path(root, rel) {
            match std::fs::remove_file(&local) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
            let _ = std::fs::remove_file(part_path(&local));
            // Folders left empty go too; one with anything else in it stays.
            let mut dir = local.parent();
            while let Some(here) = dir.filter(|here| *here != root) {
                if std::fs::remove_dir(here).is_err() {
                    break;
                }
                dir = here.parent();
            }
        }
        library.sync_forget(rel)?;
        removed += 1;
    }
    Ok(removed)
}
