//! Opening the library database and bringing its schema up to date.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, OptionalExtension};

use crate::error::{Error, Result};
use crate::schema::MIGRATIONS;

/// The music library: its database and its cover cache.
pub struct Library {
    pub(crate) conn: Connection,
    pub(crate) covers_dir: PathBuf,
    /// Files outside this folder are only read, never written, renamed or
    /// moved (SPEC §15 A5: a phone's own music folder). `None`: no limit.
    pub(crate) writable_root: Option<PathBuf>,
    /// Library folders whose files come from a list rather than a walk
    /// (SPEC §15 A5: a phone's music, as MediaStore knows it).
    pub(crate) listers: std::collections::HashMap<PathBuf, crate::scan::Lister>,
}

impl Library {
    /// Opens (or creates) the library database at `db_path`, with covers
    /// cached under `cache_dir`, and applies any pending migrations.
    pub fn open(db_path: &Path, cache_dir: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| Error::io(parent, source))?;
        }
        let mut conn = Connection::open(db_path)?;
        // Readers (the interface) and the scanner work side by side.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        let copied = back_up_before_migrating(&conn, db_path)?;
        // On Windows, paths an old Rapikan wrote with both separators are
        // put right (v1.14.0), after a copy like a migration's.
        let mixed = cfg!(windows) && crate::separators::any_mixed(&conn)?;
        if mixed && !copied {
            back_up(&conn, db_path, "before-paths")?;
        }
        Self::with_connection(&mut conn, cache_dir)?;
        if mixed {
            let repaired = crate::separators::repair(&mut conn)?;
            tracing::info!(?repaired, "paths with both separators put right");
        }
        Ok(Self {
            conn,
            covers_dir: cache_dir.join("covers"),
            writable_root: None,
            listers: Default::default(),
        })
    }

    /// An in-memory library, for tests.
    pub fn open_in_memory(cache_dir: &Path) -> Result<Self> {
        let mut conn = Connection::open_in_memory()?;
        Self::with_connection(&mut conn, cache_dir)?;
        Ok(Self {
            conn,
            covers_dir: cache_dir.join("covers"),
            writable_root: None,
            listers: Default::default(),
        })
    }

    fn with_connection(conn: &mut Connection, cache_dir: &Path) -> Result<()> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        register_functions(conn)?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.busy_timeout(Duration::from_secs(5))?;
        let covers = cache_dir.join("covers");
        std::fs::create_dir_all(&covers).map_err(|source| Error::io(&covers, source))?;
        migrate(conn)?;
        Ok(())
    }

    /// Schema version of the open database.
    pub fn schema_version(&self) -> Result<u32> {
        schema_version(&self.conn)
    }

    /// Folder the cover thumbnails live in.
    pub fn covers_dir(&self) -> &Path {
        &self.covers_dir
    }

    /// Reads a setting (a JSON value).
    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    /// Stores a setting (a JSON value).
    pub fn set_setting(&self, key: &str, json: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, json],
        )?;
        Ok(())
    }
}

/// Adds `onsa_parent(path)`, the folder a file sits in, so the folder view
/// can group and filter tracks in SQL (SPEC §5.3).
fn register_functions(conn: &Connection) -> Result<()> {
    conn.create_scalar_function(
        "onsa_parent",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |context| {
            let path = context.get_raw(0).as_str()?;
            Ok(parent_of(path).to_owned())
        },
    )?;
    // The file name without its extension, for telling untagged copies apart.
    conn.create_scalar_function(
        "onsa_stem",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |context| {
            let path = context.get_raw(0).as_str()?;
            let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            Ok(name
                .rsplit_once('.')
                .map_or(name, |(stem, _)| stem)
                .to_owned())
        },
    )?;
    Ok(())
}

/// The folder part of a path, without its separator. Both separators count,
/// so a database written on one system still groups on the other.
pub(crate) fn parent_of(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(0) => &path[..1],
        Some(cut) => &path[..cut],
        None => "",
    }
}

fn schema_version(conn: &Connection) -> Result<u32> {
    Ok(conn.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

/// Copies a library that is about to be migrated to
/// `<name>-v<version>.backup.db` beside it, so a migration that goes wrong
/// costs nothing. A new database has nothing to keep. No migration runs
/// without its copy: a failed copy stops the opening.
fn back_up_before_migrating(conn: &Connection, db_path: &Path) -> Result<bool> {
    let found = schema_version(conn)?;
    if found == 0 || found >= MIGRATIONS.len() as u32 {
        return Ok(false);
    }
    back_up(conn, db_path, &format!("v{found}"))?;
    Ok(true)
}

/// Copies the library to `<name>-<label>.backup.db` beside it, over an
/// older copy with the same label.
fn back_up(conn: &Connection, db_path: &Path, label: &str) -> Result<()> {
    let stem = db_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "library".into());
    let backup = db_path.with_file_name(format!("{stem}-{label}.backup.db"));
    // VACUUM INTO refuses to write over a file.
    let _ = std::fs::remove_file(&backup);
    let text = backup
        .to_str()
        .ok_or_else(|| Error::Invalid(format!("{backup:?} is not valid Unicode")))?;
    conn.execute("VACUUM INTO ?1", [text])?;
    tracing::info!(backup = %backup.display(), "library backed up before changing it");
    Ok(())
}

/// Applies the migrations the database has not seen yet, each in its own
/// transaction. Returns the resulting version.
pub(crate) fn migrate(conn: &mut Connection) -> Result<u32> {
    let known = MIGRATIONS.len() as u32;
    let found = schema_version(conn)?;
    if found > known {
        return Err(Error::UnsupportedSchema { found, known });
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(found as usize) {
        let version = index as u32 + 1;
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
        tracing::info!(version, "library schema migrated");
    }
    Ok(known)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("onsa ライブラリ db {} {name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_new_database_gets_every_migration() {
        let dir = temp_dir("new");
        let library = Library::open(&dir.join("library.db"), &dir).unwrap();
        assert_eq!(library.schema_version().unwrap(), MIGRATIONS.len() as u32);
        assert!(library.covers_dir().is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reopening_applies_nothing_twice() {
        let dir = temp_dir("reopen");
        let db = dir.join("library.db");
        drop(Library::open(&db, &dir).unwrap());
        let library = Library::open(&db, &dir).unwrap();
        assert_eq!(library.schema_version().unwrap(), MIGRATIONS.len() as u32);
        drop(library);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_library_is_copied_before_it_is_migrated() {
        let dir = temp_dir("backup");
        let db = dir.join("library.db");
        drop(Library::open(&db, &dir).unwrap());
        // A v13 library: before the marks went with their songs (v14) and
        // before songs knew their source (v15).
        let older = 13;
        let conn = Connection::open(&db).unwrap();
        conn.execute_batch(
            "DROP TRIGGER tracks_take_their_marks;
             DROP INDEX tracks_by_source;
             ALTER TABLE tracks DROP COLUMN source_id;",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", older).unwrap();
        conn.execute("INSERT INTO settings (key, value) VALUES ('kept', '1')", [])
            .unwrap();
        // Marks whose songs went before marks went with them.
        conn.execute_batch(
            "INSERT INTO taste_marks (kind, subject, value, active, changed_at) VALUES
                 ('track', '999', NULL, 1, 1),
                 ('notMood', '999:calm', NULL, 1, 1),
                 ('artist', 'rian', NULL, 1, 1)",
        )
        .unwrap();
        drop(conn);

        let library = Library::open(&db, &dir).unwrap();
        let left: Vec<String> = library
            .taste_marks()
            .unwrap()
            .into_iter()
            .map(|mark| mark.subject)
            .collect();
        assert_eq!(left, ["rian"], "the marks left behind are gone");
        drop(library);

        let backup = dir.join(format!("library-v{older}.backup.db"));
        let copy = Connection::open(&backup).expect("the copy is there");
        let version: u32 = copy
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, older, "the copy is the library from before");
        let kept: String = copy
            .query_row("SELECT value FROM settings WHERE key = 'kept'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(kept, "1");
        drop(copy);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_v14_library_learns_where_songs_came_from() {
        let dir = temp_dir("v14");
        let db = dir.join("library.db");
        drop(Library::open(&db, &dir).unwrap());
        let conn = Connection::open(&db).unwrap();
        conn.execute_batch(
            "DROP INDEX tracks_by_source;
             ALTER TABLE tracks DROP COLUMN source_id;
             INSERT INTO folders (id, path, added_at) VALUES (1, '/m', 1);
             INSERT INTO tracks (id, path, folder_id, mtime, size, added_at)
                 VALUES (7, '/m/Paper Boats [PaperBoats1].opus', 1, 1, 1, 1),
                        (8, '/m/Tanpa id.flac', 1, 1, 1, 1);",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 14).unwrap();
        drop(conn);

        let mut library = Library::open(&db, &dir).unwrap();
        assert!(dir.join("library-v14.backup.db").exists(), "copied first");
        let verdict = |library: &Library| {
            library
                .judge_offered(
                    &[crate::Offered {
                        id: Some("PaperBoats1".into()),
                        url: String::new(),
                        title: "?".into(),
                        seconds: None,
                    }],
                    false,
                )
                .unwrap()
        };
        assert_eq!(
            verdict(&library),
            [crate::Verdict::New],
            "the rows came over, their sources not yet known"
        );
        let round = library.fill_source_ids(10).unwrap();
        assert_eq!((round.looked_at, round.found, round.done), (2, 1, true));
        // Judged by the library alone, without looking at the disk.
        assert_eq!(verdict(&library), [crate::Verdict::Have { track: 7 }]);
        drop(library);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_up_to_date_library_is_not_copied() {
        let dir = temp_dir("no backup");
        let db = dir.join("library.db");
        drop(Library::open(&db, &dir).unwrap());
        drop(Library::open(&db, &dir).unwrap());
        let copies = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains("backup"))
            .count();
        assert_eq!(copies, 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_newer_schema_is_refused_rather_than_damaged() {
        let dir = temp_dir("newer");
        let db = dir.join("library.db");
        drop(Library::open(&db, &dir).unwrap());
        let conn = Connection::open(&db).unwrap();
        conn.pragma_update(None, "user_version", 99).unwrap();
        drop(conn);
        match Library::open(&db, &dir) {
            Err(Error::UnsupportedSchema { found: 99, .. }) => {}
            other => panic!("expected UnsupportedSchema, got {:?}", other.err()),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_round_trip() {
        let dir = temp_dir("settings");
        let library = Library::open_in_memory(&dir).unwrap();
        assert_eq!(library.setting("theme").unwrap(), None);
        library.set_setting("theme", "\"kaca-asap\"").unwrap();
        library.set_setting("theme", "\"deck-malam\"").unwrap();
        assert_eq!(
            library.setting("theme").unwrap().as_deref(),
            Some("\"deck-malam\"")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
