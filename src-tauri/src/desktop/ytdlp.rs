//! Asking yt-dlp what is at a URL, and fetching it (SPEC §7.2).
//!
//! yt-dlp is a program Onsa drives, not a library it links. Everything goes
//! through an argument array — the URL included — so nothing anybody pastes
//! can become a command (SPEC §7.3).
//!
//! Two things happen here. A **probe** asks what is at a URL without
//! fetching anything, so the listener can see what they are about to get and
//! untick what they do not want. A **download** runs the real thing and
//! reports as it goes, and can be stopped together with everything yt-dlp
//! started.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use onsa_downloader::{Program, Programs};
use onsa_library::rename::artist_folder;
use serde::{Deserialize, Serialize};

/// How long asking what is at a URL may take before Onsa gives up.
const PROBE_SECONDS: u64 = 60;

/// What is at a URL, as far as yt-dlp can say without fetching it.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    /// What the page calls itself.
    pub title: String,
    /// Whether it is a playlist rather than one recording.
    pub playlist: bool,
    /// What it holds. One entry for a single video.
    pub entries: Vec<Entry>,
    /// For a single video, how big its picture is at each height Onsa can
    /// ask for (M20 3). Empty for a playlist, whose sizes are estimated.
    pub video_sizes: Vec<VideoSize>,
}

/// How big the picture fetched for one height would be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSize {
    /// The height asked for.
    pub height: u16,
    /// The height that would come, which is lower when the video has none
    /// that tall.
    pub got: u32,
    /// Bytes, as the site lists them.
    pub bytes: u64,
}

/// What [`wanted_video`] would pick from a video's formats, read the way
/// yt-dlp's own `bestvideo` reads them closely enough to size it: the
/// tallest VP9 within the height, else H.264 within 1080p.
/// One video format as [`video_sizes`] weighs it: VP9, H.264 in MP4,
/// height, bytes and bitrate.
type Picture = (bool, bool, u32, u64, f64);

fn video_sizes(formats: &[serde_json::Value]) -> Vec<VideoSize> {
    let read = |one: &serde_json::Value| {
        let codec = one.get("vcodec").and_then(|c| c.as_str()).unwrap_or("");
        let height = one.get("height").and_then(serde_json::Value::as_u64)?;
        let bytes = one
            .get("filesize")
            .or_else(|| one.get("filesize_approx"))
            .and_then(serde_json::Value::as_u64)?;
        let rate = one
            .get("tbr")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        let vp9 = codec.starts_with("vp9") || codec.starts_with("vp09");
        let avc =
            codec.starts_with("avc1") && one.get("ext").and_then(|e| e.as_str()) == Some("mp4");
        Some((vp9, avc, u32::try_from(height).ok()?, bytes, rate))
    };
    let all: Vec<_> = formats.iter().filter_map(read).collect();
    let best = |keep: &dyn Fn(&Picture) -> bool| {
        all.iter()
            .filter(|one| keep(one))
            .max_by(|a, b| a.2.cmp(&b.2).then(a.4.total_cmp(&b.4)))
            .map(|one| (one.2, one.3))
    };
    VIDEO_HEIGHTS
        .iter()
        .filter_map(|&height| {
            let tall = u32::from(height);
            let (got, bytes) = best(&|one| one.0 && one.2 <= tall)
                .or_else(|| best(&|one| one.0 && one.2 <= 1080))
                .or_else(|| best(&|one| one.1 && one.2 <= 1080))?;
            Some(VideoSize { height, got, bytes })
        })
        .collect()
}

/// One thing at a URL.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// The URL of this one item, which is what gets downloaded.
    pub url: String,
    /// The site's id for it, which says whether the library has it already
    /// (v1.14.0).
    pub id: Option<String>,
    /// What it is called.
    pub title: String,
    /// How long it is, in seconds, when that is known.
    pub seconds: Option<f64>,
    /// Who uploaded it.
    pub uploader: Option<String>,
}

/// What to ask yt-dlp for (SPEC §7.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    /// The audio as it already is, with no conversion. What Onsa suggests.
    Original,
    /// Converted to MP3.
    Mp3,
    /// Converted to FLAC.
    Flac,
    /// No audio: the video for a song already in the library, put beside
    /// it (SPEC M18). The item's folder is the song's file.
    Video,
}

impl Format {
    /// The name a theme-free interface uses for it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
            Self::Video => "video",
        }
    }

    /// Reads the name back.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "original" => Some(Self::Original),
            "mp3" => Some(Self::Mp3),
            "flac" => Some(Self::Flac),
            "video" => Some(Self::Video),
            _ => None,
        }
    }
}

/// How a download is going.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    /// How far along the current file is, from nothing to one.
    pub fraction: Option<f64>,
    /// Bytes a second, as yt-dlp reckons it.
    pub speed: Option<f64>,
    /// Seconds left, as yt-dlp reckons it.
    pub eta: Option<f64>,
    /// The file it is working on.
    pub name: Option<String>,
    /// Bytes of the current file fetched so far.
    pub done: Option<f64>,
    /// Bytes of the current file in all, or yt-dlp's guess at them.
    pub total: Option<f64>,
    /// `audio`, `video` or `process` (converting, joining, tagging), when
    /// the step says which; a download of one part only says `process`.
    pub stage: Option<&'static str>,
}

/// Whether a URL is one Onsa will hand to yt-dlp at all.
///
/// Only http and https. A local path, a `file:` URL, or something with a
/// scheme nobody has heard of is refused here rather than handed over to
/// see what happens.
pub fn is_a_url(text: &str) -> bool {
    let text = text.trim();
    (text.starts_with("http://") || text.starts_with("https://"))
        && text.len() > 10
        && !text.contains(char::is_whitespace)
}

/// Asks what is at a URL, without fetching any of it.
pub fn probe(programs: &Programs, url: &str) -> Result<Probe, Trouble> {
    if !is_a_url(url) {
        return Err(Trouble::of("notAUrl"));
    }
    let printed = ask(programs, &["-J", "--flat-playlist", "--no-warnings", url])?;
    read_probe(&printed, url).ok_or_else(|| Trouble::of("unreadable"))
}

/// What YouTube's Mix for one video holds, as `yt-dlp -J --flat-playlist`
/// prints it: at most `most` entries, without fetching any (M20).
pub fn mix(programs: &Programs, video_id: &str, most: usize) -> Result<String, Trouble> {
    let url = format!("https://www.youtube.com/watch?v={video_id}&list=RD{video_id}");
    let most = most.to_string();
    ask(
        programs,
        &[
            "-J",
            "--flat-playlist",
            "--playlist-end",
            &most,
            "--no-warnings",
            &url,
        ],
    )
}

/// Runs yt-dlp for an answer it prints, and reads its refusal when it
/// refuses.
fn ask(programs: &Programs, args: &[&str]) -> Result<String, Trouble> {
    let ran = programs
        .run(
            Program::YtDlp,
            args,
            std::time::Duration::from_secs(PROBE_SECONDS),
        )
        .map_err(|error| {
            tracing::warn!("yt-dlp could not be asked about a URL: {error}");
            Trouble::of("cannotRun")
        })?;
    if !ran.ok {
        let said = ran
            .err
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or_default()
            .to_string();
        tracing::info!("yt-dlp refused a URL: {said}");
        // The same reading as a download that failed: this is where most
        // people meet a refusal, so it is where the sentence matters most.
        return Err(why_of(&said));
    }
    Ok(ran.out)
}

/// Reads what `yt-dlp -J --flat-playlist` printed.
fn read_probe(printed: &str, asked: &str) -> Option<Probe> {
    let answer: serde_json::Value = serde_json::from_str(printed).ok()?;
    let title = text(answer.get("title")).unwrap_or_else(|| asked.to_string());

    // A playlist has entries; a single video does not.
    let entries = answer.get("entries").and_then(|list| list.as_array());
    let Some(entries) = entries else {
        return Some(Probe {
            title: title.clone(),
            playlist: false,
            entries: vec![Entry {
                url: text(answer.get("webpage_url")).unwrap_or_else(|| asked.to_string()),
                id: text(answer.get("id")),
                title,
                seconds: answer.get("duration").and_then(serde_json::Value::as_f64),
                uploader: text(answer.get("uploader")),
            }],
            video_sizes: answer
                .get("formats")
                .and_then(|list| list.as_array())
                .map(|list| video_sizes(list))
                .unwrap_or_default(),
        });
    };

    let mut items = Vec::with_capacity(entries.len());
    for entry in entries {
        // A flat playlist gives a url or an id; an entry with neither is one
        // nobody can fetch, so it is left out rather than shown as a row
        // that will fail.
        let Some(url) = text(entry.get("url")).or_else(|| text(entry.get("webpage_url"))) else {
            continue;
        };
        items.push(Entry {
            url,
            id: text(entry.get("id")),
            title: text(entry.get("title")).unwrap_or_else(|| "?".to_string()),
            seconds: entry.get("duration").and_then(serde_json::Value::as_f64),
            uploader: text(entry.get("uploader")),
        });
    }
    Some(Probe {
        title,
        playlist: true,
        entries: items,
        video_sizes: Vec::new(),
    })
}

/// The format Onsa asks for: the best audio the site has (SPEC §7). With
/// ffmpeg, yt-dlp extracts it to a file Onsa plays and reads tags from
/// (`.opus`, `.m4a`, ...), since Onsa decodes Opus (M11).
pub const WANTED: &str = "bestaudio";

/// Without ffmpeg nothing is extracted and the file lands as the site keeps
/// it. A WebM would play but its tags cannot be read, so it would sit in the
/// library as failed; only containers that work as they are are asked for,
/// and a site with nothing else is refused before anything is fetched.
pub const WANTED_AS_IS: &str = "bestaudio[ext=m4a]/bestaudio[ext=mp3]/bestaudio[ext=aac]";

/// The video Onsa asks for beside a song (SPEC M18): VP9 up to 1080p, which
/// both webviews play with what they come with, then H.264, which WebKitGTK
/// plays only with `gstreamer1.0-libav`. Picture only: the sound is the
/// song's.
pub const WANTED_VIDEO: &str = "bestvideo[vcodec^=vp9][height<=1080]/\
bestvideo[vcodec^=vp09][height<=1080]/bestvideo[vcodec^=avc1][height<=1080][ext=mp4]";

/// The video heights a listener can ask for (M20): 1080p, 1440p and 4K.
pub const VIDEO_HEIGHTS: [u16; 3] = [1080, 1440, 2160];

/// The picture asked of yt-dlp for a height: VP9 at most that tall, the
/// tallest there is below it otherwise (DECISIONS 2026-12-14, M20 2). Above
/// 1080p there is no H.264 to fall back to, so that part stays at 1080p.
pub fn wanted_video(height: u16) -> String {
    if height <= 1080 {
        return WANTED_VIDEO.to_string();
    }
    format!(
        "bestvideo[vcodec^=vp9][height<={height}]/bestvideo[vcodec^=vp09][height<={height}]/{WANTED_VIDEO}"
    )
}

/// What yt-dlp prints for the height of the picture it fetched.
const HEIGHT_LINE: &str = "onsa-height ";

/// Where yt-dlp writes one song's files, without the extension: the
/// listener's library layout under `into`.
pub fn song_pattern(into: &Path) -> std::ffi::OsString {
    let mut pattern = into.as_os_str().to_os_string();
    pattern.push(std::path::MAIN_SEPARATOR.to_string());
    // The first credited artist, not the whole credit: `DECO*27, 初音ミク`
    // and `DECO*27` are one folder. [`hand_over`] tidies it further.
    pattern.push("%(artists.0,artist,uploader)s/%(title)s [%(id)s]");
    pattern
}

/// A song's own name as a yt-dlp output template, so the video lands with
/// the name of the song it goes with. `%` is the one character a template
/// reads.
pub fn named_pattern(into: &Path, song: &Path) -> std::ffi::OsString {
    let stem = song.file_stem().unwrap_or_default().to_string_lossy();
    into.join(stem.replace('%', "%%")).into_os_string()
}

/// `pattern` with a suffix and yt-dlp's extension field after it.
fn with_suffix(pattern: &std::ffi::OsStr, suffix: &str) -> std::ffi::OsString {
    let mut out = pattern.to_os_string();
    out.push(format!("{suffix}.%(ext)s"));
    out
}

/// The 16:9 thumbnail beside the song (SPEC M18), as the site has it,
/// converted to JPEG. Converting needs ffmpeg, so without it none is kept.
fn thumbnail_arguments(args: &mut Vec<std::ffi::OsString>, pattern: &std::ffi::OsStr) {
    args.push("--write-thumbnail".into());
    args.push("--convert-thumbnails".into());
    args.push("jpg".into());
    args.push("-o".into());
    let mut thumb = std::ffi::OsString::from("thumbnail:");
    thumb.push(with_suffix(pattern, ".thumb"));
    args.push(thumb);
}

/// The arguments that fetch only the video for a song (SPEC M18): written
/// as `<pattern>.video.<ext>`, and the thumbnail beside it when `thumb`.
pub fn video_arguments(
    url: &str,
    pattern: &std::ffi::OsStr,
    thumb: bool,
    height: u16,
    ffmpeg: Option<&Path>,
    deno: Option<&Path>,
) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = vec![
        "--newline".into(),
        // `--print` implies `--quiet`, which hides progress unless asked for.
        "--progress".into(),
        "--no-warnings".into(),
        "--progress-template".into(),
        "download:%(progress)j".into(),
        "--print".into(),
        format!("after_move:{HEIGHT_LINE}%(height)s").into(),
        "--no-playlist".into(),
        "-f".into(),
        wanted_video(height).into(),
    ];
    if let Some(found) = ffmpeg {
        args.push("--ffmpeg-location".into());
        args.push(found.as_os_str().to_os_string());
        if thumb {
            thumbnail_arguments(&mut args, pattern);
        }
    }
    deno_arguments(&mut args, deno);
    args.push("-o".into());
    args.push(with_suffix(pattern, ".video"));
    args.push(url.into());
    args
}

/// The arguments one download is run with (SPEC §7.2).
///
/// Built here, in one place, so what Onsa asks of yt-dlp can be read at a
/// glance.
pub fn arguments(
    url: &str,
    format: Format,
    into: &Path,
    contents: Contents,
    ffmpeg: Option<&Path>,
    deno: Option<&Path>,
) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = vec![
        "--newline".into(),
        // `--print` implies `--quiet`, which hides progress unless asked for.
        "--progress".into(),
        "--no-warnings".into(),
        "--progress-template".into(),
        "download:%(progress)j".into(),
        "--print".into(),
        "after_move:filepath".into(),
        "--no-playlist".into(),
    ];

    // Everything that happens to a file after it lands needs ffmpeg —
    // extracting the audio, putting the tags in, putting the cover in. On a
    // machine without one, asking for any of it fails the whole download,
    // and the listener is left with a file they never got and a word that
    // does not say why. So Onsa asks for what it can have: the audio as the
    // site already keeps it, and nothing written into it.
    args.push("-f".into());
    args.push(
        if ffmpeg.is_some() {
            WANTED
        } else {
            WANTED_AS_IS
        }
        .into(),
    );
    let pattern = song_pattern(into);
    if let Some(found) = ffmpeg {
        args.push("--embed-metadata".into());
        if !contents.description {
            // Emptied before it is written; the source address is a field
            // of its own and stays (tried 2026-12-14).
            for field in [":(?P<meta_description>)", ":(?P<meta_synopsis>)"] {
                args.push("--parse-metadata".into());
                args.push(field.into());
            }
        }
        if contents.cover {
            args.push("--embed-thumbnail".into());
        }
        if contents.thumbnail {
            thumbnail_arguments(&mut args, &pattern);
        }
        args.push("-x".into());
        args.push("--ffmpeg-location".into());
        args.push(found.as_os_str().to_os_string());
        match format {
            Format::Original | Format::Video => {}
            Format::Mp3 => {
                args.push("--audio-format".into());
                args.push("mp3".into());
                // VBR V0, the best MP3 there is: yt-dlp's own default (5)
                // would re-encode to middling quality.
                args.push("--audio-quality".into());
                args.push("0".into());
            }
            Format::Flac => {
                args.push("--audio-format".into());
                args.push("flac".into());
            }
        }
    }

    // YouTube hands out players that have to be run before a format can be
    // worked out, and yt-dlp runs them in a JavaScript runtime. It finds one
    // on PATH by itself; a copy Onsa fetched is not on PATH, so Onsa says
    // where it is, in the way the installed yt-dlp documents:
    //
    //     --js-runtimes RUNTIME[:PATH]
    //         ... with an optional location for the runtime (either the path
    //         to the binary or its containing directory)
    //
    // Left out entirely when there is no Deno, so yt-dlp keeps its own
    // default behaviour rather than being told about one that is not there.
    deno_arguments(&mut args, deno);

    // The uploader's own captions, made into a `.lrc` afterwards (see
    // [`lyrics_from_subtitles`]); captions made by speech recognition are
    // never asked for. Only languages a song is likely sung in, so a video
    // with twenty translations does not cost twenty requests.
    if contents.subtitles {
        for arg in [
            "--write-subs",
            "--sub-format",
            "vtt",
            "--sub-langs",
            SUBTITLE_LANGUAGES,
        ] {
            args.push(arg.into());
        }
    }

    args.push("-o".into());
    args.push(with_suffix(&pattern, ""));

    args.push(url.into());
    args
}

/// The caption languages asked for, as yt-dlp reads them (a pattern each).
const SUBTITLE_LANGUAGES: &str = "ja(-.+)?,ko(-.+)?,zh(-.+)?,en(-.+)?,id(-.+)?";

/// Writes the captions yt-dlp left in `work` as a `.lrc` beside `song`,
/// first line of each caption only. A `.lrc` already there is kept.
pub fn lyrics_from_subtitles(work: &Path, song: &Path) {
    let lrc = onsa_lyrics::beside::lrc_path(song);
    if lrc.exists() {
        return;
    }
    let stem = song
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    let mut pending = vec![work.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            // `<song>.<language>.vtt`
            if let Some(language) = name
                .strip_suffix(".vtt")
                .and_then(|rest| rest.strip_prefix(&format!("{stem}.")))
            {
                found.push((language.to_string(), path));
            }
        }
    }
    found.sort();
    let languages: Vec<&str> = found
        .iter()
        .map(|(language, _)| language.as_str())
        .collect();
    let Some(chosen) = sung_in(&stem, &languages) else {
        return;
    };
    let lyrics = std::fs::read_to_string(&found[chosen].1)
        .map(|text| onsa_lyrics::vtt::parse(&text))
        .unwrap_or_default();
    if lyrics.is_empty() {
        return;
    }
    match std::fs::write(&lrc, onsa_lyrics::lrc::write(&lyrics)) {
        Ok(()) => tracing::info!(language = languages[chosen], "captions became lyrics"),
        Err(error) => tracing::warn!("the captions could not be written as lyrics: {error}"),
    }
}

/// Which of `languages` the song is sung in, going by the letters of its
/// title: kana is Japanese, hangul Korean, other Han Chinese (or Japanese).
/// A title in Latin letters takes the one caption there is, or English.
/// YouTube's own language field is not used: it often says English for a
/// Japanese song.
fn sung_in(title: &str, languages: &[&str]) -> Option<usize> {
    // Pairs of first and last code point, so a one-range script reads the
    // same as a two-range one.
    let has = |ranges: &[(char, char)]| {
        title
            .chars()
            .any(|ch| ranges.iter().any(|&(low, high)| (low..=high).contains(&ch)))
    };
    let wanted: &[&str] = if has(&[('\u{3040}', '\u{30ff}')]) {
        &["ja"]
    } else if has(&[('\u{ac00}', '\u{d7af}'), ('\u{1100}', '\u{11ff}')]) {
        &["ko"]
    } else if has(&[('\u{4e00}', '\u{9fff}')]) {
        &["zh", "ja"]
    } else if languages.len() == 1 {
        return Some(0);
    } else {
        &["en"]
    };
    wanted.iter().find_map(|want| {
        languages
            .iter()
            .position(|language| *language == *want || language.starts_with(&format!("{want}-")))
    })
}

/// Where Deno is, when Onsa fetched it (see [`arguments`]).
fn deno_arguments(args: &mut Vec<std::ffi::OsString>, deno: Option<&Path>) {
    if let Some(found) = deno {
        let mut told = std::ffi::OsString::from("deno:");
        told.push(found.as_os_str());
        args.push("--js-runtimes".into());
        args.push(told);
    }
}

/// Fetches one URL, reporting as it goes: the song, and its video too when
/// `video` (SPEC M18); or, with [`Format::Video`], only the video for the
/// song at `into`, put beside it.
///
/// yt-dlp does all its work in `work`, a folder of this download's own
/// outside every library folder: the pieces, the audio before it is
/// converted, the thumbnail before it is embedded. Only the finished file
/// is moved into `into`, by [`hand_over`], so the library's watcher never
/// sees anything but the file that stays (DECISIONS 2026-10-05).
pub fn download(
    programs: &Programs,
    url: &str,
    Wanted {
        format,
        video,
        height,
        joined,
        contents,
    }: Wanted,
    into: &Path,
    work: &Path,
    stop: Arc<AtomicBool>,
    mut watching: impl FnMut(Step),
) -> Result<Fetched, Trouble> {
    if !is_a_url(url) {
        return Err(Trouble::of("notAUrl"));
    }
    let found = programs
        .find(Program::YtDlp)
        .ok_or_else(|| Trouble::of("noYtDlp"))?;
    let folder = if format == Format::Video {
        into.parent().unwrap_or(into)
    } else {
        into
    };
    for folder in [folder, work] {
        std::fs::create_dir_all(folder).map_err(|error| {
            tracing::warn!("the download folder cannot be made: {error}");
            Trouble::of("cannotWrite")
        })?;
    }

    // What yt-dlp will find for itself, not what Onsa would choose: it
    // searches PATH on its own account (see `Programs::reachable`).
    let ffmpeg = programs.reachable(Program::Ffmpeg);
    let ffmpeg = ffmpeg.as_ref().map(|one| one.path.as_path());
    // Deno is the other way round: yt-dlp finds one on PATH by itself, and
    // a copy Onsa fetched is not on PATH — so it is told about that one
    // only, and left to its own devices otherwise.
    let deno = programs.find(Program::Deno);
    let deno = deno.as_ref().map(|one| one.path.as_path());

    // The video for a song already in the library: only the picture, and
    // the thumbnail when the song has none yet, beside the song.
    if format == Format::Video {
        let song = into;
        let thumb = contents.thumbnail && !onsa_library::thumb_beside(song).exists();
        let args = video_arguments(url, &named_pattern(work, song), thumb, height, ffmpeg, deno);
        let video_height = run(&found.path, &args, stop, &mut watching, None)?;
        let (beside, _) = finished_in(work);
        if !beside.iter().any(|file| is_video_beside(file)) {
            tracing::warn!("yt-dlp finished, and left no video behind");
            return Err(Trouble::of("cannotWrite"));
        }
        for file in &beside {
            hand_over(work, folder, file, joined).map_err(|error| {
                tracing::warn!(file = %file.display(), "a video could not be put beside its song: {error}");
                Trouble::of("cannotWrite")
            })?;
        }
        return Ok(Fetched {
            files: vec![song.to_path_buf()],
            no_video: None,
            video_height,
        });
    }

    let args = arguments(url, format, work, contents, ffmpeg, deno);
    // Two runs, so the listener is told which part is coming.
    let first = video.then_some("audio");
    run(&found.path, &args, stop.clone(), &mut watching, first)?;
    // The picture comes second, so the song is there whatever happens to
    // it; a video that cannot be had leaves the song and says why.
    let mut no_video = None;
    let mut video_height = None;
    if video {
        let args = video_arguments(url, &song_pattern(work), false, height, ffmpeg, deno);
        match run(&found.path, &args, stop, &mut watching, Some("video")) {
            Ok(got) => video_height = got,
            Err(trouble) if trouble.code == "stopped" => return Err(trouble),
            Err(trouble) => no_video = Some(trouble),
        }
    }

    // What is in the work folder now is what yt-dlp finished: it deletes
    // the audio it converted from. What goes beside a song is moved before
    // the song, so the song is never read without it.
    let (beside, files) = finished_in(work);
    if files.is_empty() {
        tracing::warn!("yt-dlp finished, and left nothing playable behind");
        return Err(Trouble::of("cannotWrite"));
    }
    for file in &beside {
        if let Err(error) = hand_over(work, into, file, joined) {
            tracing::warn!(file = %file.display(), "a file beside a download stays behind: {error}");
        }
    }
    let mut arrived = Vec::with_capacity(files.len());
    for file in files {
        let placed = hand_over(work, into, &file, joined).map_err(|error| {
            tracing::warn!(file = %file.display(), "a download could not be moved into the library: {error}");
            Trouble::of("cannotWrite")
        })?;
        lyrics_from_subtitles(work, &placed);
        arrived.push(placed);
    }
    Ok(Fetched {
        files: arrived,
        no_video,
        video_height,
    })
}

/// What goes into and beside a downloaded song, as the listener set it
/// (DECISIONS 2026-12-14, "Isi unduhan"). The tags themselves always come:
/// the source address in them is what "fetch the video", Mix and the
/// duplicate check read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contents {
    /// The video's long description, in the tags.
    pub description: bool,
    /// The 16:9 thumbnail beside the song.
    pub thumbnail: bool,
    /// The thumbnail as the cover inside the file.
    pub cover: bool,
    /// The uploader's captions as a `.lrc`.
    pub subtitles: bool,
}

impl Default for Contents {
    fn default() -> Self {
        Self {
            description: true,
            thumbnail: true,
            cover: true,
            subtitles: true,
        }
    }
}

/// What one download asks for: the song in this format, and whether its
/// video comes too.
#[derive(Debug, Clone, Copy)]
pub struct Wanted<'a> {
    /// The audio format, or [`Format::Video`] for a song's video alone.
    pub format: Format,
    /// The video too, beside the song.
    pub video: bool,
    /// How tall the video may be (one of [`VIDEO_HEIGHTS`]).
    pub height: u16,
    /// Artist names kept whole when the folder is chosen.
    pub joined: &'a [String],
    /// What goes into and beside the song.
    pub contents: Contents,
}

/// What one download left in the library.
#[derive(Debug)]
pub struct Fetched {
    /// The songs, where they are now.
    pub files: Vec<PathBuf>,
    /// Why the video asked for with them could not be had, when it could not.
    pub no_video: Option<Trouble>,
    /// How tall the video that came is, when yt-dlp said.
    pub video_height: Option<u32>,
}

/// Runs yt-dlp once, to the end.
///
/// Every line it prints is read: the progress lines become [`Step`]s, and
/// the path it prints is only logged — on Windows it prints in the
/// console's code page, so a title in Korean comes back without its
/// Korean, and a path that names no file is no path to move. A line that is
/// neither goes to the log and stops nothing, as SPEC §7.2 asks.
fn run(
    program: &Path,
    args: &[std::ffi::OsString],
    stop: Arc<AtomicBool>,
    watching: &mut impl FnMut(Step),
    stage: Option<&'static str>,
) -> Result<Option<u32>, Trouble> {
    let mut height = None;
    let finished =
        onsa_downloader::runner::stream(program, args, stop, |line| match read_line(line) {
            Line::Progress(mut step) => {
                // A file fetched to the end is next converted or joined.
                if step.stage.is_none() {
                    step.stage = stage;
                }
                watching(step)
            }
            Line::Height(tall) => height = Some(tall),
            Line::File(path) => tracing::debug!(file = %path.display(), "yt-dlp says it finished"),
            Line::Other => tracing::debug!(target: "onsa::ytdlp", "{line}"),
        })
        .map_err(|error| {
            tracing::warn!("yt-dlp could not be run: {error}");
            Trouble::of("cannotRun")
        })?;
    if finished.stopped {
        return Err(Trouble::of("stopped"));
    }
    if !finished.ok {
        let said = finished.reason();
        tracing::warn!("yt-dlp failed: {said}");
        return Err(why_of(&said));
    }
    Ok(height)
}

/// Whether a file is the video that goes beside a song.
fn is_video_beside(file: &Path) -> bool {
    onsa_library::scan::is_beside(file)
        && file
            .file_stem()
            .and_then(|stem| Path::new(stem).extension())
            .is_some_and(|what| what.eq_ignore_ascii_case("video"))
}

/// What yt-dlp left under the folder it worked in: the files that go
/// beside a song (its video, its thumbnail), and the songs, by what the
/// library reads. Anything else (a thumbnail it could not convert) stays
/// out.
fn finished_in(work: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut beside, mut found) = (Vec::new(), Vec::new());
    let mut pending = vec![work.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(path),
                Ok(kind) if kind.is_file() && onsa_library::scan::is_beside(&path) => {
                    beside.push(path)
                }
                Ok(kind) if kind.is_file() && onsa_library::scan::is_supported(&path) => {
                    found.push(path)
                }
                _ => {}
            }
        }
    }
    beside.sort();
    found.sort();
    (beside, found)
}

/// What a file is called while it is being copied into the library.
///
/// Hidden, and ending in something no scanner reads as audio, so the
/// watcher passes over it. It only exists when the folder yt-dlp worked in
/// is on another drive than the library and a rename is not possible.
const ARRIVING: &str = "onsa-arriving";

/// Moves one finished file from where yt-dlp worked into the library.
///
/// It keeps the folders yt-dlp made under `work` (the artist), so the file
/// lands where it would have if yt-dlp had written it there itself. A
/// rename is tried first, which on one drive is a single step: the file is
/// not there, and then it is, whole. Across drives the bytes are copied to
/// a hidden name beside the destination and renamed once complete, so a
/// half-copied file is never one the library can see either.
///
/// The artist folder is the main artist of what yt-dlp wrote (see
/// [`artist_folder`]), so `A feat. B` lands with `A`.
pub fn hand_over(
    work: &Path,
    into: &Path,
    file: &Path,
    joined: &[String],
) -> std::io::Result<PathBuf> {
    let below = match file.strip_prefix(work) {
        Ok(below) if below.components().count() > 1 => {
            let mut parts = below.iter();
            let written = parts.next().unwrap_or_default().to_string_lossy();
            let mut tidied = PathBuf::from(artist_folder(into, &written, joined));
            tidied.extend(parts);
            tidied
        }
        Ok(below) if below.components().count() > 0 => below.to_path_buf(),
        // yt-dlp only ever writes where it was told; if a path ever comes
        // back from elsewhere, the name is all that is used of it.
        _ => PathBuf::from(file.file_name().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "a path with no name")
        })?),
    };
    let target = into.join(below);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if std::fs::rename(file, &target).is_ok() {
        return Ok(target);
    }
    copy_into_place(file, &target)?;
    Ok(target)
}

/// The way across drives: copied under a hidden name, then renamed.
fn copy_into_place(file: &Path, target: &Path) -> std::io::Result<()> {
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let arriving = target.with_file_name(format!(".{name}.{ARRIVING}"));
    let copied = (|| {
        std::fs::copy(file, &arriving)?;
        // Flushing needs a handle that may write, on Windows at least.
        std::fs::OpenOptions::new()
            .write(true)
            .open(&arriving)?
            .sync_all()?;
        std::fs::rename(&arriving, target)
    })();
    if let Err(error) = copied {
        let _ = std::fs::remove_file(&arriving);
        return Err(error);
    }
    let _ = std::fs::remove_file(file);
    Ok(())
}

/// Why a download ended badly: a word the interface can say in the
/// listener's own language, and the program's own sentence when there was
/// one.
///
/// Both are kept. The word is what a listener reads; the sentence is what
/// somebody looking into it needs afterwards, and throwing it away to tidy
/// the screen would throw away the only account of what happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    /// A fixed word the dictionaries translate.
    pub code: String,
    /// What yt-dlp itself said, when it said anything.
    pub said: Option<String>,
}

impl Trouble {
    /// A trouble Onsa found on its own, with nothing quoted.
    fn of(code: &str) -> Self {
        Self {
            code: code.to_string(),
            said: None,
        }
    }
}

/// The complaints worth telling apart, and the word for each.
///
/// A listener can act on every one of these: install ffmpeg, choose another
/// source, open the page somewhere they are signed in, wait a while, check
/// the address. A complaint that matches none of them is `other`, and then
/// yt-dlp's own sentence is all there is — which still says more than
/// "it failed".
const KNOWN: &[(&str, &[&str])] = &[
    // First: YouTube's "Sign in to confirm you're not a bot" also reads as
    // a sign-in, but signing in is not what it needs (M20 11).
    ("notABot", &["not a bot"]),
    (
        "noFfmpeg",
        &["ffmpeg not found", "ffprobe and ffmpeg not found"],
    ),
    (
        "noPlayableFormat",
        &["requested format is not available", "requested format not"],
    ),
    (
        "unsupportedSite",
        &["unsupported url", "no suitable extractor"],
    ),
    (
        "needsSignIn",
        &[
            "sign in to confirm",
            "private video",
            "login required",
            "requires authentication",
            "members-only",
            "available to this channel",
            "use --cookies",
        ],
    ),
    (
        "geoBlocked",
        &[
            "available in your country",
            "geo restricted",
            "geo-restricted",
            "blocked it in your country",
            "available from your location",
        ],
    ),
    (
        "gone",
        &[
            "video unavailable",
            "has been removed",
            "has been terminated",
            "no longer available",
            "http error 404",
            "404: not found",
        ],
    ),
    (
        "tooManyAsks",
        &["http error 429", "too many requests", "rate-limit"],
    ),
    (
        "siteRefused",
        &["http error 403", "http error 401", "forbidden"],
    ),
    (
        "siteBroken",
        &[
            "http error 500",
            "http error 502",
            "http error 503",
            "http error 504",
        ],
    ),
    (
        "cannotReach",
        &[
            "unable to download webpage",
            "unable to download api page",
            "urlopen error",
            "temporary failure in name resolution",
            "failed to resolve",
            "connection refused",
            "connection reset",
            "timed out",
            "network is unreachable",
        ],
    ),
];

/// What a complaint from yt-dlp means.
fn why_of(said: &str) -> Trouble {
    let lowered = said.to_lowercase();
    let code = KNOWN
        .iter()
        .find(|(_, marks)| marks.iter().any(|mark| lowered.contains(mark)))
        .map(|(code, _)| *code)
        .unwrap_or("other");
    Trouble {
        code: code.to_string(),
        said: Some(said.to_string()),
    }
}

/// What one line of yt-dlp's output turned out to be.
enum Line {
    Progress(Step),
    File(PathBuf),
    /// The height of the picture fetched.
    Height(u32),
    Other,
}

/// Reads one line, without ever letting an unfamiliar one matter.
fn read_line(line: &str) -> Line {
    let line = line.trim();
    if line.is_empty() {
        return Line::Other;
    }
    // `--progress-template download:...` names the kind of template; yt-dlp
    // prints only the JSON after it, so a progress line is bare JSON.
    if line.starts_with('{') {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
            if value.get("status").is_some() {
                return Line::Progress(read_step(&value));
            }
        }
        return Line::Other;
    }
    if let Some(tall) = line.strip_prefix(HEIGHT_LINE) {
        return tall.trim().parse().map(Line::Height).unwrap_or(Line::Other);
    }
    // The only other line Onsa asked for is the path of a finished file.
    let looks_like_a_path = Path::new(line).is_absolute();
    if looks_like_a_path {
        return Line::File(PathBuf::from(line));
    }
    Line::Other
}

/// Reads one progress report.
fn read_step(value: &serde_json::Value) -> Step {
    let number = |key: &str| value.get(key).and_then(serde_json::Value::as_f64);
    let done = number("downloaded_bytes");
    let total = number("total_bytes").or_else(|| number("total_bytes_estimate"));
    let finished = value.get("status").and_then(|status| status.as_str()) == Some("finished");
    Step {
        done,
        total,
        stage: finished.then_some("process"),
        fraction: match (done, total) {
            (Some(done), Some(total)) if total > 0.0 => Some((done / total).clamp(0.0, 1.0)),
            _ => None,
        },
        // A finished file says its average speed; nothing is moving now.
        speed: number("speed").filter(|_| !finished),
        eta: number("eta").filter(|_| !finished),
        name: value
            .get("info_dict")
            .and_then(|info| info.get("title"))
            .and_then(|title| title.as_str())
            .map(str::to_string)
            .or_else(|| text(value.get("filename")).map(|path| file_name(&path))),
    }
}

/// The last part of a path, whichever separator it uses, as a title: without
/// its extension or the `.video` a picture beside a song carries.
fn file_name(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let name = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    name.strip_suffix(".video").unwrap_or(name).to_string()
}

/// A string field that is there and says something.
fn text(value: Option<&serde_json::Value>) -> Option<String> {
    value
        .and_then(|value| value.as_str())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_web_address_is_handed_over() {
        assert!(is_a_url("https://example.com/watch?v=abc"));
        assert!(is_a_url("http://example.com/x"));
        for wrong in [
            "file:///C:/Windows/System32",
            "C:\\music\\song.mp3",
            "/etc/passwd",
            "ftp://example.com/x",
            "https://a b.com",
            "https://",
            "",
            "   ",
        ] {
            assert!(!is_a_url(wrong), "{wrong}");
        }
    }

    #[test]
    fn a_single_video_reads_as_one_entry() {
        let printed = r#"{
            "title": "Lampu Kota",
            "webpage_url": "https://example.com/watch?v=abc",
            "duration": 215.4,
            "uploader": "Lilith"
        }"#;
        let probe = read_probe(printed, "https://example.com/x").expect("read");
        assert!(!probe.playlist);
        assert_eq!(probe.entries.len(), 1);
        assert_eq!(probe.entries[0].title, "Lampu Kota");
        assert_eq!(probe.entries[0].seconds, Some(215.4));
        assert_eq!(probe.entries[0].uploader.as_deref(), Some("Lilith"));
    }

    #[test]
    fn a_playlist_reads_as_its_items() {
        let printed = r#"{
            "title": "Kota Sunyi",
            "entries": [
                { "url": "https://example.com/1", "title": "Satu", "duration": 100 },
                { "url": "https://example.com/2", "title": "Dua" },
                { "title": "no url at all" }
            ]
        }"#;
        let probe = read_probe(printed, "https://example.com/list").expect("read");
        assert!(probe.playlist);
        assert_eq!(probe.title, "Kota Sunyi");
        assert_eq!(
            probe.entries.len(),
            2,
            "the one nobody can fetch is left out"
        );
        assert_eq!(probe.entries[0].seconds, Some(100.0));
    }

    #[test]
    fn a_progress_line_is_read_and_anything_else_is_not() {
        let line = r#"{"status": "downloading", "downloaded_bytes": 500, "total_bytes": 2000, "speed": 125000.0, "eta": 12, "filename": "C:\\music\\Lampu Kota [abc].m4a"}"#;
        match read_line(line) {
            Line::Progress(step) => {
                assert_eq!(step.fraction, Some(0.25));
                assert_eq!(step.speed, Some(125_000.0));
                assert_eq!(step.eta, Some(12.0));
                assert_eq!(step.name.as_deref(), Some("Lampu Kota [abc]"));
                assert_eq!(
                    file_name("/m/Lampu Kota [abc].video.webm"),
                    "Lampu Kota [abc]"
                );
                assert_eq!((step.done, step.total), (Some(500.0), Some(2000.0)));
                assert_eq!(step.stage, None);
            }
            _ => panic!("that was a progress line"),
        }
        // A file fetched to the end goes on to be converted or joined.
        let line = r#"{"status": "finished", "downloaded_bytes": 2000, "total_bytes": 2000}"#;
        match read_line(line) {
            Line::Progress(step) => assert_eq!(step.stage, Some("process")),
            _ => panic!("that was a progress line"),
        }

        // Nothing else is allowed to matter.
        for other in [
            "[youtube] abc: Downloading webpage",
            "{not json at all",
            r#"{"no": "status"}"#,
            "WARNING: something",
            "",
        ] {
            assert!(matches!(read_line(other), Line::Other), "{other}");
        }
    }

    #[test]
    fn the_line_that_is_a_path_is_the_file_that_arrived() {
        let path = if cfg!(windows) {
            r"C:\music\Lilith\Lampu Kota [abc].m4a"
        } else {
            "/home/rian/music/Lilith/Lampu Kota [abc].m4a"
        };
        match read_line(path) {
            Line::File(found) => assert_eq!(found, PathBuf::from(path)),
            _ => panic!("that was the finished file"),
        }
    }

    #[test]
    fn a_progress_line_without_a_total_says_only_what_it_knows() {
        let line = r#"{"status": "downloading", "downloaded_bytes": 500}"#;
        match read_line(line) {
            Line::Progress(step) => {
                assert_eq!(step.fraction, None, "a bar with no length is not drawn");
                assert_eq!(step.speed, None);
            }
            _ => panic!("that was a progress line"),
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "onsa ytdlp {} {name} 音叉 テスト",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    /// Every file under `dir`, as paths relative to it.
    fn everything_in(dir: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in std::fs::read_dir(&next).expect("readable").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    found.push(path.strip_prefix(dir).expect("below").to_path_buf());
                }
            }
        }
        found.sort();
        found
    }

    #[test]
    fn only_the_finished_file_reaches_the_library() {
        let root = scratch("hand over");
        let work = root.join("work");
        let library = root.join("Musik Saya").join("Unduhan");
        let artist = work.join("Lilith");
        std::fs::create_dir_all(&artist).unwrap();
        // What yt-dlp leaves while it converts: the audio it fetched, the
        // thumbnail it has not embedded yet, and the finished file.
        std::fs::write(artist.join("Lampu Kota [abc].m4a"), b"before").unwrap();
        std::fs::write(artist.join("Lampu Kota [abc].webp"), b"cover").unwrap();
        let finished = artist.join("Lampu Kota [abc].mp3");
        std::fs::write(&finished, b"after").unwrap();

        let placed = hand_over(&work, &library, &finished, &[]).expect("moved");
        assert_eq!(placed, library.join("Lilith").join("Lampu Kota [abc].mp3"));
        assert_eq!(std::fs::read(&placed).unwrap(), b"after");
        assert_eq!(
            everything_in(&library),
            vec![PathBuf::from("Lilith").join("Lampu Kota [abc].mp3")],
            "nothing else ever enters the library folder"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn captions_are_taken_in_the_language_the_title_is_written_in() {
        let all = ["de", "en", "id", "ja", "ko", "zh-Hans"];
        let pick = |title: &str, languages: &[&str]| {
            sung_in(title, languages).map(|at| languages[at].to_string())
        };
        assert_eq!(
            pick("愛されなくても君がいる feat. 初音ミク", &all).as_deref(),
            Some("ja")
        );
        assert_eq!(pick("밤편지", &all).as_deref(), Some("ko"));
        assert_eq!(pick("月亮代表我的心", &all).as_deref(), Some("zh-Hans"));
        assert_eq!(pick("Lampu Kota", &["id"]).as_deref(), Some("id"));
        assert_eq!(pick("Lampu Kota", &all).as_deref(), Some("en"));
        assert_eq!(pick("ラビットホール", &["en"]), None);

        let root = scratch("captions");
        let song = root.join("library").join("夜 [x].opus");
        std::fs::create_dir_all(song.parent().unwrap()).unwrap();
        std::fs::write(&song, b"song").unwrap();
        let work = root.join("work").join("Lilith");
        std::fs::create_dir_all(&work).unwrap();
        let vtt = "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\n夜の歌\nyoru no uta\n";
        std::fs::write(work.join("夜 [x].ja.vtt"), vtt).unwrap();
        std::fs::write(
            work.join("夜 [x].en.vtt"),
            "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nnight\n",
        )
        .unwrap();
        lyrics_from_subtitles(&root.join("work"), &song);
        let lrc = song.with_extension("lrc");
        assert_eq!(std::fs::read_to_string(&lrc).unwrap(), "[00:01.00]夜の歌\n");
        // A `.lrc` already there is never written over.
        std::fs::write(&lrc, "mine").unwrap();
        lyrics_from_subtitles(&root.join("work"), &song);
        assert_eq!(std::fs::read_to_string(&lrc).unwrap(), "mine");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_shared_credit_lands_in_the_main_artists_folder() {
        let root = scratch("artist folder");
        let library = root.join("Unduhan");
        std::fs::create_dir_all(library.join("DECO_27")).unwrap();
        let joined = vec!["Tyler, the Creator".to_string()];
        for (written, folder) in [
            ("DECO*27, 初音ミク", "DECO_27"),
            ("deco27 feat. 初音ミク", "DECO_27"),
            ("Lilith & ミナ", "Lilith"),
            ("Tyler, the Creator, Kali Uchis", "Tyler, the Creator"),
            ("ヒトリエ ⧸ wowaka", "ヒトリエ ⧸ wowaka"),
        ] {
            assert_eq!(
                artist_folder(&library, written, &joined),
                folder,
                "{written}"
            );
        }
        let work = root.join("work");
        // yt-dlp writes `*` as `＊` on Windows.
        let song = work
            .join("DECO＊27, 初音ミク")
            .join("ラビットホール [x].opus");
        std::fs::create_dir_all(song.parent().unwrap()).unwrap();
        std::fs::write(&song, b"song").unwrap();
        let placed = hand_over(&work, &library, &song, &joined).expect("moved");
        assert_eq!(
            placed,
            library.join("DECO_27").join("ラビットホール [x].opus")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn what_yt_dlp_finished_is_found_by_looking_not_by_its_word() {
        let root = scratch("finished");
        let artist = root.join("officialpsy");
        std::fs::create_dir_all(&artist).unwrap();
        // The real name, which the printed one lost its Korean from.
        let real = artist.join("PSY - GANGNAM STYLE(강남스타일) MV [9bZkp7q19f0].mp3");
        std::fs::write(&real, b"audio").unwrap();
        std::fs::write(artist.join("PSY [9bZkp7q19f0].webp"), b"a cover left over").unwrap();
        let thumb = artist.join("PSY - GANGNAM STYLE(강남스타일) MV [9bZkp7q19f0].thumb.jpg");
        let video = artist.join("PSY - GANGNAM STYLE(강남스타일) MV [9bZkp7q19f0].video.webm");
        std::fs::write(&thumb, b"thumbnail").unwrap();
        std::fs::write(&video, b"picture").unwrap();
        assert_eq!(finished_in(&root), (vec![thumb, video.clone()], vec![real]));
        assert!(is_video_beside(&video));
        assert_eq!(finished_in(&root.join("nowhere")), (vec![], vec![]));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn across_drives_the_copy_is_hidden_until_it_is_whole() {
        let root = scratch("copy");
        let from = root.join("work").join("Lampu Kota [abc].flac");
        std::fs::create_dir_all(from.parent().unwrap()).unwrap();
        std::fs::write(&from, b"audio").unwrap();
        let target = root.join("library").join("Lampu Kota [abc].flac");
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();

        copy_into_place(&from, &target).expect("copied");
        assert_eq!(std::fs::read(&target).unwrap(), b"audio");
        assert!(!from.exists(), "the working copy goes");
        assert_eq!(
            everything_in(&root.join("library")),
            vec![PathBuf::from("Lampu Kota [abc].flac")],
            "no hidden name is left behind"
        );
        // And the hidden name is one no scanner reads as audio.
        let arriving = format!(".Lampu Kota [abc].flac.{ARRIVING}");
        assert!(!onsa_library::scan::is_supported(Path::new(&arriving)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn yt_dlp_is_told_to_work_outside_the_library() {
        let work = if cfg!(windows) {
            PathBuf::from(r"C:\cache\downloads")
        } else {
            PathBuf::from("/home/rian/.cache/onsa/downloads/7")
        };
        let args = arguments(
            "https://example.com/v",
            Format::Mp3,
            &work,
            Contents::default(),
            None,
            None,
        );
        let pattern = args
            .iter()
            .position(|one| one == "-o")
            .and_then(|at| args.get(at + 1))
            .expect("an output pattern");
        assert!(
            Path::new(pattern).starts_with(&work),
            "{pattern:?} is not in the folder yt-dlp works in"
        );
    }

    /// The arguments as words, which is how these tests read them.
    #[test]
    fn a_video_is_the_picture_only_and_lands_beside_the_song() {
        let ffmpeg = PathBuf::from("/usr/bin/ffmpeg");
        let song = Path::new("/music/ミナ/夜明け 100% [abc].opus");
        let pattern = named_pattern(Path::new("/work"), song);
        assert!(
            pattern.to_string_lossy().ends_with("夜明け 100%% [abc]"),
            "a % in the name is not read as a field: {pattern:?}"
        );
        let words: Vec<String> = video_arguments(
            "https://example.com/v",
            &pattern,
            true,
            1080,
            Some(&ffmpeg),
            None,
        )
        .iter()
        .map(|one| one.to_string_lossy().to_string())
        .collect();
        assert!(words.contains(&WANTED_VIDEO.to_string()));
        assert!(
            !words.contains(&"-x".to_string()),
            "nothing is extracted from a picture"
        );
        assert!(words.iter().any(|word| word.ends_with(".video.%(ext)s")));
        assert!(words
            .iter()
            .any(|word| word.starts_with("thumbnail:") && word.ends_with(".thumb.%(ext)s")));
        assert_eq!(
            words.last().map(String::as_str),
            Some("https://example.com/v")
        );

        // No thumbnail without ffmpeg to make it a JPEG, nor when not asked.
        for (thumb, ffmpeg) in [(true, None), (false, Some(ffmpeg.as_path()))] {
            let words: Vec<String> =
                video_arguments("https://example.com/v", &pattern, thumb, 1080, ffmpeg, None)
                    .iter()
                    .map(|one| one.to_string_lossy().to_string())
                    .collect();
            assert!(!words.contains(&"--write-thumbnail".to_string()));
        }

        // The size shown before a download is the format that would be picked.
        let formats: Vec<serde_json::Value> = serde_json::from_str(
            r#"[{"vcodec":"vp09.00.40.08","height":1080,"filesize":30,"tbr":2.0,"ext":"webm"},
                {"vcodec":"vp09.00.50.08","height":1440,"filesize":200,"tbr":9.0,"ext":"webm"},
                {"vcodec":"av01.0.12M.08","height":2160,"filesize":300,"tbr":20.0,"ext":"mp4"},
                {"vcodec":"avc1.640028","height":1080,"filesize":90,"tbr":4.0,"ext":"mp4"},
                {"vcodec":"none","acodec":"opus","filesize":3}]"#,
        )
        .unwrap_or_default();
        let sizes = video_sizes(&formats);
        assert_eq!(
            sizes,
            vec![
                VideoSize {
                    height: 1080,
                    got: 1080,
                    bytes: 30
                },
                VideoSize {
                    height: 1440,
                    got: 1440,
                    bytes: 200
                },
                // No VP9 4K: the tallest VP9 below it.
                VideoSize {
                    height: 2160,
                    got: 1440,
                    bytes: 200
                },
            ]
        );

        // Taller pictures are VP9 up to the height asked, then 1080p as before.
        let tall: Vec<String> =
            video_arguments("https://example.com/v", &pattern, false, 2160, None, None)
                .iter()
                .map(|one| one.to_string_lossy().to_string())
                .collect();
        assert!(tall.contains(&wanted_video(2160)));
        assert!(wanted_video(2160).starts_with("bestvideo[vcodec^=vp9][height<=2160]/"));
        assert!(wanted_video(2160).ends_with(WANTED_VIDEO));
        assert!(matches!(read_line("onsa-height 1440"), Line::Height(1440)));
        assert!(matches!(read_line("onsa-height NA"), Line::Other));

        // A song download keeps its thumbnail beside it, when it can.
        let words = words_of(Format::Original, Some(&ffmpeg));
        assert!(words.contains(&"--write-thumbnail".to_string()));
        assert!(!words_of(Format::Original, None).contains(&"--write-thumbnail".to_string()));
    }

    #[test]
    fn what_goes_into_a_download_can_be_left_out() {
        let ffmpeg = PathBuf::from("/usr/bin/ffmpeg");
        let all = words_of(Format::Mp3, Some(&ffmpeg));
        for wanted in [
            "--embed-thumbnail",
            "--write-thumbnail",
            "--write-subs",
            "--embed-metadata",
        ] {
            assert!(all.contains(&wanted.to_string()), "{wanted}");
        }
        assert!(!all.contains(&"--parse-metadata".to_string()));
        assert!(all.windows(2).any(|pair| pair == ["--audio-quality", "0"]));

        let none = Contents {
            description: false,
            thumbnail: false,
            cover: false,
            subtitles: false,
        };
        let words: Vec<String> = arguments(
            "https://example.com/watch?v=abc",
            Format::Original,
            Path::new("/music"),
            none,
            Some(&ffmpeg),
            None,
        )
        .iter()
        .map(|one| one.to_string_lossy().to_string())
        .collect();
        for gone in ["--embed-thumbnail", "--write-thumbnail", "--write-subs"] {
            assert!(!words.contains(&gone.to_string()), "{gone}");
        }
        // The tags still come, without the description.
        assert!(words.contains(&"--embed-metadata".to_string()));
        assert!(words.contains(&":(?P<meta_description>)".to_string()));
        assert!(words.contains(&":(?P<meta_synopsis>)".to_string()));
    }

    fn words_of(format: Format, ffmpeg: Option<&Path>) -> Vec<String> {
        words_with(format, ffmpeg, None)
    }

    fn words_with(format: Format, ffmpeg: Option<&Path>, deno: Option<&Path>) -> Vec<String> {
        arguments(
            "https://example.com/watch?v=abc",
            format,
            Path::new("/music"),
            Contents::default(),
            ffmpeg,
            deno,
        )
        .iter()
        .map(|one| one.to_string_lossy().to_string())
        .collect()
    }

    /// Where Deno is only said when Onsa has one to point at.
    ///
    /// yt-dlp looks along PATH for a JavaScript runtime by itself. Telling
    /// it about one that is not there would be worse than saying nothing,
    /// and saying nothing when Onsa has fetched one would waste it.
    #[test]
    fn a_deno_onsa_fetched_is_the_one_yt_dlp_is_told_about() {
        let plain = words_of(Format::Original, None);
        assert!(
            !plain.iter().any(|word| word.starts_with("--js-runtimes")),
            "nothing is said when there is no Deno: {plain:?}"
        );

        let deno = PathBuf::from("/home/someone/.onsa/bin/deno");
        let words = words_with(Format::Original, None, Some(&deno));
        let at = words
            .iter()
            .position(|word| word == "--js-runtimes")
            .expect("it is told where Deno is");
        assert_eq!(
            words[at + 1],
            format!("deno:{}", deno.display()),
            "the shape the installed yt-dlp documents: RUNTIME[:PATH]"
        );
    }

    #[test]
    fn what_onsa_asks_yt_dlp_for_is_readable_at_a_glance() {
        let ffmpeg = PathBuf::from("/usr/bin/ffmpeg");
        let words = words_of(Format::Original, Some(&ffmpeg));

        assert!(words.contains(&"-x".to_string()), "audio only");
        assert!(words.contains(&"--embed-metadata".to_string()));
        assert!(
            words.contains(&"--no-playlist".to_string()),
            "one at a time"
        );
        // The best audio, whatever its container (SPEC §7.2, after M11).
        assert!(words.contains(&"bestaudio".to_string()));
        assert_eq!(
            words.last().map(String::as_str),
            Some("https://example.com/watch?v=abc"),
            "the URL is an argument, and the last one"
        );
    }

    #[test]
    fn without_ffmpeg_nothing_is_asked_that_needs_it() {
        // A machine with no ffmpeg cannot extract, cannot write tags in and
        // cannot put a cover in. Asking anyway fails the whole download, so
        // Onsa asks for the audio as it is and says nothing about the rest.
        let words = words_of(Format::Original, None);
        for needs_it in [
            "-x",
            "--embed-metadata",
            "--embed-thumbnail",
            "--ffmpeg-location",
            "--audio-format",
        ] {
            assert!(!words.contains(&needs_it.to_string()), "{needs_it}");
        }
        assert!(
            words.contains(&WANTED_AS_IS.to_string()),
            "the audio is still asked for, in a container that works as it is"
        );
    }

    #[test]
    fn a_conversion_says_which_one() {
        let ffmpeg = PathBuf::from("/usr/bin/ffmpeg");
        for (format, name) in [(Format::Mp3, "mp3"), (Format::Flac, "flac")] {
            let words = words_of(format, Some(&ffmpeg));
            assert!(words.contains(&"--audio-format".to_string()));
            assert!(words.contains(&name.to_string()));
        }
        // And a conversion asked for without one is simply not asked for:
        // the interface does not offer it, and the arguments do not carry it.
        let words = words_of(Format::Mp3, None);
        assert!(!words.contains(&"mp3".to_string()));
    }

    #[test]
    fn a_complaint_becomes_something_the_window_can_say() {
        let cases = [
            (
                "ERROR: Postprocessing: ffmpeg not found. Please install",
                "noFfmpeg",
            ),
            (
                "ERROR: ffprobe and ffmpeg not found. Please install",
                "noFfmpeg",
            ),
            (
                "ERROR: [youtube] abc: Requested format is not available",
                "noPlayableFormat",
            ),
            (
                "ERROR: Unsupported URL: https://example.com/",
                "unsupportedSite",
            ),
            (
                "ERROR: [youtube] abc: Sign in to confirm your age",
                "needsSignIn",
            ),
            (
                "ERROR: [youtube] abc: Private video. Sign in if you have been granted access",
                "needsSignIn",
            ),
            (
                "ERROR: [youtube] abc: The uploader has not made this video available in your country",
                "geoBlocked",
            ),
            ("ERROR: [youtube] abc: Video unavailable", "gone"),
            (
                "ERROR: unable to download webpage: HTTP Error 404: Not Found",
                "gone",
            ),
            ("ERROR: HTTP Error 429: Too Many Requests", "tooManyAsks"),
            (
                "ERROR: [generic] Unable to download webpage: HTTP Error 503: Service Unavailable",
                "siteBroken",
            ),
            ("ERROR: HTTP Error 403: Forbidden", "siteRefused"),
            (
                "ERROR: [youtube] abc: Sign in to confirm you’re not a bot. Use --cookies-from-browser or --cookies for the authentication.",
                "notABot",
            ),
            (
                "ERROR: unable to download webpage: <urlopen error [Errno 111] Connection refused>",
                "cannotReach",
            ),
        ];
        for (said, code) in cases {
            let trouble = why_of(said);
            assert_eq!(trouble.code, code, "for: {said}");
            // Whatever the word, the program's own sentence is kept.
            assert_eq!(trouble.said.as_deref(), Some(said));
        }

        // A complaint nothing recognises still carries its own sentence.
        let strange = why_of("ERROR: something nobody has seen before");
        assert_eq!(strange.code, "other");
        assert_eq!(
            strange.said.as_deref(),
            Some("ERROR: something nobody has seen before")
        );
    }

    #[test]
    fn every_format_survives_the_round_trip_to_its_name() {
        for format in [Format::Original, Format::Mp3, Format::Flac] {
            assert_eq!(Format::from_name(format.name()), Some(format));
        }
        assert_eq!(Format::from_name("wav"), None);
    }
}
