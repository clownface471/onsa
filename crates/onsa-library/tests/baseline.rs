//! The baseline (RENCANA-INTI I0): the database a fresh library is created
//! with — its schema version and every table, index and trigger — written
//! down in `tests/baseline/schema.txt`, so that moving code cannot change it
//! unseen. A schema change is meant to come with a new migration (CLAUDE.md);
//! when it does, run this test once with `ONSA_BASELINE_UPDATE=1` and commit
//! the new file with the migration.

use std::path::PathBuf;

use onsa_library::Library;

const UPDATE_VAR: &str = "ONSA_BASELINE_UPDATE";

fn temp_dir(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("onsa パターン test {} {name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_new_library_has_the_recorded_schema() {
    let dir = temp_dir("schema");
    let db = dir.join("library.db");
    let version = {
        let library = Library::open(&db, &dir.join("cache")).unwrap();
        library.schema_version().unwrap()
    };

    let conn = rusqlite::Connection::open(&db).unwrap();
    let mut statement = conn
        .prepare(
            "SELECT type, name, tbl_name, COALESCE(sql, '') FROM sqlite_master \
             WHERE name NOT LIKE 'sqlite_%' ORDER BY type, name",
        )
        .unwrap();
    let mut lines = vec![format!("user_version {version}")];
    let rows = statement
        .query_map([], |row| {
            let sql: String = row.get(3)?;
            Ok(format!(
                "{} {} on {}: {}",
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                sql.split_whitespace().collect::<Vec<_>>().join(" ")
            ))
        })
        .unwrap();
    for row in rows {
        lines.push(row.unwrap());
    }
    drop(statement);
    drop(conn);
    let _ = std::fs::remove_dir_all(&dir);

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/baseline/schema.txt");
    if std::env::var_os(UPDATE_VAR).is_some() {
        let mut text =
            String::from("// The database a new library is created with. RENCANA-INTI I0.\n");
        for line in &lines {
            text.push_str(line);
            text.push('\n');
        }
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        return;
    }
    let recorded = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| {
            panic!(
                "{} is missing; run with {UPDATE_VAR}=1 once",
                path.display()
            )
        })
        .replace('\r', "");
    let recorded: Vec<&str> = recorded
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .collect();
    let now: Vec<&str> = lines.iter().map(String::as_str).collect();
    let gone: Vec<&&str> = recorded.iter().filter(|line| !now.contains(line)).collect();
    let new: Vec<&&str> = now.iter().filter(|line| !recorded.contains(line)).collect();
    assert!(
        gone.is_empty() && new.is_empty() && recorded.len() == now.len(),
        "the schema baseline no longer holds.\n\nRecorded, now gone or changed:\n{}\n\nNew or changed:\n{}\n\n\
         If a new migration is intended, run this test with {UPDATE_VAR}=1 and commit \
         tests/baseline/schema.txt with it.",
        gone.iter().map(|line| format!("  - {line}")).collect::<Vec<_>>().join("\n"),
        new.iter().map(|line| format!("  + {line}")).collect::<Vec<_>>().join("\n"),
    );
}
