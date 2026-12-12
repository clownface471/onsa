//! Editing one song's tags (SPEC §8).
//!
//! The Tidy page changes many songs at once and asks for the folder, the
//! summary and the button before it does. This is the other half: one song,
//! its fields in front of the listener, typed by hand.
//!
//! It is the same machinery underneath. An edit here is an override like
//! any other: it is kept in the database first, it lands in the same
//! history and can be taken back the same way, and putting it into the file
//! itself stays a separate thing the listener asks for. The folder a run is
//! held to is the song's own folder, so an editor open on one song cannot
//! touch anything else even by accident.

use std::path::PathBuf;

use onsa_library::edits::{Change, Scope};
use serde::{Deserialize, Serialize};

use crate::error::ErrorCode;
use crate::events::Events;
use crate::library::LibraryService;
use crate::tidy::{field_of, keep_full_covers, ReportDto, SummaryDto};

/// The fields this editor offers, in the order it shows them.
pub const FIELDS: &[&str] = &[
    "title",
    "artist",
    "album",
    "album_artist",
    "track_number",
    "track_total",
    "disc_number",
    "disc_total",
    "year",
    "genre",
    "composer",
    "comment",
    "lyrics",
];

/// One field, as the editor shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldDto {
    /// Its name, which is the name the rest of Onsa uses for it.
    pub name: String,
    /// What is shown: Onsa's value when there is one, else the file's.
    pub value: Option<String>,
    /// Whether that value is Onsa's rather than the file's.
    pub edited: bool,
    /// Whether the file itself still says something else.
    pub unwritten: bool,
}

/// How often a song was heard, and its rating (SPEC §5.1 `stats`).
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsDto {
    /// Times played (heard for half its length or four minutes).
    pub play_count: u32,
    /// Times skipped: moved on from by hand before it counted as played.
    pub skip_count: u32,
    /// When it was last played, in milliseconds since 1970.
    pub last_played: Option<i64>,
    /// 0 (none) to 5.
    pub rating: u8,
}

/// What a file says about its own loudness. Read only (SPEC §8).
#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GainDto {
    /// Track gain in dB.
    pub track_gain_db: Option<f64>,
    /// Track peak, linear.
    pub track_peak: Option<f64>,
    /// Album gain in dB.
    pub album_gain_db: Option<f64>,
    /// Album peak, linear.
    pub album_peak: Option<f64>,
}

/// One song, as the editor sees it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackFieldsDto {
    /// Which song.
    pub track_id: i64,
    /// Where it is, which is the one thing the listener cannot change here.
    pub path: String,
    /// The fields, in the order they are shown.
    pub fields: Vec<FieldDto>,
    /// What the file says about its loudness.
    pub gain: GainDto,
    /// The cover Onsa shows for it, if any.
    pub cover_id: Option<i64>,
    /// Whether anything Onsa holds has yet to reach the file.
    pub any_unwritten: bool,
    /// Plays and rating.
    pub stats: StatsDto,
}

/// One value the listener typed.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypedDto {
    /// The field's name.
    pub field: String,
    /// What was typed. Empty means the field is to be emptied.
    pub value: Option<String>,
}

/// The folder one song is held to: its own, and nothing else.
fn around(path: &str) -> Scope {
    let folder = PathBuf::from(path)
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(path));
    Scope::folder(folder).take(1)
}

/// What was typed, as changes to one song.
fn changes_of(track_id: i64, fields: Vec<TypedDto>) -> Result<Vec<Change>, ErrorCode> {
    fields
        .into_iter()
        .map(|typed| {
            Ok(Change {
                track_id,
                field: field_of(&typed.field)?,
                value: typed.value.filter(|value| !value.trim().is_empty()),
            })
        })
        .collect()
}

/// Everything the editor shows about one song.
pub fn fields<E>(library: &LibraryService<E>, track_id: i64) -> Result<TrackFieldsDto, ErrorCode> {
    let Some(track) = library.read(|library| library.track(track_id))? else {
        return Err(ErrorCode::Library);
    };
    let edits = library.read(|library| library.overrides_of(track_id))?;
    let gain = library
        .read(|library| library.replay_gain(track_id))?
        .unwrap_or_default();

    let mut fields = Vec::with_capacity(FIELDS.len());
    for name in FIELDS {
        let edit = edits.iter().find(|edit| edit.field == *name);
        // The library's view already answers with the override where there
        // is one — but only for the fields every list query needs. The
        // totals, the composer, the comment and the lyrics are not among
        // them (a song's words in every row of a list would be absurd), so
        // for those the editor reads the file itself, which is what it is
        // editing anyway.
        let shown = match *name {
            "title" => track.title.clone(),
            "artist" => track.artist.clone(),
            "album" => track.album.clone(),
            "album_artist" => track.album_artist.clone(),
            "track_number" => track.track_number.map(|value| value.to_string()),
            "disc_number" => track.disc_number.map(|value| value.to_string()),
            "year" => track.year.map(|value| value.to_string()),
            "genre" => track.genre.clone(),
            "track_total" | "disc_total" | "composer" | "comment" | "lyrics" => match edit {
                Some(edit) => edit.value.clone(),
                None => onsa_library::write::read_field(std::path::Path::new(&track.path), name)
                    .unwrap_or_default(),
            },
            _ => None,
        };
        fields.push(FieldDto {
            name: (*name).to_string(),
            value: shown,
            edited: edit.is_some(),
            unwritten: edit.is_some_and(|edit| edit.unwritten),
        });
    }

    let stats = library.read(|library| library.stats(track_id))?;
    Ok(TrackFieldsDto {
        stats: StatsDto {
            play_count: stats.play_count,
            skip_count: stats.skip_count,
            last_played: stats.last_played,
            rating: stats.rating,
        },
        track_id,
        path: track.path.clone(),
        cover_id: track.cover_id,
        any_unwritten: fields.iter().any(|field| field.unwritten),
        fields,
        gain: GainDto {
            track_gain_db: gain.track_gain_db,
            track_peak: gain.track_peak,
            album_gain_db: gain.album_gain_db,
            album_peak: gain.album_peak,
        },
    })
}

/// Puts what was typed into the database, as a run that can be taken back.
///
/// Nothing reaches the file here. That is [`write`], which the
/// listener asks for separately (SPEC §8).
pub fn apply<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    note: &str,
    track_id: i64,
    fields: Vec<TypedDto>,
) -> Result<ReportDto, ErrorCode> {
    let Some(track) = library.read(|library| library.track(track_id))? else {
        return Err(ErrorCode::Library);
    };
    let scope = around(&track.path);
    let changes = changes_of(track_id, fields)?;
    let report = library.write(|library| library.apply_edits(note, &scope, &changes))?;
    // The lists showing this song are showing what it used to say.
    library.changed();
    Ok(report.into())
}

/// What applying those values would do, before there is a button to press.
pub fn preview<E>(
    library: &LibraryService<E>,
    track_id: i64,
    fields: Vec<TypedDto>,
) -> Result<SummaryDto, ErrorCode> {
    let Some(track) = library.read(|library| library.track(track_id))? else {
        return Err(ErrorCode::Library);
    };
    let scope = around(&track.path);
    let changes = changes_of(track_id, fields)?;
    Ok(library
        .read(|library| library.preview_edits(&scope, &changes))?
        .into())
}

/// Rates a song, 0 (none) to 5. Kept in Onsa only, not in the file.
pub fn rate<E>(library: &LibraryService<E>, track_id: i64, rating: u8) -> Result<(), ErrorCode> {
    library.write(|library| library.set_rating(track_id, rating))
}

/// Writes what Onsa holds into the file itself (SPEC §8).
///
/// Rewriting a file takes a while: the shell calls this away from the
/// thread that answers the window.
pub fn write<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    note: &str,
    track_id: i64,
) -> Result<ReportDto, ErrorCode> {
    let Some(track) = library.read(|library| library.track(track_id))? else {
        return Err(ErrorCode::Library);
    };
    if !library.read(|library| Ok(library.may_write(std::path::Path::new(&track.path))))? {
        return Err(ErrorCode::ReadOnly);
    }
    let scope = around(&track.path);
    let keep_full = keep_full_covers(library)?;
    let outcome =
        library.write(|library| library.write_to_files(note, &scope, &[track_id], keep_full))?;
    library.changed();
    Ok(outcome.into())
}

/// Takes the song's cover away in Onsa, as a run that can be taken back.
/// The file loses it too once it is written (SPEC §8).
pub fn remove_cover<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    note: &str,
    track_id: i64,
) -> Result<ReportDto, ErrorCode> {
    let Some(track) = library.read(|library| library.track(track_id))? else {
        return Err(ErrorCode::Library);
    };
    let scope = around(&track.path);
    let report = library.write(|library| library.remove_covers(note, &scope, &[track_id]))?;
    library.changed();
    Ok(report.into())
}

/// The song's cover, whole, and the file extension that fits it.
pub fn cover_picture<E>(
    library: &LibraryService<E>,
    track_id: i64,
) -> Result<Option<(Vec<u8>, &'static str)>, ErrorCode> {
    Ok(library
        .read(|library| library.cover_picture(track_id))?
        .map(|bytes| {
            let extension = onsa_library::cover::extension_of(&bytes);
            (bytes, extension)
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_is_held_to_its_own_folder_and_nothing_else() {
        let scope = around(if cfg!(windows) {
            r"C:\Music\Album\01 Satu.flac"
        } else {
            "/music/Album/01 Satu.flac"
        });
        assert_eq!(scope.limit, 1, "one song is one song");
        let inside = if cfg!(windows) {
            r"C:\Music\Album\02 Dua.flac"
        } else {
            "/music/Album/02 Dua.flac"
        };
        let outside = if cfg!(windows) {
            r"C:\Music\Lain\03 Tiga.flac"
        } else {
            "/music/Lain/03 Tiga.flac"
        };
        assert!(scope.allows(std::path::Path::new(inside)));
        assert!(!scope.allows(std::path::Path::new(outside)));
    }

    #[test]
    fn every_field_the_editor_offers_is_one_the_library_can_hold() {
        for name in FIELDS {
            field_of(name).unwrap_or_else(|_| panic!("{name} should be a field"));
        }
        assert!(field_of("nonsense").is_err());
    }
}
