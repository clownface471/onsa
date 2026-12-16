//! Onsa application shell.
//!
//! This crate is the glue: it owns application state, exposes commands to the
//! user interface, forwards engine and library events, and holds the
//! operating system integration. The feature crates meet only here (SPEC §2).

#![warn(missing_docs)]

#[cfg(target_os = "android")]
mod android;
mod commands;
#[cfg(desktop)]
mod desktop;
mod dto;
mod editor;
mod error;
mod events;
mod features;
mod folders;
mod library;
mod logging;
mod lyrics;
mod matching;
mod online;
mod player;
mod power;
mod session;
mod sleep;
mod startup;
mod sync;
mod taste;
mod tidy;

// What only the desktop has, under the names it had before it moved there.
#[cfg(desktop)]
use desktop::{
    acoustid, downloads, inspection, media, mix, open, programs, sources, tray, window, ytdlp,
};

// Moved to onsa-core (RENCANA-INTI I1). Brought in here so that every
// `crate::` path into them still holds.
pub use onsa_core::theme;
use onsa_core::{keys, net, settings};

use anyhow::{Context, Result};
#[cfg(desktop)]
use tauri::AppHandle;
use tauri::Manager;

use crate::logging::Logging;
use crate::player::Player;
#[cfg(desktop)]
use crate::window::WindowMode;

/// Where Android starts Onsa. A failure is logged, as `main` does on the
/// desktop; there is no console to print it to.
#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn mobile_main() {
    if let Err(error) = run() {
        tracing::error!("Onsa cannot start: {error:#}");
    }
}

/// Starts the application: sets up logging, the library and the player,
/// builds the window and runs until the user closes it.
pub fn run() -> Result<()> {
    // Before anything else, and before the window: whether something
    // outside Onsa may open a debugging port into it (see `inspection`).
    #[cfg(desktop)]
    inspection::close();
    let builder = tauri::Builder::default();
    // A second Onsa hands its files to the one already running (SPEC §13).
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
        tray::show_window(app);
        let paths = open::from_arguments(argv);
        if !paths.is_empty() {
            open::accept(app, paths);
        }
    }));
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // The phone's notification, lock screen and system bars (SPEC §15 A3).
        .plugin(tauri_plugin_onsa_phone::init())
        .register_uri_scheme_protocol("onsa", library::cover_protocol)
        .setup(|app| setup(app).map_err(Into::into))
        .invoke_handler(tauri::generate_handler![
            startup::startup_trouble,
            startup::startup_open_folder,
            commands::app_info,
            commands::app_state,
            commands::theme_list,
            commands::theme_get,
            commands::theme_troubles,
            commands::theme_copy_builtin,
            commands::theme_open_folder,
            commands::set_theme,
            commands::set_locale,
            #[cfg(desktop)]
            commands::pick_folder,
            commands::library_add_folder,
            commands::library_rescan,
            folders::library_remove_folder,
            folders::library_move_folder,
            folders::library_exclusions,
            folders::library_missing,
            folders::library_forget_missing,
            folders::library_exclude,
            folders::library_include,
            #[cfg(desktop)]
            folders::folders_pick,
            folders::files_delete_allowed,
            folders::files_delete,
            tidy::tidy_move_plan,
            tidy::tidy_move_apply,
            commands::library_scan_status,
            commands::library_folders,
            commands::library_track_count,
            commands::library_tracks,
            commands::library_track_place,
            commands::library_album_count,
            commands::library_albums,
            commands::library_album_tracks,
            commands::library_search,
            commands::library_artist_count,
            commands::window_set_fullscreen,
            commands::library_joined_artists,
            commands::library_set_joined_artists,
            commands::library_artists,
            commands::library_artist_tracks,
            commands::library_genre_count,
            commands::library_genres,
            commands::library_genre_tracks,
            commands::library_folder_count,
            commands::library_directories,
            commands::library_folder_tracks,
            commands::player_play,
            commands::player_toggle,
            commands::player_next,
            commands::player_previous,
            commands::player_seek,
            commands::player_jump,
            commands::player_snapshot,
            commands::player_queue,
            commands::player_enqueue,
            commands::player_remove,
            commands::player_move,
            commands::player_clear,
            commands::player_shuffle,
            commands::settings_get,
            commands::settings_set_display,
            commands::player_watch,
            commands::settings_set_output,
            commands::settings_set_playback,
            commands::settings_set_dsp,
            commands::output_devices,
            commands::eq_curve,
            commands::autoeq_import,
            commands::autoeq_export,
            #[cfg(desktop)]
            window::window_set_mini,
            #[cfg(desktop)]
            tray::tray_setup,
            commands::sleep_arm,
            commands::sleep_cancel,
            commands::sleep_status,
            commands::set_close_to_tray,
            commands::log_open_folder,
            commands::log_set_debug,
            commands::playlist_list,
            commands::playlist_get,
            commands::playlist_tracks,
            commands::playlist_create,
            commands::playlist_rename,
            commands::playlist_set_rules,
            commands::playlist_delete,
            commands::playlist_duplicate,
            commands::playlist_add,
            commands::playlist_remove,
            commands::playlist_move,
            commands::playlist_from_queue,
            commands::playlist_export,
            commands::playlist_import,
            commands::smart_preview,
            commands::metadata_get,
            commands::settings_set_metadata,
            commands::acoustid_test,
            tidy::tidy_scope,
            tidy::tidy_set_scope,
            #[cfg(desktop)]
            tidy::tidy_pick_folder,
            tidy::tidy_tracks,
            tidy::tidy_auto,
            tidy::tidy_preview_edits,
            tidy::tidy_apply_edits,
            tidy::tidy_preview_writes,
            tidy::tidy_write,
            tidy::tidy_rename_plan,
            tidy::tidy_rename_apply,
            tidy::edit_history,
            tidy::edit_undo,
            #[cfg(desktop)]
            programs::program_status,
            #[cfg(desktop)]
            sources::download_sources,
            #[cfg(desktop)]
            programs::program_choose,
            #[cfg(desktop)]
            programs::program_pick,
            #[cfg(desktop)]
            programs::program_open_page,
            features::features_progress,
            taste::taste_for_you,
            taste::taste_continue,
            taste::taste_mark,
            online::match_state,
            online::match_start,
            online::match_stop,
            online::tidy_preview_covers,
            online::tidy_apply_covers,
            #[cfg(desktop)]
            downloads::binaries_status,
            #[cfg(desktop)]
            downloads::binary_install,
            #[cfg(desktop)]
            downloads::binary_stop,
            #[cfg(desktop)]
            downloads::binaries_use_system,
            #[cfg(desktop)]
            downloads::download_probe,
            #[cfg(desktop)]
            mix::mix_state,
            #[cfg(desktop)]
            mix::mix_set_on,
            #[cfg(desktop)]
            mix::mix_ignore,
            #[cfg(desktop)]
            mix::mix_search,
            #[cfg(desktop)]
            downloads::download_artist_folders_plan,
            #[cfg(desktop)]
            downloads::download_artist_folders_apply,
            #[cfg(desktop)]
            downloads::download_queue,
            #[cfg(desktop)]
            downloads::download_set_at_once,
            #[cfg(desktop)]
            downloads::download_set_contents,
            #[cfg(desktop)]
            downloads::download_set_alike,
            #[cfg(desktop)]
            downloads::download_judge,
            #[cfg(desktop)]
            downloads::download_choose_folder,
            #[cfg(desktop)]
            downloads::download_keep_outside,
            #[cfg(desktop)]
            downloads::download_resume,
            #[cfg(desktop)]
            downloads::download_start,
            #[cfg(desktop)]
            downloads::video_download,
            #[cfg(desktop)]
            downloads::download_stop,
            lyrics::lyrics_for,
            lyrics::lyrics_state,
            lyrics::lyrics_look_again,
            lyrics::lyrics_offset,
            lyrics::lyrics_write_beside,
            lyrics::lyrics_tidy,
            lyrics::lyrics_from_taps,
            lyrics::lyrics_save,
            lyrics::lyrics_settings,
            lyrics::lyrics_set_settings,
            lyrics::lyrics_batch_start,
            lyrics::lyrics_batch_resume,
            lyrics::lyrics_batch_stop,
            lyrics::lyrics_batch_status,
            lyrics::lyrics_batch_report,
            lyrics::lyrics_batch_clear,
            editor::track_fields,
            editor::track_rate,
            editor::track_preview,
            editor::track_apply,
            editor::track_write,
            editor::track_cover_remove,
            editor::track_cover_export,
            #[cfg(desktop)]
            sync::sync_laptop_state,
            #[cfg(desktop)]
            sync::sync_laptop_enable,
            #[cfg(desktop)]
            sync::sync_pair_start,
            #[cfg(desktop)]
            sync::sync_pair_stop,
            #[cfg(desktop)]
            sync::sync_device_forget,
            #[cfg(mobile)]
            sync::sync_phone_state,
            #[cfg(mobile)]
            sync::sync_find,
            #[cfg(mobile)]
            sync::sync_pair,
            #[cfg(mobile)]
            sync::sync_pair_scan,
            #[cfg(mobile)]
            sync::sync_forget_laptop,
            #[cfg(mobile)]
            sync::sync_start,
            #[cfg(mobile)]
            sync::sync_stop,
            #[cfg(mobile)]
            sync::sync_video_estimate,
            #[cfg(mobile)]
            sync::sync_set_videos,
            #[cfg(target_os = "android")]
            android::music::phone_music,
            #[cfg(target_os = "android")]
            android::music::phone_music_ask,
            #[cfg(target_os = "android")]
            android::music::phone_music_settings,
            #[cfg(target_os = "android")]
            android::music::phone_video_folders,
            #[cfg(target_os = "android")]
            android::music::phone_video_folder_set,
        ])
        .run(context())
        .context("the application window could not be started")
}

/// Where Onsa keeps its own things (data, cache, logs, config), found once in
/// `setup` and handed to whatever needs them.
pub use onsa_core::paths::Folders;

/// The application as `tauri.conf.json` describes it.
///
/// A test build started with `ONSA_TEST_BACKGROUND` opens its window
/// without taking the focus from whatever the person at the machine is
/// typing into: a test window left open once took nine theme changes
/// meant for somewhere else (DECISIONS 2026-10-16).
fn context() -> tauri::Context<tauri::Wry> {
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    #[cfg(all(desktop, feature = "test-harness"))]
    {
        let background = std::env::var_os("ONSA_TEST_BACKGROUND").is_some();
        let browser_args = inspection::test_browser_args();
        for window in &mut context.config_mut().app.windows {
            if background {
                window.focus = false;
            }
            if browser_args.is_some() {
                window.additional_browser_args.clone_from(&browser_args);
            }
        }
    }
    context
}

/// A whole set of folders somewhere else, when `ONSA_DATA_DIR` names one.
///
/// Onsa keeps the listener's library where the system says applications
/// keep things. This is the way past that, and it exists for two reasons:
/// trying something out against a library that can be thrown away without
/// going anywhere near the real one, and a portable build later (SPEC §15,
/// M12). One variable moves the database, the covers, the log and the
/// user's own themes together, because a library without its covers is not
/// the same library, and a trial that writes themes into the real folder
/// has gone near the real one.
fn folders_from_env() -> Option<Folders> {
    Some(Folders::under(&data_root_from_env()?))
}

fn data_root_from_env() -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var_os("ONSA_DATA_DIR")?);
    (!root.as_os_str().is_empty()).then_some(root)
}

/// Everything that needs the application's folders: logging, the library
/// with the stored settings, then the player.
fn setup(app: &mut tauri::App) -> Result<()> {
    // Before the player: the engine may ask it as soon as a track plays.
    #[cfg(target_os = "android")]
    android::audio::start(app.handle());
    // The one place the platform is asked where things go; everything else
    // is handed `Folders`.
    let paths = app.path();
    let folders = match folders_from_env() {
        Some(folders) => folders,
        None => Folders {
            data: paths.app_data_dir().context("no data folder")?,
            cache: paths.app_cache_dir().context("no cache folder")?,
            logs: paths.app_log_dir().context("no log folder")?,
            config: paths.app_config_dir().context("no config folder")?,
        },
    };
    let (data_dir, cache_dir, log_dir) = (
        folders.data.clone(),
        folders.cache.clone(),
        folders.logs.clone(),
    );
    // Managed before the library opens, so the user's themes are found even
    // when it cannot be.
    app.manage(folders);

    let logging = Logging::init(&log_dir);
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        data = %data_dir.display(),
        "Onsa starting"
    );
    #[cfg(desktop)]
    inspection::report();

    let database = data_dir.join("library.db");
    let library = match library::start(app.handle().clone(), &database, &cache_dir)
        .context("the library cannot be opened")
    {
        Ok(library) => library,
        Err(error) => {
            // The one failure that must not end the application before the
            // window exists. Onsa opens anyway and says what happened; the
            // database is the listener's to decide about (see `startup`).
            tracing::error!("the library cannot be opened: {error:#}");
            app.manage(startup::Startup::from(&error, &database));
            if let Some(window) = app.get_webview_window(session::MAIN_WINDOW) {
                let _ = window.show();
            }
            return Ok(());
        }
    };
    let (output, playback, dsp, log_debug) = library
        .read(|library| {
            Ok((
                settings::load(library, settings::OUTPUT_KEY),
                settings::load(library, settings::PLAYBACK_KEY),
                settings::load(library, settings::DSP_KEY),
                settings::load::<bool>(library, settings::LOG_DEBUG_KEY),
            ))
        })
        .map_err(|code| anyhow::anyhow!("settings cannot be read: {code:?}"))?;
    if log_debug {
        logging.set_debug(true);
    }

    // A phone has no folder picker: the one library folder is `Music` in the
    // app's own data folder, scanned again at every start (SPEC §15 A1).
    #[cfg(mobile)]
    {
        let music = data_dir.join("Music");
        if let Err(error) = std::fs::create_dir_all(&music) {
            tracing::warn!("the music folder cannot be made: {error}");
        }
        if library.add_folder(music).is_err() {
            tracing::warn!("the music folder cannot be added to the library");
        }
    }

    let player = Player::start(events::Shell(app.handle().clone()), output, playback, dsp);

    // The queue and the window come back as they were left (SPEC §13).
    onsa_core::session::restore_queue(&library, &player);

    #[cfg(desktop)]
    let window_state: window::WindowState = session::load(&library, window::WINDOW_KEY);

    app.manage(std::sync::Arc::new(matching::Matching::default()));
    #[cfg(desktop)]
    app.manage(std::sync::Arc::new(downloads::Fetching::default()));
    #[cfg(desktop)]
    app.manage(std::sync::Arc::new(downloads::Queue::default()));
    #[cfg(desktop)]
    app.manage(mix::Mixes::default());
    #[cfg(desktop)]
    app.manage(std::sync::Arc::new(sources::Sources::default()));
    app.manage(std::sync::Arc::new(lyrics::Lookups::default()));
    app.manage(lyrics::LyricsBatch::default());
    app.manage(logging);
    app.manage(library);
    app.manage(player);
    power::start(app.handle());
    // What each song sounds like, for taste and mood (M19).
    features::start(app.handle());
    #[cfg(desktop)]
    app.manage(WindowMode::default());
    app.manage(sleep::SleepTimer::default());
    // What was left unfinished when Onsa was last closed (SPEC §7.3).
    #[cfg(desktop)]
    downloads::restore(app.handle());
    // Thumbnails for videos that came without one (SPEC M18).
    #[cfg(desktop)]
    desktop::thumbs::start(app.handle());
    // Where downloaded songs came from, once for the songs already there
    // (v1.14.0).
    #[cfg(desktop)]
    desktop::origins::start(app.handle());
    // Phones sync from the laptop only when the listener turned it on (A4).
    #[cfg(desktop)]
    sync::restore(app.handle());
    #[cfg(mobile)]
    app.manage(sync::Syncing::default());

    #[cfg(desktop)]
    if let Some(main) = app.get_webview_window(session::MAIN_WINDOW) {
        window::restore_window(&main, &window_state, &app.state::<WindowMode>());
        window::remember_window(app.handle().clone(), main);
    }
    // The system's media keys and media display (SPEC §13).
    #[cfg(desktop)]
    media::start(app.handle());
    #[cfg(target_os = "android")]
    android::media::start(app.handle());
    #[cfg(target_os = "android")]
    android::thumbs::start(app.handle());

    // Files given on the command line, as "Open with Onsa" does.
    #[cfg(desktop)]
    {
        let opened = open::from_arguments(std::env::args().collect::<Vec<_>>());
        if !opened.is_empty() {
            open::accept(app.handle(), opened);
        }
    }
    Ok(())
}

/// Tells the player whether the window is on screen.
#[cfg(desktop)]
pub(crate) fn window_visible(app: &AppHandle, visible: bool) {
    if let Some(player) = app.try_state::<Player>() {
        player.set_window_visible(visible);
    }
}

#[cfg(test)]
mod tests {
    /// The `"version": "x.y.z"` a JSON file carries at its top.
    fn json_version(text: &str) -> Option<String> {
        let value: serde_json::Value = serde_json::from_str(text).ok()?;
        value.get("version")?.as_str().map(str::to_string)
    }

    /// The version is written in three places, and the Linux packages are
    /// named from one of them. v1.4 nearly shipped packages called 1.3.0.
    #[test]
    fn every_place_that_carries_the_version_says_the_same() {
        let crate_version = env!("CARGO_PKG_VERSION");
        assert_eq!(
            json_version(include_str!("../tauri.conf.json")).as_deref(),
            Some(crate_version),
            "src-tauri/tauri.conf.json"
        );
        assert_eq!(
            json_version(include_str!("../../ui/package.json")).as_deref(),
            Some(crate_version),
            "ui/package.json"
        );
    }
}
