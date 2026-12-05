//! Looking a track up on the internet, as the Tidy page asks for it
//! (SPEC §8, §14).
//!
//! Every way in begins by asking whether that is allowed at all. Looking
//! things up is off until it is turned on, and turning it off stops a run
//! that is going.
//!
//! What comes out is a list of suggestions. Applying them is not here: it
//! goes through `tidy::preview_edits` and `tidy::apply_edits` like every
//! other change on the Tidy page, so a suggestion from the internet passes
//! exactly the same folder, the same summary and the same undo as a value
//! typed by hand. There is no second door. Covers are the one exception in
//! form only: they go through the same scope and the same history.

use std::sync::Arc;

use onsa_library::edits::MAX_BATCH;
use serde::{Deserialize, Serialize};

use crate::acoustid::Fingerprinter;
use crate::error::ErrorCode;
use crate::events::Events;
use crate::keys;
use crate::library::LibraryService;
use crate::matching::{self, Matching, Orders, Progress};
use crate::proposal::TrackMatch;
use crate::settings::{self, MetadataPrefs};
use crate::tidy::{self, scope_of, ReportDto, SummaryDto};

/// How a matching run stands, with everything it has found.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchStateDto {
    /// Whether a run is going, and how far along.
    #[serde(flatten)]
    pub progress: Progress,
    /// What has been found so far. Kept whole, whatever happened to the run.
    pub found: Vec<TrackMatch>,
    /// Whether looking things up is allowed at all.
    pub online: bool,
    /// Whether there is a key to look things up with.
    pub key: bool,
    /// Whether the fingerprinter is installed.
    pub fingerprinter: bool,
}

/// One cover the listener said yes to.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverPick {
    /// The track it goes on.
    pub track_id: i64,
    /// Which picture: the name the suggestion carried.
    pub key: String,
}

fn metadata<E>(library: &LibraryService<E>) -> Result<MetadataPrefs, ErrorCode> {
    library.read(|library| {
        Ok(settings::load::<MetadataPrefs>(
            library,
            settings::METADATA_KEY,
        ))
    })
}

/// How a matching run stands, and everything it has found. `fingerprinter`
/// is whether one is installed, which only the shell can tell.
pub fn state<E>(
    library: &LibraryService<E>,
    matching: &Matching,
    fingerprinter: bool,
) -> Result<MatchStateDto, ErrorCode> {
    let prefs = metadata(library)?;
    let (progress, found) = matching.state();
    Ok(MatchStateDto {
        progress,
        found,
        online: prefs.online,
        key: keys::acoustid(prefs.acoustid_key.as_deref()).is_some(),
        fingerprinter,
    })
}

/// Starts looking the tracks in the folder up, on a thread of its own, and
/// comes back at once with how things stand.
pub fn start<E, F>(
    library: &LibraryService<E>,
    events: E,
    matching: &Arc<Matching>,
    reader: F,
    tracks: Vec<i64>,
) -> Result<MatchStateDto, ErrorCode>
where
    E: Events + Send + 'static,
    F: Fingerprinter,
{
    let prefs = metadata(library)?;
    let present = reader.present();
    if !prefs.online {
        // The switch is the switch. Nothing here goes round it.
        return Err(ErrorCode::Offline);
    }
    if matching.busy() {
        return state(library, matching, present);
    }

    let scope = scope_of(&tidy::prefs(library)?);
    let wanted: Vec<onsa_library::TrackRow> = library.read(|library| {
        let inside = library.tracks_in_scope(&scope, MAX_BATCH)?;
        Ok(inside
            .into_iter()
            .filter(|row| tracks.is_empty() || tracks.contains(&row.id))
            .take(scope.limit)
            .collect())
    })?;
    if wanted.is_empty() {
        return state(library, matching, present);
    }

    let covers_dir = library.read(|library| Ok(library.covers_dir().to_path_buf()))?;
    let key = keys::acoustid(prefs.acoustid_key.as_deref()).map(|key| key.value);
    tracing::info!(
        tracks = wanted.len(),
        fingerprinter = present,
        "a matching run is starting"
    );
    matching::start(
        events,
        matching,
        Orders {
            key,
            fingerprinter: reader,
            covers_dir,
            tracks: wanted,
        },
    );
    state(library, matching, present)
}

/// What putting these covers on would do, without storing any of them.
pub fn preview_covers<E>(
    library: &LibraryService<E>,
    tracks: &[i64],
) -> Result<SummaryDto, ErrorCode> {
    let scope = scope_of(&tidy::prefs(library)?);
    Ok(library
        .read(|library| library.preview_covers(&scope, tracks))?
        .into())
}

/// Puts the chosen covers on, as one run that can be taken back.
///
/// The pictures are the ones already fetched and looked at; nothing is
/// downloaded again here.
pub fn apply_covers<E>(
    library: &LibraryService<E>,
    matching: &Matching,
    note: &str,
    picks: Vec<CoverPick>,
) -> Result<ReportDto, ErrorCode> {
    let scope = scope_of(&tidy::prefs(library)?);
    let covers_dir = library.read(|library| Ok(library.covers_dir().to_path_buf()))?;
    let mut ready: Vec<(i64, Vec<u8>)> = Vec::new();
    for pick in picks {
        match matching.proposed_cover(&covers_dir, &pick.key) {
            Some(bytes) => ready.push((pick.track_id, bytes)),
            // A picture that is no longer waiting is one this run never
            // offered. It is left out rather than fetched again.
            None => tracing::warn!("a chosen cover is no longer there"),
        }
    }
    Ok(library
        .write(|library| library.apply_covers(note, &scope, &ready))?
        .into())
}
