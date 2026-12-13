//! What a song sounds like (SPEC §15 M19), as measured in the background.
//! The library only keeps the numbers; the measuring is done elsewhere.

use std::collections::HashMap;

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::db::Library;
use crate::error::Result;

/// The measures of one song.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Features {
    /// Beats a minute; `None` when there is no beat to find.
    pub tempo_bpm: Option<f64>,
    /// Average level of the sounding parts, in dBFS.
    pub loudness_db: f64,
    /// Spectral centroid, in Hz.
    pub brightness_hz: f64,
    /// Distance between loud and quiet passages, in dB.
    pub dynamics_db: f64,
}

/// How far the measuring has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FeaturesProgress {
    /// Songs measured with the current measures (or found unreadable).
    pub done: usize,
    /// Songs in the library.
    pub total: usize,
}

fn read(row: &Row<'_>) -> rusqlite::Result<Option<Features>> {
    let loudness: Option<f64> = row.get(1)?;
    Ok(match (loudness, row.get(2)?, row.get(3)?) {
        (Some(loudness_db), Some(brightness_hz), Some(dynamics_db)) => Some(Features {
            tempo_bpm: row.get(0)?,
            loudness_db,
            brightness_hz,
            dynamics_db,
        }),
        _ => None,
    })
}

impl Library {
    /// Songs still to measure with measures of `version`, oldest first.
    /// With `own_only`, songs that came from the laptop are left out: they
    /// bring their measures with them (decision 2026-12-12, 6C).
    pub fn tracks_to_measure(
        &self,
        version: u32,
        own_only: bool,
        limit: usize,
    ) -> Result<Vec<(i64, String)>> {
        let mut statement = self.conn.prepare_cached(
            "SELECT t.id, t.path FROM tracks t
             LEFT JOIN features f ON f.track_id = t.id
             WHERE t.status = 'ok' AND (f.track_id IS NULL OR f.version < ?1)
               AND (?2 = 0 OR NOT EXISTS
                    (SELECT 1 FROM sync_files s WHERE s.local_path = t.path))
             ORDER BY t.id LIMIT ?3",
        )?;
        let rows = statement
            .query_map(params![version, own_only, limit as i64], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Keeps a song's measures; `None` marks a file that could not be read,
    /// so it is not tried again until the measures change.
    pub fn save_features(
        &self,
        track_id: i64,
        version: u32,
        features: Option<Features>,
    ) -> Result<()> {
        store(&self.conn, track_id, version, features)
    }

    /// A song's measures, when it has been measured and could be read.
    pub fn features(&self, track_id: i64) -> Result<Option<Features>> {
        Ok(self
            .conn
            .query_row(
                "SELECT tempo_bpm, loudness_db, brightness_hz, dynamics_db
                 FROM features WHERE track_id = ?1",
                [track_id],
                read,
            )
            .optional()?
            .flatten())
    }

    /// The measures of every song that has them.
    pub fn all_features(&self) -> Result<HashMap<i64, Features>> {
        let mut statement = self.conn.prepare_cached(
            "SELECT tempo_bpm, loudness_db, brightness_hz, dynamics_db, track_id
             FROM features WHERE loudness_db IS NOT NULL",
        )?;
        let rows = statement
            .query_map([], |row| Ok((row.get::<_, i64>(4)?, read(row)?)))?
            .filter_map(|row| match row {
                Ok((id, Some(features))) => Some(Ok((id, features))),
                Ok((_, None)) => None,
                Err(error) => Some(Err(error)),
            })
            .collect::<std::result::Result<HashMap<_, _>, _>>()?;
        Ok(rows)
    }

    /// How many songs have been measured with measures of `version`.
    pub fn features_progress(&self, version: u32) -> Result<FeaturesProgress> {
        let (done, total): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(f.track_id), COUNT(*) FROM tracks t
             LEFT JOIN features f ON f.track_id = t.id AND f.version >= ?1
             WHERE t.status = 'ok'",
            [version],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(FeaturesProgress {
            done: done as usize,
            total: total as usize,
        })
    }
}

/// Keeps a song's measures on any connection or transaction.
pub(crate) fn store(
    conn: &Connection,
    track_id: i64,
    version: u32,
    features: Option<Features>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO features
             (track_id, version, tempo_bpm, loudness_db, brightness_hz, dynamics_db, analyzed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(track_id) DO UPDATE SET version = excluded.version,
             tempo_bpm = excluded.tempo_bpm, loudness_db = excluded.loudness_db,
             brightness_hz = excluded.brightness_hz, dynamics_db = excluded.dynamics_db,
             analyzed_at = excluded.analyzed_at",
        params![
            track_id,
            version,
            features.and_then(|f| f.tempo_bpm),
            features.map(|f| f.loudness_db),
            features.map(|f| f.brightness_hz),
            features.map(|f| f.dynamics_db),
            crate::edits::now_ms(),
        ],
    )?;
    Ok(())
}

/// Every stored result, readable or not, with its version: what a laptop
/// sends a phone.
pub(crate) fn every(conn: &Connection) -> Result<HashMap<i64, (u32, Option<Features>)>> {
    let mut statement = conn.prepare(
        "SELECT tempo_bpm, loudness_db, brightness_hz, dynamics_db, track_id, version FROM features",
    )?;
    let rows = statement
        .query_map([], |row| Ok((row.get(4)?, (row.get(5)?, read(row)?))))?
        .collect::<std::result::Result<HashMap<_, _>, _>>()?;
    Ok(rows)
}
