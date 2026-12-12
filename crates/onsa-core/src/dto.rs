//! The shapes the interface receives that onsa-core builds itself: a track
//! as listed, and an entry of the play queue (SPEC §2).

use onsa_library::TrackRow;
use serde::Serialize;

/// A track as listed.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackDto {
    /// Track id.
    pub id: i64,
    /// Path of the file.
    pub path: String,
    /// Title.
    pub title: Option<String>,
    /// Artist.
    pub artist: Option<String>,
    /// Album.
    pub album: Option<String>,
    /// Album artist.
    pub album_artist: Option<String>,
    /// Track number.
    pub track_number: Option<u32>,
    /// Disc number.
    pub disc_number: Option<u32>,
    /// Year.
    pub year: Option<i32>,
    /// Genre.
    pub genre: Option<String>,
    /// Length in milliseconds.
    pub duration_ms: Option<i64>,
    /// Album id.
    pub album_id: Option<i64>,
    /// Cover id.
    pub cover_id: Option<i64>,
    /// `ok`, `missing` or `failed`.
    pub status: String,
    /// The 16:9 thumbnail, served like a cover (SPEC M18).
    pub thumb_id: Option<i64>,
    /// Whether the song has a video to show (SPEC M18).
    pub has_video: bool,
}

impl From<&TrackRow> for TrackDto {
    fn from(row: &TrackRow) -> Self {
        Self {
            id: row.id,
            path: row.path.clone(),
            title: row.title.clone(),
            artist: row.artist.clone(),
            album: row.album.clone(),
            album_artist: row.album_artist.clone(),
            track_number: row.track_number,
            disc_number: row.disc_number,
            year: row.year,
            genre: row.genre.clone(),
            duration_ms: row.duration_ms,
            album_id: row.album_id,
            cover_id: row.cover_id,
            status: row.status.clone(),
            thumb_id: row.thumb_id,
            has_video: row.video.is_some(),
        }
    }
}

/// One entry of the play queue: the track, and what tells this entry apart
/// from another entry of the same track.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueEntryDto {
    /// Identity of the entry, stable while it sits in the queue.
    pub entry_id: u64,
    /// The track it plays.
    pub track: TrackDto,
}
