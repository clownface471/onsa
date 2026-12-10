//! Bit-perfect playback through a USB DAC (SPEC §15 A6). The audio engine
//! asks, each time it opens the device for a track, where a bit-perfect
//! stream goes; the Kotlin half sets the DAC's bit-perfect mixer for that
//! rate and answers.

use tauri::{AppHandle, Manager};
use tauri_plugin_onsa_phone::Phone;

use onsa_audio::output::aaudio::{set_router, Route};

/// Hands the engine its way to the Kotlin half. Called once, at start.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    set_router(move |rate| route(&app, rate));
}

/// Gives the DAC back to the ordinary mixer, once bit-perfect is off.
pub fn end(app: &AppHandle) {
    if let Some(phone) = app.try_state::<Phone<tauri::Wry>>() {
        if let Err(error) = phone.end_bit_perfect() {
            tracing::warn!("the bit-perfect mixer cannot be cleared: {error}");
        }
    }
}

fn route(app: &AppHandle, rate: u32) -> Route {
    let answer = app
        .try_state::<Phone<tauri::Wry>>()
        .map(|phone| phone.bit_perfect(rate));
    match answer {
        Some(Ok(answer)) => Route {
            device_id: answer.device_id,
            name: answer.name,
            direct: answer.direct,
            bits: answer.bits,
            reason: answer.reason.as_deref().map(reason),
        },
        other => {
            if let Some(Err(error)) = other {
                tracing::warn!("the bit-perfect mixer cannot be asked: {error}");
            }
            Route {
                reason: Some("mixer"),
                ..Route::default()
            }
        }
    }
}

/// The engine's names for why a stream is not bit-perfect.
fn reason(said: &str) -> &'static str {
    match said {
        "android" => "android",
        "noDac" => "noDac",
        "rate" => "rate",
        _ => "mixer",
    }
}
