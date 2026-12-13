//! The For you page, "Continue from this song", and the listener's
//! corrections (SPEC §15 M19). The scoring lives in `onsa_core::taste`.

use onsa_core::taste::{ForYou, Now, Suggestion, Taste};
use onsa_library::{fold_artist, MarkKind};
use serde::Deserialize;
use tauri::State;

use crate::error::ErrorCode;
use crate::library::LibraryService;

/// How far back plays are looked at.
const HISTORY_MS: i64 = 400 * 86_400_000;

fn taste(library: &LibraryService, now: Now) -> Result<Taste, ErrorCode> {
    library.read(|library| {
        Ok(Taste::new(
            library.taste_tracks()?,
            library.plays_since(now.ms - HISTORY_MS)?,
            library.taste_marks()?,
        ))
    })
}

/// The For you page. `offset_minutes` is the interface's
/// `Date.getTimezoneOffset()`, so hours are the listener's own.
#[tauri::command]
pub fn taste_for_you(
    library: State<'_, LibraryService>,
    now_ms: i64,
    offset_minutes: i32,
) -> Result<ForYou, ErrorCode> {
    let now = Now {
        ms: now_ms,
        offset_minutes,
    };
    Ok(taste(&library, now)?.for_you(now))
}

/// Songs to play after `track_id`, best first, each with its reason.
#[tauri::command]
pub fn taste_continue(
    library: State<'_, LibraryService>,
    track_id: i64,
    now_ms: i64,
) -> Result<Vec<Suggestion>, ErrorCode> {
    let now = Now {
        ms: now_ms,
        offset_minutes: 0,
    };
    Ok(taste(&library, now)?.continue_from(track_id))
}

/// What kind of correction the interface makes.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MarkKindDto {
    Track,
    Artist,
    NotMood,
    MoodName,
}

/// Makes or takes back a correction: hide a song or an artist, take a
/// song out of a mood, or name a mood (`value`; empty takes the name back).
#[tauri::command]
pub fn taste_mark(
    library: State<'_, LibraryService>,
    kind: MarkKindDto,
    subject: String,
    value: Option<String>,
    active: bool,
) -> Result<(), ErrorCode> {
    let (kind, subject) = match kind {
        MarkKindDto::Track => (MarkKind::Track, subject),
        MarkKindDto::Artist => (MarkKind::Artist, fold_artist(&subject)),
        MarkKindDto::NotMood => (MarkKind::NotMood, subject),
        MarkKindDto::MoodName => (MarkKind::MoodName, subject),
    };
    let value = value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let active = active && (kind != MarkKind::MoodName || value.is_some());
    library.write(|library| library.set_taste_mark(kind, &subject, value.as_deref(), active))
}
