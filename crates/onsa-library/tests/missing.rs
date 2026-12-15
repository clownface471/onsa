//! Songs whose files went away: what marks them missing, what must not
//! leave a missing row behind, and how the listener clears them out.
//!
//! Fixtures are short sine WAV files made while the test runs, in folders
//! whose names hold Japanese characters and spaces.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use lofty::config::WriteOptions;
use lofty::prelude::{Accessor, TagExt};
use lofty::tag::{Tag, TagType};
use onsa_library::{Change, FolderWatcher, Library, MarkKind};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("onsa 消えた test {} {name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A mono 16-bit WAV with a quiet sine, tagged with a title and an artist.
fn song(path: &Path, title: &str, artist: &str) {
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
    retag(path, title, artist);
}

fn retag(path: &Path, title: &str, artist: &str) {
    let mut tag = Tag::new(TagType::Id3v2);
    tag.set_title(title.into());
    tag.set_artist(artist.into());
    tag.save_to_path(path, WriteOptions::default()).unwrap();
}

fn open(dir: &Path) -> Library {
    Library::open(&dir.join("library.db"), &dir.join("cache")).unwrap()
}

fn status(library: &Library, path: &Path) -> Option<String> {
    let id = library.track_id(path).unwrap()?;
    Some(library.track(id).unwrap().unwrap().status)
}

/// The copy Onsa writes tags into before it replaces the song
/// (`.onsa-<stamp>-<name>`) is not a song. A rescan or the watcher that
/// sees it in the moment it exists must not take it in, or it stays behind
/// as a missing twin with the tags from before the edit.
#[test]
fn the_copy_a_tag_write_works_on_is_never_a_song() {
    let dir = temp_dir("tag copy");
    let music = dir.join("音楽 folder");
    let file = music.join("Non-Fiction.wav");
    song(&file, "Non-Fiction", "Myth");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();

    let copy = music.join(".onsa-1765800000000-Non-Fiction.wav");
    std::fs::copy(&file, &copy).unwrap();
    retag(&copy, "Non-Fiction", "Mori Calliope, Myth");

    library.scan(|_| {}).unwrap();
    assert_eq!(
        library.track_id(&copy).unwrap(),
        None,
        "a rescan took it in"
    );
    library
        .apply_changes(&[Change::Changed(copy.clone())])
        .unwrap();
    assert_eq!(
        library.track_id(&copy).unwrap(),
        None,
        "the watcher took it in"
    );

    std::fs::rename(&copy, &file).unwrap();
    library
        .apply_changes(&[Change::Removed(copy.clone()), Change::Changed(file.clone())])
        .unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(library.track_count().unwrap(), 1, "no twin");
    assert!(
        library.missing_tracks().unwrap().is_empty(),
        "nothing missing"
    );

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Another program's tag editor can do what Onsa's does: write a copy
/// beside the song, then rename it over the song. If the copy was taken in
/// as a song meanwhile, its row matches the song's new size and time and
/// its own file is gone, which is what a move looks like. But the song's
/// path already has its row: the arrival is a change to that row, not a
/// move into it.
#[test]
fn a_copy_renamed_over_a_known_song_is_not_a_move() {
    let dir = temp_dir("rename over");
    let music = dir.join("音楽 folder");
    let file = music.join("Lampu Kota.wav");
    song(&file, "Lampu Kota", "Rian");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();
    library.record_play(id, 1, 1_000).unwrap();

    let copy = music.join("Lampu Kota.tmp.wav");
    std::fs::copy(&file, &copy).unwrap();
    retag(&copy, "Lampu Kota", "Rian & Dewi");
    library
        .apply_changes(&[Change::Changed(copy.clone())])
        .unwrap();
    assert!(library.track_id(&copy).unwrap().is_some());

    std::fs::rename(&copy, &file).unwrap();
    library
        .apply_changes(&[Change::Removed(copy.clone())])
        .unwrap();
    library
        .apply_changes(&[Change::Changed(file.clone())])
        .expect("the batch went through");

    assert_eq!(
        library.track_id(&file).unwrap(),
        Some(id),
        "the song keeps its row"
    );
    assert_eq!(library.stats(id).unwrap().play_count, 1, "and its history");
    assert_eq!(status(&library, &file).as_deref(), Some("ok"));

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The last step of a tag write is a rename of the copy over the song, and
/// a watcher may report it as exactly that. The song must come out of it
/// with its row: its plays and its playlists hang from it.
#[test]
fn a_copy_renamed_over_a_song_leaves_the_song_its_row() {
    let dir = temp_dir("renamed over");
    let music = dir.join("音楽 folder");
    let file = music.join("Lampu Kota.wav");
    song(&file, "Lampu Kota", "Rian");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();
    library.record_play(id, 1, 1_000).unwrap();

    let copy = music.join(".onsa-1765800000000-Lampu Kota.wav");
    std::fs::copy(&file, &copy).unwrap();
    retag(&copy, "Lampu Kota", "Rian & Dewi");
    std::fs::rename(&copy, &file).unwrap();
    library
        .apply_changes(&[Change::Renamed {
            from: copy.clone(),
            to: file.clone(),
        }])
        .unwrap();

    assert_eq!(
        library.track_id(&file).unwrap(),
        Some(id),
        "the song keeps its row"
    );
    assert_eq!(library.stats(id).unwrap().play_count, 1, "and its history");
    assert_eq!(
        library.track(id).unwrap().unwrap().artist.as_deref(),
        Some("Rian & Dewi"),
        "and the row reads the new tags"
    );
    assert_eq!(library.track_count().unwrap(), 1);

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same, end to end: Onsa writes a tag while the real watcher follows
/// the folder, and whatever the system reports about it, the song keeps
/// its history.
#[test]
fn a_tag_write_under_the_watcher_keeps_the_history() {
    let dir = temp_dir("write watched");
    let music = dir.join("音楽 folder");
    let file = music.join("Lampu Kota.wav");
    song(&file, "Lampu Kota", "Rian");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();
    library.record_play(id, 1, 1_000).unwrap();

    let (sender, changes) = mpsc::channel();
    let watcher = FolderWatcher::start(&library.folder_paths().unwrap(), move |batch| {
        let _ = sender.send(batch);
    })
    .unwrap();
    std::thread::sleep(Duration::from_millis(500));

    onsa_library::write::write_fields(&file, &[("artist".into(), Some("Rian & Dewi".into()))])
        .unwrap();
    // Everything the write stirs up, until the folder has been quiet a while.
    while let Ok(batch) = changes.recv_timeout(Duration::from_secs(3)) {
        eprintln!("watcher batch: {batch:?}");
        library.apply_changes(&batch).unwrap();
    }
    drop(watcher);

    assert_eq!(
        library.track_id(&file).unwrap(),
        Some(id),
        "the song keeps its row"
    );
    assert_eq!(library.stats(id).unwrap().play_count, 1, "and its history");
    assert_eq!(library.track_count().unwrap(), 1, "and no twin");

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A phone names songs by the laptop's ids, and only learns new ones at
/// its next sync. If the laptop gave an id to another song meanwhile (a
/// folder let go of and added again), what the phone heard must land on
/// the song at the path the phone has, never on the one that has the id.
#[test]
fn a_phone_with_old_ids_adds_to_the_song_at_its_path() {
    use onsa_library::sync::{StatsBatch, StatsDelta};
    use onsa_library::taste::{SyncHeard, SyncHistory, SyncMark};

    let dir = temp_dir("old ids");
    let music = dir.join("音楽 folder");
    song(&music.join("A.wav"), "A", "Rian");
    song(&music.join("B.wav"), "B", "Dewi");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let a = library.track_id(&music.join("A.wav")).unwrap().unwrap();
    let b = library.track_id(&music.join("B.wav")).unwrap().unwrap();

    // The phone still calls song A by `b`, the id A had before.
    let batch = StatsBatch {
        batch: "batch-1".into(),
        tracks: vec![StatsDelta {
            id: b,
            path: "Rian/A.wav".into(),
            plays: 2,
            skips: 0,
            last_played: Some(5_000),
            rating: 0,
            rating_at: None,
        }],
        history: SyncHistory {
            plays: vec![SyncHeard {
                id: b,
                at: 5_000,
                ms: 200,
            }],
            skips: Vec::new(),
        },
        marks: vec![SyncMark {
            kind: "track".into(),
            subject: b.to_string(),
            value: None,
            active: true,
            changed_at: 6_000,
        }],
    };
    let paths = [(a, "Rian/A.wav".to_string()), (b, "Dewi/B.wav".to_string())]
        .into_iter()
        .collect();
    library.sync_apply_stats("phone", &batch, &paths).unwrap();

    assert_eq!(library.stats(b).unwrap().play_count, 0, "B was not played");
    assert!(
        library.play_history(b, 10).unwrap().is_empty(),
        "B has no plays"
    );
    assert_eq!(library.stats(a).unwrap().play_count, 2, "A was");
    assert_eq!(
        library.play_history(a, 10).unwrap().len(),
        1,
        "A has the play"
    );
    let marks = library.taste_marks().unwrap();
    let track_marks: Vec<&str> = marks
        .iter()
        .filter(|mark| mark.kind == MarkKind::Track)
        .map(|mark| mark.subject.as_str())
        .collect();
    assert_eq!(track_marks, [a.to_string()], "the mark is A's");

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

fn track_marks(library: &Library) -> Vec<String> {
    library
        .taste_marks()
        .unwrap()
        .into_iter()
        .filter(|mark| matches!(mark.kind, MarkKind::Track | MarkKind::NotMood))
        .map(|mark| mark.subject)
        .collect()
}

/// A deleted file leaves a missing song that a rescan keeps, and that goes
/// only when the listener clears it out: with its plays, its playlist
/// place and its marks, and never with a file.
#[test]
fn a_deleted_file_waits_to_be_cleared_out() {
    let dir = temp_dir("deleted");
    let music = dir.join("音楽 folder");
    let gone = music.join("アルバム one").join("Non-Fiction.wav");
    let kept = music.join("アルバム one").join("Myth.wav");
    song(&gone, "Non-Fiction", "Myth");
    song(&kept, "Myth", "Myth");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&gone).unwrap().unwrap();
    let other = library.track_id(&kept).unwrap().unwrap();
    library.record_play(id, 1, 1_000).unwrap();
    let list = library.create_playlist("Daftar").unwrap();
    library.add_to_playlist(list, &[id, other]).unwrap();
    library
        .set_taste_mark(MarkKind::Track, &id.to_string(), None, true)
        .unwrap();
    library
        .set_taste_mark(MarkKind::NotMood, &format!("{id}:calm"), None, true)
        .unwrap();
    library
        .set_taste_mark(MarkKind::Track, &other.to_string(), None, true)
        .unwrap();

    std::fs::remove_file(&gone).unwrap();
    library.scan(|_| {}).unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(
        status(&library, &gone).as_deref(),
        Some("missing"),
        "a rescan only marks"
    );
    let missing = library.missing_tracks().unwrap();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].path, gone.to_string_lossy(), "in full");
    assert!(!missing[0].held, "it may go");

    assert_eq!(
        library.forget_missing(&[id, other]).unwrap(),
        1,
        "only the missing one"
    );
    assert_eq!(library.track_id(&gone).unwrap(), None);
    assert!(library.stats(id).unwrap().play_count == 0);
    assert_eq!(
        library.playlist_tracks(list).unwrap().len(),
        1,
        "its place went"
    );
    assert_eq!(track_marks(&library), [other.to_string()], "its marks went");
    assert!(kept.exists(), "no file was touched");

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A whole album folder deleted is gone too, not out of sight: its library
/// folder is there and can be read.
#[test]
fn a_deleted_folder_may_be_cleared_out() {
    let dir = temp_dir("deleted folder");
    let music = dir.join("音楽 folder");
    let album = music.join("アルバム two");
    song(&album.join("Satu.wav"), "Satu", "Rian");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();

    std::fs::remove_dir_all(&album).unwrap();
    library.scan(|_| {}).unwrap();
    let missing = library.missing_tracks().unwrap();
    assert_eq!(missing.len(), 1);
    assert!(!missing[0].held);
    assert_eq!(library.purge_missing().unwrap(), 1);

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file moved while the watcher is not looking: the old row is missing,
/// the file is in again at its new place, and clearing out the old row
/// leaves the new one alone.
#[test]
fn a_moved_file_leaves_only_its_old_place_to_clear() {
    let dir = temp_dir("moved");
    let music = dir.join("音楽 folder");
    let from = music.join("Lama.wav");
    let to = music.join("サブ folder").join("Lama.wav");
    song(&from, "Lama", "Dewi");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();

    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::rename(&from, &to).unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(status(&library, &from).as_deref(), Some("missing"));
    assert_eq!(status(&library, &to).as_deref(), Some("ok"));

    assert_eq!(library.purge_missing().unwrap(), 1);
    assert_eq!(library.track_id(&from).unwrap(), None);
    assert_eq!(status(&library, &to).as_deref(), Some("ok"));
    assert!(to.exists());

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An unplugged drive: every song on it is missing, none of them may be
/// cleared out, even when asked by id, and plugging it back in brings
/// them all back as they were.
#[test]
fn an_unplugged_drive_is_never_cleared_out() {
    let dir = temp_dir("unplugged");
    let music = dir.join("音楽 drive");
    let file = music.join("Lagu.wav");
    song(&file, "Lagu", "Rian");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&file).unwrap().unwrap();
    library.record_play(id, 1, 1_000).unwrap();
    library
        .set_taste_mark(MarkKind::Track, &id.to_string(), None, true)
        .unwrap();

    let away = dir.join("away");
    std::fs::rename(&music, &away).unwrap();
    library.scan(|_| {}).unwrap();
    let missing = library.missing_tracks().unwrap();
    assert_eq!(missing.len(), 1);
    assert!(missing[0].held, "out of sight is not gone");
    assert_eq!(library.forget_missing(&[id]).unwrap(), 0, "not even by id");
    assert_eq!(library.purge_missing().unwrap(), 0);

    std::fs::rename(&away, &music).unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(status(&library, &file).as_deref(), Some("ok"));
    assert_eq!(library.stats(id).unwrap().play_count, 1);
    assert_eq!(track_marks(&library), [id.to_string()]);

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Letting a folder go takes its songs' marks too: a mark left behind
/// would land on whichever song gets the id next.
#[test]
fn a_folder_let_go_takes_its_marks_and_leaves_no_mark_on_a_new_song() {
    let dir = temp_dir("marks");
    let music = dir.join("音楽 folder");
    song(&music.join("Satu.wav"), "Satu", "Rian");
    let mut library = open(&dir);
    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let id = library.track_id(&music.join("Satu.wav")).unwrap().unwrap();
    library
        .set_taste_mark(MarkKind::Track, &id.to_string(), None, true)
        .unwrap();
    library
        .set_taste_mark(MarkKind::Artist, "rian", None, true)
        .unwrap();

    library.remove_folder(&music).unwrap();
    assert!(track_marks(&library).is_empty(), "the song's marks went");
    assert_eq!(
        library.taste_marks().unwrap().len(),
        1,
        "the artist's stays"
    );

    library.add_folder(&music).unwrap();
    library.scan(|_| {}).unwrap();
    assert!(
        track_marks(&library).is_empty(),
        "nothing waits for the new id"
    );

    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}
