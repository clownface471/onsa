//! Reading tags and stream properties with lofty (SPEC §5.2).

use std::path::Path;

use lofty::file::FileType;
use lofty::picture::PictureType;
use lofty::prelude::{Accessor, AudioFile, ItemKey, TaggedFileExt};

/// What the library keeps about one file, straight from the file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrackMeta {
    /// Length in milliseconds.
    pub duration_ms: Option<i64>,
    /// Container or codec name, for display.
    pub codec: Option<String>,
    /// Sample rate in Hz.
    pub sample_rate: Option<u32>,
    /// Bits per sample, for lossless formats.
    pub bit_depth: Option<u8>,
    /// Channel count.
    pub channels: Option<u8>,
    /// Bitrate in kbit/s.
    pub bitrate: Option<u32>,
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
    /// Tracks on the disc.
    pub track_total: Option<u32>,
    /// Disc number.
    pub disc_number: Option<u32>,
    /// Discs in the set.
    pub disc_total: Option<u32>,
    /// Year.
    pub year: Option<i32>,
    /// Genre.
    pub genre: Option<String>,
    /// Composer.
    pub composer: Option<String>,
    /// ReplayGain track gain in dB.
    pub rg_track_gain: Option<f64>,
    /// ReplayGain track peak, linear.
    pub rg_track_peak: Option<f64>,
    /// ReplayGain album gain in dB.
    pub rg_album_gain: Option<f64>,
    /// ReplayGain album peak, linear.
    pub rg_album_peak: Option<f64>,
    /// The embedded cover: the front cover when marked, else the first
    /// picture.
    pub picture: Option<Vec<u8>>,
}

/// Reads one file. The error is a readable reason, kept for the log; the
/// caller records the file as failed.
pub fn read(path: &Path) -> Result<TrackMeta, String> {
    if is_matroska(path) {
        return read_matroska(path);
    }
    let tagged = lofty::read_from_path(path).map_err(|error| error.to_string())?;
    let properties = tagged.properties();
    let duration = properties.duration().as_millis() as i64;
    let mut meta = TrackMeta {
        duration_ms: (duration > 0).then_some(duration),
        codec: Some(codec_name(tagged.file_type())),
        sample_rate: properties.sample_rate(),
        bit_depth: properties.bit_depth(),
        channels: properties.channels(),
        bitrate: properties
            .audio_bitrate()
            .or_else(|| properties.overall_bitrate()),
        ..TrackMeta::default()
    };

    if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
        meta.title = clean(tag.title().as_deref());
        meta.artist = clean(tag.artist().as_deref());
        meta.album = clean(tag.album().as_deref());
        meta.genre = clean(tag.genre().as_deref());
        meta.album_artist = clean(tag.get_string(ItemKey::AlbumArtist));
        meta.composer = clean(tag.get_string(ItemKey::Composer));
        meta.track_number = tag.track();
        meta.track_total = tag.track_total();
        meta.disc_number = tag.disk();
        meta.disc_total = tag.disk_total();
        meta.year = tag
            .date()
            .map(|date| i32::from(date.year))
            .or_else(|| tag.get_string(ItemKey::Year).and_then(leading_year));
        meta.rg_track_gain = tag.get_string(ItemKey::ReplayGainTrackGain).and_then(gain);
        meta.rg_track_peak = tag
            .get_string(ItemKey::ReplayGainTrackPeak)
            .and_then(number);
        meta.rg_album_gain = tag.get_string(ItemKey::ReplayGainAlbumGain).and_then(gain);
        meta.rg_album_peak = tag
            .get_string(ItemKey::ReplayGainAlbumPeak)
            .and_then(number);
    }

    // The picture may sit in any of the file's tags.
    meta.picture = tagged
        .tags()
        .iter()
        .flat_map(|tag| tag.pictures())
        .min_by_key(|picture| picture.pic_type() != PictureType::CoverFront)
        .map(|picture| picture.data().to_vec());
    Ok(meta)
}

/// Where a downloaded song came from (SPEC M18): yt-dlp's
/// `--embed-metadata` writes the page's address into the comment (and into
/// `PURL`, which lofty's common tag does not carry). `None` when the
/// comment is not a web address.
pub fn source_url(path: &Path) -> Option<String> {
    let tagged = lofty::read_from_path(path).ok()?;
    tagged.tags().iter().find_map(|tag| {
        tag.items().find_map(|item| {
            // lofty reads a Vorbis `COMMENT` as a description.
            let fits = matches!(item.key(), ItemKey::Comment | ItemKey::Description);
            let text = item.value().text()?.trim();
            (fits
                && (text.starts_with("https://") || text.starts_with("http://"))
                && !text.contains(char::is_whitespace))
            .then(|| text.to_string())
        })
    })
}

/// WebM and Matroska, which lofty does not read (SPEC M18).
fn is_matroska(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("webm") || extension.eq_ignore_ascii_case("mkv")
        })
}

/// Reads a WebM or Matroska file through symphonia, which the engine plays
/// it with: the audio track's properties and the tags it knows.
fn read_matroska(path: &Path) -> Result<TrackMeta, String> {
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::{FormatOptions, TrackType};
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::{MetadataOptions, StandardTag};

    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mkv");
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|error| error.to_string())?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or("no audio track")?;
    let audio = track
        .codec_params
        .as_ref()
        .and_then(|params| params.audio());
    let duration_ms = track
        .time_base
        .zip(track.duration)
        .and_then(|(base, duration)| base.calc_duration(duration))
        .map(|time| time.as_millis() as i64)
        .filter(|ms| *ms > 0);
    let mut meta = TrackMeta {
        duration_ms,
        codec: Some(
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("webm"))
            {
                "WebM".into()
            } else {
                "Matroska".into()
            },
        ),
        sample_rate: audio.and_then(|audio| audio.sample_rate),
        channels: audio
            .and_then(|audio| audio.channels.as_ref())
            .and_then(|channels| u8::try_from(channels.count()).ok()),
        ..TrackMeta::default()
    };
    // symphonia leaves the segment's own title and length unread; both sit
    // in its Info element near the start of the file.
    let (title, length) = segment_info(path);
    meta.title = title;
    meta.duration_ms = meta.duration_ms.or(length);
    let mut metadata = format.metadata();
    if let Some(revision) = metadata.skip_to_latest() {
        let tags = revision.media.tags.iter().chain(
            revision
                .per_track
                .iter()
                .flat_map(|track| &track.metadata.tags),
        );
        for tag in tags {
            let (slot, value) = match &tag.std {
                Some(StandardTag::TrackTitle(value)) => (&mut meta.title, value),
                Some(StandardTag::Artist(value)) => (&mut meta.artist, value),
                Some(StandardTag::Album(value)) => (&mut meta.album, value),
                Some(StandardTag::AlbumArtist(value)) => (&mut meta.album_artist, value),
                Some(StandardTag::Genre(value)) => (&mut meta.genre, value),
                Some(StandardTag::Composer(value)) => (&mut meta.composer, value),
                _ => continue,
            };
            if slot.is_none() {
                *slot = clean(Some(value.as_str()));
            }
        }
    }
    Ok(meta)
}

/// The title and length in milliseconds kept in a Matroska segment's Info
/// element, read from the first 256 KiB of the file.
fn segment_info(path: &Path) -> (Option<String>, Option<i64>) {
    use std::io::Read;
    let mut head = Vec::new();
    let read =
        std::fs::File::open(path).and_then(|file| file.take(256 * 1024).read_to_end(&mut head));
    if read.is_err() {
        return (None, None);
    }
    info_fields(&head)
}

/// Reads an EBML variable-length number at `at`: its value and its length.
fn vint(bytes: &[u8], at: usize) -> Option<(u64, usize)> {
    let first = *bytes.get(at)?;
    let length = first.leading_zeros() as usize + 1;
    if length > 8 {
        return None;
    }
    let mut value = u64::from(first) & (0xFF >> length);
    for offset in 1..length {
        value = (value << 8) | u64::from(*bytes.get(at + offset)?);
    }
    Some((value, length))
}

/// The Info element's Title (0x7BA9), Duration (0x4489) and TimecodeScale
/// (0x2AD7B1, one million nanoseconds when absent).
fn info_fields(bytes: &[u8]) -> (Option<String>, Option<i64>) {
    const INFO: [u8; 4] = [0x15, 0x49, 0xA9, 0x66];
    // The id also appears earlier as a reference in the SeekHead, so every
    // place it appears is read until one holds what is looked for.
    bytes
        .windows(4)
        .enumerate()
        .filter(|(_, window)| *window == INFO)
        .map(|(start, _)| info_at(bytes, start))
        .find(|found| *found != (None, None))
        .unwrap_or((None, None))
}

fn info_at(bytes: &[u8], start: usize) -> (Option<String>, Option<i64>) {
    let Some((size, size_length)) = vint(bytes, start + 4) else {
        return (None, None);
    };
    let body = start + 4 + size_length;
    let end = bytes.len().min(body.saturating_add(size as usize));
    let (mut title, mut duration, mut scale) = (None, None, 1_000_000.0);
    let mut at = body;
    while at < end {
        // An element id keeps its length marker; ids here are 2 or 3 bytes.
        let Some((_, id_length)) = vint(bytes, at) else {
            break;
        };
        let id = &bytes[at..(at + id_length).min(end)];
        let Some((size, size_length)) = vint(bytes, at + id_length) else {
            break;
        };
        let data = at + id_length + size_length;
        let Some(value) = bytes.get(data..data.saturating_add(size as usize)) else {
            break;
        };
        match id {
            [0x7B, 0xA9] => title = clean(std::str::from_utf8(value).ok()),
            [0x44, 0x89] => {
                duration = match value.len() {
                    4 => value
                        .try_into()
                        .ok()
                        .map(|raw| f64::from(f32::from_be_bytes(raw))),
                    8 => value.try_into().ok().map(f64::from_be_bytes),
                    _ => None,
                }
            }
            [0x2A, 0xD7, 0xB1] => {
                scale = value
                    .iter()
                    .fold(0u64, |acc, byte| (acc << 8) | u64::from(*byte))
                    as f64
            }
            _ => {}
        }
        at = data + value.len();
    }
    let length = duration
        .map(|ticks| (ticks * scale / 1_000_000.0).round() as i64)
        .filter(|ms| *ms > 0);
    (title, length)
}

fn codec_name(file_type: FileType) -> String {
    match file_type {
        FileType::Flac => "FLAC".into(),
        FileType::Mpeg => "MP3".into(),
        FileType::Mp4 => "MP4".into(),
        FileType::Aac => "AAC".into(),
        FileType::Vorbis => "Vorbis".into(),
        FileType::Opus => "Opus".into(),
        FileType::Wav => "WAV".into(),
        FileType::Aiff => "AIFF".into(),
        other => format!("{other:?}"),
    }
}

/// Trimmed text; nothing when empty.
fn clean(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// The year at the start of a date such as `2011-04-03`.
fn leading_year(text: &str) -> Option<i32> {
    text.trim()
        .get(..4)
        .and_then(|year| year.parse().ok())
        .filter(|year| (1000..=9999).contains(year))
}

/// A ReplayGain gain such as `-6.54 dB`.
fn gain(text: &str) -> Option<f64> {
    number(
        text.trim()
            .trim_end_matches(|c: char| c.is_ascii_alphabetic() || c.is_whitespace()),
    )
}

fn number(text: &str) -> Option<f64> {
    text.trim()
        .trim_start_matches('+')
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_loose_values() {
        assert_eq!(leading_year("2011-04-03"), Some(2011));
        assert_eq!(leading_year("97"), None);
        assert_eq!(gain("-6.54 dB"), Some(-6.54));
        assert_eq!(gain("+1,5 dB"), Some(1.5));
        assert_eq!(number("0.988"), Some(0.988));
        assert_eq!(clean(Some("  ")), None);
        assert_eq!(clean(Some(" 夜明け ")), Some("夜明け".into()));
    }

    #[test]
    fn reads_a_matroska_title_and_length() {
        // Info: TimecodeScale 1 ms, Duration 3000.0 (f64), Title "夜明け".
        let title = "夜明け".as_bytes();
        let mut info = vec![0x2A, 0xD7, 0xB1, 0x83, 0x0F, 0x42, 0x40];
        info.extend([0x44, 0x89, 0x88]);
        info.extend(3000.0f64.to_be_bytes());
        info.extend([0x7B, 0xA9, 0x80 | title.len() as u8]);
        info.extend(title);
        let mut file = vec![0x1A, 0x45, 0xDF, 0xA3, 0x80, 0x15, 0x49, 0xA9, 0x66];
        file.push(0x80 | info.len() as u8);
        file.extend(info);
        assert_eq!(info_fields(&file), (Some("夜明け".into()), Some(3000)));
        assert_eq!(info_fields(b"not matroska"), (None, None));
    }

    #[test]
    fn a_file_that_is_not_audio_is_an_error() {
        let path = std::env::temp_dir().join(format!("onsa tags {}.flac", std::process::id()));
        std::fs::write(&path, b"definitely not flac").unwrap();
        assert!(read(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
