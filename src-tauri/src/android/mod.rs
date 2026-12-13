//! What only the Android build has (SPEC §15 A3).

pub mod audio;
pub mod media;
pub mod music;
pub mod thumbs;

/// The phone's name, for the laptop's list of paired phones (SPEC §15 A4).
pub fn device_name(app: &tauri::AppHandle) -> String {
    use tauri::Manager;
    app.try_state::<tauri_plugin_onsa_phone::Phone<tauri::Wry>>()
        .and_then(|phone| phone.device_name().ok())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Android".to_string())
}
