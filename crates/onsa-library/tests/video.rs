//! Music videos in the library (SPEC M18): a WebM music video is a song of
//! its own, a video beside a song is not, and the song finds the video and
//! the 16:9 thumbnail beside it, also when they arrive later.
//!
//! The fixtures are made with ffmpeg while the test runs, in a folder whose
//! name holds Japanese characters and spaces; without ffmpeg on PATH the
//! test says so and is skipped.

use std::path::{Path, PathBuf};
use std::process::Command;

use onsa_library::{Change, Library, TrackRow, TrackSort};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("onsa ビデオ test {} {name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ffmpeg(args: &[&str], out: &Path) {
    let status = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .arg(out)
        .status()
        .unwrap();
    assert!(status.success(), "ffmpeg could not make {}", out.display());
}

const PICTURE: [&str; 4] = ["-f", "lavfi", "-i", "testsrc2=size=320x180:rate=15"];
const SINE: [&str; 4] = ["-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000"];

fn tracks(library: &Library) -> Vec<TrackRow> {
    library
        .tracks_page(TrackSort::Title, false, 0, 100)
        .unwrap()
}

#[test]
fn music_videos_and_the_files_beside_songs() {
    if Command::new("ffmpeg").arg("-version").output().is_err() {
        eprintln!("skipping: ffmpeg is not on PATH, so no video can be made");
        return;
    }
    let dir = temp_dir("scan");
    let music = dir.join("ミュージック ビデオ");
    std::fs::create_dir_all(&music).unwrap();

    // A music video with its own sound and a title in its tags.
    let mv = music.join("夜明け MV.webm");
    let mut args = PICTURE.to_vec();
    args.extend(SINE);
    args.extend([
        "-t",
        "3",
        "-c:v",
        "libvpx-vp9",
        "-deadline",
        "realtime",
        "-cpu-used",
        "8",
        "-c:a",
        "libopus",
        "-metadata",
        "title=夜明け",
        "-metadata",
        "artist=ミナ",
    ]);
    ffmpeg(&args, &mv);

    // A song, with a picture-only video and a thumbnail beside it.
    let song = music.join("Lampu Kota.opus");
    let mut args = SINE.to_vec();
    args.extend([
        "-t",
        "2",
        "-c:a",
        "libopus",
        "-metadata",
        "comment=https://example.com/watch?v=abc",
    ]);
    ffmpeg(&args, &song);
    assert_eq!(
        onsa_library::tags::source_url(&song).as_deref(),
        Some("https://example.com/watch?v=abc"),
        "where a download came from is read back from its comment"
    );
    assert_eq!(onsa_library::tags::source_url(&mv), None);
    let video = music.join("Lampu Kota.video.webm");
    let mut args = PICTURE.to_vec();
    args.extend([
        "-t",
        "2",
        "-c:v",
        "libvpx-vp9",
        "-deadline",
        "realtime",
        "-an",
    ]);
    ffmpeg(&args, &video);
    let thumb = onsa_library::thumb_beside(&song);
    let mut args = PICTURE.to_vec();
    args.extend(["-frames:v", "1"]);
    ffmpeg(&args, &thumb);

    let mut library = Library::open(&dir.join("library.db"), &dir.join("cache")).unwrap();
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();

    let found = tracks(&library);
    assert_eq!(
        found.len(),
        2,
        "the video beside the song is not a song: {found:?}"
    );
    let lampu = found
        .iter()
        .find(|track| track.path.ends_with("Lampu Kota.opus"))
        .unwrap();
    assert_eq!(lampu.video.as_deref(), Some("Lampu Kota.video.webm"));
    assert!(lampu.thumb_id.is_some(), "the thumbnail beside it is read");
    let lampu_cover = lampu.cover_id;

    let mv_row = found
        .iter()
        .find(|track| track.path.ends_with("夜明け MV.webm"))
        .unwrap();
    assert_eq!(
        mv_row.video.as_deref(),
        Some("夜明け MV.webm"),
        "the video is the song itself"
    );
    assert_eq!(mv_row.title.as_deref(), Some("夜明け"));
    assert_eq!(mv_row.artist.as_deref(), Some("ミナ"));
    assert_eq!(mv_row.status, "ok");
    let ms = mv_row.duration_ms.unwrap();
    assert!((2_900..=3_100).contains(&ms), "about three seconds: {ms}");

    // A phone gets the thumbnail, never the video beside a song.
    let (manifest, _) = library.sync_manifest().unwrap();
    let names: Vec<&str> = manifest
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert!(
        names
            .iter()
            .any(|name| name.ends_with("Lampu Kota.thumb.jpg")),
        "{names:?}"
    );
    assert!(
        !names.iter().any(|name| name.contains(".video.")),
        "{names:?}"
    );

    // The watcher sees the thumbnail go and the video go.
    std::fs::remove_file(&thumb).unwrap();
    library
        .apply_changes(&[Change::Removed(thumb.clone())])
        .unwrap();
    std::fs::remove_file(&video).unwrap();
    library
        .apply_changes(&[Change::Removed(video.clone())])
        .unwrap();
    let lampu = tracks(&library)
        .into_iter()
        .find(|track| track.path.ends_with("Lampu Kota.opus"))
        .unwrap();
    assert_eq!(lampu.video, None);
    assert_eq!(lampu.thumb_id, None);
    assert_eq!(
        lampu.cover_id, lampu_cover,
        "the cover is not the thumbnail"
    );

    // And Onsa itself, having written a video beside the song, says so.
    let mut args = PICTURE.to_vec();
    args.extend([
        "-t",
        "1",
        "-c:v",
        "libvpx-vp9",
        "-deadline",
        "realtime",
        "-an",
    ]);
    ffmpeg(&args, &video);
    assert!(library.refresh_beside(&song).unwrap());
    let lampu = tracks(&library)
        .into_iter()
        .find(|track| track.path.ends_with("Lampu Kota.opus"))
        .unwrap();
    assert_eq!(lampu.video.as_deref(), Some("Lampu Kota.video.webm"));

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}
