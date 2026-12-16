//! The download queue, kept so it outlives Onsa being closed (SPEC §7.3).
//!
//! The table holds exactly what is left to do: a row is added when a
//! download is asked for and removed when it ends, however it ends. Onsa
//! closed part way leaves the rows of what had not finished, and those are
//! what is offered again when it opens.
//!
//! Each row carries the format and the folder it was asked for with, so a
//! download picked up again lands where, and as what, it would have.

use rusqlite::params;

use crate::{Library, Result};

/// One download waiting to be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedDownload {
    /// Its row, which is also how the queue on screen follows it.
    pub id: i64,
    /// The URL of this one item.
    pub url: String,
    /// What it is called, as far as anyone knows yet.
    pub title: String,
    /// The format asked for, by its name.
    pub format: String,
    /// Where the finished file goes.
    pub folder: String,
}

impl Library {
    /// Remembers a download that has been asked for. Answers with its row.
    pub fn queue_download(
        &mut self,
        url: &str,
        title: &str,
        format: &str,
        folder: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO download_queue (url, title, format, folder, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![url, title, format, folder, now_ms()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Writes down the name a download turned out to have, so the queue
    /// offered after a restart says what it is rather than what was guessed.
    pub fn retitle_queued_download(&mut self, id: i64, title: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE download_queue SET title = ?2 WHERE id = ?1",
            params![id, title],
        )?;
        Ok(())
    }

    /// Forgets a download, because it is over: done, failed or stopped.
    pub fn forget_queued_download(&mut self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM download_queue WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Everything still to do, oldest first.
    pub fn queued_downloads(&self) -> Result<Vec<QueuedDownload>> {
        let mut statement = self.conn.prepare(
            "SELECT id, url, title, format, folder FROM download_queue ORDER BY added_at, id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(QueuedDownload {
                id: row.get(0)?,
                url: row.get(1)?,
                title: row.get(2)?,
                format: row.get(3)?,
                folder: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }
}

/// Now, in milliseconds since the Unix epoch.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_left_to_do_is_still_there_when_the_library_opens_again() {
        let dir =
            std::env::temp_dir().join(format!("onsa downloads queue {} 音叉", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("library.db");
        let folder = dir.join("Unduhan").display().to_string();

        let (first, second) = {
            let mut library = Library::open(&db, &dir.join("covers")).unwrap();
            let first = library
                .queue_download("https://example.com/1", "satu", "mp3", &folder)
                .unwrap();
            let second = library
                .queue_download("https://example.com/2", "dua", "original", &folder)
                .unwrap();
            let third = library
                .queue_download("https://example.com/3", "tiga", "flac", &folder)
                .unwrap();
            library
                .retitle_queued_download(second, "Dua, judul aslinya")
                .unwrap();
            // The third finished before Onsa was closed.
            library.forget_queued_download(third).unwrap();
            (first, second)
        };

        let library = Library::open(&db, &dir.join("covers")).unwrap();
        let left = library.queued_downloads().unwrap();
        assert_eq!(
            left,
            vec![
                QueuedDownload {
                    id: first,
                    url: "https://example.com/1".into(),
                    title: "satu".into(),
                    format: "mp3".into(),
                    folder: folder.clone(),
                },
                QueuedDownload {
                    id: second,
                    url: "https://example.com/2".into(),
                    title: "Dua, judul aslinya".into(),
                    format: "original".into(),
                    folder,
                },
            ]
        );
        drop(library);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_id_is_never_given_out_twice_even_once_the_queue_is_empty() {
        let mut library = Library::open_in_memory(&std::env::temp_dir()).unwrap();
        let first = library
            .queue_download("https://example.com/1", "satu", "mp3", "/x")
            .unwrap();
        library.forget_queued_download(first).unwrap();
        assert!(library.queued_downloads().unwrap().is_empty());
        let second = library
            .queue_download("https://example.com/2", "dua", "mp3", "/x")
            .unwrap();
        assert_ne!(first, second, "the screen would take them for one download");
    }
}

/// The site's id in a downloaded file's name: Onsa names what it fetches
/// `title [id].ext`, so the last bracket of the name says where it came
/// from (M20 9).
pub fn video_id_in_name(path: &str) -> Option<&str> {
    let name = path.rsplit(['/', '\\']).next()?;
    let open = name.rfind('[')?;
    let id = name[open + 1..].split(']').next()?;
    let fits = id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    fits.then_some(id)
}

/// A song a Mix can be asked for from (M20 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixSeed {
    /// The song.
    pub id: i64,
    /// Its file, whose tags say where it came from.
    pub path: String,
    /// "Artist — Title", or the file name.
    pub label: String,
}

impl Library {
    /// Every site id the library's songs came from, missing files too: a
    /// song moved away for now is still one the listener has. The stored
    /// source counts (v1.14.0), so a song renamed by Rapikan is still known;
    /// the file name is read as well, for a song not looked at yet.
    pub fn known_video_ids(&self) -> Result<std::collections::HashSet<String>> {
        let mut statement = self.conn.prepare("SELECT path, source_id FROM tracks")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })?;
        let mut ids = std::collections::HashSet::new();
        for row in rows {
            let (path, source) = row?;
            if let Some(id) = source {
                ids.insert(id);
            }
            if let Some(id) = video_id_in_name(&path) {
                ids.insert(id.to_string());
            }
        }
        Ok(ids)
    }

    /// The favourites a Mix is asked for from by default, best first: the
    /// most played since `since_ms`, then the best rated, among songs played
    /// in that time or rated four stars and up.
    pub fn mix_seeds(&self, since_ms: i64, most: usize) -> Result<Vec<MixSeed>> {
        let mut statement = self.conn.prepare(
            "SELECT v.id, v.path, v.artist, v.title
             FROM track_view v
             LEFT JOIN stats s ON s.track_id = v.id
             LEFT JOIN (SELECT track_id, COUNT(*) AS n FROM plays
                        WHERE started_at >= ?1 GROUP BY track_id) p ON p.track_id = v.id
             WHERE v.status = 'ok' AND (COALESCE(p.n, 0) > 0 OR COALESCE(s.rating, 0) >= 4)
             ORDER BY COALESCE(p.n, 0) DESC, COALESCE(s.rating, 0) DESC, v.id
             LIMIT ?2",
        )?;
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let rows = statement.query_map(params![since_ms, most], seed_row)?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    /// One song as a seed, whether or not it is a favourite.
    pub fn mix_seed(&self, id: i64) -> Result<Option<MixSeed>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                "SELECT id, path, artist, title FROM track_view WHERE id = ?1",
                [id],
                seed_row,
            )
            .optional()?)
    }
}

fn seed_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MixSeed> {
    let path: String = row.get(1)?;
    let artist: Option<String> = row.get(2)?;
    let title: Option<String> = row.get(3)?;
    let label = match (artist, title) {
        (Some(artist), Some(title)) => format!("{artist} — {title}"),
        (None, Some(title)) => title,
        _ => path.rsplit(['/', '\\']).next().unwrap_or(&path).to_string(),
    };
    Ok(MixSeed {
        id: row.get(0)?,
        path,
        label,
    })
}

#[cfg(test)]
mod mix_tests {
    use super::*;

    #[test]
    fn the_id_in_a_downloaded_name() {
        assert_eq!(
            video_id_in_name("C:\\Music\\YOASOBI\\アイドル [ZRtdQ81jPUQ].opus"),
            Some("ZRtdQ81jPUQ")
        );
        assert_eq!(
            video_id_in_name("/m/a [x]/song [M2cckDmNLMI].video.webm"),
            Some("M2cckDmNLMI")
        );
        assert_eq!(video_id_in_name("/m/[Live] song.flac"), None);
        assert_eq!(video_id_in_name("/m/song [abc def ghi].flac"), None);
    }
}
