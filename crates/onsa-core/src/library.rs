//! The library as the application uses it (SPEC §5).
//!
//! Two connections to one database: the reader answers the interface, the
//! writer belongs to the library thread that scans and applies what the
//! folder watcher sees. Browsing never waits for a scan, and playback never
//! waits for either (SPEC §13.1). The library thread sleeps on its job
//! channel, so an idle library costs no CPU.
//!
//! The shell opens the two connections, since what goes wrong opening a
//! database is its to report, and hands over something to send events with.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};

use onsa_library::{Change, FolderWatcher, Library, ScanProgress};
use serde::Serialize;

use crate::error::ErrorCode;
use crate::events::Events;

/// Scan progress for the interface.
pub const SCAN_EVENT: &str = "library://scan";
/// The library contents changed; lists should reload.
pub const CHANGED_EVENT: &str = "library://changed";
/// The set of playlists changed; the sidebar should reload.
pub const PLAYLISTS_EVENT: &str = "library://playlists";

/// Where a scan stands.
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    /// Whether a scan is running.
    pub running: bool,
    /// Audio files found.
    pub seen: u64,
    /// Files whose tags were read.
    pub read: u64,
    /// Files skipped because they did not change.
    pub unchanged: u64,
    /// Files that could not be read.
    pub failed: u64,
    /// Tracks newly marked missing (after the scan).
    pub missing: u64,
    /// Duration of the last scan, in milliseconds.
    pub elapsed_ms: u64,
}

enum Job {
    AddFolder(PathBuf),
    Rescan,
    /// The set of folders itself changed: watch what there is now, and say
    /// so, without walking the disk again (SPEC §15, M13).
    Rewatch,
    /// The same, and the folders have moved or grown, so walk them too.
    Refresh,
    Changes(Vec<Change>),
    /// A scan, then a change that needs what it found.
    RescanThen(AfterScan),
}

/// A change made on the library thread once a scan is done.
type AfterScan = Box<dyn FnOnce(&mut Library) -> onsa_library::Result<()> + Send>;

/// The library service kept in the application state.
pub struct LibraryService<E> {
    events: E,
    reader: Mutex<Library>,
    jobs: Sender<Job>,
    status: Arc<Mutex<ScanStatus>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic elsewhere must not take the library down with it.
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl<E> LibraryService<E> {
    /// Runs a query on the reader connection.
    pub fn read<T>(
        &self,
        query: impl FnOnce(&Library) -> onsa_library::Result<T>,
    ) -> Result<T, ErrorCode> {
        Ok(query(&lock(&self.reader))?)
    }

    /// Runs a change on the same connection the interface reads from.
    ///
    /// Playlist edits are the listener's own doing and must be visible the
    /// moment the command returns, so they do not go through the library
    /// thread. The database is in WAL mode with a busy timeout, so a scan
    /// running at the same time keeps reading while this short transaction
    /// commits.
    pub fn write<T>(
        &self,
        change: impl FnOnce(&mut Library) -> onsa_library::Result<T>,
    ) -> Result<T, ErrorCode> {
        Ok(change(&mut lock(&self.reader))?)
    }
}

impl<E: Events + Clone + Send + 'static> LibraryService<E> {
    /// Starts the library thread on two connections to the same database.
    pub fn start(events: E, reader: Library, writer: Library) -> std::io::Result<Self> {
        let (jobs, receive) = mpsc::channel();
        let status = Arc::new(Mutex::new(ScanStatus::default()));
        let worker = Worker {
            events: events.clone(),
            library: writer,
            watcher: None,
            jobs: jobs.clone(),
            status: status.clone(),
        };
        std::thread::Builder::new()
            .name("onsa-library".into())
            .spawn(move || worker.run(receive))?;
        Ok(Self {
            events,
            reader: Mutex::new(reader),
            jobs,
            status,
        })
    }

    /// Adds a folder, then scans it.
    pub fn add_folder(&self, path: PathBuf) -> Result<(), ErrorCode> {
        self.jobs
            .send(Job::AddFolder(path))
            .map_err(|_| ErrorCode::Library)
    }

    /// Scans every folder again.
    pub fn rescan(&self) -> Result<(), ErrorCode> {
        self.jobs.send(Job::Rescan).map_err(|_| ErrorCode::Library)
    }

    /// Scans every folder again, then makes `then` on the library thread,
    /// where the scan ran: for a change that needs what the scan found.
    pub fn rescan_then(
        &self,
        then: impl FnOnce(&mut Library) -> onsa_library::Result<()> + Send + 'static,
    ) -> Result<(), ErrorCode> {
        self.jobs
            .send(Job::RescanThen(Box::new(then)))
            .map_err(|_| ErrorCode::Library)
    }

    /// Watches whatever the library folders are now, and tells the interface
    /// the contents changed. Nothing is read from disk.
    pub fn rewatch(&self) -> Result<(), ErrorCode> {
        self.jobs.send(Job::Rewatch).map_err(|_| ErrorCode::Library)
    }

    /// The same, followed by a scan: for a folder that moved or a subfolder
    /// that is being looked at again.
    pub fn refresh(&self) -> Result<(), ErrorCode> {
        self.jobs.send(Job::Refresh).map_err(|_| ErrorCode::Library)
    }

    /// Says the library contents changed, for a change made on the reader
    /// connection that the library thread knows nothing about.
    pub fn changed(&self) {
        let _ = self.events.emit(CHANGED_EVENT, ());
    }

    /// Where the current or last scan stands.
    pub fn status(&self) -> ScanStatus {
        *lock(&self.status)
    }
}

/// The library thread.
struct Worker<E> {
    events: E,
    library: Library,
    watcher: Option<FolderWatcher>,
    jobs: Sender<Job>,
    status: Arc<Mutex<ScanStatus>>,
}

impl<E: Events + Clone> Worker<E> {
    fn run(mut self, jobs: Receiver<Job>) {
        self.watch_folders();
        for job in jobs {
            let result = match job {
                Job::AddFolder(path) => self.add_folder(&path),
                Job::Rescan => self.scan(),
                Job::Rewatch => {
                    self.watch_folders();
                    let _ = self.events.emit(CHANGED_EVENT, ());
                    Ok(())
                }
                Job::Refresh => {
                    self.watch_folders();
                    self.scan()
                }
                Job::Changes(changes) => self.apply(&changes),
                Job::RescanThen(then) => self.scan().and_then(|()| {
                    then(&mut self.library)?;
                    let _ = self.events.emit(CHANGED_EVENT, ());
                    Ok(())
                }),
            };
            if let Err(error) = result {
                tracing::error!("library: {error}");
            }
        }
    }

    /// (Re)starts the folder watcher on every library folder.
    fn watch_folders(&mut self) {
        self.watcher = None;
        let mut folders = match self.library.folder_paths() {
            Ok(folders) => folders,
            Err(error) => {
                tracing::error!("library folders cannot be read: {error}");
                return;
            }
        };
        // A listed folder (a phone's music) is read from its list at each
        // scan, never walked or watched.
        folders.retain(|folder| !self.library.is_listed(folder));
        if folders.is_empty() {
            return;
        }
        let jobs = self.jobs.clone();
        match FolderWatcher::start(&folders, move |changes| {
            let _ = jobs.send(Job::Changes(changes));
        }) {
            Ok(watcher) => {
                tracing::info!(folders = folders.len(), "watching library folders");
                self.watcher = Some(watcher);
            }
            Err(error) => tracing::warn!("folders are not watched: {error}"),
        }
    }

    fn add_folder(&mut self, path: &Path) -> onsa_library::Result<()> {
        self.library.add_folder(path)?;
        tracing::info!(folder = %path.display(), "folder added to the library");
        self.watch_folders();
        self.scan()
    }

    fn scan(&mut self) -> onsa_library::Result<()> {
        self.publish(ScanStatus {
            running: true,
            ..ScanStatus::default()
        });
        let events = self.events.clone();
        let status = self.status.clone();
        let result = self.library.scan(|progress: &ScanProgress| {
            let current = ScanStatus {
                running: true,
                seen: progress.seen,
                read: progress.read,
                unchanged: progress.unchanged,
                failed: progress.failed,
                ..ScanStatus::default()
            };
            *lock(&status) = current;
            let _ = events.emit(SCAN_EVENT, current);
        });
        let finished = match &result {
            Ok(report) => ScanStatus {
                running: false,
                seen: report.seen,
                read: report.read,
                unchanged: report.unchanged,
                failed: report.failed,
                missing: report.missing,
                elapsed_ms: report.elapsed.as_millis() as u64,
            },
            Err(_) => ScanStatus {
                running: false,
                ..*lock(&self.status)
            },
        };
        self.publish(finished);
        let _ = self.events.emit(CHANGED_EVENT, ());
        result.map(|_| ())
    }

    fn apply(&mut self, changes: &[Change]) -> onsa_library::Result<()> {
        let report = self.library.apply_changes(changes)?;
        tracing::debug!(?report, "folder changes applied");
        if report.updated + report.missing + report.moved > 0 {
            let _ = self.events.emit(CHANGED_EVENT, ());
        }
        Ok(())
    }

    fn publish(&self, status: ScanStatus) {
        *lock(&self.status) = status;
        let _ = self.events.emit(SCAN_EVENT, status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::EmitError;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    /// Passes each event's name on to the test.
    #[derive(Clone)]
    struct Told(Sender<String>);

    impl Events for Told {
        fn emit<T: Serialize + Clone>(&self, event: &str, _: T) -> Result<(), EmitError> {
            let _ = self.0.send(event.to_string());
            Ok(())
        }
    }

    #[test]
    fn a_folder_added_is_scanned_and_the_window_is_told() {
        let root = std::env::temp_dir().join(format!("onsa-core-library-{}", std::process::id()));
        let music = root.join("音楽 folder");
        std::fs::create_dir_all(&music).unwrap();
        let db = root.join("library.db");
        let cache = root.join("cache");
        let (send, told) = mpsc::channel();
        let service = LibraryService::start(
            Told(send),
            Library::open(&db, &cache).unwrap(),
            Library::open(&db, &cache).unwrap(),
        )
        .unwrap();

        service.add_folder(music.clone()).unwrap();
        let mut events = Vec::new();
        loop {
            match told.recv_timeout(Duration::from_secs(10)) {
                Ok(event) if event == CHANGED_EVENT => break,
                Ok(event) => events.push(event),
                Err(RecvTimeoutError::Timeout) => panic!("no change was told: {events:?}"),
                Err(RecvTimeoutError::Disconnected) => panic!("the library thread stopped"),
            }
        }
        assert!(events.iter().any(|event| event == SCAN_EVENT));
        assert!(!service.status().running);
        let folders = service.read(|library| library.folder_paths()).unwrap();
        assert_eq!(folders.len(), 1);
        drop(service);
        let _ = std::fs::remove_dir_all(&root);
    }
}
