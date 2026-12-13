//! Sync between a laptop and a phone (SPEC §15 A4): the laptop's server
//! on the desktop, the fetching on Android. The work itself is in
//! `onsa_core::sync`; this holds it in the application and answers the
//! window.

#[cfg(desktop)]
pub use laptop::*;

#[cfg(desktop)]
mod laptop {
    use std::sync::Mutex;

    use onsa_core::settings;
    use onsa_core::sync::laptop::{local_address, Laptop, Pairable};
    use serde::Serialize;
    use tauri::{AppHandle, Manager, State};

    use crate::error::ErrorCode;
    use crate::events::Shell;
    use crate::library::LibraryService;
    use crate::Folders;

    /// A paired phone, for the laptop's list.
    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct DeviceDto {
        /// Its id.
        pub id: String,
        /// The name it gave.
        pub name: String,
        /// When it was paired.
        pub paired_at: i64,
        /// When it last synced.
        pub last_sync: Option<i64>,
    }

    /// Whether the laptop serves phones; off until the listener turns it on.
    const ENABLED_KEY: &str = "sync.enabled";

    /// The server, when it runs.
    #[derive(Default)]
    pub struct Server {
        running: Mutex<Option<Laptop>>,
        /// Why it did not start, the last time it was asked to.
        failed: Mutex<bool>,
    }

    fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        mutex
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The laptop's sync, for the settings page.
    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct LaptopState {
        /// The listener turned it on.
        pub enabled: bool,
        /// It is on but could not start (the port is taken).
        pub failed: bool,
        /// The laptop's name.
        pub name: String,
        /// What to type on the phone: address and port.
        pub address: Option<String>,
        /// The paired phones.
        pub devices: Vec<DeviceDto>,
        /// A code being shown.
        pub pairing: Option<Pairable>,
        /// The QR code for it, one string of `0` and `1` per row (`1` is
        /// dark); the window draws it. Holds the address, the code and the
        /// one-time secret (decision 2026-12-12).
        pub qr: Option<Vec<String>>,
    }

    /// The QR code's rows for pairing at `address`.
    fn qr_rows(address: &str, pairing: &Pairable) -> Option<Vec<String>> {
        let text = onsa_core::sync::QrPairing {
            address: address.to_string(),
            code: pairing.code.clone(),
            secret: onsa_sync::sign::unhex(&pairing.secret)?,
        }
        .text();
        let code = qrcode::QrCode::with_error_correction_level(&text, qrcode::EcLevel::M).ok()?;
        let width = code.width();
        let dark: Vec<bool> = code
            .to_colors()
            .into_iter()
            .map(|color| color == qrcode::Color::Dark)
            .collect();
        Some(
            dark.chunks(width)
                .map(|row| row.iter().map(|&on| if on { '1' } else { '0' }).collect())
                .collect(),
        )
    }

    /// Where to listen. A test build may keep it to this machine with
    /// `ONSA_SYNC_BIND=127.0.0.1`, so no firewall question comes up.
    fn bind_address() -> String {
        #[cfg(feature = "test-harness")]
        if let Ok(bind) = std::env::var("ONSA_SYNC_BIND") {
            return bind;
        }
        "0.0.0.0".to_string()
    }

    fn start_server(app: &AppHandle, server: &Server) {
        let folders = app.state::<Folders>();
        let started = Laptop::start(
            Shell(app.clone()),
            &folders.data.join("library.db"),
            &folders.cache,
            &bind_address(),
            onsa_sync::PORT,
        );
        match started {
            Ok(laptop) => {
                *lock(&server.running) = Some(laptop);
                *lock(&server.failed) = false;
            }
            Err(error) => {
                tracing::warn!("sync: the server cannot start: {error}");
                *lock(&server.failed) = true;
            }
        }
    }

    /// Starts serving at launch when the listener left it on.
    pub fn restore(app: &AppHandle) {
        let enabled = app
            .state::<LibraryService>()
            .read(|library| Ok(settings::load::<bool>(library, ENABLED_KEY)))
            .unwrap_or(false);
        let server = Server::default();
        if enabled {
            start_server(app, &server);
        }
        app.manage(server);
    }

    fn state(library: &LibraryService, server: &Server) -> Result<LaptopState, ErrorCode> {
        let running = lock(&server.running);
        let devices = library.read(|library| library.sync_devices())?;
        let address = running.as_ref().map(|laptop| {
            let host = local_address().unwrap_or_else(|| "127.0.0.1".into());
            format!("{host}:{}", laptop.port())
        });
        let pairing = running.as_ref().and_then(Laptop::pairing);
        let qr = address
            .as_deref()
            .zip(pairing.as_ref())
            .and_then(|(address, pairing)| qr_rows(address, pairing));
        Ok(LaptopState {
            enabled: running.is_some() || *lock(&server.failed),
            failed: *lock(&server.failed),
            name: onsa_core::sync::machine_name(),
            address,
            devices: devices
                .into_iter()
                .map(|device| DeviceDto {
                    id: device.id,
                    name: device.name,
                    paired_at: device.paired_at,
                    last_sync: device.last_sync,
                })
                .collect(),
            pairing,
            qr,
        })
    }

    /// The laptop's sync as it stands.
    #[tauri::command]
    pub fn sync_laptop_state(
        library: State<'_, LibraryService>,
        server: State<'_, Server>,
    ) -> Result<LaptopState, ErrorCode> {
        state(&library, &server)
    }

    /// Turns serving phones on or off, and remembers it.
    #[tauri::command]
    pub fn sync_laptop_enable(
        app: AppHandle,
        enabled: bool,
        library: State<'_, LibraryService>,
        server: State<'_, Server>,
    ) -> Result<LaptopState, ErrorCode> {
        library.read(|library| settings::save(library, ENABLED_KEY, &enabled))?;
        // Restarting a running server races its own port, which the old one
        // has not let go of yet.
        if enabled && lock(&server.running).is_some() {
            return state(&library, &server);
        }
        *lock(&server.running) = None;
        *lock(&server.failed) = false;
        if enabled {
            start_server(&app, &server);
        }
        state(&library, &server)
    }

    /// Shows a pairing code.
    #[tauri::command]
    pub fn sync_pair_start(
        library: State<'_, LibraryService>,
        server: State<'_, Server>,
    ) -> Result<LaptopState, ErrorCode> {
        if let Some(laptop) = lock(&server.running).as_ref() {
            laptop.start_pairing()?;
        }
        state(&library, &server)
    }

    /// Stops showing the pairing code.
    #[tauri::command]
    pub fn sync_pair_stop(
        library: State<'_, LibraryService>,
        server: State<'_, Server>,
    ) -> Result<LaptopState, ErrorCode> {
        if let Some(laptop) = lock(&server.running).as_ref() {
            laptop.stop_pairing();
        }
        state(&library, &server)
    }

    /// Forgets a phone: it has to pair again to sync.
    #[tauri::command]
    pub fn sync_device_forget(
        id: String,
        library: State<'_, LibraryService>,
        server: State<'_, Server>,
    ) -> Result<LaptopState, ErrorCode> {
        library.read(|library| library.sync_remove_device(&id))?;
        state(&library, &server)
    }
}

#[cfg(mobile)]
pub use phone::*;

#[cfg(mobile)]
mod phone {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use onsa_core::events::Events;
    use onsa_core::library::PLAYLISTS_EVENT;
    use onsa_core::settings;
    use onsa_core::sync::phone::{
        self, Found, Link, Outcome, Progress, Removal, LINK_KEY, VIDEOS_KEY,
    };
    use onsa_core::sync::PROGRESS_EVENT;
    use serde::Serialize;
    use tauri::{AppHandle, Manager, State};

    use crate::error::ErrorCode;
    use crate::events::Shell;
    use crate::library::LibraryService;
    use crate::Folders;

    /// A sync in progress, if any.
    #[derive(Default)]
    pub struct Syncing {
        running: AtomicBool,
        stop: Arc<AtomicBool>,
        last: Mutex<Option<SyncReport>>,
    }

    /// The paired laptop, for the settings page. The key stays behind.
    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct LaptopDto {
        /// Its name.
        pub name: String,
        /// Its address.
        pub address: String,
        /// When the last sync finished.
        pub last_sync: Option<i64>,
    }

    /// How a sync is going or how it ended.
    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SyncReport {
        /// It is still going.
        pub running: bool,
        /// How far it is.
        pub progress: Progress,
        /// How it ended.
        pub outcome: Option<Outcome>,
        /// Why it failed.
        pub error: Option<ErrorCode>,
    }

    /// The phone's sync, for the settings page.
    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct PhoneState {
        /// The paired laptop.
        pub laptop: Option<LaptopDto>,
        /// The current or last sync.
        pub sync: Option<SyncReport>,
        /// The videos beside songs come too (decision 7C).
        pub videos: bool,
        /// The videos from the laptop on the phone now.
        pub videos_here: VideoCount,
    }

    /// How many videos, and how many bytes they take.
    #[derive(Debug, Clone, Copy, Default, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct VideoCount {
        /// Videos.
        pub count: usize,
        /// Their size together.
        pub bytes: u64,
    }

    fn link(library: &LibraryService) -> Result<Option<Link>, ErrorCode> {
        library.read(|library| Ok(settings::load::<Option<Link>>(library, LINK_KEY)))
    }

    fn state(library: &LibraryService, syncing: &Syncing) -> Result<PhoneState, ErrorCode> {
        Ok(PhoneState {
            laptop: link(library)?.map(|link| LaptopDto {
                name: link.laptop,
                address: link.address,
                last_sync: link.last_sync,
            }),
            sync: syncing
                .last
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .clone(),
            videos: library.read(|library| Ok(settings::load::<bool>(library, VIDEOS_KEY)))?,
            videos_here: library.read(|library| {
                let here = library.sync_videos_here()?;
                Ok(VideoCount {
                    count: here.len(),
                    bytes: here.iter().map(|(_, size)| size).sum(),
                })
            })?,
        })
    }

    /// What turning the videos on would fetch, asked of the laptop.
    #[tauri::command]
    pub async fn sync_video_estimate(app: AppHandle) -> Result<VideoCount, ErrorCode> {
        let link = link(&app.state::<LibraryService>())?.ok_or(ErrorCode::Refused)?;
        let folders = app.state::<Folders>();
        let (database, cache) = (folders.data.join("library.db"), folders.cache.clone());
        let root = laptop_folder(&folders);
        let asked = tauri::async_runtime::spawn_blocking(move || {
            phone::video_estimate(&database, &cache, &root, &link)
        })
        .await
        .map_err(|_| ErrorCode::Unreachable)?;
        match asked {
            Ok((count, bytes)) => Ok(VideoCount { count, bytes }),
            Err(phone::Error::Sync(error)) => Err(ErrorCode::from(error)),
            Err(error) => {
                tracing::warn!("sync: the videos cannot be counted: {error}");
                Err(ErrorCode::Io)
            }
        }
    }

    /// Turns the videos on or off. Turning them off with `remove` also takes
    /// the ones already here off the phone.
    #[tauri::command]
    pub async fn sync_set_videos(
        app: AppHandle,
        on: bool,
        remove: bool,
    ) -> Result<PhoneState, ErrorCode> {
        let syncing = app.state::<Syncing>();
        if syncing.running.load(Ordering::SeqCst) {
            return Err(ErrorCode::Busy);
        }
        let library = app.state::<LibraryService>();
        library.read(|library| settings::save(library, VIDEOS_KEY, &on))?;
        if !on && remove {
            let folders = app.state::<Folders>();
            let (database, cache) = (folders.data.join("library.db"), folders.cache.clone());
            let root = laptop_folder(&folders);
            let removed = tauri::async_runtime::spawn_blocking(move || {
                phone::remove_videos(&database, &cache, &root)
            })
            .await
            .map_err(|_| ErrorCode::Io)?;
            match removed {
                Ok(count) => tracing::info!(count, "sync: videos taken off the phone"),
                Err(error) => {
                    tracing::error!("sync: the videos cannot be removed: {error}");
                    return Err(ErrorCode::Io);
                }
            }
            library.changed();
        }
        state(&library, &syncing)
    }

    /// Where the laptop's songs are kept on the phone.
    fn laptop_folder(folders: &Folders) -> std::path::PathBuf {
        folders.data.join("Music").join("Laptop")
    }

    /// The phone's sync as it stands.
    #[tauri::command]
    pub fn sync_phone_state(
        library: State<'_, LibraryService>,
        syncing: State<'_, Syncing>,
    ) -> Result<PhoneState, ErrorCode> {
        state(&library, &syncing)
    }

    /// Looks for laptops on the network for a moment.
    #[tauri::command]
    pub async fn sync_find() -> Vec<Found> {
        tauri::async_runtime::spawn_blocking(|| phone::find(Duration::from_millis(1500)))
            .await
            .unwrap_or_default()
    }

    /// Pairs with the laptop at `address` using the code it shows.
    #[tauri::command]
    pub async fn sync_pair(
        app: AppHandle,
        address: String,
        code: String,
    ) -> Result<PhoneState, ErrorCode> {
        let name = crate::android::device_name(&app);
        let paired =
            tauri::async_runtime::spawn_blocking(move || phone::pair(&address, &code, &name))
                .await
                .map_err(|_| ErrorCode::Unreachable)?;
        let link = paired.map_err(|error| match error {
            phone::Error::Sync(error) => ErrorCode::from(error),
            _ => ErrorCode::Unreachable,
        })?;
        let library = app.state::<LibraryService>();
        library.read(|library| settings::save(library, LINK_KEY, &Some(link)))?;
        tracing::info!("sync: paired with a laptop");
        state(&library, &app.state::<Syncing>())
    }

    /// Pairs with the laptop whose QR code the camera reads (decision
    /// 2026-12-12). A scan the listener backs out of changes nothing.
    #[tauri::command]
    pub async fn sync_pair_scan(app: AppHandle) -> Result<PhoneState, ErrorCode> {
        let name = crate::android::device_name(&app);
        let scanner = app.clone();
        let paired = tauri::async_runtime::spawn_blocking(move || {
            let phone = scanner.state::<tauri_plugin_onsa_phone::Phone<tauri::Wry>>();
            let scanned = phone.scan_qr().map_err(|error| {
                tracing::warn!("sync: the camera cannot scan: {error}");
                ErrorCode::NoCamera
            })?;
            if scanned.denied {
                return Err(ErrorCode::NoCamera);
            }
            let Some(text) = scanned.text else {
                return Ok(None);
            };
            phone::pair_qr(&text, &name)
                .map(Some)
                .map_err(|error| match error {
                    phone::Error::NotOnsa => ErrorCode::NotPairingCode,
                    phone::Error::Sync(error) => ErrorCode::from(error),
                    _ => ErrorCode::Unreachable,
                })
        })
        .await
        .map_err(|_| ErrorCode::Unreachable)??;
        let library = app.state::<LibraryService>();
        if let Some(link) = paired {
            library.read(|library| settings::save(library, LINK_KEY, &Some(link)))?;
            tracing::info!("sync: paired with a laptop by QR code");
        }
        state(&library, &app.state::<Syncing>())
    }

    /// Forgets the laptop.
    #[tauri::command]
    pub fn sync_forget_laptop(
        library: State<'_, LibraryService>,
        syncing: State<'_, Syncing>,
    ) -> Result<PhoneState, ErrorCode> {
        library.read(|library| settings::save(library, LINK_KEY, &None::<Link>))?;
        state(&library, &syncing)
    }

    /// Starts a sync. `removal` answers the question a previous sync asked.
    #[tauri::command]
    pub fn sync_start(
        app: AppHandle,
        removal: Removal,
        library: State<'_, LibraryService>,
        syncing: State<'_, Syncing>,
    ) -> Result<(), ErrorCode> {
        let link = link(&library)?.ok_or(ErrorCode::Refused)?;
        if syncing.running.swap(true, Ordering::SeqCst) {
            return Err(ErrorCode::Busy);
        }
        syncing.stop.store(false, Ordering::SeqCst);
        // Running from this moment, so nobody reads the last sync's end as this one's.
        *syncing
            .last
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(SyncReport {
            running: true,
            progress: Progress::default(),
            outcome: None,
            error: None,
        });
        let spawned = std::thread::Builder::new()
            .name("sync-phone".into())
            .spawn(move || run(app, link, removal));
        if spawned.is_err() {
            syncing.running.store(false, Ordering::SeqCst);
            return Err(ErrorCode::Busy);
        }
        Ok(())
    }

    /// Stops a sync after the file it is on.
    #[tauri::command]
    pub fn sync_stop(syncing: State<'_, Syncing>) {
        syncing.stop.store(true, Ordering::SeqCst);
    }

    fn report(app: &AppHandle, report: SyncReport) {
        let syncing = app.state::<Syncing>();
        *syncing
            .last
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(report.clone());
        let _ = Shell(app.clone()).emit(PROGRESS_EVENT, report);
    }

    fn run(app: AppHandle, link: Link, removal: Removal) {
        let folders = app.state::<Folders>();
        let root = laptop_folder(&folders);
        let stop = app.state::<Syncing>().stop.clone();
        let mut last_sent = std::time::Instant::now();
        let mut current = Progress::default();
        let result = phone::run(
            &folders.data.join("library.db"),
            &folders.cache,
            &root,
            &link,
            removal,
            &stop,
            |progress| {
                current = progress;
                // Four a second is plenty for a bar.
                if last_sent.elapsed() >= Duration::from_millis(250) {
                    last_sent = std::time::Instant::now();
                    report(
                        &app,
                        SyncReport {
                            running: true,
                            progress,
                            outcome: None,
                            error: None,
                        },
                    );
                }
            },
        );
        let library = app.state::<LibraryService>();
        let (outcome, error) = match result {
            Ok(outcome) => (Some(outcome), None),
            Err(phone::Error::Sync(error)) => (None, Some(ErrorCode::from(error))),
            Err(phone::Error::Stopped) => (None, None),
            Err(error) => {
                tracing::error!("sync: {error}");
                (None, Some(ErrorCode::Io))
            }
        };
        if matches!(outcome, Some(Outcome::Done { .. })) {
            let finished = Link {
                last_sync: Some(onsa_sync::sign::now() as i64 * 1000),
                ..link
            };
            let _ = library.read(|library| settings::save(library, LINK_KEY, &Some(finished)));
            tracing::info!(?outcome, "sync: finished");
            // The phone's own copies of what just arrived step aside.
            let _ = library.rescan();
        }
        library.changed();
        let _ = Shell(app.clone()).emit(PLAYLISTS_EVENT, ());
        app.state::<Syncing>()
            .running
            .store(false, Ordering::SeqCst);
        report(
            &app,
            SyncReport {
                running: false,
                progress: current,
                outcome,
                error,
            },
        );
    }
}
