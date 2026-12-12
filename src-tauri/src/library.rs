//! The library as the application uses it (SPEC §5). The service itself
//! lives in `onsa_core::library`; the shell opens the database and serves
//! the covers.

use std::path::Path;

use tauri::http::{header, Response, StatusCode};
use tauri::{AppHandle, Manager, Runtime, UriSchemeContext};

use onsa_library::Library;

pub use onsa_core::library::{ScanStatus, CHANGED_EVENT, PLAYLISTS_EVENT};

use crate::events::Shell;

/// The library service kept in the application state.
pub type LibraryService = onsa_core::library::LibraryService<Shell>;

/// Opens the database twice and starts the library thread. Folders
/// already in the library are rescanned, which is quick for anything that
/// did not change while Onsa was closed.
pub fn start(app: AppHandle, db: &Path, cache: &Path) -> anyhow::Result<LibraryService> {
    #[cfg_attr(not(mobile), allow(unused_mut))]
    let mut reader = Library::open(db, cache)?;
    #[cfg_attr(not(mobile), allow(unused_mut))]
    let mut writer = Library::open(db, cache)?;
    // A phone changes only its own files, those in the app's data folder;
    // the phone's Music folder is read, never written (SPEC §15 A5).
    #[cfg(mobile)]
    if let Some(own) = db.parent() {
        reader.keep_writes_under(own.to_path_buf());
        writer.keep_writes_under(own.to_path_buf());
    }
    #[cfg(target_os = "android")]
    crate::android::music::list_phone_music(&app, &mut writer);
    let rescan = !reader.folder_paths()?.is_empty();
    let service = LibraryService::start(Shell(app), reader, writer)?;
    if rescan {
        let _ = service.rescan();
    }
    Ok(service)
}

/// Serves `onsa://localhost/cover/<id>/<size>` (on Windows
/// `http://onsa.localhost/cover/<id>/<size>`): cover thumbnails straight from
/// the cache, never as base64 in an event (SPEC §2).
///
/// It also serves `onsa://localhost/proposed/<hash>/<size>`, which is a
/// cover a service has offered and nobody has agreed to yet. It is read the
/// same way and from the same cache, one folder further in, so a picture can
/// be looked at before it is applied without ever being applied to look at.
pub fn cover_protocol<R: Runtime>(
    context: UriSchemeContext<'_, R>,
    request: tauri::http::Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let mut parts = request.uri().path().trim_matches('/').split('/');
    let (Some(kind), Some(id), size, None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return status(StatusCode::NOT_FOUND);
    };
    if kind == "proposed" {
        return proposed_cover(&context, id, size);
    }
    if kind == "video" {
        return video(&context, id, request.headers().get(header::RANGE));
    }
    if kind != "cover" {
        return status(StatusCode::NOT_FOUND);
    }
    let Ok(id) = id.parse::<i64>() else {
        return status(StatusCode::NOT_FOUND);
    };
    let size = size
        .and_then(|size| size.parse::<u32>().ok())
        .unwrap_or(512);
    let Some(service) = context.app_handle().try_state::<LibraryService>() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let file = match service.read(|library| library.cover_file(id, size)) {
        Ok(Some(file)) => file,
        Ok(None) | Err(_) => return status(StatusCode::NOT_FOUND),
    };
    match std::fs::read(&file) {
        Ok(bytes) => Response::builder()
            .header(header::CONTENT_TYPE, "image/jpeg")
            // A cover id always names the same image.
            .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
            .body(bytes)
            .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR)),
        Err(error) => {
            tracing::warn!(file = %file.display(), "cover cannot be read: {error}");
            status(StatusCode::NOT_FOUND)
        }
    }
}

/// A cover a service has offered, from the folder this run keeps them in.
///
/// The name has to be one Onsa itself wrote — the hash of the picture — or
/// nothing is read: the name becomes part of a path, and a path from the
/// interface is not a path to follow.
fn proposed_cover<R: Runtime>(
    context: &UriSchemeContext<'_, R>,
    key: &str,
    size: Option<&str>,
) -> Response<Vec<u8>> {
    if !crate::matching::is_a_hash(key) {
        return status(StatusCode::NOT_FOUND);
    }
    let size = size
        .and_then(|size| size.parse::<u32>().ok())
        .filter(|size| onsa_library::cover::THUMB_SIZES.contains(size))
        .unwrap_or(512);
    let Some(service) = context.app_handle().try_state::<LibraryService>() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Ok(covers) = service.read(|library| Ok(library.covers_dir().to_path_buf())) else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let file = covers.join("proposed").join(format!("{key}_{size}.jpg"));
    match std::fs::read(&file) {
        Ok(bytes) => Response::builder()
            .header(header::CONTENT_TYPE, "image/jpeg")
            // The name is the picture, so it is always the same picture.
            .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
            .body(bytes)
            .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR)),
        Err(_) => status(StatusCode::NOT_FOUND),
    }
}

/// The most one answer carries when the webview asks for "the rest of the
/// file": it asks again from where this ends, so a long video is never read
/// into memory whole.
const VIDEO_CHUNK: u64 = 4 * 1024 * 1024;

/// Serves `video/<track id>` (SPEC M18) in byte ranges, which is how a
/// `<video>` element reads and seeks. Only a video the library records for
/// a song is served, never a path from the interface.
fn video<R: Runtime>(
    context: &UriSchemeContext<'_, R>,
    id: &str,
    range: Option<&header::HeaderValue>,
) -> Response<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};

    let Ok(id) = id.parse::<i64>() else {
        return status(StatusCode::NOT_FOUND);
    };
    let Some(service) = context.app_handle().try_state::<LibraryService>() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let Ok(Some(file)) = service.read(|library| library.video_file(id)) else {
        return status(StatusCode::NOT_FOUND);
    };
    let Ok(mut opened) = std::fs::File::open(&file) else {
        return status(StatusCode::NOT_FOUND);
    };
    let Ok(length) = opened.metadata().map(|metadata| metadata.len()) else {
        return status(StatusCode::NOT_FOUND);
    };
    let asked = range.and_then(|value| value.to_str().ok());
    let Some((start, end)) = byte_range(asked, length) else {
        return Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{length}"))
            .body(Vec::new())
            .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR));
    };
    let mut bytes = Vec::new();
    let read = opened
        .seek(SeekFrom::Start(start))
        .and_then(|_| opened.take(end + 1 - start).read_to_end(&mut bytes));
    if let Err(error) = read {
        tracing::warn!(file = %file.display(), "video cannot be read: {error}");
        return status(StatusCode::NOT_FOUND);
    }
    let kind = match file.extension().and_then(|extension| extension.to_str()) {
        Some(extension)
            if extension.eq_ignore_ascii_case("mp4") || extension.eq_ignore_ascii_case("m4v") =>
        {
            "video/mp4"
        }
        _ => "video/webm",
    };
    Response::builder()
        .status(StatusCode::PARTIAL_CONTENT)
        .header(header::CONTENT_TYPE, kind)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(
            header::CONTENT_RANGE,
            format!("bytes {start}-{end}/{length}"),
        )
        .body(bytes)
        .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR))
}

/// The bytes a `Range: bytes=<start>-<end>` header asks for, inclusive and
/// held to the file and to [`VIDEO_CHUNK`]. No header is read as "from the
/// start". `None` when the range lies outside the file.
fn byte_range(header: Option<&str>, length: u64) -> Option<(u64, u64)> {
    if length == 0 {
        return None;
    }
    let (start, end) = match header.and_then(|text| text.trim().strip_prefix("bytes=")) {
        None => (0, None),
        Some(spec) => {
            let (from, to) = spec.split(',').next()?.split_once('-')?;
            let (from, to) = (from.trim(), to.trim());
            if from.is_empty() {
                // The last `to` bytes.
                let last: u64 = to.parse().ok()?;
                (length.saturating_sub(last), Some(length - 1))
            } else {
                (from.parse().ok()?, to.parse().ok())
            }
        }
    };
    if start >= length {
        return None;
    }
    let end = end
        .unwrap_or(u64::MAX)
        .min(length - 1)
        .min(start + VIDEO_CHUNK - 1);
    (end >= start).then_some((start, end))
}

fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = code;
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_ranges_are_held_to_the_file_and_the_chunk() {
        assert_eq!(byte_range(Some("bytes=0-99"), 1000), Some((0, 99)));
        assert_eq!(byte_range(Some("bytes=900-"), 1000), Some((900, 999)));
        assert_eq!(byte_range(Some("bytes=-100"), 1000), Some((900, 999)));
        assert_eq!(byte_range(Some("bytes=0-5000"), 1000), Some((0, 999)));
        assert_eq!(byte_range(None, 1000), Some((0, 999)));
        assert_eq!(byte_range(Some("bytes=1000-"), 1000), None);
        assert_eq!(byte_range(Some("bytes=5-1"), 1000), None);
        assert_eq!(byte_range(Some("rubbish"), 1000), Some((0, 999)));
        let big = 100 * VIDEO_CHUNK;
        assert_eq!(
            byte_range(Some("bytes=10-"), big),
            Some((10, 10 + VIDEO_CHUNK - 1))
        );
        assert_eq!(byte_range(None, 0), None);
    }
}
