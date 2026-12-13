//! A laptop and a phone in one process, talking over loopback (SPEC §15 A4).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use onsa_core::events::{EmitError, Events};
use onsa_core::sync::laptop::Laptop;
use onsa_core::sync::phone::{self, Link, Outcome, Removal};
use onsa_library::{Library, MarkKind};

#[derive(Clone)]
struct Quiet;

impl Events for Quiet {
    fn emit<T: serde::Serialize + Clone>(&self, _: &str, _: T) -> Result<(), EmitError> {
        Ok(())
    }
}

/// A mono 16-bit WAV with a sine of `pitch` Hz, so no two songs are alike.
fn write_wav(path: &Path, pitch: f32) {
    let rate = 8_000u32;
    let frames = rate / 4;
    let data_len = frames * 2;
    let mut bytes = Vec::new();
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
        let phase = n as f32 * pitch * std::f32::consts::TAU / rate as f32;
        bytes.extend_from_slice(&((phase.sin() * 3000.0) as i16).to_le_bytes());
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

struct Side {
    dir: PathBuf,
    music: PathBuf,
}

impl Side {
    fn new(root: &Path, name: &str) -> Self {
        let dir = root.join(name);
        // A name with spaces and Japanese in it, as CLAUDE.md asks.
        let music = dir.join("音楽 フォルダ");
        std::fs::create_dir_all(&music).unwrap();
        Self { dir, music }
    }
    fn db(&self) -> PathBuf {
        self.dir.join("library.db")
    }
    fn cache(&self) -> PathBuf {
        self.dir.join("cache")
    }
    fn open(&self) -> Library {
        Library::open(&self.db(), &self.cache()).unwrap()
    }
}

fn track_ids(library: &Library) -> Vec<(i64, String)> {
    let page = library
        .tracks_page(onsa_library::TrackSort::default(), false, 0, 10_000)
        .unwrap();
    page.into_iter()
        .map(|track| (track.id, track.path.clone()))
        .collect()
}

fn files_below(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn a_phone_gets_the_laptop_library_and_keeps_up_with_it() {
    let root = std::env::temp_dir().join(format!("onsa-sync-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let laptop_side = Side::new(&root, "laptop");
    let phone_side = Side::new(&root, "phone");
    let album = laptop_side.music.join("アルバム A");
    for n in 0..5 {
        write_wav(
            &album.join(format!("{n:02} song.wav")),
            200.0 + n as f32 * 50.0,
        );
    }
    std::fs::write(album.join("00 song.lrc"), "[00:01.00]hello\n").unwrap();
    image::RgbImage::from_pixel(8, 8, image::Rgb([200, 40, 90]))
        .save(album.join("cover.png"))
        .unwrap();

    let mut laptop_library = laptop_side.open();
    laptop_library.add_folder(&laptop_side.music).unwrap();
    laptop_library.scan(|_| {}).unwrap();
    let laptop_tracks = track_ids(&laptop_library);
    assert_eq!(laptop_tracks.len(), 5);
    let mix = laptop_library.create_playlist("Mix").unwrap();
    laptop_library
        .add_to_playlist(mix, &[laptop_tracks[3].0, laptop_tracks[1].0])
        .unwrap();
    laptop_library
        .record_play(laptop_tracks[0].0, 1_000, 60_000)
        .unwrap();
    let measured = onsa_library::Features {
        tempo_bpm: Some(128.0),
        loudness_db: -10.0,
        brightness_hz: 2_400.0,
        dynamics_db: 7.0,
    };
    laptop_library
        .save_features(laptop_tracks[0].0, 1, Some(measured))
        .unwrap();
    laptop_library
        .save_features(laptop_tracks[1].0, 1, None)
        .unwrap();

    let laptop = Laptop::start(
        Quiet,
        &laptop_side.db(),
        &laptop_side.cache(),
        "127.0.0.1",
        0,
    )
    .unwrap();
    let address = format!("127.0.0.1:{}", laptop.port());

    // Not paired: no code shown, then a wrong one, then the right one.
    assert!(phone::pair(&address, "123456", "Test phone").is_err());
    let code = laptop.start_pairing().unwrap().code;
    let wrong = if code == "000000" { "111111" } else { "000000" };
    assert!(phone::pair(&address, wrong, "Test phone").is_err());
    let mut link: Link = phone::pair(&address, &code, "Test phone").unwrap();
    assert!(laptop.pairing().is_none(), "a code works once");
    assert_eq!(laptop_library.sync_devices().unwrap().len(), 1);

    // A phone with a key of its own making is turned away.
    let stranger = Link {
        key: "00".repeat(32),
        ..link.clone()
    };
    let stop = AtomicBool::new(false);
    let phone_root = phone_side.music.join("Laptop");
    let mut phone_library = phone_side.open();
    phone_library.add_folder(&phone_side.music).unwrap();
    let run = |link: &Link, removal| {
        phone::run(
            &phone_side.db(),
            &phone_side.cache(),
            &phone_root,
            link,
            removal,
            &stop,
            |_| {},
        )
    };
    assert!(run(&stranger, Removal::Ask).is_err());

    // The first sync brings everything.
    let first = run(&link, Removal::Ask).unwrap();
    assert_eq!(
        first,
        Outcome::Done {
            fetched: 7,
            moved: 0,
            removed: 0,
            changed: 0
        }
    );
    let phone_song = phone_root
        .join("音楽 フォルダ")
        .join("アルバム A")
        .join("00 song.wav");
    assert_eq!(
        std::fs::read(&phone_song).unwrap(),
        std::fs::read(album.join("00 song.wav")).unwrap()
    );
    assert!(phone_song.with_extension("lrc").is_file());
    assert_eq!(track_ids(&phone_library).len(), 5);
    let playlists = phone_library.playlists().unwrap();
    assert_eq!(playlists.len(), 1);
    assert_eq!(playlists[0].name, "Mix");
    let mix_on_phone = phone_library.playlist_tracks(playlists[0].id).unwrap();
    let names: Vec<String> = mix_on_phone
        .iter()
        .map(|t| {
            Path::new(&t.path)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["03 song.wav", "01 song.wav"]);
    let phone_first = phone_library.track_id(&phone_song).unwrap().unwrap();
    // The folder's cover came first, so every song found it.
    let covered = phone_library
        .tracks_page(onsa_library::TrackSort::default(), false, 0, 100)
        .unwrap()
        .iter()
        .filter(|track| track.cover_id.is_some())
        .count();
    assert_eq!(covered, 5);
    assert_eq!(phone_library.stats(phone_first).unwrap().play_count, 1);
    // The laptop's measures came along, and the phone does not measure
    // what came from the laptop again.
    assert_eq!(phone_library.features(phone_first).unwrap(), Some(measured));
    assert_eq!(phone_library.features_progress(1).unwrap().done, 2);
    assert!(phone_library
        .tracks_to_measure(1, true, 100)
        .unwrap()
        .is_empty());

    // Nothing new: nothing is sent again.
    assert_eq!(
        run(&link, Removal::Ask).unwrap(),
        Outcome::Done {
            fetched: 0,
            moved: 0,
            removed: 0,
            changed: 0
        }
    );

    // A new song and a changed playlist arrive; a sync cut short carries on.
    write_wav(&album.join("05 new.wav"), 600.0);
    write_wav(&album.join("06 newer.wav"), 650.0);
    laptop_library.scan(|_| {}).unwrap();
    let new_ids = track_ids(&laptop_library);
    let newest = new_ids
        .iter()
        .find(|(_, p)| p.ends_with("06 newer.wav"))
        .unwrap()
        .0;
    laptop_library.add_to_playlist(mix, &[newest]).unwrap();
    // Half of one song already came before the connection dropped.
    let half = std::fs::read(album.join("06 newer.wav")).unwrap();
    let part = phone_root
        .join("音楽 フォルダ")
        .join("アルバム A")
        .join("06 newer.wav.part");
    std::fs::write(&part, &half[..half.len() / 2]).unwrap();
    let second = run(&link, Removal::Ask).unwrap();
    assert_eq!(
        second,
        Outcome::Done {
            fetched: 2,
            moved: 0,
            removed: 0,
            changed: 0
        }
    );
    assert!(!part.exists());
    assert_eq!(
        std::fs::read(
            phone_root
                .join("音楽 フォルダ")
                .join("アルバム A")
                .join("06 newer.wav")
        )
        .unwrap(),
        half
    );
    assert_eq!(track_ids(&phone_library).len(), 7);
    assert_eq!(
        phone_library
            .playlist_tracks(playlists[0].id)
            .unwrap()
            .len(),
        3
    );
    let leftovers: Vec<_> = files_below(&phone_root)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "part"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");

    // Plays on both sides add up, once.
    phone_library
        .record_play(phone_first, 5_000, 60_000)
        .unwrap();
    phone_library
        .record_play(phone_first, 6_000, 60_000)
        .unwrap();
    phone_library.set_rating(phone_first, 4).unwrap();
    laptop_library
        .record_play(laptop_tracks[0].0, 7_000, 60_000)
        .unwrap();
    run(&link, Removal::Ask).unwrap();
    run(&link, Removal::Ask).unwrap();
    let laptop_stats = laptop_library.stats(laptop_tracks[0].0).unwrap();
    let phone_stats = phone_library.stats(phone_first).unwrap();
    assert_eq!(
        laptop_stats.play_count, 4,
        "1 + 1 on the laptop, 2 on the phone"
    );
    assert_eq!(phone_stats.play_count, 4);
    assert_eq!(laptop_stats.rating, 4);
    assert_eq!(laptop_stats.last_played, Some(7_000));
    assert_eq!(phone_stats.last_played, Some(7_000));

    // Each side's plays, skips and corrections reach the other, once (M19).
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let phone_id = |laptop_path: &str| {
        let name = Path::new(laptop_path).file_name().unwrap().to_owned();
        phone_library
            .track_id(
                &phone_root
                    .join("音楽 フォルダ")
                    .join("アルバム A")
                    .join(name),
            )
            .unwrap()
            .unwrap()
    };
    let (second, third) = (phone_id(&laptop_tracks[1].1), phone_id(&laptop_tracks[2].1));
    laptop_library
        .record_play(laptop_tracks[1].0, now - 1_000, 60_000)
        .unwrap();
    laptop_library
        .set_taste_mark(MarkKind::Track, &laptop_tracks[2].0.to_string(), None, true)
        .unwrap();
    laptop_library
        .set_taste_mark(MarkKind::MoodName, "calm-dark", Some("Malam"), true)
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    phone_library.record_skip(phone_first).unwrap();
    phone_library
        .set_taste_mark(
            MarkKind::NotMood,
            &format!("{phone_first}:calm-dark"),
            None,
            true,
        )
        .unwrap();
    // Named again on the phone, later: the later name wins on both.
    phone_library
        .set_taste_mark(MarkKind::MoodName, "calm-dark", Some("Larut"), true)
        .unwrap();
    run(&link, Removal::Ask).unwrap();
    run(&link, Removal::Ask).unwrap();

    let laptop_plays = laptop_library.plays_since(0).unwrap();
    let from_phone: Vec<i64> = laptop_plays
        .iter()
        .filter(|play| play.track_id == laptop_tracks[0].0)
        .map(|play| play.at)
        .collect();
    assert_eq!(from_phone, [1_000, 5_000, 6_000, 7_000], "each play once");
    assert_eq!(laptop_library.skips_since(0).unwrap().len(), 1);
    let phone_plays = phone_library.plays_since(now - 10_000).unwrap();
    assert_eq!(phone_plays.len(), 1);
    assert_eq!(phone_plays[0].track_id, second);
    let marks = |library: &Library| {
        let mut marks: Vec<(MarkKind, String, Option<String>)> = library
            .taste_marks()
            .unwrap()
            .into_iter()
            .map(|mark| (mark.kind, mark.subject, mark.value))
            .collect();
        marks.sort_by(|a, b| a.1.cmp(&b.1));
        marks
    };
    let on_laptop = marks(&laptop_library);
    let on_phone = marks(&phone_library);
    assert!(on_laptop.contains(&(
        MarkKind::NotMood,
        format!("{}:calm-dark", laptop_tracks[0].0),
        None
    )));
    assert!(on_phone.contains(&(MarkKind::Track, third.to_string(), None)));
    for side in [&on_laptop, &on_phone] {
        assert!(side.contains(&(MarkKind::MoodName, "calm-dark".into(), Some("Larut".into()))));
        assert_eq!(side.len(), 3);
    }

    // A play on the phone while the laptop's answer was lost is not lost
    // and not counted twice: the batch goes again under the same name.
    phone_library
        .record_play(phone_first, 8_000, 60_000)
        .unwrap();
    let pending = phone_library.sync_stats_batch("lost").unwrap();
    assert_eq!(
        pending.tracks.iter().find(|d| d.plays > 0).map(|d| d.plays),
        Some(1)
    );
    run(&link, Removal::Ask).unwrap();
    assert_eq!(
        laptop_library.stats(laptop_tracks[0].0).unwrap().play_count,
        5
    );
    assert_eq!(phone_library.stats(phone_first).unwrap().play_count, 5);

    // A song renamed on the laptop is renamed on the phone, not sent again.
    let old = album.join("02 song.wav");
    let new = album.join("02 renamed.wav");
    std::fs::rename(&old, &new).unwrap();
    laptop_library
        .apply_changes(&[onsa_library::Change::Renamed { from: old, to: new }])
        .unwrap();
    let renamed = run(&link, Removal::Ask).unwrap();
    assert_eq!(
        renamed,
        Outcome::Done {
            fetched: 0,
            moved: 1,
            removed: 0,
            changed: 0
        }
    );
    let phone_album = phone_root.join("音楽 フォルダ").join("アルバム A");
    assert!(phone_album.join("02 renamed.wav").is_file());
    assert!(!phone_album.join("02 song.wav").exists());
    assert_eq!(track_ids(&phone_library).len(), 7);

    // Most of the library gone from the laptop: the phone asks first.
    for name in [
        "01 song.wav",
        "02 renamed.wav",
        "03 song.wav",
        "04 song.wav",
    ] {
        std::fs::remove_file(album.join(name)).unwrap();
    }
    laptop_library.scan(|_| {}).unwrap();
    let asked = run(&link, Removal::Ask).unwrap();
    assert_eq!(asked, Outcome::AskRemoval { songs: 4, of: 7 });
    assert_eq!(
        track_ids(&phone_library).len(),
        7,
        "nothing went before the answer"
    );
    let kept = run(&link, Removal::Keep).unwrap();
    assert!(matches!(kept, Outcome::Done { removed: 0, .. }));
    let allowed = run(&link, Removal::Allow).unwrap();
    assert!(
        matches!(allowed, Outcome::Done { removed: 4, .. }),
        "{allowed:?}"
    );
    assert_eq!(track_ids(&phone_library).len(), 3);

    // The folder let go of and added again on the laptop: every song gets
    // a new id there, and the phone keeps its copies rather than fetching
    // them again or removing them.
    laptop_library.remove_folder(&laptop_side.music).unwrap();
    // Another folder first, so the ids really are new ones.
    let other = laptop_side.dir.join("other");
    write_wav(&other.join("x.wav"), 900.0);
    laptop_library.add_folder(&other).unwrap();
    laptop_library.scan(|_| {}).unwrap();
    laptop_library.add_folder(&laptop_side.music).unwrap();
    laptop_library.scan(|_| {}).unwrap();
    let first_again = track_ids(&laptop_library)
        .into_iter()
        .find(|(_, path)| path.ends_with("00 song.wav"))
        .unwrap();
    assert_ne!(first_again.0, laptop_tracks[0].0, "the ids moved");
    let again = run(&link, Removal::Ask).unwrap();
    // Only the other folder's one song is new.
    assert_eq!(
        again,
        Outcome::Done {
            fetched: 1,
            moved: 0,
            removed: 0,
            changed: 0
        }
    );
    assert_eq!(track_ids(&phone_library).len(), 4);
    // A play on the phone lands on the same song under its new id.
    let before = laptop_library.stats(first_again.0).unwrap().play_count;
    phone_library
        .record_play(phone_first, 9_000, 60_000)
        .unwrap();
    run(&link, Removal::Ask).unwrap();
    assert_eq!(
        laptop_library.stats(first_again.0).unwrap().play_count,
        before + 1
    );

    // Forgotten on the laptop: the phone can no longer sync.
    let device = laptop_library.sync_devices().unwrap()[0].id.clone();
    assert!(laptop_library.sync_remove_device(&device).unwrap());
    assert!(run(&link, Removal::Ask).is_err());
    link.last_sync = None;

    drop(laptop);
    drop(phone_library);
    drop(laptop_library);
    let _ = std::fs::remove_dir_all(&root);
}

/// Pairing by QR code (decision 2026-12-12): the key is made from the
/// code's secret on both sides, the laptop proves it knows the secret, and
/// the key that results signs a sync like a typed-code key does.
#[test]
fn a_phone_pairs_by_qr_code_without_the_key_crossing_the_network() {
    use onsa_core::sync::QrPairing;

    let root = std::env::temp_dir().join(format!("onsa-sync-qr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let laptop_side = Side::new(&root, "laptop");
    let phone_side = Side::new(&root, "phone");
    write_wav(&laptop_side.music.join("一曲.wav"), 330.0);
    let mut laptop_library = laptop_side.open();
    laptop_library.add_folder(&laptop_side.music).unwrap();
    laptop_library.scan(|_| {}).unwrap();

    let laptop = Laptop::start(
        Quiet,
        &laptop_side.db(),
        &laptop_side.cache(),
        "127.0.0.1",
        0,
    )
    .unwrap();
    let address = format!("127.0.0.1:{}", laptop.port());
    let shown = laptop.start_pairing().unwrap();
    let qr = QrPairing {
        address: address.clone(),
        code: shown.code.clone(),
        secret: onsa_sync::sign::unhex(&shown.secret).unwrap(),
    };

    // A code with another secret: the laptop refuses it and pairs nothing;
    // the phone keeps nothing either.
    let forged = QrPairing {
        secret: vec![1; 32],
        ..qr.clone()
    };
    assert!(phone::pair_qr(&forged.text(), "Phone").is_err());
    assert!(laptop_library.sync_devices().unwrap().is_empty());
    assert!(matches!(
        phone::pair_qr("https://example.com", "Phone"),
        Err(phone::Error::NotOnsa)
    ));

    let link = phone::pair_qr(&qr.text(), "Phone").unwrap();
    assert_eq!(link.address, address);
    assert!(laptop.pairing().is_none(), "a code works once");
    assert_eq!(laptop_library.sync_devices().unwrap().len(), 1);

    let stop = AtomicBool::new(false);
    let mut phone_library = phone_side.open();
    phone_library.add_folder(&phone_side.music).unwrap();
    let synced = phone::run(
        &phone_side.db(),
        &phone_side.cache(),
        &phone_side.music.join("Laptop"),
        &link,
        Removal::Ask,
        &stop,
        |_| {},
    )
    .unwrap();
    assert!(
        matches!(synced, Outcome::Done { fetched: 1, .. }),
        "{synced:?}"
    );
    drop(laptop);
    let _ = std::fs::remove_dir_all(&root);
}
