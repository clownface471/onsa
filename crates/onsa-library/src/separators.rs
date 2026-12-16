//! Paths written with both separators (v1.14.0).
//!
//! Before 24b9013, Rapikan on Windows wrote a pattern's folders with `/`
//! after a root written with `\` (`D:\Musik\Rian/Lagu.flac`). Windows opens
//! such a path, but a scan writes `\`, so the two never matched: a rescan
//! took the moved song for a new one and left the old row, with its history,
//! missing.
//!
//! [`repair`] puts those rows right when the library opens, on Windows only:
//! elsewhere `\` may be part of a file's name. A row whose path, written
//! with `\` throughout, belongs to no other row only has its path put right.
//! When another row has that path, the two are one file and become one song:
//! the row with the mixed path (the older one, with the history) is kept.
//! It is safe to run any number of times: once no path has a `/`, it does
//! nothing.

use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::Result;

/// Whether any song's path has a `/` in it.
pub(crate) fn any_mixed(conn: &Connection) -> Result<bool> {
    let has_tracks: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'tracks')",
        [],
        |row| row.get(0),
    )?;
    if !has_tracks {
        return Ok(false);
    }
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM tracks WHERE instr(path, '/') > 0)",
        [],
        |row| row.get(0),
    )?)
}

/// What [`repair`] did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Repaired {
    /// Paths put right, the song otherwise left as it was.
    pub paths: usize,
    /// Songs that were two rows for one file and are now one.
    pub merged: usize,
}

/// Puts right every path written with both separators. See the module.
pub(crate) fn repair(conn: &mut Connection) -> Result<Repaired> {
    let tx = conn.transaction()?;
    let mixed: Vec<(i64, String)> = tx
        .prepare("SELECT id, path FROM tracks WHERE instr(path, '/') > 0 ORDER BY id")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let mut repaired = Repaired::default();
    for (id, path) in mixed {
        let right = path.replace('/', "\\");
        let twin: Option<i64> = tx
            .query_row("SELECT id FROM tracks WHERE path = ?1", [&right], |row| {
                row.get(0)
            })
            .optional()?;
        if let Some(twin) = twin {
            merge(&tx, id, twin)?;
            repaired.merged += 1;
        } else {
            repaired.paths += 1;
        }
        tx.execute(
            "UPDATE tracks SET path = ?2 WHERE id = ?1",
            params![id, right],
        )?;
    }
    tx.commit()?;
    Ok(repaired)
}

/// The columns that describe the file itself, as the last scan read it.
const FILE_COLUMNS: &str = "folder_id, mtime, size, duration_ms, codec, sample_rate, bit_depth, \
     channels, bitrate, title, artist, album, album_artist, track_number, track_total, \
     disc_number, disc_total, year, genre, composer, rg_track_gain, rg_track_peak, \
     rg_album_gain, rg_album_peak, album_id, cover_id, status, video, thumb_id";

/// Makes `gone` part of `kept`: two rows for one file. Where both hold a
/// value, the one set later wins; counts are added together.
fn merge(tx: &Transaction<'_>, kept: i64, gone: i64) -> Result<()> {
    // The file as the scan that found it last saw it. A row whose file was
    // there wins over a missing one; between two, the newer row.
    let kept_ok: bool = tx.query_row(
        "SELECT status = 'ok' FROM tracks WHERE id = ?1",
        [kept],
        |row| row.get(0),
    )?;
    let gone_ok: bool = tx.query_row(
        "SELECT status = 'ok' FROM tracks WHERE id = ?1",
        [gone],
        |row| row.get(0),
    )?;
    if gone_ok || !kept_ok {
        tx.execute(
            &format!(
                "UPDATE tracks SET ({FILE_COLUMNS}) = (SELECT {FILE_COLUMNS} FROM tracks WHERE id = ?2)
                 WHERE id = ?1"
            ),
            params![kept, gone],
        )?;
    }
    tx.execute(
        "UPDATE tracks SET
             added_at = MIN(added_at, (SELECT added_at FROM tracks WHERE id = ?2)),
             source_id = COALESCE(source_id, (SELECT source_id FROM tracks WHERE id = ?2))
         WHERE id = ?1",
        params![kept, gone],
    )?;

    // Every play and skip, and the counts added together. The rating given
    // last wins; a rating with no time is older than one with a time.
    tx.execute(
        "UPDATE plays SET track_id = ?1 WHERE track_id = ?2",
        params![kept, gone],
    )?;
    tx.execute(
        "UPDATE skips SET track_id = ?1 WHERE track_id = ?2",
        params![kept, gone],
    )?;
    tx.execute(
        "INSERT INTO stats (track_id, play_count, skip_count, last_played, rating, rating_at)
         SELECT ?1, play_count, skip_count, last_played, rating, rating_at
           FROM stats WHERE track_id = ?2
         ON CONFLICT(track_id) DO UPDATE SET
             play_count = play_count + excluded.play_count,
             skip_count = skip_count + excluded.skip_count,
             last_played = MAX(COALESCE(last_played, 0), COALESCE(excluded.last_played, 0)),
             rating = CASE WHEN COALESCE(excluded.rating_at, -1) >= COALESCE(rating_at, -1)
                                AND (excluded.rating_at IS NOT NULL OR rating = 0)
                           THEN excluded.rating ELSE rating END,
             rating_at = MAX(COALESCE(rating_at, 0), COALESCE(excluded.rating_at, 0))",
        params![kept, gone],
    )?;
    tx.execute(
        "UPDATE stats SET last_played = NULL WHERE track_id = ?1 AND last_played = 0",
        [kept],
    )?;
    tx.execute(
        "UPDATE stats SET rating_at = NULL WHERE track_id = ?1 AND rating_at = 0",
        [kept],
    )?;

    // Playlists: the song keeps every place, but appears once in a list
    // that held both rows.
    let doubled: Vec<(i64, i64)> = tx
        .prepare(
            "SELECT playlist_id, position FROM playlist_items
              WHERE track_id = ?2
                AND playlist_id IN (SELECT playlist_id FROM playlist_items WHERE track_id = ?1)
              ORDER BY playlist_id, position DESC",
        )?
        .query_map(params![kept, gone], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    for (playlist, position) in doubled {
        tx.execute(
            "DELETE FROM playlist_items WHERE playlist_id = ?1 AND position = ?2",
            params![playlist, position],
        )?;
        tx.execute(
            "UPDATE playlist_items SET position = position - 1
              WHERE playlist_id = ?1 AND position > ?2",
            params![playlist, position],
        )?;
    }
    tx.execute(
        "UPDATE playlist_items SET track_id = ?1 WHERE track_id = ?2",
        params![kept, gone],
    )?;

    // Tag edits: the newer row's edit of a field wins, as it was made later.
    tx.execute(
        "INSERT INTO overrides (track_id, field, value, unwritten)
         SELECT ?1, field, value, unwritten FROM overrides WHERE track_id = ?2
         ON CONFLICT(track_id, field) DO UPDATE SET
             value = excluded.value, unwritten = excluded.unwritten",
        params![kept, gone],
    )?;
    // Lyrics and sound measures: the ones fetched or made last.
    tx.execute(
        "INSERT INTO lyrics (track_id, source, text, synced, offset_ms, fetched_at)
         SELECT ?1, source, text, synced, offset_ms, fetched_at FROM lyrics WHERE track_id = ?2
         ON CONFLICT(track_id) DO UPDATE SET
             source = excluded.source, text = excluded.text, synced = excluded.synced,
             offset_ms = excluded.offset_ms, fetched_at = excluded.fetched_at
         WHERE COALESCE(excluded.fetched_at, -1) > COALESCE(lyrics.fetched_at, -1)",
        params![kept, gone],
    )?;
    tx.execute(
        "INSERT INTO features (track_id, version, tempo_bpm, loudness_db, brightness_hz,
                               dynamics_db, analyzed_at)
         SELECT ?1, version, tempo_bpm, loudness_db, brightness_hz, dynamics_db, analyzed_at
           FROM features WHERE track_id = ?2
         ON CONFLICT(track_id) DO UPDATE SET
             version = excluded.version, tempo_bpm = excluded.tempo_bpm,
             loudness_db = excluded.loudness_db, brightness_hz = excluded.brightness_hz,
             dynamics_db = excluded.dynamics_db, analyzed_at = excluded.analyzed_at
         WHERE excluded.version > features.version
            OR (excluded.version = features.version
                AND excluded.analyzed_at > features.analyzed_at)",
        params![kept, gone],
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO lyrics_batch (track_id, seq, kind, source, had)
         SELECT ?1, seq, kind, source, had FROM lyrics_batch WHERE track_id = ?2",
        params![kept, gone],
    )?;
    // Taste marks on the song itself: the one changed last.
    for (kind, from, to) in [
        ("track", gone.to_string(), kept.to_string()),
        ("notMood", format!("{gone}:"), format!("{kept}:")),
    ] {
        tx.execute(
            "INSERT INTO taste_marks (kind, subject, value, active, changed_at)
             SELECT kind, ?3 || substr(subject, length(?2) + 1), value, active, changed_at
               FROM taste_marks
              WHERE kind = ?1 AND (subject = ?2 OR (?1 = 'notMood' AND subject LIKE ?2 || '%'))
             ON CONFLICT(kind, subject) DO UPDATE SET
                 value = excluded.value, active = excluded.active,
                 changed_at = excluded.changed_at
             WHERE excluded.changed_at > taste_marks.changed_at",
            params![kind, from, to],
        )?;
    }
    // What a Rapikan or tag run can take back follows the song.
    tx.execute(
        "UPDATE edit_steps SET track_id = ?1 WHERE track_id = ?2",
        params![kept, gone],
    )?;
    // Whatever is left of the newer row goes with it, its marks too.
    tx.execute("DELETE FROM tracks WHERE id = ?1", [gone])?;
    tracing::info!(kept, gone, "two rows for one file made one song");
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use std::path::{Path, PathBuf};

    use crate::Library;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("onsa 区切り {} {name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A tiny 16-bit mono WAV, enough for the scanner.
    fn song(path: &Path) {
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
        bytes.resize(bytes.len() + data_len as usize, 0);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn open(dir: &Path) -> Library {
        Library::open(&dir.join("library.db"), &dir.join("cache")).unwrap()
    }

    /// The path a Rapikan run before 24b9013 wrote for `file`: the root with
    /// `\`, the pattern's folders with `/`.
    fn mixed(music: &Path, file: &Path) -> String {
        let rest = file
            .strip_prefix(music)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        format!("{}\\{rest}", music.display())
    }

    /// One song in `Rian\Lagu.wav`, its row given the mixed path, as the
    /// old Rapikan left it.
    fn library_with_a_mixed_path(dir: &Path) -> (Library, PathBuf, i64) {
        let music = dir.join("音楽 folder");
        let file = music.join("Rian").join("Lagu satu.wav");
        song(&file);
        let mut library = open(dir);
        library.add_folder(&music).unwrap();
        library.scan(|_| {}).unwrap();
        let id = library.track_id(&file).unwrap().unwrap();
        library
            .conn
            .execute(
                "UPDATE tracks SET path = ?2 WHERE id = ?1",
                rusqlite::params![id, mixed(&music, &file)],
            )
            .unwrap();
        (library, file, id)
    }

    fn count(library: &Library, sql: &str, id: i64) -> i64 {
        library.conn.query_row(sql, [id], |row| row.get(0)).unwrap()
    }

    #[test]
    fn a_mixed_path_not_yet_rescanned_is_put_right() {
        let dir = temp_dir("not rescanned");
        let (mut library, file, id) = library_with_a_mixed_path(&dir);
        library.record_play(id, 1_000, 200).unwrap();
        let list = library.create_playlist("Uji").unwrap();
        library.add_to_playlist(list, &[id]).unwrap();
        drop(library);

        let library = open(&dir);
        assert_eq!(
            library.track_id(&file).unwrap(),
            Some(id),
            "the same row, path put right"
        );
        assert_eq!(library.stats(id).unwrap().play_count, 1);
        let in_list: Vec<i64> = library
            .playlist_tracks(list)
            .unwrap()
            .iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(in_list, [id]);
        assert!(
            dir.join("library-before-paths.backup.db").exists(),
            "copied before anything was changed"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_rows_for_one_file_become_one_song() {
        let dir = temp_dir("rescanned");
        let (mut library, file, old) = library_with_a_mixed_path(&dir);
        // Before the move: plays, a rating, a playlist, an edit, lyrics and
        // taste marks, all on the old row.
        library.record_play(old, 1_000, 200).unwrap();
        library.record_play(old, 2_000, 200).unwrap();
        library.record_skip(old).unwrap();
        library.set_rating(old, 4).unwrap();
        let list = library.create_playlist("Uji").unwrap();
        library.add_to_playlist(list, &[old]).unwrap();
        library
            .conn
            .execute_batch(&format!(
                "INSERT INTO overrides (track_id, field, value, unwritten) VALUES
                     ({old}, 'album', 'Album lama', 1), ({old}, 'genre', 'Pop', 1);
                 INSERT INTO lyrics (track_id, source, text, synced, offset_ms, fetched_at)
                     VALUES ({old}, 'lrclib', '[00:01.00]lama', 1, 300, 100);
                 INSERT INTO taste_marks (kind, subject, value, active, changed_at) VALUES
                     ('track', '{old}', NULL, 1, 10),
                     ('notMood', '{old}:calm', NULL, 1, 10);"
            ))
            .unwrap();

        // The rescan: the file comes in again as a new row, the old one
        // goes missing.
        library.scan(|_| {}).unwrap();
        let new = library.track_id(&file).unwrap().unwrap();
        assert_ne!(new, old);
        assert_eq!(library.track(old).unwrap().unwrap().status, "missing");
        // Life went on with the new row.
        library.record_play(new, 5_000, 200).unwrap();
        library.set_rating(new, 2).unwrap();
        let other = library.create_playlist("Baru").unwrap();
        library.add_to_playlist(other, &[new]).unwrap();
        library.add_to_playlist(list, &[new]).unwrap();
        library
            .conn
            .execute_batch(&format!(
                "INSERT INTO overrides (track_id, field, value, unwritten) VALUES
                     ({new}, 'album', 'Album baru', 1);
                 INSERT INTO taste_marks (kind, subject, value, active, changed_at) VALUES
                     ('track', '{new}', NULL, 0, 20);"
            ))
            .unwrap();
        drop(library);

        for _ in 0..2 {
            let library = open(&dir);
            assert_eq!(
                library.track_id(&file).unwrap(),
                Some(old),
                "one row, the old one"
            );
            assert!(library.track(new).unwrap().is_none());
            let track = library.track(old).unwrap().unwrap();
            assert_eq!(track.status, "ok");
            let stats = library.stats(old).unwrap();
            assert_eq!((stats.play_count, stats.skip_count), (3, 1));
            assert_eq!(stats.last_played, Some(5_000));
            assert_eq!(stats.rating, 2, "the rating given last");
            assert_eq!(
                count(
                    &library,
                    "SELECT count(*) FROM plays WHERE track_id = ?1",
                    old
                ),
                3
            );
            let first: Vec<i64> = library
                .playlist_tracks(list)
                .unwrap()
                .iter()
                .map(|t| t.id)
                .collect();
            assert_eq!(first, [old], "once, not twice");
            let second: Vec<i64> = library
                .playlist_tracks(other)
                .unwrap()
                .iter()
                .map(|t| t.id)
                .collect();
            assert_eq!(second, [old]);
            let album: String = library
                .conn
                .query_row(
                    "SELECT value FROM overrides WHERE track_id = ?1 AND field = 'album'",
                    [old],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(album, "Album baru", "the edit made last");
            assert_eq!(
                count(
                    &library,
                    "SELECT count(*) FROM overrides WHERE track_id = ?1",
                    old
                ),
                2,
                "the genre edit stays too"
            );
            assert_eq!(
                count(
                    &library,
                    "SELECT offset_ms FROM lyrics WHERE track_id = ?1",
                    old
                ),
                300
            );
            assert_eq!(
                count(
                    &library,
                    "SELECT active FROM taste_marks WHERE kind = 'track' AND subject = CAST(?1 AS TEXT)",
                    old
                ),
                0,
                "the mark set last"
            );
            assert_eq!(
                count(
                    &library,
                    "SELECT count(*) FROM taste_marks WHERE kind = 'notMood' AND subject = ?1 || ':calm'",
                    old
                ),
                1
            );
            assert_eq!(library.track_count().unwrap(), 1);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_path_whose_twin_is_another_file_is_only_put_right() {
        // Nothing is guessed from a title: a different file with the same
        // tags is another song.
        let dir = temp_dir("another file");
        let (library, file, id) = library_with_a_mixed_path(&dir);
        drop(library);
        song(&file.with_file_name("Lagu dua.wav"));
        let mut library = open(&dir);
        library.scan(|_| {}).unwrap();
        assert_eq!(library.track_id(&file).unwrap(), Some(id));
        assert_eq!(library.track_count().unwrap(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
