//! Onsa's Android side (SPEC §15 A3), as a Tauri plugin with a Kotlin half.
//!
//! The Kotlin half keeps a `MediaSession`, the media notification and its
//! foreground service, audio focus, and the "headphones unplugged" signal.
//! The shell talks to it only through [`Phone`]: it reports what is playing
//! with [`Phone::update`] and waits for presses with [`Phone::next_action`].
//! The window may also ask for the system bars' sizes (`insets`), which the
//! webview does not report itself.

use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "io.github.mufuyumoku.onsa.phone";

/// What the notification and the lock screen show.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// A cover image file, read by the Kotlin half.
    pub cover: Option<String>,
    pub duration_ms: Option<i64>,
    pub position_ms: i64,
    /// `stopped`, `playing` or `paused`.
    pub state: String,
    /// The line of the lyrics being sung, if any.
    pub line: Option<String>,
}

/// A press from the notification, the lock screen or a headset, or the
/// system asking for a pause (a call, headphones unplugged).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    /// `play`, `pause`, `toggle`, `next`, `previous`, `stop` or `seek`.
    pub kind: String,
    /// Where to seek to, for `seek`.
    pub position_ms: Option<i64>,
}

/// Whether the phone's Music folder may be read (SPEC §15 A5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicAccess {
    /// The permission is given.
    pub granted: bool,
    /// The phone's Music folder.
    pub folder: String,
}

/// The way into the Kotlin half. Managed as state on Android only.
#[cfg(target_os = "android")]
pub struct Phone<R: Runtime>(tauri::plugin::PluginHandle<R>);

#[cfg(target_os = "android")]
impl<R: Runtime> Phone<R> {
    /// Shows what is playing. Returns once the Kotlin half has it.
    pub fn update(&self, now: &NowPlaying) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin::<()>("update", now)
    }

    /// The phone's maker and model.
    pub fn device_name(&self) -> Result<String, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Deserialize)]
        struct Device {
            name: String,
        }
        Ok(self.0.run_mobile_plugin::<Device>("device", ())?.name)
    }

    /// Whether Onsa may read the phone's Music folder, and where it is.
    pub fn music(&self) -> Result<MusicAccess, tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("music", ())
    }

    /// Asks the listener for that permission (the system's own question).
    /// Returns once they answered; at once when it is there already, or
    /// when Android will not ask again.
    pub fn ask_music(&self) -> Result<MusicAccess, tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("askMusic", ())
    }

    /// Opens Onsa's page in the system settings.
    pub fn open_app_settings(&self) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("openAppSettings", ())
    }

    /// Waits for the next press. Blocks until there is one.
    pub fn next_action(&self) -> Result<Action, tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("nextAction", ())
    }
}

/// The plugin. On anything but Android it does nothing; it exists there
/// only so that its permission is known when the capabilities are checked.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("onsa-phone")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let handle = api.register_android_plugin(PLUGIN_IDENTIFIER, "PhonePlugin")?;
                app.manage(Phone(handle));
            }
            #[cfg(not(target_os = "android"))]
            let _ = (app, api);
            Ok(())
        })
        .build()
}
