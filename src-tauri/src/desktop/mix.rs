//! Download suggestions from YouTube's Mix of the listener's favourites (M20).
//!
//! Nothing here touches the internet unless the listener turned it on and
//! pressed the button: there is no search in the background. A "not a bot"
//! check stops every search at once and pauses Mix for an hour; Onsa never
//! signs in or reads a browser's cookies to get past it (DECISIONS
//! 2026-12-14, M20 6–12).

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::downloads::{ProbeTrouble, Queue};
use super::ytdlp;
use crate::error::ErrorCode;
use crate::programs;
use crate::settings::MixPrefs;

/// Where the Mix setting is kept.
const MIX_KEY: &str = "downloads.mix";
/// The most entries read from one Mix.
const MOST_PER_MIX: usize = 25;
/// How many favourites a search starts from by default.
const SEEDS: usize = 5;
/// How far back "favourite" looks.
const FAVOURITE_DAYS: i64 = 90;
/// How long Mix rests after a "not a bot" check.
const PAUSE_MS: i64 = 60 * 60 * 1000;
/// The wait between two Mixes, so a search is not a burst.
const BETWEEN: Duration = Duration::from_secs(2);
/// Shorter than this is a clip, longer a compilation.
const SHORTEST: f64 = 60.0;
const LONGEST: f64 = 600.0;

/// What the last search found, kept for this run of Onsa.
#[derive(Default)]
pub struct Mixes {
    found: Mutex<Vec<MixGroup>>,
    searching: AtomicBool,
}

/// The suggestions that came from one song.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixGroup {
    /// The song they came from.
    pub seed_id: i64,
    /// What to call it.
    pub seed: String,
    /// The suggestions, in the Mix's order.
    pub entries: Vec<MixEntry>,
}

/// One suggestion.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixEntry {
    /// The site's id for it.
    pub id: String,
    /// What would be downloaded.
    pub url: String,
    /// Its title, as the site gives it.
    pub title: String,
    /// The channel that uploaded it.
    pub channel: Option<String>,
    /// How long it is.
    pub seconds: Option<f64>,
}

/// Mix as the window sees it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MixDto {
    /// Whether Onsa may ask YouTube.
    pub on: bool,
    /// Until when (Unix ms) it may not, after a "not a bot" check.
    pub paused_until: Option<i64>,
    /// Whether a search is going.
    pub searching: bool,
    /// What the last search found, less what has since been taken or
    /// ignored.
    pub groups: Vec<MixGroup>,
}

fn prefs(app: &AppHandle) -> MixPrefs {
    let library = app.state::<crate::library::LibraryService>();
    library
        .read(|library| Ok(crate::settings::load::<MixPrefs>(library, MIX_KEY)))
        .unwrap_or_default()
}

fn save(app: &AppHandle, prefs: &MixPrefs) -> Result<(), ErrorCode> {
    let library = app.state::<crate::library::LibraryService>();
    library.read(|library| crate::settings::save(library, MIX_KEY, prefs))
}

fn now_ms() -> i64 {
    onsa_core::listening::now_ms()
}

/// The site id in a YouTube address, when it is one.
pub fn youtube_id(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_ascii_lowercase();
    let id = if host == "youtu.be" {
        path.split(['?', '#', '/']).next()
    } else if matches!(
        host.as_str(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com"
    ) {
        if let Some(short) = path.strip_prefix("shorts/") {
            short.split(['?', '#', '/']).next()
        } else {
            path.strip_prefix("watch?")
                .or_else(|| path.split_once("watch?").map(|(_, query)| query))
                .and_then(|query| {
                    query
                        .split(['&', '#'])
                        .find_map(|pair| pair.strip_prefix("v="))
                })
        }
    } else {
        None
    }?;
    let fits = id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    fits.then(|| id.to_string())
}

/// What is already had or not wanted: ids in the library's file names, in
/// the download queue, and on the ignore list (M20 9).
fn taken(app: &AppHandle, prefs: &MixPrefs) -> HashSet<String> {
    let library = app.state::<crate::library::LibraryService>();
    let mut taken = library
        .read(|library| library.known_video_ids())
        .unwrap_or_default();
    let stored = library
        .read(|library| library.queued_downloads())
        .unwrap_or_default();
    let queued = app.state::<Arc<Queue>>().urls();
    taken.extend(
        stored
            .iter()
            .map(|row| row.url.as_str())
            .chain(queued.iter().map(String::as_str))
            .filter_map(youtube_id),
    );
    taken.extend(prefs.ignored.iter().cloned());
    taken
}

/// Reads one Mix and keeps what fits (M20 10): not the song itself, not a
/// stream, between one and ten minutes, not taken, not already suggested.
fn read_mix(
    printed: &str,
    seed: &str,
    taken: &HashSet<String>,
    seen: &mut HashSet<String>,
) -> Vec<MixEntry> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(printed) else {
        return Vec::new();
    };
    let Some(entries) = answer.get("entries").and_then(|list| list.as_array()) else {
        return Vec::new();
    };
    let text = |value: &serde_json::Value, key: &str| {
        value
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string)
    };
    let mut kept = Vec::new();
    for entry in entries.iter().take(MOST_PER_MIX) {
        let Some(id) = text(entry, "id") else {
            continue;
        };
        let live = text(entry, "live_status").is_some_and(|status| {
            matches!(status.as_str(), "is_live" | "is_upcoming" | "was_live")
        });
        let seconds = entry.get("duration").and_then(serde_json::Value::as_f64);
        let length_fits = seconds.is_some_and(|s| (SHORTEST..=LONGEST).contains(&s));
        if id == seed || live || !length_fits || taken.contains(&id) || !seen.insert(id.clone()) {
            continue;
        }
        kept.push(MixEntry {
            url: format!("https://www.youtube.com/watch?v={id}"),
            title: text(entry, "title").unwrap_or_else(|| id.clone()),
            channel: text(entry, "channel").or_else(|| text(entry, "uploader")),
            seconds,
            id,
        });
    }
    kept
}

/// Mix as it stands, with what was taken since the search left out.
fn state(app: &AppHandle) -> MixDto {
    let prefs = prefs(app);
    let mixes = app.state::<Mixes>();
    let groups = if prefs.on {
        let taken = taken(app, &prefs);
        let found = mixes.found.lock().unwrap_or_else(|e| e.into_inner());
        found
            .iter()
            .map(|group| MixGroup {
                entries: group
                    .entries
                    .iter()
                    .filter(|entry| !taken.contains(&entry.id))
                    .cloned()
                    .collect(),
                ..group.clone()
            })
            .filter(|group| !group.entries.is_empty())
            .collect()
    } else {
        Vec::new()
    };
    MixDto {
        on: prefs.on,
        paused_until: (prefs.paused_until > now_ms()).then_some(prefs.paused_until),
        searching: mixes.searching.load(Ordering::SeqCst),
        groups,
    }
}

/// Mix as it stands.
#[tauri::command]
pub fn mix_state(app: AppHandle) -> MixDto {
    state(&app)
}

/// Turns Mix on or off. Off forgets what was found.
#[tauri::command]
pub fn mix_set_on(app: AppHandle, on: bool) -> Result<MixDto, ErrorCode> {
    let mut stored = prefs(&app);
    stored.on = on;
    save(&app, &stored)?;
    if !on {
        app.state::<Mixes>()
            .found
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
    tracing::info!(on, "Mix suggestions");
    Ok(state(&app))
}

/// Never suggests these again.
#[tauri::command]
pub fn mix_ignore(app: AppHandle, ids: Vec<String>) -> Result<MixDto, ErrorCode> {
    let mut stored = prefs(&app);
    for id in ids {
        if !stored.ignored.contains(&id) {
            stored.ignored.push(id);
        }
    }
    save(&app, &stored)?;
    Ok(state(&app))
}

fn trouble(code: &str) -> ProbeTrouble {
    ProbeTrouble {
        code: code.to_string(),
        said: None,
    }
}

/// Asks YouTube for the Mix of the given songs, or of the favourites when
/// none are given. Only songs whose tags say they came from YouTube count.
#[tauri::command]
pub async fn mix_search(
    app: AppHandle,
    track_ids: Option<Vec<i64>>,
) -> Result<MixDto, ProbeTrouble> {
    let stored = prefs(&app);
    if !stored.on {
        return Err(trouble("mixOff"));
    }
    if stored.paused_until > now_ms() {
        return Err(trouble("notABot"));
    }
    if app.state::<Mixes>().searching.swap(true, Ordering::SeqCst) {
        return Err(trouble("busy"));
    }
    let handle = app.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || search(&handle, track_ids))
        .await
        .unwrap_or_else(|_| Err(trouble("cannotRun")));
    app.state::<Mixes>()
        .searching
        .store(false, Ordering::SeqCst);
    outcome.map(|()| state(&app))
}

fn search(app: &AppHandle, track_ids: Option<Vec<i64>>) -> Result<(), ProbeTrouble> {
    let programs = programs::programs(app).map_err(|_| trouble("cannotRun"))?;
    let library = app.state::<crate::library::LibraryService>();
    let chosen = track_ids.is_some();
    let candidates = match track_ids {
        Some(ids) => ids
            .into_iter()
            .filter_map(|id| library.read(|library| library.mix_seed(id)).ok().flatten())
            .collect(),
        None => library
            .read(|library| library.mix_seeds(now_ms() - FAVOURITE_DAYS * 86_400_000, 200))
            .unwrap_or_default(),
    };
    // Reading tags is slow on a large library, so only as many as needed.
    let seeds: Vec<(onsa_library::MixSeed, String)> = candidates
        .into_iter()
        .filter_map(|seed| {
            let url = onsa_library::tags::source_url(Path::new(&seed.path))?;
            Some((seed, youtube_id(&url)?))
        })
        .take(SEEDS)
        .collect();
    if seeds.is_empty() {
        return Err(trouble(if chosen { "mixNoSource" } else { "mixNoSeeds" }));
    }

    let mut taken = taken(app, &prefs(app));
    let mut seen = HashSet::new();
    let mut groups = Vec::new();
    let mut last_trouble = None;
    for (index, (seed, id)) in seeds.iter().enumerate() {
        if index > 0 {
            std::thread::sleep(BETWEEN);
        }
        // The songs already chosen as seeds are not suggestions either.
        taken.extend(seeds.iter().map(|(_, id)| id.clone()));
        match ytdlp::mix(&programs, id, MOST_PER_MIX) {
            Ok(printed) => {
                let entries = read_mix(&printed, id, &taken, &mut seen);
                tracing::info!(seed = seed.id, kept = entries.len(), "a Mix was read");
                groups.push(MixGroup {
                    seed_id: seed.id,
                    seed: seed.label.clone(),
                    entries,
                });
            }
            Err(why) if why.code == "notABot" => {
                // Every search stops, and Mix rests (M20 11).
                let mut stored = prefs(app);
                stored.paused_until = now_ms() + PAUSE_MS;
                let _ = save(app, &stored);
                tracing::warn!("YouTube asked for a \"not a bot\" check; Mix rests for an hour");
                keep(app, groups, chosen);
                return Err(ProbeTrouble {
                    code: why.code,
                    said: why.said,
                });
            }
            Err(why) => {
                tracing::info!(code = why.code, "a Mix could not be read");
                last_trouble = Some(ProbeTrouble {
                    code: why.code,
                    said: why.said,
                });
            }
        }
    }
    if groups.is_empty() {
        if let Some(trouble) = last_trouble {
            return Err(trouble);
        }
    }
    keep(app, groups, chosen);
    Ok(())
}

/// Keeps what a search found: all of it in place of the last search, or,
/// for songs the listener picked, in front of what was there.
fn keep(app: &AppHandle, groups: Vec<MixGroup>, chosen: bool) {
    let mixes = app.state::<Mixes>();
    let mut found = mixes.found.lock().unwrap_or_else(|e| e.into_inner());
    if chosen {
        found.retain(|old| !groups.iter().any(|new| new.seed_id == old.seed_id));
        let rest = std::mem::take(&mut *found);
        *found = groups;
        found.extend(rest);
    } else {
        *found = groups;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_addresses_give_their_id() {
        for url in [
            "https://www.youtube.com/watch?v=ZRtdQ81jPUQ",
            "https://youtube.com/watch?feature=share&v=ZRtdQ81jPUQ&list=RDx",
            "https://music.youtube.com/watch?v=ZRtdQ81jPUQ",
            "https://youtu.be/ZRtdQ81jPUQ?t=10",
            "https://m.youtube.com/shorts/ZRtdQ81jPUQ",
        ] {
            assert_eq!(youtube_id(url).as_deref(), Some("ZRtdQ81jPUQ"), "{url}");
        }
        for url in [
            "https://example.com/watch?v=ZRtdQ81jPUQ",
            "https://www.youtube.com/playlist?list=PLx",
            "https://www.youtube.com/watch?v=short",
            "file:///C:/song.flac",
        ] {
            assert_eq!(youtube_id(url), None, "{url}");
        }
    }

    #[test]
    fn a_mix_keeps_only_songs_that_fit() {
        let printed = r#"{"entries": [
            {"id": "seedseedsee", "title": "The seed", "duration": 200},
            {"id": "aaaaaaaaaaa", "title": "Kept", "channel": "Ch", "duration": 230},
            {"id": "bbbbbbbbbbb", "title": "A clip", "duration": 40},
            {"id": "ccccccccccc", "title": "A compilation", "duration": 3600},
            {"id": "ddddddddddd", "title": "Live now", "duration": 200, "live_status": "is_live"},
            {"id": "eeeeeeeeeee", "title": "Have it", "duration": 200},
            {"id": "fffffffffff", "title": "No length"},
            {"id": "ggggggggggg", "title": "Also kept", "uploader": "Up", "duration": 61}
        ]}"#;
        let taken: HashSet<String> = ["eeeeeeeeeee".to_string()].into();
        let mut seen: HashSet<String> = ["ggggggggggg".to_string()].into();
        let kept = read_mix(printed, "seedseedsee", &taken, &mut seen);
        assert_eq!(
            kept,
            vec![MixEntry {
                id: "aaaaaaaaaaa".to_string(),
                url: "https://www.youtube.com/watch?v=aaaaaaaaaaa".to_string(),
                title: "Kept".to_string(),
                channel: Some("Ch".to_string()),
                seconds: Some(230.0),
            }]
        );
        assert!(seen.contains("aaaaaaaaaaa"));
        assert!(read_mix("not json", "x", &taken, &mut seen).is_empty());
    }
}
