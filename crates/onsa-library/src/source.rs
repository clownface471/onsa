//! Where downloaded songs came from, and whether a song offered for download
//! is one the library already has (v1.14.0, "cegah unduhan ganda").
//!
//! A song's source is the site's id of the video it was fetched from, kept in
//! `tracks.source_id`. New files get it from their name as they are read
//! (`title [id].ext`); songs already in the library get it once, in the
//! background, from their name or from the address yt-dlp wrote in their
//! tags ([`Library::fill_source_ids`]). Renaming a file keeps its row, and so
//! its source.
//!
//! What is offered is judged against the library only: no file is opened and
//! no folder is read while a playlist is looked at.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{params, OptionalExtension};

use crate::downloads::video_id_in_name;
use crate::{tags, Library, Result};

/// The `settings` key for how far [`Library::fill_source_ids`] has looked:
/// every row up to this id has been looked at.
const CHECKED_KEY: &str = "source_ids.checked";

/// How far apart in length, at most, a song and something offered can be and
/// still be taken for perhaps the same recording.
pub const MAYBE_WITHIN_MS: i64 = 2_000;

/// One thing offered for download, as a playlist lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    /// The site's id, when the listing gave one.
    pub id: Option<String>,
    /// Its address, which has the id in it when the listing gave none.
    pub url: String,
    /// What it is called on the site.
    pub title: String,
    /// How long it is, in seconds, when that is known.
    pub seconds: Option<f64>,
}

/// What the library says of one thing offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Not in the library.
    New,
    /// In the library, from the same video, with its file there.
    Have {
        /// The song.
        track: i64,
    },
    /// From the same video as a song whose file is missing: fetched again,
    /// it takes that song's row back.
    Back {
        /// The song.
        track: i64,
    },
    /// Not known to be the same video, but a song with a title like it and
    /// nearly the same length is there.
    Maybe {
        /// The song.
        track: i64,
        /// "Artist — Title", as the library shows it.
        label: String,
    },
}

/// How far one round of [`Library::fill_source_ids`] got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FillProgress {
    /// Songs looked at in this round.
    pub looked_at: usize,
    /// Of those, the ones whose source was found.
    pub found: usize,
    /// Whether every song has now been looked at.
    pub done: bool,
}

/// The site's id in a YouTube address: `watch?v=`, `youtu.be/`, `shorts/`,
/// `live/` and `embed/`, on any of YouTube's hosts.
pub fn youtube_id(url: &str) -> Option<String> {
    let rest = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.trim_start_matches("www.").trim_start_matches("m.");
    let candidate = match host {
        "youtu.be" => path.split(['?', '&', '#', '/']).next(),
        "youtube.com" | "music.youtube.com" | "youtube-nocookie.com" => {
            if let Some(query) = path.strip_prefix("watch").and_then(|p| p.split_once('?')) {
                query
                    .1
                    .split('&')
                    .find_map(|pair| pair.strip_prefix("v="))
                    .map(|id| id.split('#').next().unwrap_or(id))
            } else {
                ["shorts/", "live/", "embed/", "v/"]
                    .iter()
                    .find_map(|prefix| path.strip_prefix(prefix))
                    .and_then(|id| id.split(['?', '&', '#', '/']).next())
            }
        }
        _ => None,
    }?;
    is_video_id(candidate).then(|| candidate.to_string())
}

/// Whether `text` has the shape of a YouTube video id.
fn is_video_id(text: &str) -> bool {
    text.len() == 11
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Words that dress a title on a video page and say nothing of which
/// recording it is.
const DRESSING: &[&str] = &[
    "official",
    "music",
    "video",
    "mv",
    "pv",
    "lyric",
    "lyrics",
    "audio",
    "hd",
    "hq",
    "4k",
    "full",
    "ver",
    "version",
    "original",
    "song",
    "feat",
    "ft",
    "the",
    "a",
    "topic",
    "visualizer",
    "op",
    "ed",
    "4k60",
    "1080p",
    "60fps",
    "remastered",
    "remaster",
];

/// Words that make a different recording of the same song: one that has
/// one of these is not taken for one that has not.
const OTHER_TAKES: &[&str] = &[
    "live",
    "cover",
    "covered",
    "remix",
    "acoustic",
    "instrumental",
    "inst",
    "karaoke",
    "nightcore",
    "sped",
    "slowed",
    "reverb",
    "piano",
    "orchestra",
    "orchestral",
    "mashup",
    "unplugged",
    "demo",
    "歌ってみた",
    "弾いてみた",
    "カバー",
    "ライブ",
];

/// A title as words: lower case, in pieces at anything that is not a letter
/// or a digit. Japanese and other scripts without spaces stay whole runs.
fn words(title: &str) -> Vec<String> {
    title
        .to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether a song titled `ours` and a video titled `theirs` may be one
/// recording: every telling word of our title is in theirs, and neither is
/// a live, cover, remix or other take the other is not.
pub fn titles_alike(ours: &str, theirs: &str) -> bool {
    let ours = words(ours);
    let theirs = words(theirs);
    let takes = |list: &[String]| {
        let mut found: Vec<&str> = OTHER_TAKES
            .iter()
            .copied()
            .filter(|take| list.iter().any(|word| word == take || word.contains(take)))
            .collect();
        found.sort_unstable();
        found
    };
    if takes(&ours) != takes(&theirs) {
        return false;
    }
    let telling: Vec<&String> = ours
        .iter()
        .filter(|word| !DRESSING.contains(&word.as_str()))
        .filter(|word| !OTHER_TAKES.iter().any(|take| word.contains(take)))
        .collect();
    !telling.is_empty() && telling.iter().all(|word| theirs.contains(word))
}

/// One song as [`Library::judge_offered`] weighs it.
struct Known {
    id: i64,
    source: Option<String>,
    ok: bool,
    title: String,
    artist: Option<String>,
    duration_ms: Option<i64>,
}

impl Library {
    /// What the library says of each thing offered, in the same order.
    ///
    /// The same video with its file there is [`Verdict::Have`]; the same
    /// video whose file is missing is [`Verdict::Back`], since fetching it
    /// again gives the song its row back. With `alike`, a song whose title
    /// is like the offer's and whose length is within
    /// [`MAYBE_WITHIN_MS`] is [`Verdict::Maybe`].
    pub fn judge_offered(&self, offered: &[Offered], alike: bool) -> Result<Vec<Verdict>> {
        let mut statement = self.conn.prepare(
            "SELECT t.id, t.source_id, t.status = 'ok', v.title, v.artist, t.duration_ms, t.path
             FROM tracks t JOIN track_view v ON v.id = t.id",
        )?;
        let known: Vec<Known> = statement
            .query_map([], |row| {
                let path: String = row.get(6)?;
                let title: Option<String> = row.get(3)?;
                Ok(Known {
                    id: row.get(0)?,
                    source: row.get(1)?,
                    ok: row.get(2)?,
                    // A song with no title is known by its file's name.
                    title: title.unwrap_or_else(|| {
                        Path::new(&path)
                            .file_stem()
                            .map(|stem| stem.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    }),
                    artist: row.get(4)?,
                    duration_ms: row.get(5)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut by_source: HashMap<&str, Vec<&Known>> = HashMap::new();
        for song in &known {
            if let Some(source) = song.source.as_deref() {
                by_source.entry(source).or_default().push(song);
            }
        }

        Ok(offered
            .iter()
            .map(|one| {
                let id = one
                    .id
                    .clone()
                    .filter(|id| is_video_id(id))
                    .or_else(|| youtube_id(&one.url));
                if let Some(same) = id.as_deref().and_then(|id| by_source.get(id)) {
                    if let Some(song) = same.iter().find(|song| song.ok) {
                        return Verdict::Have { track: song.id };
                    }
                    if let Some(song) = same.first() {
                        return Verdict::Back { track: song.id };
                    }
                }
                if !alike {
                    return Verdict::New;
                }
                let Some(seconds) = one.seconds else {
                    return Verdict::New;
                };
                let length = (seconds * 1000.0).round() as i64;
                known
                    .iter()
                    .filter(|song| song.ok)
                    .filter(|song| {
                        song.duration_ms
                            .is_some_and(|ms| (ms - length).abs() <= MAYBE_WITHIN_MS)
                    })
                    .find(|song| titles_alike(&song.title, &one.title))
                    .map_or(Verdict::New, |song| Verdict::Maybe {
                        track: song.id,
                        label: match &song.artist {
                            Some(artist) => format!("{artist} — {}", song.title),
                            None => song.title.clone(),
                        },
                    })
            })
            .collect())
    }

    /// The songs the next round of [`Library::fill_source_ids`] looks at:
    /// up to `most` rows past the last one looked at, with their path and
    /// whether their source is already known.
    pub fn source_id_round(&self, most: usize) -> Result<Vec<(i64, String, bool)>> {
        let after = self.source_ids_checked()?;
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let mut statement = self.conn.prepare(
            "SELECT id, path, source_id IS NOT NULL FROM tracks WHERE id > ?1 ORDER BY id LIMIT ?2",
        )?;
        let rows = statement.query_map(params![after, most], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Writes down the sources one round found, and that every row up to
    /// `checked` has been looked at, together: a round cut short by Onsa
    /// closing is looked at again, and none before it is.
    pub fn record_source_ids(&mut self, found: &[(i64, String)], checked: i64) -> Result<()> {
        let tx = self.conn.transaction()?;
        for (id, source) in found {
            tx.execute(
                "UPDATE tracks SET source_id = ?2 WHERE id = ?1 AND source_id IS NULL",
                params![id, source],
            )?;
        }
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![CHECKED_KEY, checked.to_string()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The last row [`Library::fill_source_ids`] has looked at.
    fn source_ids_checked(&self) -> Result<i64> {
        let stored: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                [CHECKED_KEY],
                |row| row.get(0),
            )
            .optional()?;
        Ok(stored.and_then(|text| text.parse().ok()).unwrap_or(0))
    }

    /// One round of finding where the library's songs came from: up to
    /// `most` songs past the last one looked at, by the id in their file's
    /// name or the address in their tags. Run it until it is
    /// [`FillProgress::done`]; it carries on from where it stopped, also
    /// after Onsa was closed, and songs added later are looked at in turn.
    ///
    /// This holds the library while it reads tags. The application reads
    /// with [`Library::source_id_round`], looks at the files without it, and
    /// writes with [`Library::record_source_ids`].
    pub fn fill_source_ids(&mut self, most: usize) -> Result<FillProgress> {
        let round = self.source_id_round(most)?;
        let Some(last) = round.last().map(|(id, _, _)| *id) else {
            return Ok(FillProgress {
                done: true,
                ..FillProgress::default()
            });
        };
        let found: Vec<(i64, String)> = round
            .iter()
            .filter(|(_, _, known)| !known)
            .filter_map(|(id, path, _)| source_of(path).map(|source| (*id, source)))
            .collect();
        self.record_source_ids(&found, last)?;
        Ok(FillProgress {
            looked_at: round.len(),
            found: found.len(),
            done: round.len() < most.max(1),
        })
    }
}

/// Where one song came from: the id in its file's name, or the address
/// yt-dlp wrote into its tags. Reads the file's tags, so it is for the
/// background, never for a playlist being looked at.
pub fn source_of(path: &str) -> Option<String> {
    if let Some(id) = video_id_in_name(path) {
        return Some(id.to_string());
    }
    let file = Path::new(path);
    if !file.is_file() {
        return None;
    }
    tags::source_url(file).and_then(|url| youtube_id(&url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_id_in_a_youtube_address() {
        for url in [
            "https://www.youtube.com/watch?v=ZRtdQ81jPUQ",
            "https://youtube.com/watch?list=PL1&v=ZRtdQ81jPUQ&t=3",
            "https://music.youtube.com/watch?v=ZRtdQ81jPUQ",
            "https://youtu.be/ZRtdQ81jPUQ?si=abc",
            "https://www.youtube.com/shorts/ZRtdQ81jPUQ",
            "http://m.youtube.com/watch?v=ZRtdQ81jPUQ#t=1",
        ] {
            assert_eq!(youtube_id(url).as_deref(), Some("ZRtdQ81jPUQ"), "{url}");
        }
        assert_eq!(
            youtube_id("https://www.youtube.com/playlist?list=PL1"),
            None
        );
        assert_eq!(youtube_id("https://soundcloud.com/a/ZRtdQ81jPUQ"), None);
        assert_eq!(youtube_id("https://youtu.be/short"), None);
    }

    #[test]
    fn titles_alike_and_not() {
        assert!(titles_alike(
            "ALiCE&u",
            "【Original Song】ALiCE&u【Ayunda Risu】"
        ));
        assert!(titles_alike(
            "アイドル",
            "YOASOBI「アイドル」 Official Music Video"
        ));
        assert!(titles_alike("Paper Boats", "Paper Boats (Official Audio)"));
        // A live take, a cover or a remix is another recording.
        assert!(!titles_alike(
            "Paper Boats",
            "Paper Boats (Live at Budokan)"
        ));
        assert!(!titles_alike("Paper Boats", "Paper Boats - Acoustic Cover"));
        assert!(!titles_alike("アイドル", "【歌ってみた】アイドル"));
        assert!(titles_alike("Paper Boats (Live)", "Paper Boats LIVE"));
        // A title of dressing alone tells nothing.
        assert!(!titles_alike(
            "Official Video",
            "Something else official video"
        ));
        assert!(!titles_alike("Paper Boats", "Lanterns Drift"));
    }
}
