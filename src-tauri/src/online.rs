//! The commands behind looking a track up on the internet (SPEC §8, §14).
//!
//! This is the only way the interface can reach AcoustID, MusicBrainz or the
//! Cover Art Archive, and every one of these commands begins by asking
//! whether that is allowed at all. Looking things up is off until it is
//! turned on, and turning it off stops a run that is going.
//!
//! What these commands produce is a list of suggestions. Applying them is
//! not here: it goes through `tidy_preview_edits` and `tidy_apply_edits`
//! like every other change on the Tidy page. What the matching commands do
//! lives in `onsa_core::online`; the outside programs stay here, since only
//! the desktop runs them.

use std::path::PathBuf;
use std::sync::Arc;

use onsa_downloader::{Program, Programs, Where};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use onsa_core::online as core;

pub use onsa_core::online::{CoverPick, MatchStateDto};

use crate::acoustid::{Fingerprinter, Fpcalc};
use crate::error::ErrorCode;
use crate::events::Shell;
use crate::library::LibraryService;
use crate::matching::Matching;
use crate::settings::{self, ProgramPrefs};
use crate::tidy::{ReportDto, SummaryDto};
use crate::Folders;

/// What the interface may know about an outside program.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramDto {
    /// Which one, by its name.
    pub key: String,
    /// Whether Onsa can run it.
    pub present: bool,
    /// Where it was found: `managed`, `chosen` or `system`.
    pub from: Option<String>,
    /// The file, so the listener can see which copy is in use.
    pub path: Option<String>,
    /// Whether that file, run, answers as the program it is meant to be.
    ///
    /// A file can be there and still be the wrong one — a song picked by
    /// mistake, a renamed copy of something else. The page says so here
    /// rather than leaving it to be discovered one failed track at a time.
    pub answers: bool,
    /// Its official release page, for showing beside the button that opens
    /// it. Fixed in the code (SPEC §7.1); never from anything typed or
    /// fetched.
    pub page: String,
    /// What the distribution calls it, where distributions are how software
    /// arrives. Nothing on Windows.
    pub system_package: Option<String>,
    /// What it says its version is.
    pub version: Option<String>,
    /// Whether Onsa can fetch this one itself.
    pub installable: bool,
    /// The exact file it would fetch, so the listener agrees to a thing
    /// rather than to a word (SPEC §7.1).
    pub url: Option<String>,
    /// Roughly what that file weighs.
    pub about_bytes: Option<u64>,
}

fn program_prefs(library: &LibraryService) -> Result<ProgramPrefs, ErrorCode> {
    library.read(|library| {
        Ok(settings::load::<ProgramPrefs>(
            library,
            settings::PROGRAMS_KEY,
        ))
    })
}

/// The program manager, set up the way the listener asked for.
pub fn programs(app: &AppHandle) -> Result<Programs, ErrorCode> {
    let library = app.state::<LibraryService>();
    let prefs = program_prefs(&library)?;
    let bin = app.state::<Folders>().data.join("bin");
    let mut programs = Programs::new(bin).use_system(prefs.use_system);
    for (key, path) in &prefs.paths {
        if let Some(program) = Program::from_key(key) {
            programs.choose(program, PathBuf::from(path));
        }
    }
    Ok(programs)
}

/// Which outside programs are installed, and where they came from.
#[tauri::command]
pub async fn program_status(app: AppHandle) -> Result<Vec<ProgramDto>, ErrorCode> {
    // Asking a program its version means running it, which is not work for
    // the thread that answers the interface.
    tauri::async_runtime::spawn_blocking(move || {
        let programs = programs(&app)?;
        Ok(Program::ALL
            .into_iter()
            .map(|program| {
                let found = programs.find(program);
                // Asking what it is and asking its version are the same
                // question asked once: the answer either names the program
                // or says the file is a different one.
                let said = found
                    .as_ref()
                    .map(|found| onsa_downloader::identify(program, &found.path));
                let release = onsa_downloader::install::release_for(program);
                ProgramDto {
                    key: program.key().to_string(),
                    present: found.is_some(),
                    from: found.as_ref().map(|found| {
                        match found.from {
                            Where::Managed => "managed",
                            Where::Chosen => "chosen",
                            Where::System => "system",
                        }
                        .to_string()
                    }),
                    path: found.as_ref().map(|found| found.path.display().to_string()),
                    answers: said.as_ref().is_some_and(Result::is_ok),
                    page: onsa_downloader::release_page(program).to_string(),
                    system_package: onsa_downloader::system_package(program).map(str::to_string),
                    version: said.and_then(Result::ok),
                    installable: release.is_some(),
                    url: release.as_ref().map(|one| one.url.to_string()),
                    about_bytes: release.as_ref().map(|one| one.about_bytes),
                }
            })
            .collect())
    })
    .await
    .map_err(|_| ErrorCode::Library)?
}

/// Points one program at a file the listener chose, or forgets the choice.
///
/// A chosen file is run before it is believed. The dialog can only filter
/// by extension, and on Linux a program has no extension at all, so the
/// thing that keeps a song file out of the fingerprinter's place is this:
/// the file is asked what it is, and a file that does not answer as the
/// program is refused here rather than blamed on a track later.
#[tauri::command]
pub async fn program_choose(
    app: AppHandle,
    program: String,
    path: Option<String>,
) -> Result<(), ErrorCode> {
    let Some(which) = Program::from_key(&program) else {
        return Err(ErrorCode::Library);
    };
    let wanted = path
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty());

    if let Some(path) = wanted.clone() {
        // Running a file to see what it is is not work for the thread that
        // answers the interface.
        let answered = tauri::async_runtime::spawn_blocking(move || {
            onsa_downloader::identify(which, std::path::Path::new(&path))
        })
        .await
        .map_err(|_| ErrorCode::Library)?;
        match answered {
            Ok(version) => tracing::info!(program, version, "a chosen file answered as itself"),
            Err(why) => {
                // The path itself stays out of the log: what went wrong is
                // the kind of file it was, not which of their files it is.
                tracing::warn!(program, "a chosen file is not that program: {why}");
                return Err(ErrorCode::NotThatProgram);
            }
        }
    }

    let library = app.state::<LibraryService>();
    let mut prefs = program_prefs(&library)?;
    match wanted {
        Some(path) => prefs.paths.insert(program.clone(), path),
        None => prefs.paths.remove(&program),
    };
    library.read(|library| settings::save(library, settings::PROGRAMS_KEY, &prefs))?;
    tracing::info!(program, "where to find an outside program was set");
    Ok(())
}

/// Asks for the file a program lives in.
///
/// The dialog is pointed at the file being looked for as far as it can be:
/// on Windows that is the name filled in and the extension filtered, which
/// is as much as a file dialog can do. It cannot be relied on — the filter
/// can be changed in the dialog, and on Linux there is no extension to
/// filter — so what is picked is still run and asked what it is.
#[tauri::command]
pub async fn program_pick(
    app: AppHandle,
    title: String,
    program: Option<String>,
) -> Result<Option<String>, ErrorCode> {
    let looking_for = program.as_deref().and_then(Program::from_key);
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app.dialog().file().set_title(title);
        if let Some(program) = looking_for {
            let file_name = program.file_name();
            if cfg!(windows) {
                dialog = dialog
                    .add_filter(&file_name, &["exe"])
                    .set_file_name(&file_name);
            }
        }
        dialog.blocking_pick_file()
    })
    .await
    .map_err(|_| ErrorCode::Dialog)?;
    Ok(picked
        .and_then(|file| file.into_path().ok())
        .map(|path| path.display().to_string()))
}

/// Opens a program's official release page in the listener's browser.
///
/// What is passed in is a program's name, never a URL: the address itself
/// is fixed in the code beside the one Onsa fetches from (SPEC §7.1), so
/// nothing that arrived from a person or from a service can decide where
/// this window goes.
#[tauri::command]
pub fn program_open_page(app: AppHandle, program: String) -> Result<(), ErrorCode> {
    let Some(program) = Program::from_key(&program) else {
        return Err(ErrorCode::Library);
    };
    let page = onsa_downloader::release_page(program);
    tracing::info!(program = program.key(), "opening a release page");
    app.opener().open_url(page, None::<&str>).map_err(|error| {
        tracing::warn!("the release page cannot be opened: {error}");
        ErrorCode::Io
    })
}

/// How a matching run stands, and everything it has found.
#[tauri::command]
pub fn match_state(app: AppHandle) -> Result<MatchStateDto, ErrorCode> {
    let present = Fpcalc(programs(&app)?).present();
    core::state(
        &app.state::<LibraryService>(),
        &app.state::<Arc<Matching>>(),
        present,
    )
}

/// Starts looking the tracks in the folder up.
///
/// It comes back at once: the run goes on a thread of its own, and what it
/// finds arrives as it is found.
#[tauri::command]
pub fn match_start(app: AppHandle, tracks: Vec<i64>) -> Result<MatchStateDto, ErrorCode> {
    let reader = Fpcalc(programs(&app)?);
    core::start(
        &app.state::<LibraryService>(),
        Shell(app.clone()),
        &app.state::<Arc<Matching>>(),
        reader,
        tracks,
    )
}

/// Asks a matching run to stop. What it found stays.
#[tauri::command]
pub fn match_stop(app: AppHandle) -> Result<MatchStateDto, ErrorCode> {
    app.state::<Arc<Matching>>().stop();
    tracing::info!("a matching run was asked to stop");
    match_state(app.clone())
}

/// What putting these covers on would do, without storing any of them.
#[tauri::command]
pub fn tidy_preview_covers(
    library: State<'_, LibraryService>,
    tracks: Vec<i64>,
) -> Result<SummaryDto, ErrorCode> {
    core::preview_covers(&library, &tracks)
}

/// Puts the chosen covers on, as one run that can be taken back.
#[tauri::command]
pub async fn tidy_apply_covers(
    app: AppHandle,
    note: String,
    picks: Vec<CoverPick>,
) -> Result<ReportDto, ErrorCode> {
    tauri::async_runtime::spawn_blocking(move || {
        core::apply_covers(
            &app.state::<LibraryService>(),
            &app.state::<Arc<Matching>>(),
            &note,
            picks,
        )
    })
    .await
    .map_err(|_| ErrorCode::Library)?
}
