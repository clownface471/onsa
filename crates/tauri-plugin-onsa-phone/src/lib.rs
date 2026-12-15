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
    /// Videos may be read too (decision 2026-12-12).
    #[serde(default)]
    pub videos: bool,
}

/// What a QR scan read (decision 2026-12-12).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scanned {
    /// The code's text; none when the scan was cancelled or refused.
    pub text: Option<String>,
    /// The camera was refused.
    pub denied: bool,
}

/// Where a bit-perfect stream goes (SPEC §15 A6).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BitPerfectRoute {
    /// The USB DAC, when there is one.
    pub device_id: Option<i32>,
    /// Its name.
    pub name: Option<String>,
    /// Its bit-perfect mixer is set for the asked rate.
    pub direct: bool,
    /// Bits per sample the mixer takes (0 for float), when `direct`.
    pub bits: Option<u32>,
    /// Why not: `android`, `noDac`, `rate` or `mixer`.
    pub reason: Option<String>,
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

    /// The video on the whole screen in landscape, or back.
    pub fn fullscreen(&self, on: bool) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Serialize)]
        struct Args {
            on: bool,
        }
        self.0.run_mobile_plugin::<()>("fullscreen", Args { on })
    }

    /// Whether the phone's battery saver is on.
    pub fn battery_saver(&self) -> Result<bool, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Deserialize)]
        struct Saver {
            on: bool,
        }
        Ok(self.0.run_mobile_plugin::<Saver>("batterySaver", ())?.on)
    }

    /// Whether the phone is charging.
    pub fn charging(&self) -> Result<bool, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Deserialize)]
        struct Charging {
            on: bool,
        }
        Ok(self.0.run_mobile_plugin::<Charging>("charging", ())?.on)
    }

    /// Whether Onsa may read the phone's Music folder, and where it is.
    pub fn music(&self) -> Result<MusicAccess, tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("music", ())
    }

    /// Every song on the phone that MediaStore calls music, by path; none
    /// without the permission.
    /// Music videos come along from Music/, Download/ and `video_folders`
    /// (MediaStore's relative paths, such as `Movies/Clips/`).
    pub fn music_files(
        &self,
        video_folders: &[String],
    ) -> Result<Vec<String>, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Ask<'a> {
            video_folders: &'a [String],
        }
        #[derive(Deserialize)]
        struct Files {
            files: Vec<String>,
        }
        Ok(self
            .0
            .run_mobile_plugin::<Files>("musicFiles", Ask { video_folders })?
            .files)
    }

    /// The folders on the phone with videos in them.
    pub fn video_folders(&self) -> Result<Vec<String>, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Deserialize)]
        struct Folders {
            folders: Vec<String>,
        }
        Ok(self
            .0
            .run_mobile_plugin::<Folders>("videoFolders", ())?
            .folders)
    }

    /// Saves the frame of `video` at `at_ms` as a JPEG at `target`.
    pub fn video_frame(
        &self,
        video: &str,
        at_ms: i64,
        target: &str,
    ) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Frame<'a> {
            video: &'a str,
            at_ms: i64,
            target: &'a str,
        }
        self.0.run_mobile_plugin(
            "videoFrame",
            Frame {
                video,
                at_ms,
                target,
            },
        )
    }

    /// Asks the listener for that permission (the system's own question).
    /// Returns once they answered; at once when it is there already, or
    /// when Android will not ask again.
    pub fn ask_music(&self) -> Result<MusicAccess, tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("askMusic", ())
    }

    /// Reads a QR code with the camera, asking for the camera first.
    /// Returns once the listener scanned, backed out, or refused.
    pub fn scan_qr(&self) -> Result<Scanned, tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("scanQr", ())
    }

    /// Opens Onsa's page in the system settings.
    pub fn open_app_settings(&self) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("openAppSettings", ())
    }

    /// Sets the USB DAC's bit-perfect mixer for a stereo track at `rate`,
    /// and says where the stream goes; or why it cannot.
    pub fn bit_perfect(
        &self,
        rate: u32,
    ) -> Result<BitPerfectRoute, tauri::plugin::mobile::PluginInvokeError> {
        #[derive(Serialize)]
        struct Rate {
            rate: u32,
        }
        self.0.run_mobile_plugin("bitPerfect", Rate { rate })
    }

    /// Gives the DAC back to the ordinary mixer.
    pub fn end_bit_perfect(&self) -> Result<(), tauri::plugin::mobile::PluginInvokeError> {
        self.0.run_mobile_plugin("endBitPerfect", ())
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
