//! Hands the Kotlin half (android/) to the Tauri build, and writes the
//! permission for the one command the window may call.

const COMMANDS: &[&str] = &["insets"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .build();
}
