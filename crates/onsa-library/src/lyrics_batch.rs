//! The songs a lyrics run is going through (SPEC M17).
//!
//! A run is a list in the database rather than in memory, so Onsa closed
//! part way through loses nothing: the songs already done keep what was
//! found, and the rest are still marked as to do. A song is on the list
//! once, however many times it is added, which is what lets a run be
//! started again over the same songs without doing any of them twice.

use rusqlite::params;

use crate::{Library, Result};

/// One song on the run, and what came of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchEntry {
    /// The track.
    pub track_id: i64,
    /// Its title, when it has one.
    pub title: Option<String>,
    /// Its artist, when it has one.
    pub artist: Option<String>,
    /// The file.
    pub path: String,
    /// `synced`, `plain` or `none`, once the song is done.
    pub kind: Option<String>,
    /// Where the words were, or why there are none.
    pub source: Option<String>,
    /// Whether the song had words before the run, and was left alone.
    pub had: bool,
}

/// How far a run has come, counted without reading the songs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatchCounts {
    /// Songs on the run.
    pub total: usize,
    /// Songs done.
    pub done: usize,
    /// Done, with words that follow the song.
    pub synced: usize,
    /// Done, with words but no timing.
    pub plain: usize,
    /// Done, with no words found.
    pub missing: usize,
}

/// One pass over the run's own table, nothing joined: the interface asks
/// for this once per song, so it must not grow with what it reads.
const COUNTS: &str = "SELECT COUNT(*), COUNT(kind), COALESCE(SUM(kind = 'synced'), 0),
        COALESCE(SUM(kind = 'plain'), 0), COALESCE(SUM(kind = 'none'), 0)
     FROM lyrics_batch";

impl Library {
    /// Adds songs to the run. A run that has finished is cleared first, so
    /// its report makes way; one still going is added to. Answers with how
    /// many songs were new to it.
    pub fn add_to_lyrics_batch(&mut self, track_ids: &[i64]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let left: i64 = tx.query_row(
            "SELECT COUNT(*) FROM lyrics_batch WHERE kind IS NULL",
            [],
            |row| row.get(0),
        )?;
        if left == 0 {
            tx.execute("DELETE FROM lyrics_batch", [])?;
        }
        let mut seq: i64 = tx.query_row(
            "SELECT COALESCE(MAX(seq), 0) FROM lyrics_batch",
            [],
            |row| row.get(0),
        )?;
        let mut added = 0;
        {
            let mut insert = tx.prepare(
                "INSERT OR IGNORE INTO lyrics_batch (track_id, seq)
                 SELECT id, ?2 FROM tracks WHERE id = ?1",
            )?;
            for &track_id in track_ids {
                seq += 1;
                added += insert.execute(params![track_id, seq])?;
            }
        }
        tx.commit()?;
        Ok(added)
    }

    /// The next song still to do, in the order they were added.
    pub fn next_in_lyrics_batch(&self) -> Result<Option<i64>> {
        let mut statement = self
            .conn
            .prepare("SELECT track_id FROM lyrics_batch WHERE kind IS NULL ORDER BY seq LIMIT 1")?;
        let mut rows = statement.query([])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get(0)?),
            None => None,
        })
    }

    /// Writes down what came of one song.
    pub fn mark_in_lyrics_batch(
        &mut self,
        track_id: i64,
        kind: &str,
        source: &str,
        had: bool,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE lyrics_batch SET kind = ?2, source = ?3, had = ?4 WHERE track_id = ?1",
            params![track_id, kind, source, i64::from(had)],
        )?;
        Ok(())
    }

    /// Puts the songs done for this reason back on the list, in their old
    /// places, and says how many.
    pub fn reopen_in_lyrics_batch(&mut self, source: &str) -> Result<usize> {
        Ok(self.conn.execute(
            "UPDATE lyrics_batch SET kind = NULL, source = NULL, had = 0
             WHERE kind = 'none' AND source = ?1",
            params![source],
        )?)
    }

    /// How far the run has come.
    pub fn lyrics_batch_counts(&self) -> Result<BatchCounts> {
        let count = |n: i64| usize::try_from(n).unwrap_or(0);
        Ok(self.conn.query_row(COUNTS, [], |row| {
            Ok(BatchCounts {
                total: count(row.get(0)?),
                done: count(row.get(1)?),
                synced: count(row.get(2)?),
                plain: count(row.get(3)?),
                missing: count(row.get(4)?),
            })
        })?)
    }

    /// Every song on the run, in order, with its title for the report.
    pub fn lyrics_batch(&self) -> Result<Vec<BatchEntry>> {
        let mut statement = self.conn.prepare(
            "SELECT b.track_id, v.title, v.artist, v.path, b.kind, b.source, b.had
             FROM lyrics_batch b JOIN track_view v ON v.id = b.track_id
             ORDER BY b.seq",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(BatchEntry {
                track_id: row.get(0)?,
                title: row.get(1)?,
                artist: row.get(2)?,
                path: row.get(3)?,
                kind: row.get(4)?,
                source: row.get(5)?,
                had: row.get::<_, i64>(6)? != 0,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    /// Forgets the run and its report.
    pub fn clear_lyrics_batch(&mut self) -> Result<()> {
        self.conn.execute("DELETE FROM lyrics_batch", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library_with_tracks(n: i64) -> Library {
        let cache = std::env::temp_dir().join(format!("onsa-lyrics-batch-{}", std::process::id()));
        std::fs::create_dir_all(&cache).expect("a folder for the covers");
        let library = Library::open_in_memory(&cache).expect("a library");
        library
            .conn
            .execute(
                "INSERT INTO folders (id, path, added_at) VALUES (1, '/musik', 0)",
                [],
            )
            .expect("a folder");
        for id in 1..=n {
            library
                .conn
                .execute(
                    "INSERT INTO tracks (id, path, folder_id, mtime, size, added_at, title)
                     VALUES (?1, ?2, 1, 0, 0, 0, ?3)",
                    params![id, format!("/musik/{id}.flac"), format!("lagu {id}")],
                )
                .expect("a track");
        }
        library
    }

    #[test]
    fn a_run_takes_each_song_once_and_survives_being_added_to() {
        let mut library = library_with_tracks(4);
        assert_eq!(library.add_to_lyrics_batch(&[2, 1, 2, 99]).unwrap(), 2);
        assert_eq!(library.next_in_lyrics_batch().unwrap(), Some(2));
        library
            .mark_in_lyrics_batch(2, "synced", "file", true)
            .unwrap();
        // Started again over the same songs and one more: nothing twice.
        assert_eq!(library.add_to_lyrics_batch(&[1, 2, 3]).unwrap(), 1);
        assert_eq!(library.next_in_lyrics_batch().unwrap(), Some(1));
        library
            .mark_in_lyrics_batch(1, "none", "none", false)
            .unwrap();
        library
            .mark_in_lyrics_batch(3, "plain", "lrclib", false)
            .unwrap();
        assert_eq!(library.next_in_lyrics_batch().unwrap(), None);

        let report = library.lyrics_batch().unwrap();
        let order: Vec<i64> = report.iter().map(|entry| entry.track_id).collect();
        assert_eq!(order, [2, 1, 3]);
        assert!(report[0].had);
        assert_eq!(report[2].kind.as_deref(), Some("plain"));
        assert_eq!(
            library.lyrics_batch_counts().unwrap(),
            BatchCounts {
                total: 3,
                done: 3,
                synced: 1,
                plain: 1,
                missing: 1
            }
        );

        // A finished run makes way for the next one.
        assert_eq!(library.add_to_lyrics_batch(&[4]).unwrap(), 1);
        assert_eq!(library.lyrics_batch().unwrap().len(), 1);
        library.clear_lyrics_batch().unwrap();
        assert!(library.lyrics_batch().unwrap().is_empty());
        assert_eq!(
            library.lyrics_batch_counts().unwrap(),
            BatchCounts::default()
        );
    }

    fn plan(library: &Library, sql: &str) -> String {
        let mut statement = library
            .conn
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap();
        let rows = statement
            .query_map([], |row| row.get::<_, String>(3))
            .unwrap();
        rows.map(|row| row.unwrap()).collect::<Vec<_>>().join("; ")
    }

    #[test]
    fn what_is_asked_once_per_song_never_reads_the_songs() {
        let library = library_with_tracks(1);
        // The counts touch the run's own table and nothing else: no titles,
        // no paths, no join to the songs.
        let counts = plan(&library, COUNTS);
        assert!(counts.contains("lyrics_batch"), "{counts}");
        assert!(!counts.contains("tracks"), "{counts}");
        assert!(!counts.contains("track_view"), "{counts}");
        // The next song is found from the songs still to do alone, not by
        // walking past every song already done.
        let next = plan(
            &library,
            "SELECT track_id FROM lyrics_batch WHERE kind IS NULL ORDER BY seq LIMIT 1",
        );
        assert!(next.contains("lyrics_batch_todo"), "{next}");
        assert!(!next.contains("TEMP B-TREE"), "{next}");
    }
}
