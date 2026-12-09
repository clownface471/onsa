//! The phone's own Music folder (SPEC §15 A5): read through the media
//! permission, by path, as a second library folder. Nothing in it is ever
//! written; the library is told so at start (`library::start`).

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use onsa_core::error::ErrorCode;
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
}

impl From<MusicAccess> for PhoneMusicDto {
    fn from(access: MusicAccess) -> Self {
        Self {
            granted: access.granted,
            folder: access.folder,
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
