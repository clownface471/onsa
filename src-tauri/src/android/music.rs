//! The music already on the phone (SPEC §15 A5): every file MediaStore
//! calls music, read through the media permission, by path, as one library
//! folder, `/storage`, whose files come from MediaStore's list instead of a
//! walk. Nothing in it is ever written; the library is told so at start
//! (`library::start`).

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Manager};

use onsa_core::error::ErrorCode;
use onsa_core::settings;
use tauri_plugin_onsa_phone::{MusicAccess, Phone};

use crate::library::LibraryService;

/// What the settings page shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneMusicDto {
    /// Onsa may read the folder.
    pub granted: bool,
    /// Where it is.
    pub folder: String,
    /// Music videos may be read too (decision 2026-12-12).
    pub videos: bool,
}

impl From<MusicAccess> for PhoneMusicDto {
    fn from(access: MusicAccess) -> Self {
        Self {
            granted: access.granted,
            folder: access.folder,
            videos: access.videos,
        }
    }
}

fn access(app: &AppHandle, ask: bool) -> Result<MusicAccess, ErrorCode> {
    let phone = app.try_state::<Phone<tauri::Wry>>().ok_or(ErrorCode::Io)?;
    let answer = if ask {
        phone.ask_music()
    } else {
        phone.music()
    };
    answer.map_err(|error| {
        tracing::warn!("the music permission cannot be read: {error}");
        ErrorCode::Io
    })
}

/// Whether Onsa may read the phone's Music folder.
#[tauri::command]
pub async fn phone_music(app: AppHandle) -> Result<PhoneMusicDto, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || access(&app, false).map(Into::into))
        .await
        .map_err(|_| ErrorCode::Io)?
}

/// Asks for the permission (the system's own question) and, once it is
/// given, adds the folder to the library.
#[tauri::command]
pub async fn phone_music_ask(app: AppHandle) -> Result<PhoneMusicDto, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || {
        // Once added, the folder is a library folder like any other: it is
        // scanned again at every start, so songs put there while Onsa was
        // closed show up then, and letting it go keeps it gone.
        let access = access(&app, true)?;
        if access.granted
            && app
                .state::<LibraryService>()
                .add_folder(PathBuf::from(&access.folder))
                .is_err()
        {
            tracing::warn!("the phone's music folder cannot be added to the library");
        }
        Ok(access.into())
    })
    .await
    .map_err(|_| ErrorCode::Io)?
}

/// Opens Onsa's page in the system settings, where a refused permission is
/// given by hand.
#[tauri::command]
pub fn phone_music_settings(app: AppHandle) -> Result<(), ErrorCode> {
    let phone = app.try_state::<Phone<tauri::Wry>>().ok_or(ErrorCode::Io)?;
    phone.open_app_settings().map_err(|_| ErrorCode::Io)
}

/// The folders, besides Music/ and Download/, whose videos the listener
/// added (decision 2026-12-12), as MediaStore names them (`Movies/Clips/`).
const VIDEO_FOLDERS_KEY: &str = "phone.video_folders";

/// Those folders, kept here as well: the scan reads them while it holds
/// the library, so it cannot ask the library for them.
#[derive(Default, Clone)]
pub struct VideoFolders(Arc<Mutex<Vec<String>>>);

impl VideoFolders {
    fn get(&self) -> Vec<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

/// The folders whose music videos Onsa reads, for the settings page.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFoldersDto {
    /// The folders the listener added.
    pub added: Vec<String>,
    /// Other folders with videos in them, to add.
    pub others: Vec<String>,
}

/// Whether a folder is one of those read anyway.
fn always_read(folder: &str) -> bool {
    ["Music/", "Download/"].iter().any(|known| {
        folder.len() >= known.len() && folder[..known.len()].eq_ignore_ascii_case(known)
    })
}

fn video_folders_dto(app: &AppHandle) -> Result<VideoFoldersDto, ErrorCode> {
    let phone = app.try_state::<Phone<tauri::Wry>>().ok_or(ErrorCode::Io)?;
    let added = app.state::<VideoFolders>().get();
    let others = phone
        .video_folders()
        .map_err(|error| {
            tracing::warn!("the phone's video folders cannot be listed: {error}");
            ErrorCode::Io
        })?
        .into_iter()
        .filter(|folder| !always_read(folder) && !added.contains(folder))
        .collect();
    Ok(VideoFoldersDto { added, others })
}

/// The folders whose music videos Onsa reads.
#[tauri::command]
pub async fn phone_video_folders(app: AppHandle) -> Result<VideoFoldersDto, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || video_folders_dto(&app))
        .await
        .map_err(|_| ErrorCode::Io)?
}

/// Adds a folder whose music videos Onsa reads, or lets it go, and looks
/// at the phone's music again.
#[tauri::command]
pub async fn phone_video_folder_set(
    app: AppHandle,
    folder: String,
    read: bool,
) -> Result<VideoFoldersDto, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || {
        let folders = app.state::<VideoFolders>();
        let saved = {
            let mut list = folders.0.lock().unwrap_or_else(|e| e.into_inner());
            list.retain(|known| known != &folder);
            if read && !always_read(&folder) {
                list.push(folder.clone());
                list.sort();
            }
            list.clone()
        };
        let library = app.state::<LibraryService>();
        library.read(|library| settings::save(library, VIDEO_FOLDERS_KEY, &saved))?;
        // The scan finds a let-go folder's videos missing; like a folder
        // left out (A5), they then leave the library. The files stay.
        library.rescan_then(move |library| {
            if !read {
                library.forget_missing_in(std::path::Path::new(PHONE_MUSIC), &folder)?;
            }
            Ok(())
        })?;
        video_folders_dto(&app)
    })
    .await
    .map_err(|_| ErrorCode::Io)?
}

/// Hands the library the phone's list of songs and music videos, read
/// again at every scan.
pub fn list_phone_music(app: &AppHandle, library: &mut onsa_library::Library) {
    let folders = VideoFolders(Arc::new(Mutex::new(settings::load(
        library,
        VIDEO_FOLDERS_KEY,
    ))));
    app.manage(folders.clone());
    let app = app.clone();
    library.list_folder(PathBuf::from(PHONE_MUSIC), move || {
        let Some(phone) = app.try_state::<Phone<tauri::Wry>>() else {
            return Vec::new();
        };
        match phone.music_files(&folders.get()) {
            Ok(files) => files.into_iter().map(PathBuf::from).collect(),
            Err(error) => {
                tracing::warn!("the phone's songs cannot be listed: {error}");
                Vec::new()
            }
        }
    });
    // shortcut: the Music-folder-only build of A5 never left the emulator;
    // its folder is replaced by the whole phone. Drop this once it is old.
    let _ = library.remove_folder(std::path::Path::new("/storage/emulated/0/Music"));
}

/// The library folder that stands for the music on the phone.
const PHONE_MUSIC: &str = "/storage";
