//! Where downloaded songs came from (v1.14.0): what is already there is not
//! fetched again, and a missing song fetched again keeps its row.
//!
//! Fixtures are short sine WAV files made while the test runs, in folders
//! whose names hold Japanese characters and spaces.

use std::path::{Path, PathBuf};

use lofty::config::WriteOptions;
use lofty::prelude::{Accessor, TagExt};
use lofty::tag::{Tag, TagType};
use onsa_library::{Library, Offered, Scope, Verdict};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("onsa 出所 test {} {name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A quarter of a second of quiet sine, tagged; `url` goes in the comment,
/// where yt-dlp writes the page a download came from.
fn song(path: &Path, title: &str, url: Option<&str>) {
    let rate = 44_100u32;
    let frames = rate / 4;
    let data_len = frames * 2;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for n in 0..frames {
        let phase = n as f32 * 440.0 * std::f32::consts::TAU / rate as f32;
        bytes.extend_from_slice(&((phase.sin() * 3000.0) as i16).to_le_bytes());
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
    let mut tag = Tag::new(TagType::Id3v2);
    tag.set_title(title.into());
    tag.set_artist("Rian".into());
    if let Some(url) = url {
        tag.set_comment(url.into());
    }
    tag.save_to_path(path, WriteOptions::default()).unwrap();
}

fn open(dir: &Path) -> Library {
    Library::open(&dir.join("library.db"), &dir.join("cache")).unwrap()
}

fn offered(id: &str, title: &str, seconds: f64) -> Offered {
    Offered {
        id: Some(id.to_string()),
        url: format!("https://www.youtube.com/watch?v={id}"),
        title: title.to_string(),
        seconds: Some(seconds),
    }
}

const PAPER: &str = "PaperBoats1";
const LANTERN: &str = "Lanterns-_2";

#[test]
fn the_same_video_is_one_the_library_has() {
    let dir = temp_dir("same id");
    let music = dir.join("音楽 folder");
    let file = music
        .join("Rian")
        .join(format!("Paper Boats [{PAPER}].wav"));
    song(&file, "Paper Boats", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();

    let verdicts = library
        .judge_offered(
            &[
                offered(PAPER, "Something else entirely", 200.0),
                offered(LANTERN, "Lanterns Drift", 180.0),
                // The address alone says which video it is.
                Offered {
                    id: None,
                    url: format!("https://youtu.be/{PAPER}"),
                    title: "?".into(),
                    seconds: None,
                },
            ],
            true,
        )
        .unwrap();
    assert_eq!(
        verdicts,
        vec![
            Verdict::Have { track: id },
            Verdict::New,
            Verdict::Have { track: id },
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_title_alike_and_as_long_is_perhaps_the_same() {
    let dir = temp_dir("alike");
    let music = dir.join("音楽 folder");
    let file = music.join("Paper Boats.wav");
    song(&file, "Paper Boats", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();

    let offers = [
        // A quarter of a second long, like the song; under 2 s apart.
        offered(PAPER, "Rian - Paper Boats (Official Audio)", 1.9),
        // Too long to be it.
        offered(PAPER, "Rian - Paper Boats (Official Audio)", 2.5),
        // A live take and a cover are other recordings.
        offered(PAPER, "Rian - Paper Boats (Live at Budokan)", 0.25),
        offered(PAPER, "Paper Boats【歌ってみた】", 0.25),
        offered(PAPER, "Rian - Paper Boats Acoustic Cover", 0.25),
    ];
    assert_eq!(
        library.judge_offered(&offers, true).unwrap(),
        vec![
            Verdict::Maybe {
                track: id,
                label: "Rian — Paper Boats".into()
            },
            Verdict::New,
            Verdict::New,
            Verdict::New,
            Verdict::New,
        ]
    );
    // Turned off in the settings, alike is not looked for.
    assert_eq!(
        library.judge_offered(&offers[..1], false).unwrap(),
        vec![Verdict::New]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_song_fetched_again_keeps_its_row() {
    let dir = temp_dir("back");
    let music = dir.join("音楽 folder");
    let old = music
        .join("Rian")
        .join(format!("Paper Boats [{PAPER}].wav"));
    song(&old, "Paper Boats", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&old).unwrap().unwrap();
    library.record_play(id, 1_000, 200).unwrap();
    library.set_rating(id, 5).unwrap();
    let list = library.create_playlist("Uji").unwrap();
    library.add_to_playlist(list, &[id]).unwrap();

    std::fs::remove_file(&old).unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(
        library
            .judge_offered(&[offered(PAPER, "Paper Boats", 0.25)], true)
            .unwrap(),
        vec![Verdict::Back { track: id }],
        "a missing song is not one the library has"
    );

    // Downloaded again, into another artist folder.
    let again = music
        .join("Rian Lain")
        .join(format!("Paper Boats [{PAPER}].wav"));
    song(&again, "Paper Boats", None);
    library.scan(|_| {}).unwrap();
    assert_eq!(library.track_id(&again).unwrap(), Some(id), "the same row");
    assert_eq!(library.track(id).unwrap().unwrap().status, "ok");
    assert_eq!(library.stats(id).unwrap().play_count, 1);
    assert_eq!(library.stats(id).unwrap().rating, 5);
    let in_list: Vec<i64> = library
        .playlist_tracks(list)
        .unwrap()
        .into_iter()
        .map(|track| track.id)
        .collect();
    assert_eq!(in_list, [id]);
    assert_eq!(library.track_count().unwrap(), 1, "no second entry");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_deleted_and_fetched_again_before_a_rescan_keeps_its_row() {
    let dir = temp_dir("between scans");
    let music = dir.join("音楽 folder");
    let old = music.join(format!("Paper Boats [{PAPER}].wav"));
    song(&old, "Paper Boats", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&old).unwrap().unwrap();

    std::fs::remove_file(&old).unwrap();
    let again = music
        .join("baru")
        .join(format!("Paper Boats [{PAPER}].wav"));
    song(&again, "Paper Boats", None);
    library.scan(|_| {}).unwrap();
    assert_eq!(library.track_id(&again).unwrap(), Some(id));
    assert_eq!(library.track_count().unwrap(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_copies_of_one_video_are_two_songs() {
    let dir = temp_dir("two copies");
    let music = dir.join("音楽 folder");
    let first = music.join(format!("Paper Boats [{PAPER}].wav"));
    song(&first, "Paper Boats", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let second = music
        .join("lagi")
        .join(format!("Paper Boats [{PAPER}].wav"));
    song(&second, "Paper Boats", None);
    library.scan(|_| {}).unwrap();
    assert_ne!(
        library.track_id(&first).unwrap(),
        library.track_id(&second).unwrap()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_song_renamed_by_tidy_up_keeps_its_source() {
    let dir = temp_dir("tidy");
    let music = dir.join("音楽 folder");
    let file = music.join(format!("Paper Boats [{PAPER}].wav"));
    song(&file, "Paper Boats", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();

    let plan = library
        .rename_plan(&music, "{artist}/{title}", &Scope::folder(&music), &[id])
        .unwrap();
    let report = library
        .apply_rename("rapikan", &Scope::folder(&music), &plan)
        .unwrap();
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    let moved = music.join("Rian").join("Paper Boats.wav");
    assert!(moved.exists());
    assert_eq!(
        library.track_id(&moved).unwrap(),
        Some(id),
        "written the way a scan writes it"
    );
    library.scan(|_| {}).unwrap();
    assert_eq!(library.track_id(&moved).unwrap(), Some(id));

    assert_eq!(
        library
            .judge_offered(&[offered(PAPER, "?", 0.25)], false)
            .unwrap(),
        vec![Verdict::Have { track: id }],
        "the name lost its [id]; the song did not"
    );
    assert!(library.known_video_ids().unwrap().contains(PAPER));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn filling_in_sources_carries_on_where_it_stopped() {
    let dir = temp_dir("fill");
    let music = dir.join("音楽 folder");
    let ids = [
        "Aaaaaaaaaa1",
        "Bbbbbbbbbb2",
        "Cccccccccc3",
        "Dddddddddd4",
        "Eeeeeeeeee5",
    ];
    // Renamed long ago: the id is only in the tags.
    for (n, id) in ids.iter().enumerate() {
        song(
            &music.join(format!("Lagu {n}.wav")),
            &format!("Lagu {n}"),
            Some(&format!("https://www.youtube.com/watch?v={id}")),
        );
    }
    song(&music.join("Bukan unduhan.wav"), "Bukan unduhan", None);
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let have = |library: &Library| {
        let offers: Vec<Offered> = ids.iter().map(|id| offered(id, "?", 0.0)).collect();
        library
            .judge_offered(&offers, false)
            .unwrap()
            .into_iter()
            .filter(|verdict| matches!(verdict, Verdict::Have { .. }))
            .count()
    };
    assert_eq!(have(&library), 0, "not looked at yet");

    let first = library.fill_source_ids(2).unwrap();
    assert_eq!((first.looked_at, first.done), (2, false));
    // Onsa closes part way.
    drop(library);

    let mut library = open(&dir);
    let mut looked_at = first.looked_at;
    loop {
        let round = library.fill_source_ids(2).unwrap();
        looked_at += round.looked_at;
        if round.done {
            break;
        }
    }
    assert_eq!(looked_at, 6, "each song looked at once, none twice");
    assert_eq!(have(&library), 5);

    // A song added later is looked at in its turn.
    song(
        &music.join("Lagu baru.wav"),
        "Lagu baru",
        Some("https://youtu.be/Ffffffffff6"),
    );
    library.scan(|_| {}).unwrap();
    let round = library.fill_source_ids(10).unwrap();
    assert_eq!((round.looked_at, round.found), (1, 1));
    let _ = std::fs::remove_dir_all(&dir);
}
