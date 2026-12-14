//! How tall a video beside a song is, read from its container's header.
//!
//! Only as much of WebM (Matroska) and MP4 as it takes to find the picture's
//! height: sync leaves videos taller than 1080p on the laptop (M20 5), and
//! nothing else in Onsa reads video headers.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// How much of a WebM is read looking for its tracks. They come before the
/// first cluster, a few kilobytes in.
const WEBM_HEAD: u64 = 1 << 20;
/// The largest `moov` box read whole. A music video's is well under a megabyte.
const MOOV_MOST: u64 = 16 << 20;

/// The picture's height in pixels, when the file says.
pub fn height(path: &Path) -> Option<u32> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    let mut file = File::open(path).ok()?;
    match ext.as_str() {
        "webm" | "mkv" => {
            let mut head = Vec::new();
            file.take(WEBM_HEAD).read_to_end(&mut head).ok()?;
            webm_height(&head)
        }
        "mp4" | "m4v" => mp4_height(&mut file),
        _ => None,
    }
}

/// An EBML variable-length number at `at`: its value (with the length
/// marker kept for an ID, dropped for a size), its length, and whether it
/// is the "unknown size" pattern.
fn vint(bytes: &[u8], at: usize, id: bool) -> Option<(u64, usize, bool)> {
    let first = *bytes.get(at)?;
    let len = first.leading_zeros() as usize + 1;
    if len > 8 {
        return None;
    }
    let mut value = if id {
        u64::from(first)
    } else {
        u64::from(first) & (0xFF >> len)
    };
    for i in 1..len {
        value = (value << 8) | u64::from(*bytes.get(at + i)?);
    }
    let unknown = !id && value == (1u64 << (7 * len)) - 1;
    Some((value, len, unknown))
}

/// Walks Segment → Tracks → TrackEntry → Video → PixelHeight.
fn webm_height(bytes: &[u8]) -> Option<u32> {
    const SEGMENT: u64 = 0x1853_8067;
    const TRACKS: u64 = 0x1654_AE6B;
    const TRACK_ENTRY: u64 = 0xAE;
    const VIDEO: u64 = 0xE0;
    const PIXEL_HEIGHT: u64 = 0xBA;
    const CLUSTER: u64 = 0x1F43_B675;

    let mut at = 0;
    let mut end = bytes.len();
    while at < end {
        let (id, id_len, _) = vint(bytes, at, true)?;
        let (size, size_len, unknown) = vint(bytes, at + id_len, false)?;
        let body = at + id_len + size_len;
        let stop = if unknown {
            end
        } else {
            body.saturating_add(usize::try_from(size).ok()?).min(end)
        };
        match id {
            // Containers: step inside, and stay within them.
            SEGMENT | TRACKS | TRACK_ENTRY | VIDEO => {
                at = body;
                end = stop;
            }
            PIXEL_HEIGHT => {
                let raw = bytes.get(body..stop)?;
                if raw.is_empty() || raw.len() > 4 {
                    return None;
                }
                return Some(raw.iter().fold(0u32, |v, b| (v << 8) | u32::from(*b)));
            }
            // The pictures themselves: the tracks were not before them.
            CLUSTER => return None,
            _ => at = stop,
        }
    }
    None
}

/// Reads an MP4's `moov` box, wherever it is, and takes the tallest track
/// header (an audio track's is zero).
fn mp4_height(file: &mut File) -> Option<u32> {
    let total = file.metadata().ok()?.len();
    let mut at = 0u64;
    while at + 8 <= total {
        file.seek(SeekFrom::Start(at)).ok()?;
        let mut head = [0u8; 16];
        file.read_exact(&mut head[..8]).ok()?;
        let mut size = u64::from(u32::from_be_bytes(head[..4].try_into().ok()?));
        let mut header = 8;
        if size == 1 {
            file.read_exact(&mut head[8..16]).ok()?;
            size = u64::from_be_bytes(head[8..16].try_into().ok()?);
            header = 16;
        } else if size == 0 {
            size = total - at;
        }
        if size < header {
            return None;
        }
        if &head[4..8] == b"moov" {
            let body = size - header;
            if body > MOOV_MOST {
                return None;
            }
            let mut moov = vec![0u8; usize::try_from(body).ok()?];
            file.read_exact(&mut moov).ok()?;
            return tallest_track(&moov);
        }
        at = at.checked_add(size)?;
    }
    None
}

/// The boxes directly inside `bytes`, as (kind, body).
fn boxes(bytes: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut at = 0usize;
    std::iter::from_fn(move || {
        let size =
            usize::try_from(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?)).ok()?;
        let kind = bytes.get(at + 4..at + 8)?;
        let body = bytes.get(at + 8..at.checked_add(size)?)?;
        at += size.max(8);
        Some((kind, body))
    })
}

fn tallest_track(moov: &[u8]) -> Option<u32> {
    boxes(moov)
        .filter(|(kind, _)| *kind == b"trak")
        .flat_map(|(_, trak)| boxes(trak))
        .filter(|(kind, _)| *kind == b"tkhd")
        // The height is the box's last four bytes, 16.16 fixed point, in
        // both versions of the track header.
        .filter_map(|(_, tkhd)| {
            let last = tkhd.get(tkhd.len().checked_sub(4)?..)?;
            Some(u32::from_be_bytes(last.try_into().ok()?) >> 16)
        })
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(id: &[u8], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        // An eight-byte size, as some muxers write.
        out.push(0x01);
        out.extend_from_slice(&(body.len() as u64).to_be_bytes()[1..]);
        out.extend_from_slice(body);
        out
    }

    #[test]
    fn a_webm_says_how_tall_it_is() {
        let height = element(&[0xBA], &1440u16.to_be_bytes());
        let width = element(&[0xB0], &2560u16.to_be_bytes());
        let video = element(&[0xE0], &[width, height].concat());
        let entry = element(&[0xAE], &[element(&[0xD7], &[1]), video].concat());
        let tracks = element(&[0x16, 0x54, 0xAE, 0x6B], &entry);
        let info = element(&[0x15, 0x49, 0xA9, 0x66], &[0; 12]);
        // A live-written segment, with its size unknown.
        let mut file = element(&[0x1A, 0x45, 0xDF, 0xA3], &[0x42, 0x86, 0x81, 0x01]);
        file.extend_from_slice(&[
            0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        ]);
        file.extend(info);
        file.extend(tracks);
        assert_eq!(webm_height(&file), Some(1440));
        assert_eq!(webm_height(&file[..20]), None);
    }

    fn mp4_box(kind: &[u8], body: &[u8]) -> Vec<u8> {
        let mut out = u32::try_from(body.len() + 8)
            .unwrap_or(0)
            .to_be_bytes()
            .to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out
    }

    fn tkhd(height: u32) -> Vec<u8> {
        let mut body = vec![0u8; 76];
        body.extend_from_slice(&(1920u32 << 16).to_be_bytes());
        body.extend_from_slice(&(height << 16).to_be_bytes());
        mp4_box(b"tkhd", &body)
    }

    #[test]
    fn an_mp4_says_how_tall_it_is_with_moov_last() {
        let dir = std::env::temp_dir().join(format!("onsa-video-height-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok();
        let path = dir.join("夜明け テスト.video.mp4");
        let moov = mp4_box(
            b"moov",
            &[mp4_box(b"trak", &tkhd(0)), mp4_box(b"trak", &tkhd(2160))].concat(),
        );
        let file = [mp4_box(b"ftyp", b"isom"), mp4_box(b"mdat", &[7; 64]), moov].concat();
        std::fs::write(&path, file).ok();
        assert_eq!(height(&path), Some(2160));
        std::fs::remove_dir_all(&dir).ok();
    }
}
