//! The library's database schema, as numbered migrations (SPEC §5.1).
//!
//! Every schema change is a new migration appended to [`MIGRATIONS`]; an
//! applied migration is never edited. The number of applied migrations is
//! kept in SQLite's `user_version`.
//!
//! Version 1 holds what the library itself needs (M3), version 2 the
//! playlists (M6), version 3 the record of what Onsa has changed so that it
//! can be taken back again (M7), and version 4 lets that record hold a
//! cover as well, version 5 holds the lyrics (M8), version 6 the
//! subfolders left out of scanning (M13), version 7 the download queue
//! (v1.4.1), version 8 the songs a lyrics run is going through (M17), version 9 the
//! phone sync (A4), version 10 the phone's own copies left out (A5), and
//! version 11 a song's video and 16:9 thumbnail (M18), version 12 what a
//! song sounds like and a dated record of skips (M19), and version 13 the
//! listener's corrections to suggestions and names for moods (M19). The scrobble queue arrives as a later migration with the
//! milestone that uses it.
//!
//! The numbers follow the order the work was done in, not the milestone
//! numbers (see `docs/DECISIONS.md`).

/// The migrations, in order. Index 0 is version 1.
pub const MIGRATIONS: &[&str] = &[
    V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14, V15,
];

const V1: &str = r#"
CREATE TABLE folders (
    id          INTEGER PRIMARY KEY,
    path        TEXT NOT NULL UNIQUE,
    added_at    INTEGER NOT NULL
);

CREATE TABLE covers (
    id          INTEGER PRIMARY KEY,
    hash        TEXT NOT NULL UNIQUE,     -- SHA-256 of the image bytes, hex
    width       INTEGER NOT NULL,
    height      INTEGER NOT NULL,
    thumb_128   TEXT NOT NULL,            -- file name in the cover cache
    thumb_512   TEXT NOT NULL
);

CREATE TABLE albums (
    id           INTEGER PRIMARY KEY,
    title        TEXT NOT NULL,
    album_artist TEXT NOT NULL,
    year         INTEGER,
    cover_id     INTEGER REFERENCES covers(id) ON DELETE SET NULL,
    UNIQUE (title, album_artist)
);

CREATE TABLE tracks (
    id              INTEGER PRIMARY KEY,
    path            TEXT NOT NULL UNIQUE,
    folder_id       INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    mtime           INTEGER NOT NULL,     -- milliseconds since the Unix epoch
    size            INTEGER NOT NULL,
    duration_ms     INTEGER,
    codec           TEXT,
    sample_rate     INTEGER,
    bit_depth       INTEGER,
    channels        INTEGER,
    bitrate         INTEGER,              -- kbit/s
    title           TEXT,
    artist          TEXT,
    album           TEXT,
    album_artist    TEXT,
    track_number    INTEGER,
    track_total     INTEGER,
    disc_number     INTEGER,
    disc_total      INTEGER,
    year            INTEGER,
    genre           TEXT,
    composer        TEXT,
    rg_track_gain   REAL,
    rg_track_peak   REAL,
    rg_album_gain   REAL,
    rg_album_peak   REAL,
    album_id        INTEGER REFERENCES albums(id) ON DELETE SET NULL,
    cover_id        INTEGER REFERENCES covers(id) ON DELETE SET NULL,
    status          TEXT NOT NULL DEFAULT 'ok'
                    CHECK (status IN ('ok', 'missing', 'failed')),
    added_at        INTEGER NOT NULL
);
CREATE INDEX tracks_folder ON tracks(folder_id);
CREATE INDEX tracks_album  ON tracks(album_id);
CREATE INDEX tracks_status ON tracks(status);

-- Edits kept in Onsa (SPEC §8): one row per track and field.
CREATE TABLE overrides (
    track_id    INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    field       TEXT NOT NULL,
    value       TEXT,
    unwritten   INTEGER NOT NULL DEFAULT 1,   -- not yet written to the file
    PRIMARY KEY (track_id, field)
);

CREATE TABLE stats (
    track_id     INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    play_count   INTEGER NOT NULL DEFAULT 0,
    skip_count   INTEGER NOT NULL DEFAULT 0,
    last_played  INTEGER,
    rating       INTEGER NOT NULL DEFAULT 0 CHECK (rating BETWEEN 0 AND 5)
);

CREATE TABLE plays (
    id           INTEGER PRIMARY KEY,
    track_id     INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    started_at   INTEGER NOT NULL,
    listened_ms  INTEGER NOT NULL
);
CREATE INDEX plays_track ON plays(track_id);

CREATE TABLE settings (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL                      -- JSON
);

-- The values shown to the user: an override when there is one, otherwise
-- what the file says (SPEC §5.1).
CREATE VIEW track_view AS
SELECT t.id, t.path, t.folder_id, t.duration_ms, t.codec, t.sample_rate,
       t.bit_depth, t.channels, t.bitrate, t.album_id, t.cover_id, t.status,
       t.added_at,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'title'), t.title) AS title,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'artist'), t.artist) AS artist,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'album'), t.album) AS album,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'album_artist'), t.album_artist) AS album_artist,
       COALESCE((SELECT CAST(value AS INTEGER) FROM overrides o WHERE o.track_id = t.id AND o.field = 'track_number'), t.track_number) AS track_number,
       COALESCE((SELECT CAST(value AS INTEGER) FROM overrides o WHERE o.track_id = t.id AND o.field = 'disc_number'), t.disc_number) AS disc_number,
       COALESCE((SELECT CAST(value AS INTEGER) FROM overrides o WHERE o.track_id = t.id AND o.field = 'year'), t.year) AS year,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'genre'), t.genre) AS genre,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'composer'), t.composer) AS composer
FROM tracks t;

-- Full-text search over the displayed values (SPEC §5.3), overrides
-- included: the triggers index from track_view, and setting an override
-- refreshes the track's entry.
CREATE VIRTUAL TABLE tracks_fts USING fts5(
    title, artist, album, album_artist, genre,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER tracks_fts_insert AFTER INSERT ON tracks BEGIN
    INSERT INTO tracks_fts(rowid, title, artist, album, album_artist, genre)
    SELECT id, title, artist, album, album_artist, genre FROM track_view WHERE id = new.id;
END;

CREATE TRIGGER tracks_fts_update AFTER UPDATE OF title, artist, album, album_artist, genre ON tracks BEGIN
    DELETE FROM tracks_fts WHERE rowid = old.id;
    INSERT INTO tracks_fts(rowid, title, artist, album, album_artist, genre)
    SELECT id, title, artist, album, album_artist, genre FROM track_view WHERE id = new.id;
END;

CREATE TRIGGER tracks_fts_delete AFTER DELETE ON tracks BEGIN
    DELETE FROM tracks_fts WHERE rowid = old.id;
END;
"#;

const V2: &str = r#"
-- Playlists, manual and smart (SPEC §6.2, §6.3).
CREATE TABLE playlists (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('manual', 'smart')),
    rules       TEXT,                         -- JSON, smart playlists only
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

-- A manual playlist has an order of its own and may hold the same track
-- more than once, so the position is part of the key rather than the track
-- (SPEC §6.2).
CREATE TABLE playlist_items (
    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    track_id    INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    PRIMARY KEY (playlist_id, position)
);
CREATE INDEX playlist_items_track ON playlist_items(track_id);
"#;

const V3: &str = r#"
-- What Onsa changed, so that it can be changed back (SPEC §8).
--
-- A batch is one run of one operation. Undoing works on the batch, not on
-- single steps: a half-undone run is worse than either end of it.
CREATE TABLE edit_batches (
    id          INTEGER PRIMARY KEY,
    note        TEXT NOT NULL,            -- what the run was
    scope       TEXT,                     -- the folder it was held to
    created_at  INTEGER NOT NULL,
    undone_at   INTEGER                   -- when it was taken back, if ever
);

-- One step of a batch: a field that changed, or a file that moved.
--
-- `track_id` is deliberately not a foreign key. The record of what happened
-- outlives the track row: a file can leave the library and still need its
-- name put back.
CREATE TABLE edit_steps (
    id          INTEGER PRIMARY KEY,
    batch_id    INTEGER NOT NULL REFERENCES edit_batches(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,         -- the order it was done in
    track_id    INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('override', 'tag', 'move')),
    field       TEXT,                     -- for 'override' and 'tag'
    before      TEXT,                     -- what was there; NULL means nothing
    after       TEXT                      -- what was put there
);
CREATE INDEX edit_steps_batch ON edit_steps(batch_id, position);
"#;

const V4: &str = r#"
-- A run can now put a cover on a track (SPEC §8), which is a fourth kind of
-- step. SQLite cannot widen a CHECK constraint in place, so the table is
-- rebuilt around its rows; nothing anybody undid or has yet to undo is lost.
CREATE TABLE edit_steps_v4 (
    id          INTEGER PRIMARY KEY,
    batch_id    INTEGER NOT NULL REFERENCES edit_batches(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    track_id    INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('override', 'tag', 'move', 'cover')),
    field       TEXT,                     -- for 'override' and 'tag'
    before      TEXT,                     -- what was there; NULL means nothing
    after       TEXT                      -- what was put there
);
INSERT INTO edit_steps_v4 (id, batch_id, position, track_id, kind, field, before, after)
SELECT id, batch_id, position, track_id, kind, field, before, after FROM edit_steps;
DROP TABLE edit_steps;
ALTER TABLE edit_steps_v4 RENAME TO edit_steps;
CREATE INDEX edit_steps_batch ON edit_steps(batch_id, position);
"#;

const V5: &str = r#"
-- A song's words, and how they sit against it (SPEC §10).
--
-- Only what came from the internet is kept here. A `.lrc` beside the song
-- and the words in the song's own tags are read again each time, because
-- reading a small file costs less than working out whether what was
-- remembered about it is still true.
--
-- The offset the listener set is in the same row, and outlives the text: a
-- song can have an offset with nothing cached, and asking the source again
-- does not lose the half second the listener tuned by ear.
CREATE TABLE lyrics (
    track_id    INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    source      TEXT,                        -- 'lrclib', or 'none' for a miss
    text        TEXT,                        -- LRC or plain words
    synced      INTEGER NOT NULL DEFAULT 0,
    offset_ms   INTEGER NOT NULL DEFAULT 0,
    fetched_at  INTEGER                      -- when the source was asked
);
"#;

/// Version 6 (M13): subfolders inside a library folder that are left out
/// of scanning — sample folders, working files, anything that is not music
/// somebody wants to listen to.
const V6: &str = r#"
CREATE TABLE folder_exclusions (
    id         INTEGER PRIMARY KEY,
    folder_id  INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    path       TEXT NOT NULL UNIQUE,
    added_at   INTEGER NOT NULL
);
CREATE INDEX folder_exclusions_folder ON folder_exclusions(folder_id);
"#;

/// Version 7 (v1.4.1, the rest of M10b): the downloads still to do, so the
/// queue outlives Onsa being closed (SPEC §7.3). A row is removed when its
/// download ends, however it ends.
///
/// `AUTOINCREMENT`, because the id is also how the queue on screen follows
/// a download: without it SQLite hands out the same id again once the
/// table is empty, and a finished download and a new one become one row.
const V7: &str = r#"
CREATE TABLE download_queue (
    id        INTEGER PRIMARY KEY AUTOINCREMENT,
    url       TEXT NOT NULL,
    title     TEXT NOT NULL,
    format    TEXT NOT NULL,
    folder    TEXT NOT NULL,
    added_at  INTEGER NOT NULL
);
"#;

/// Version 8 (M17): the songs a lyrics run is going through, so a run
/// outlives Onsa being closed. A row with no `kind` is still to do; the
/// rest are what the run found, kept for its report until the next run.
const V8: &str = r#"
CREATE TABLE lyrics_batch (
    track_id  INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    seq       INTEGER NOT NULL,
    kind      TEXT,                     -- 'synced', 'plain' or 'none'; NULL to do
    source    TEXT,                     -- where the words were, or why not
    had       INTEGER NOT NULL DEFAULT 0 -- the song had words before the run
);
-- Only the songs still to do: finding the next one never walks past the
-- songs already done.
CREATE INDEX lyrics_batch_todo ON lyrics_batch(seq) WHERE kind IS NULL;
"#;

/// Version 9 (A4): sync between a laptop and a phone (SPEC §15 A4).
///
/// The laptop keeps the phones it is paired with; the phone keeps what it
/// received, so the next sync sends only what changed, and how many plays
/// it has already handed over, so a play is never counted twice. A rating
/// now says when it was given: the newer of two ratings wins.
const V9: &str = r#"
-- Laptop side: the phones that may sync.
CREATE TABLE sync_devices (
    id          TEXT PRIMARY KEY,         -- chosen at pairing, random hex
    name        TEXT NOT NULL,
    key         TEXT NOT NULL,            -- the shared key, hex
    paired_at   INTEGER NOT NULL,
    last_sync   INTEGER,
    last_batch  TEXT                      -- the last statistics batch applied
);

-- Phone side: every file that came from the laptop.
CREATE TABLE sync_files (
    rel_path    TEXT PRIMARY KEY,         -- below the sync folder, '/' between parts
    local_path  TEXT NOT NULL,            -- where it is on the phone
    size        INTEGER NOT NULL,         -- as the laptop had it
    mtime       INTEGER NOT NULL,
    remote_id   INTEGER UNIQUE,           -- the track's id on the laptop; NULL for a cover image or .lrc
    plays_base  INTEGER NOT NULL DEFAULT 0, -- the play count the laptop already knows about
    skips_base  INTEGER NOT NULL DEFAULT 0
);

-- Phone side: playlists that came from the laptop, by the laptop's id.
CREATE TABLE sync_playlists (
    remote_id   INTEGER PRIMARY KEY,
    playlist_id INTEGER NOT NULL UNIQUE REFERENCES playlists(id) ON DELETE CASCADE
);

ALTER TABLE stats ADD COLUMN rating_at INTEGER;   -- when the rating was given
"#;

const V10: &str = r#"
-- Phone side (SPEC §15 A5): songs of the phone's own music left out of the
-- library because the laptop sent the same song. Kept, with what they are
-- matched by, so that they come back once the laptop's copy is gone.
CREATE TABLE hidden_copies (
    path        TEXT PRIMARY KEY,
    folder_id   INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    mtime       INTEGER NOT NULL,
    size        INTEGER NOT NULL,
    title       TEXT,
    artist      TEXT,
    album       TEXT,
    duration_ms INTEGER
);
"#;

/// Version 11 (M18): a song's video and its 16:9 thumbnail. `video` is the
/// file name of the video beside the song (`<name>.video.webm`), or the
/// song's own file name when the song is a music video; `thumb_id` is the
/// `<name>.thumb.jpg` beside it, kept with the covers but apart from the
/// cover, which stays the square one for tags and albums.
const V11: &str = r#"
ALTER TABLE tracks ADD COLUMN video TEXT;
ALTER TABLE tracks ADD COLUMN thumb_id INTEGER REFERENCES covers(id) ON DELETE SET NULL;
DROP VIEW track_view;
CREATE VIEW track_view AS
SELECT t.id, t.path, t.folder_id, t.duration_ms, t.codec, t.sample_rate,
       t.bit_depth, t.channels, t.bitrate, t.album_id, t.cover_id, t.status,
       t.added_at, t.video, t.thumb_id,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'title'), t.title) AS title,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'artist'), t.artist) AS artist,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'album'), t.album) AS album,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'album_artist'), t.album_artist) AS album_artist,
       COALESCE((SELECT CAST(value AS INTEGER) FROM overrides o WHERE o.track_id = t.id AND o.field = 'track_number'), t.track_number) AS track_number,
       COALESCE((SELECT CAST(value AS INTEGER) FROM overrides o WHERE o.track_id = t.id AND o.field = 'disc_number'), t.disc_number) AS disc_number,
       COALESCE((SELECT CAST(value AS INTEGER) FROM overrides o WHERE o.track_id = t.id AND o.field = 'year'), t.year) AS year,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'genre'), t.genre) AS genre,
       COALESCE((SELECT value FROM overrides o WHERE o.track_id = t.id AND o.field = 'composer'), t.composer) AS composer
FROM tracks t;
"#;

/// Version 12 (M19): what a song sounds like, measured in the background,
/// and a dated record of skips beside the one of plays. `origin` says which
/// device heard a play or skip that arrived by sync; it is empty for the
/// ones heard here, which are the only ones a sync sends on.
const V12: &str = r#"
CREATE TABLE features (
    track_id      INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    version       INTEGER NOT NULL,       -- of the measures; older ones are redone
    tempo_bpm     REAL,                   -- NULL: no beat to find
    loudness_db   REAL,                   -- NULL: the file could not be read
    brightness_hz REAL,
    dynamics_db   REAL,
    analyzed_at   INTEGER NOT NULL
);

CREATE TABLE skips (
    id        INTEGER PRIMARY KEY,
    track_id  INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    at        INTEGER NOT NULL,
    origin    TEXT
);
CREATE INDEX skips_track ON skips(track_id);
CREATE UNIQUE INDEX skips_from ON skips(track_id, at, origin) WHERE origin IS NOT NULL;

ALTER TABLE plays ADD COLUMN origin TEXT;
CREATE UNIQUE INDEX plays_from ON plays(track_id, started_at, origin) WHERE origin IS NOT NULL;
"#;

/// Version 13 (M19): what the listener told the suggestions. One row per
/// kind and subject; taking a correction back keeps the row, switched off,
/// so a sync can tell the newer of two changes (decision 2026-12-12, 7B).
const V13: &str = r#"
CREATE TABLE taste_marks (
    kind        TEXT NOT NULL
                CHECK (kind IN ('track', 'artist', 'notMood', 'moodName')),
    subject     TEXT NOT NULL,      -- a track id, an artist folded to lower case,
                                    -- '<track id>:<mood>', or a mood
    value       TEXT,               -- a mood's name
    active      INTEGER NOT NULL,
    changed_at  INTEGER NOT NULL,
    PRIMARY KEY (kind, subject)
);
"#;

/// Version 14 (v1.13.1): a song taken out of the library takes its marks
/// with it, whichever way it went (letting a folder go, clearing missing
/// songs, a sync, a file moved over it). Marks name songs by id, without a
/// foreign key, and an id can be handed out again: a mark left behind
/// would end up on another song. The ones already left behind go now.
const V14: &str = r#"
DELETE FROM taste_marks
 WHERE kind = 'track' AND CAST(subject AS INTEGER) NOT IN (SELECT id FROM tracks);
DELETE FROM taste_marks
 WHERE kind = 'notMood'
   AND CAST(substr(subject, 1, instr(subject, ':') - 1) AS INTEGER) NOT IN (SELECT id FROM tracks);

CREATE TRIGGER tracks_take_their_marks AFTER DELETE ON tracks BEGIN
    DELETE FROM taste_marks
     WHERE (kind = 'track' AND subject = CAST(old.id AS TEXT))
        OR (kind = 'notMood' AND subject LIKE old.id || ':%');
END;
"#;

/// v1.14.0: where a downloaded song came from, as the site's id, so a song
/// already there is not fetched again and a missing one fetched again keeps
/// its row. It is filled from the file name as songs are read, and for songs
/// already in the library by [`crate::Library::fill_source_ids`], which
/// remembers how far it got (`settings`, key `source_ids.checked`).
const V15: &str = r#"
ALTER TABLE tracks ADD COLUMN source_id TEXT;
CREATE INDEX tracks_by_source ON tracks(source_id) WHERE source_id IS NOT NULL;
"#;
