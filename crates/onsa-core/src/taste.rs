//! Suggestions from taste and mood (SPEC §15 M19): the For you page and
//! "Continue from this song". Everything is worked out here, on this
//! device, from what the library holds; nothing leaves the machine and no
//! trained model is involved (decision 2026-12-12, 2C and 6C).
//!
//! Every suggestion carries the one reason that weighed most, so the
//! interface can say why (5A). What the listener hid is never suggested,
//! and a "not this mood" also pushes away songs that sound like it (7B).

use std::collections::{HashMap, HashSet};

use onsa_library::{fold_artist, Heard, Mark, MarkKind, TasteTrack};
use serde::Serialize;

use crate::dto::TrackDto;

const DAY_MS: i64 = 86_400_000;
const HOUR_MS: i64 = 3_600_000;
/// Songs a shelf holds.
const SHELF: usize = 12;
/// Songs "Continue from this song" lines up.
const CONTINUE: usize = 20;
/// A favourite counts as long unheard after this many days.
const LONG_UNHEARD_DAYS: i64 = 30;
/// A song counts as new for this many days.
const NEW_DAYS: i64 = 60;
/// Measured songs needed before moods are drawn.
const MOODS_FROM: usize = 4;
/// Songs a mood needs to get a shelf.
const MOOD_SHELF_FROM: usize = 2;

/// The time now, and how far local time is behind UTC, in minutes (as
/// JavaScript's `getTimezoneOffset` gives it).
#[derive(Debug, Clone, Copy)]
pub struct Now {
    /// Milliseconds since 1970.
    pub ms: i64,
    /// UTC minus local time, in minutes.
    pub offset_minutes: i32,
}

impl Now {
    fn local(&self, ms: i64) -> i64 {
        ms - i64::from(self.offset_minutes) * 60_000
    }

    /// Hour of the day, 0–23, local time.
    fn hour(&self, ms: i64) -> i64 {
        self.local(ms).rem_euclid(DAY_MS) / HOUR_MS
    }

    /// Whether the day is a Saturday or Sunday, local time.
    fn weekend(&self, ms: i64) -> bool {
        // 1 January 1970 was a Thursday.
        let weekday = (self.local(ms).div_euclid(DAY_MS) + 3).rem_euclid(7);
        weekday >= 5
    }
}

/// The four corners of the mood map: calm or lively, dark or bright.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mood {
    /// Calm and dark.
    CalmDark,
    /// Calm and bright.
    CalmBright,
    /// Lively and dark.
    LivelyDark,
    /// Lively and bright.
    LivelyBright,
}

impl Mood {
    const ALL: [Mood; 4] = [
        Mood::CalmDark,
        Mood::CalmBright,
        Mood::LivelyDark,
        Mood::LivelyBright,
    ];

    /// The name kept in marks and sent to the interface.
    pub fn key(self) -> &'static str {
        match self {
            Self::CalmDark => "calm-dark",
            Self::CalmBright => "calm-bright",
            Self::LivelyDark => "lively-dark",
            Self::LivelyBright => "lively-bright",
        }
    }

    /// The mood a name stands for.
    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mood| mood.key() == key)
    }

    fn of(spot: &Spot) -> Self {
        match (spot.energy >= 0.5, spot.brightness >= 0.5) {
            (false, false) => Self::CalmDark,
            (false, true) => Self::CalmBright,
            (true, false) => Self::LivelyDark,
            (true, true) => Self::LivelyBright,
        }
    }
}

/// Why a song is suggested.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Reason {
    /// Often played around this hour.
    UsualHour {
        /// The hour, local time.
        hour: u32,
    },
    /// A favourite not heard for a while.
    LongUnheard {
        /// Plays so far.
        plays: u32,
        /// Days since last heard; `None` when never played but rated.
        days: Option<u32>,
    },
    /// New in the library and not played yet.
    NewUnplayed {
        /// Days in the library.
        days: u32,
    },
    /// Sits in this mood.
    InMood {
        /// Its tempo, when it has a beat.
        tempo: Option<u32>,
        /// Plays so far.
        plays: u32,
    },
    /// Often played right after the song.
    OftenAfter {
        /// How often.
        times: u32,
    },
    /// Same artist.
    SameArtist {
        /// The artist.
        artist: String,
    },
    /// Same album.
    SameAlbum {
        /// The album.
        album: String,
    },
    /// Same genre.
    SameGenre {
        /// The genre.
        genre: String,
    },
    /// Sounds alike.
    SoundsAlike {
        /// Its tempo, when it has a beat.
        tempo: Option<u32>,
    },
    /// Played often, nothing more particular to say.
    Liked {
        /// Plays so far.
        plays: u32,
    },
}

/// One suggestion.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    /// The song.
    pub track: TrackDto,
    /// Why.
    pub reason: Reason,
}

/// What a shelf of the For you page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ShelfKind {
    /// "Usually at this hour".
    UsualHour,
    /// "Favourites not heard for a while".
    LongUnheard,
    /// "New and not played yet".
    NewUnplayed,
    /// One mood.
    Mood,
}

/// One row of the For you page.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    /// What it is.
    pub kind: ShelfKind,
    /// The mood, for a mood shelf.
    pub mood: Option<&'static str>,
    /// The listener's name for the mood, once given.
    pub name: Option<String>,
    /// The songs.
    pub items: Vec<Suggestion>,
}

/// A correction, as the "Hidden" list shows it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HiddenItem {
    /// `track`, `artist` or `notMood`.
    pub kind: &'static str,
    /// The subject, as the mark keeps it; sent back to take it back.
    pub subject: String,
    /// A song's title or an artist's name, for showing.
    pub title: Option<String>,
    /// A song's file, for showing when it has no title.
    pub path: Option<String>,
    /// A song's artist.
    pub artist: Option<String>,
    /// For "not this mood": the mood.
    pub mood: Option<&'static str>,
    /// The mood's name, when given.
    pub mood_name: Option<String>,
}

/// The For you page.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForYou {
    /// The rows, in order; empty ones are left out.
    pub shelves: Vec<Shelf>,
    /// Songs measured so far.
    pub measured: usize,
    /// Songs in all.
    pub total: usize,
    /// Plays on record: few means the suggestions are still learning.
    pub plays: usize,
    /// What the listener hid.
    pub hidden: Vec<HiddenItem>,
}

/// Where a song sits among the library's songs, each measure as a share
/// from 0 (lowest in the library) to 1 (highest).
#[derive(Debug, Clone, Copy)]
struct Spot {
    loudness: f64,
    tempo: f64,
    brightness: f64,
    dynamics: f64,
    /// Calm (0) to lively (1).
    energy: f64,
}

impl Spot {
    fn distance2(&self, other: &Spot) -> f64 {
        (self.loudness - other.loudness).powi(2)
            + (self.tempo - other.tempo).powi(2)
            + (self.brightness - other.brightness).powi(2)
            + 0.5 * (self.dynamics - other.dynamics).powi(2)
    }
}

/// Everything suggestions are made from.
pub struct Taste {
    tracks: Vec<TasteTrack>,
    plays: Vec<Heard>,
    marks: Vec<Mark>,
    spots: HashMap<i64, Spot>,
    hidden: HashSet<i64>,
}

/// Each value's share of the values below it, ties sharing.
fn ranks(mut values: Vec<(i64, f64)>) -> HashMap<i64, f64> {
    values.sort_by(|a, b| a.1.total_cmp(&b.1));
    let last = values.len().saturating_sub(1).max(1) as f64;
    let mut ranked = HashMap::new();
    let mut start = 0;
    while start < values.len() {
        let mut end = start;
        while end + 1 < values.len() && values[end + 1].1 == values[start].1 {
            end += 1;
        }
        let share = (start + end) as f64 / 2.0 / last;
        for (id, _) in &values[start..=end] {
            ranked.insert(*id, share);
        }
        start = end + 1;
    }
    ranked
}

fn days(ms: i64) -> u32 {
    u32::try_from((ms / DAY_MS).max(0)).unwrap_or(u32::MAX)
}

fn folded(text: &Option<String>) -> Option<String> {
    text.as_deref()
        .map(fold_artist)
        .filter(|text| !text.is_empty())
}

fn tempo(track: &TasteTrack) -> Option<u32> {
    track
        .features
        .and_then(|features| features.tempo_bpm)
        .map(|bpm| bpm.round() as u32)
}

/// How much the listener seems to like a song: plays and rating up,
/// skips down. Zero for a song nobody has touched.
fn liking(track: &TasteTrack) -> f64 {
    let plays = f64::from(track.stats.play_count);
    let skips = f64::from(track.stats.skip_count);
    let rating = match track.stats.rating {
        0 => 0.0,
        stars => (f64::from(stars) - 2.5) * 0.5,
    };
    (1.0 + plays).ln() + rating - 2.0 * skips / (plays + skips + 1.0)
}

impl Taste {
    /// Prepares the songs, their history and the corrections.
    pub fn new(tracks: Vec<TasteTrack>, plays: Vec<Heard>, marks: Vec<Mark>) -> Self {
        let measured = |pick: fn(&onsa_library::Features) -> Option<f64>| {
            ranks(
                tracks
                    .iter()
                    .filter_map(|track| Some((track.row.id, pick(track.features.as_ref()?)?)))
                    .collect(),
            )
        };
        let loudness = measured(|f| Some(f.loudness_db));
        let tempos = measured(|f| f.tempo_bpm);
        let brightness = measured(|f| Some(f.brightness_hz));
        let dynamics = measured(|f| Some(f.dynamics_db));
        let mut spots = HashMap::new();
        if loudness.len() >= MOODS_FROM {
            for (id, loud) in &loudness {
                let tempo = tempos.get(id).copied().unwrap_or(0.5);
                spots.insert(
                    *id,
                    Spot {
                        loudness: *loud,
                        tempo,
                        brightness: brightness.get(id).copied().unwrap_or(0.5),
                        dynamics: dynamics.get(id).copied().unwrap_or(0.5),
                        energy: 0.6 * loud + 0.4 * tempo,
                    },
                );
            }
        }

        let active = |kind: MarkKind| {
            marks
                .iter()
                .filter(move |mark| mark.active && mark.kind == kind)
                .map(|mark| mark.subject.clone())
        };
        let hidden_tracks: HashSet<i64> = active(MarkKind::Track)
            .filter_map(|subject| subject.parse().ok())
            .collect();
        let hidden_artists: HashSet<String> = active(MarkKind::Artist).collect();
        let hidden = tracks
            .iter()
            .filter(|track| {
                hidden_tracks.contains(&track.row.id)
                    || folded(&track.row.artist).is_some_and(|a| hidden_artists.contains(&a))
            })
            .map(|track| track.row.id)
            .collect();
        Self {
            tracks,
            plays,
            marks,
            spots,
            hidden,
        }
    }

    fn open(&self) -> impl Iterator<Item = &TasteTrack> {
        self.tracks
            .iter()
            .filter(|track| !self.hidden.contains(&track.row.id))
    }

    fn mood_names(&self) -> HashMap<String, String> {
        self.marks
            .iter()
            .filter(|mark| mark.active && mark.kind == MarkKind::MoodName)
            .filter_map(|mark| Some((mark.subject.clone(), mark.value.clone()?)))
            .collect()
    }

    /// The For you page at `now`.
    pub fn for_you(&self, now: Now) -> ForYou {
        let mut shelves = Vec::new();
        let mut push =
            |kind, mood: Option<Mood>, name: Option<String>, mut items: Vec<(f64, Suggestion)>| {
                items.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.track.id.cmp(&b.1.track.id)));
                items.truncate(SHELF);
                if !items.is_empty() {
                    shelves.push(Shelf {
                        kind,
                        mood: mood.map(Mood::key),
                        name,
                        items: items.into_iter().map(|(_, item)| item).collect(),
                    });
                }
            };
        push(ShelfKind::UsualHour, None, None, self.usual_hour(now));
        push(ShelfKind::LongUnheard, None, None, self.long_unheard(now));
        push(ShelfKind::NewUnplayed, None, None, self.new_unplayed(now));
        let names = self.mood_names();
        for mood in Mood::ALL {
            let items = self.in_mood(mood);
            if items.len() >= MOOD_SHELF_FROM {
                push(
                    ShelfKind::Mood,
                    Some(mood),
                    names.get(mood.key()).cloned(),
                    items,
                );
            }
        }
        ForYou {
            shelves,
            measured: self
                .tracks
                .iter()
                .filter(|track| track.features.is_some())
                .count(),
            total: self.tracks.len(),
            plays: self.plays.len(),
            hidden: self.hidden_items(),
        }
    }

    fn suggest(track: &TasteTrack, reason: Reason) -> Suggestion {
        Suggestion {
            track: TrackDto::from(&track.row),
            reason,
        }
    }

    fn usual_hour(&self, now: Now) -> Vec<(f64, Suggestion)> {
        let hour = now.hour(now.ms);
        let weekend = now.weekend(now.ms);
        let mut weight: HashMap<i64, f64> = HashMap::new();
        for play in &self.plays {
            let apart = (now.hour(play.at) - hour).rem_euclid(24);
            if apart.min(24 - apart) <= 1 {
                let same_days = now.weekend(play.at) == weekend;
                *weight.entry(play.track_id).or_default() += if same_days { 1.0 } else { 0.5 };
            }
        }
        self.open()
            .filter(|track| {
                weight.get(&track.row.id).copied().unwrap_or(0.0) >= 2.0
                    // Not what was just heard.
                    && track
                        .stats
                        .last_played
                        .is_none_or(|last| now.ms - last > 3 * HOUR_MS)
            })
            .map(|track| {
                let score = weight[&track.row.id] + 0.1 * liking(track);
                let hour = u32::try_from(hour).unwrap_or(0);
                (score, Self::suggest(track, Reason::UsualHour { hour }))
            })
            .collect()
    }

    fn long_unheard(&self, now: Now) -> Vec<(f64, Suggestion)> {
        self.open()
            .filter_map(|track| {
                let stats = track.stats;
                if stats.play_count < 3 && stats.rating < 4 {
                    return None;
                }
                let apart = stats.last_played.map(|last| now.ms - last);
                if apart.is_some_and(|apart| apart < LONG_UNHEARD_DAYS * DAY_MS) {
                    return None;
                }
                let away = apart.map_or(1.0, |apart| {
                    (apart as f64 / (LONG_UNHEARD_DAYS * DAY_MS) as f64).ln()
                });
                let reason = Reason::LongUnheard {
                    plays: stats.play_count,
                    days: apart.map(days),
                };
                Some((liking(track) + away, Self::suggest(track, reason)))
            })
            .collect()
    }

    fn new_unplayed(&self, now: Now) -> Vec<(f64, Suggestion)> {
        let newest = self.open().map(|track| track.added_at).max().unwrap_or(0);
        self.open()
            .filter(|track| {
                track.stats.play_count == 0
                    && track.stats.skip_count == 0
                    // New to the library, or the library itself is new.
                    && (now.ms - track.added_at < NEW_DAYS * DAY_MS
                        || newest - track.added_at < NEW_DAYS * DAY_MS)
            })
            .map(|track| {
                let reason = Reason::NewUnplayed {
                    days: days(now.ms - track.added_at),
                };
                (track.added_at as f64, Self::suggest(track, reason))
            })
            .collect()
    }

    fn in_mood(&self, mood: Mood) -> Vec<(f64, Suggestion)> {
        let suffix = format!(":{}", mood.key());
        let refused: Vec<(i64, Spot)> = self
            .marks
            .iter()
            .filter(|mark| mark.active && mark.kind == MarkKind::NotMood)
            .filter_map(|mark| mark.subject.strip_suffix(&suffix)?.parse::<i64>().ok())
            .filter_map(|id| Some((id, *self.spots.get(&id)?)))
            .collect();
        self.open()
            .filter_map(|track| {
                let spot = self.spots.get(&track.row.id)?;
                if Mood::of(spot) != mood || refused.iter().any(|(id, _)| *id == track.row.id) {
                    return None;
                }
                // Deep in its corner says more about the mood than the edge.
                let depth = (spot.energy - 0.5).abs() + (spot.brightness - 0.5).abs();
                // Songs that sound like ones the listener took out of this
                // mood are pushed away too.
                let pushed: f64 = refused
                    .iter()
                    .map(|(_, other)| 2.0 * (-spot.distance2(other) / 0.05).exp())
                    .sum();
                let reason = Reason::InMood {
                    tempo: tempo(track),
                    plays: track.stats.play_count,
                };
                Some((liking(track) + depth - pushed, Self::suggest(track, reason)))
            })
            .collect()
    }

    fn hidden_items(&self) -> Vec<HiddenItem> {
        let by_id: HashMap<i64, &TasteTrack> = self
            .tracks
            .iter()
            .map(|track| (track.row.id, track))
            .collect();
        let names = self.mood_names();
        self.marks
            .iter()
            .filter(|mark| mark.active)
            .filter_map(|mark| {
                let song = |id: &str| id.parse::<i64>().ok().and_then(|id| by_id.get(&id));
                Some(match mark.kind {
                    MarkKind::Track => {
                        let track = song(&mark.subject);
                        HiddenItem {
                            kind: "track",
                            subject: mark.subject.clone(),
                            title: track.and_then(|t| t.row.title.clone()),
                            path: track.map(|t| t.row.path.clone()),
                            artist: track.and_then(|t| t.row.artist.clone()),
                            mood: None,
                            mood_name: None,
                        }
                    }
                    MarkKind::Artist => HiddenItem {
                        kind: "artist",
                        subject: mark.subject.clone(),
                        title: Some(mark.subject.clone()),
                        path: None,
                        artist: None,
                        mood: None,
                        mood_name: None,
                    },
                    MarkKind::NotMood => {
                        let (id, key) = mark.subject.split_once(':')?;
                        let mood = Mood::parse(key)?;
                        let track = song(id);
                        HiddenItem {
                            kind: "notMood",
                            subject: mark.subject.clone(),
                            title: track.and_then(|t| t.row.title.clone()),
                            path: track.map(|t| t.row.path.clone()),
                            artist: track.and_then(|t| t.row.artist.clone()),
                            mood: Some(mood.key()),
                            mood_name: names.get(mood.key()).cloned(),
                        }
                    }
                    MarkKind::MoodName => return None,
                })
            })
            .collect()
    }

    /// Songs to play after `seed`, best first.
    pub fn continue_from(&self, seed: i64) -> Vec<Suggestion> {
        let Some(first) = self.tracks.iter().find(|track| track.row.id == seed) else {
            return Vec::new();
        };
        // What was played right after it before.
        let gap = first.row.duration_ms.unwrap_or(5 * 60_000) + 10 * 60_000;
        let mut after: HashMap<i64, u32> = HashMap::new();
        for pair in self.plays.windows(2) {
            if pair[0].track_id == seed
                && pair[1].track_id != seed
                && pair[1].at - pair[0].at <= gap
            {
                *after.entry(pair[1].track_id).or_default() += 1;
            }
        }
        let artist = folded(&first.row.artist);
        let album = folded(&first.row.album);
        let genre = folded(&first.row.genre);
        let spot = self.spots.get(&seed);

        let mut scored: Vec<(f64, Suggestion)> = self
            .open()
            .filter(|track| track.row.id != seed)
            .map(|track| {
                let times = after.get(&track.row.id).copied().unwrap_or(0);
                let same = |mine: &Option<String>, theirs: &Option<String>| {
                    mine.is_some() && *mine == folded(theirs)
                };
                let mut parts = vec![
                    (
                        2.0 * (1.0 + f64::from(times)).ln(),
                        Reason::OftenAfter { times },
                    ),
                    (
                        if same(&artist, &track.row.artist) {
                            1.0
                        } else {
                            0.0
                        },
                        Reason::SameArtist {
                            artist: track.row.artist.clone().unwrap_or_default(),
                        },
                    ),
                    (
                        if same(&album, &track.row.album) {
                            0.8
                        } else {
                            0.0
                        },
                        Reason::SameAlbum {
                            album: track.row.album.clone().unwrap_or_default(),
                        },
                    ),
                    (
                        if same(&genre, &track.row.genre) {
                            0.5
                        } else {
                            0.0
                        },
                        Reason::SameGenre {
                            genre: track.row.genre.clone().unwrap_or_default(),
                        },
                    ),
                ];
                if let (Some(mine), Some(theirs)) = (spot, self.spots.get(&track.row.id)) {
                    parts.push((
                        1.5 * (-mine.distance2(theirs) / 0.15).exp(),
                        Reason::SoundsAlike {
                            tempo: tempo(track),
                        },
                    ));
                }
                let total: f64 =
                    parts.iter().map(|(weight, _)| weight).sum::<f64>() + 0.3 * liking(track);
                let reason = parts
                    .into_iter()
                    .filter(|(weight, _)| *weight >= 0.2)
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .map_or(
                        Reason::Liked {
                            plays: track.stats.play_count,
                        },
                        |(_, reason)| reason,
                    );
                (total, Self::suggest(track, reason))
            })
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.track.id.cmp(&b.1.track.id)));
        scored.truncate(CONTINUE);
        scored.into_iter().map(|(_, item)| item).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use onsa_library::{Features, TrackRow, TrackStats};

    const NOW: i64 = 1_800_000_000_000;

    fn song(id: i64, artist: &str, genre: &str, added_days_ago: i64) -> TasteTrack {
        TasteTrack {
            row: TrackRow {
                id,
                path: format!("/music/{id}.flac"),
                title: Some(format!("Song {id}")),
                artist: Some(artist.into()),
                album: Some(format!("Album of {artist}")),
                album_artist: None,
                track_number: None,
                disc_number: None,
                year: None,
                genre: Some(genre.into()),
                duration_ms: Some(200_000),
                album_id: None,
                cover_id: None,
                status: "ok".into(),
                codec: None,
                sample_rate: None,
                bit_depth: None,
                channels: None,
                thumb_id: None,
                video: None,
            },
            added_at: NOW - added_days_ago * DAY_MS,
            stats: TrackStats::default(),
            features: None,
        }
    }

    fn sounding(mut track: TasteTrack, loud: f64, bpm: f64, bright: f64) -> TasteTrack {
        track.features = Some(Features {
            tempo_bpm: Some(bpm),
            loudness_db: loud,
            brightness_hz: bright,
            dynamics_db: 6.0,
        });
        track
    }

    fn mark(kind: MarkKind, subject: &str, value: Option<&str>) -> Mark {
        Mark {
            kind,
            subject: subject.into(),
            value: value.map(Into::into),
            active: true,
            changed_at: NOW,
        }
    }

    fn now() -> Now {
        Now {
            ms: NOW,
            offset_minutes: -420,
        }
    }

    fn ids(items: &[Suggestion]) -> Vec<i64> {
        items.iter().map(|item| item.track.id).collect()
    }

    fn shelf(page: &ForYou, kind: ShelfKind) -> Option<&Shelf> {
        page.shelves.iter().find(|shelf| shelf.kind == kind)
    }

    #[test]
    fn a_new_library_still_gets_suggestions() {
        let tracks = (1..=5).map(|id| song(id, "A", "Pop", 1)).collect();
        let page = Taste::new(tracks, Vec::new(), Vec::new()).for_you(now());
        let new = shelf(&page, ShelfKind::NewUnplayed).expect("new songs");
        assert_eq!(new.items.len(), 5);
        assert_eq!(new.items[0].reason, Reason::NewUnplayed { days: 1 });
        assert_eq!(page.plays, 0);
    }

    #[test]
    fn the_usual_hour_and_old_favourites_are_found() {
        let mut usual = song(1, "A", "Pop", 400);
        usual.stats = TrackStats {
            play_count: 3,
            skip_count: 0,
            last_played: Some(NOW - 2 * DAY_MS),
            rating: 0,
        };
        let mut old = song(2, "B", "Jazz", 400);
        old.stats = TrackStats {
            play_count: 9,
            skip_count: 0,
            last_played: Some(NOW - 90 * DAY_MS),
            rating: 5,
        };
        let plays = (1..=3)
            .map(|day| Heard {
                track_id: 1,
                at: NOW - day * 7 * DAY_MS + 20 * 60_000,
                listened_ms: 200_000,
            })
            .collect();
        let page = Taste::new(vec![usual, old], plays, Vec::new()).for_you(now());
        let usual = shelf(&page, ShelfKind::UsualHour).expect("usual hour");
        assert_eq!(ids(&usual.items), [1]);
        let hour = now().hour(NOW) as u32;
        assert_eq!(usual.items[0].reason, Reason::UsualHour { hour });
        let old = shelf(&page, ShelfKind::LongUnheard).expect("old favourites");
        assert_eq!(ids(&old.items), [2]);
        assert_eq!(
            old.items[0].reason,
            Reason::LongUnheard {
                plays: 9,
                days: Some(90)
            }
        );
    }

    #[test]
    fn moods_have_neutral_names_until_named_and_learn_from_corrections() {
        let tracks: Vec<TasteTrack> = (1..=8)
            .map(|id| {
                let step = id as f64;
                sounding(
                    song(id, "A", "Pop", 400),
                    -32.0 + step,
                    60.0 + 10.0 * step,
                    200.0 * step,
                )
            })
            .collect();
        let page = Taste::new(tracks.clone(), Vec::new(), Vec::new()).for_you(now());
        let calm = page
            .shelves
            .iter()
            .find(|shelf| shelf.mood == Some("calm-dark"))
            .expect("calm and dark");
        assert_eq!(calm.name, None);
        assert_eq!(ids(&calm.items), [1, 2, 3, 4]);
        assert!(page
            .shelves
            .iter()
            .any(|shelf| shelf.mood == Some("lively-bright")));

        let marks = vec![
            mark(MarkKind::MoodName, "calm-dark", Some("Malam")),
            mark(MarkKind::NotMood, "1:calm-dark", None),
        ];
        let page = Taste::new(tracks, Vec::new(), marks).for_you(now());
        let calm = page
            .shelves
            .iter()
            .find(|shelf| shelf.mood == Some("calm-dark"))
            .expect("calm and dark");
        assert_eq!(calm.name.as_deref(), Some("Malam"));
        // Gone, and the song that sounds most like it comes last now.
        assert_eq!(ids(&calm.items), [3, 4, 2]);
        assert_eq!(page.hidden.len(), 1);
        assert_eq!(page.hidden[0].mood_name.as_deref(), Some("Malam"));
    }

    #[test]
    fn hidden_songs_and_artists_are_never_suggested() {
        let tracks = (1..=4)
            .map(|id| song(id, if id <= 2 { "A" } else { "B" }, "Pop", 1))
            .collect();
        let marks = vec![
            mark(MarkKind::Track, "3", None),
            mark(MarkKind::Artist, "a", None),
        ];
        let taste = Taste::new(tracks, Vec::new(), marks);
        let page = taste.for_you(now());
        let new = shelf(&page, ShelfKind::NewUnplayed).expect("new songs");
        assert_eq!(ids(&new.items), [4]);
        assert_eq!(ids(&taste.continue_from(4)), Vec::<i64>::new());
        assert_eq!(page.hidden.len(), 2);
    }

    #[test]
    fn continuing_follows_habit_then_artist_then_sound() {
        let tracks = vec![
            sounding(song(1, "A", "Rock", 10), -10.0, 120.0, 2_000.0),
            sounding(song(2, "Z", "Jazz", 10), -30.0, 70.0, 300.0),
            sounding(song(3, "A", "Folk", 10), -30.0, 70.0, 300.0),
            sounding(song(4, "C", "Pop", 10), -10.5, 121.0, 2_050.0),
            sounding(song(5, "D", "Rock", 10), -25.0, 80.0, 500.0),
        ];
        let plays = (0..3)
            .flat_map(|n| {
                let at = NOW - (n + 1) * DAY_MS;
                [
                    Heard {
                        track_id: 1,
                        at,
                        listened_ms: 200_000,
                    },
                    Heard {
                        track_id: 2,
                        at: at + 200_000,
                        listened_ms: 200_000,
                    },
                ]
            })
            .collect();
        let next = Taste::new(tracks, plays, Vec::new()).continue_from(1);
        assert_eq!(ids(&next)[..2], [2, 3]);
        assert_eq!(next[0].reason, Reason::OftenAfter { times: 3 });
        assert_eq!(next[1].reason, Reason::SameArtist { artist: "A".into() });
        let alike = next.iter().find(|item| item.track.id == 4).expect("4");
        assert_eq!(alike.reason, Reason::SoundsAlike { tempo: Some(121) });
        let rock = next.iter().find(|item| item.track.id == 5).expect("5");
        assert_eq!(
            rock.reason,
            Reason::SameGenre {
                genre: "Rock".into()
            }
        );
    }
}
