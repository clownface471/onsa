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
//! lives in `onsa_core::online`; the outside programs are in
//! `desktop::programs`, since only the desktop runs them.

use std::sync::Arc;

use tauri::{AppHandle, Manager, State};

use onsa_core::online as core;

pub use onsa_core::online::{CoverPick, MatchStateDto};

use onsa_core::acoustid::Fingerprinter;

use crate::error::ErrorCode;
use crate::events::Shell;
use crate::library::LibraryService;
use crate::matching::Matching;
use crate::tidy::{ReportDto, SummaryDto};

/// What reads fingerprints here: `fpcalc` on the desktop.
#[cfg(desktop)]
fn fingerprinter(app: &AppHandle) -> Result<impl Fingerprinter, ErrorCode> {
    Ok(crate::acoustid::Fpcalc(crate::programs::programs(app)?))
}

/// What reads fingerprints here: nothing, since a phone runs no outside
/// programs. Matching then says there is no fingerprinter, as it does on a
/// desktop without `fpcalc`.
#[cfg(not(desktop))]
fn fingerprinter(_app: &AppHandle) -> Result<impl Fingerprinter, ErrorCode> {
    Ok(NoFingerprinter)
}

#[cfg(not(desktop))]
struct NoFingerprinter;

#[cfg(not(desktop))]
impl Fingerprinter for NoFingerprinter {
    fn present(&self) -> bool {
        false
    }

    fn check(&self) -> Result<(), onsa_core::acoustid::Failure> {
        Err(onsa_core::acoustid::Failure::NoFingerprinter)
    }

    fn read(
        &self,
        _path: &std::path::Path,
    ) -> Result<onsa_core::acoustid::Fingerprint, onsa_core::acoustid::Failure> {
        Err(onsa_core::acoustid::Failure::NoFingerprinter)
    }
}

/// How a matching run stands, and everything it has found.
#[tauri::command]
pub fn match_state(app: AppHandle) -> Result<MatchStateDto, ErrorCode> {
    let present = fingerprinter(&app)?.present();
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
    let reader = fingerprinter(&app)?;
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
