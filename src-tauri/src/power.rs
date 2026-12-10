//! Whether the system's battery saver is on, which power saving may follow
//! (SPEC §3.4): Windows' energy saver, Android's battery saver, and the
//! `power-saver` profile of power-profiles-daemon on Linux.

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::player::Player;

/// shortcut: polls instead of listening for the system's notice, so a
/// change shows up to this late; listen if that ever matters.
const EVERY: Duration = Duration::from_secs(30);

/// Watches the battery saver for as long as Onsa runs.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    let started = thread::Builder::new()
        .name("battery saver".into())
        .spawn(move || {
            let mut last = None;
            loop {
                let now = system_saving(&app);
                if now != last {
                    tracing::info!(?now, "system battery saver");
                    if let (Some(on), Some(player)) = (now, app.try_state::<Player>()) {
                        player.set_system_saving(on);
                    }
                    last = now;
                }
                thread::sleep(EVERY);
            }
        });
    if let Err(error) = started {
        tracing::warn!("battery saver not watched: {error}");
    }
}

/// `None` when the system cannot say.
#[cfg(windows)]
fn system_saving(_app: &AppHandle) -> Option<bool> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    // SAFETY: an all-zero SYSTEM_POWER_STATUS is a valid value of a plain
    // C struct, and the call only writes into the one it is given.
    let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    // SAFETY: `status` is a live, writable SYSTEM_POWER_STATUS.
    if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
        return None;
    }
    // 1 while battery saver (energy saver on Windows 11) is on.
    Some(status.SystemStatusFlag == 1)
}

#[cfg(target_os = "linux")]
fn system_saving(_app: &AppHandle) -> Option<bool> {
    let bus = zbus::blocking::Connection::system().ok()?;
    // The daemon's newer name first, then the one it still answers to.
    [
        "org.freedesktop.UPower.PowerProfiles",
        "net.hadess.PowerProfiles",
    ]
    .into_iter()
    .find_map(|name| {
        let path = format!("/{}", name.replace('.', "/"));
        let reply = bus
            .call_method(
                Some(name),
                path.as_str(),
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(name, "ActiveProfile"),
            )
            .ok()?;
        let value: zbus::zvariant::OwnedValue = reply.body().deserialize().ok()?;
        let profile = String::try_from(value).ok()?;
        Some(profile == "power-saver")
    })
}

#[cfg(target_os = "android")]
fn system_saving(app: &AppHandle) -> Option<bool> {
    app.try_state::<tauri_plugin_onsa_phone::Phone<tauri::Wry>>()?
        .battery_saver()
        .ok()
}

#[cfg(not(any(windows, target_os = "linux", target_os = "android")))]
fn system_saving(_app: &AppHandle) -> Option<bool> {
    None
}
