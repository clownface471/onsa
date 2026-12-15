//! Managing the folders the library is made of, and the files in them
//! (SPEC §15, M13).
//!
//! Three of these change nothing on disk: letting a folder go, following one
//! that moved, and leaving a subfolder out of scanning. The fourth does:
//! deleting files. It goes to the Recycle Bin or the Trash and never further
//! than that — a place that cannot promise as much is refused, with the
//! reason, rather than deleted from. The shell asks for folders and keeps
//! the slow parts off the thread that answers the window.

use std::path::Path;

use serde::Serialize;

use crate::error::ErrorCode;
use crate::events::Events;
use crate::library::LibraryService;

/// A subfolder left out of scanning.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExclusionDto {
    /// Where it is.
    pub path: String,
    /// Whether it is still on disk.
    pub present: bool,
}

/// One file that was not deleted, and why.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptDto {
    /// The file.
    pub path: String,
    /// The reason, as a code the interface has words for.
    pub reason: String,
    /// What the system said, when the reason carries it. The interface shows
    /// this next to its own sentence, not instead of it.
    pub detail: Option<String>,
}

/// What came of a deletion.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteDto {
    /// The files that are now in the Recycle Bin or the Trash.
    pub deleted: Vec<String>,
    /// The files that stayed, with the reason for each.
    pub kept: Vec<KeptDto>,
}

impl From<onsa_library::DeleteReport> for DeleteDto {
    fn from(report: onsa_library::DeleteReport) -> Self {
        use onsa_library::Refusal;
        Self {
            deleted: report
                .deleted
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
            kept: report
                .kept
                .iter()
                .map(|(path, why)| KeptDto {
                    path: path.display().to_string(),
                    reason: match why {
                        Refusal::NoTrashHere => "no_trash",
                        Refusal::CannotTell(_) => "cannot_tell",
                        Refusal::NotThere => "not_there",
                        Refusal::Failed(_) => "failed",
                    }
                    .into(),
                    detail: match why {
                        Refusal::CannotTell(what) | Refusal::Failed(what) => Some(what.clone()),
                        _ => None,
                    },
                })
                .collect(),
        }
    }
}

/// Stops using a library folder. The files on disk are not touched.
pub fn remove<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    path: &str,
) -> Result<bool, ErrorCode> {
    let gone = library.write(|library| library.remove_folder(Path::new(path)))?;
    if gone {
        tracing::info!(folder = %path, "a library folder was let go");
        library.rewatch()?;
    }
    Ok(gone)
}

/// Follows a library folder to where it is now, keeping its songs.
pub fn relocate<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    from: &str,
    to: &str,
) -> Result<u64, ErrorCode> {
    let carried = library.write(|library| library.move_folder(Path::new(from), Path::new(to)))?;
    library.refresh()?;
    Ok(carried)
}

/// A song whose file is gone (v1.13.1).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissingDto {
    /// The song.
    pub id: i64,
    /// Where its file was, in full.
    pub path: String,
    /// Its title, if it has one.
    pub title: Option<String>,
    /// Its artist, if it has one.
    pub artist: Option<String>,
    /// Not to be cleared out now: its drive or folder cannot be read, or
    /// the file is back.
    pub held: bool,
}

/// The songs marked missing.
pub fn missing<E>(library: &LibraryService<E>) -> Result<Vec<MissingDto>, ErrorCode> {
    library.read(|library| {
        Ok(library
            .missing_tracks()?
            .into_iter()
            .map(|track| MissingDto {
                id: track.id,
                path: track.path,
                title: track.title,
                artist: track.artist,
                held: track.held,
            })
            .collect())
    })
}

/// Takes missing songs out of the library, with their history, rating,
/// playlist places and marks. Files are never touched; a song whose drive
/// or folder cannot be read stays. Answers how many went.
pub fn forget_missing<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    ids: &[i64],
) -> Result<u64, ErrorCode> {
    let gone = library.write(|library| library.forget_missing(ids))?;
    if gone > 0 {
        library.changed();
    }
    Ok(gone)
}

/// The subfolders left out of scanning.
pub fn exclusions<E>(library: &LibraryService<E>) -> Result<Vec<ExclusionDto>, ErrorCode> {
    library.read(|library| {
        Ok(library
            .exclusions()?
            .into_iter()
            .map(|path| ExclusionDto {
                present: path.is_dir(),
                path: path.display().to_string(),
            })
            .collect())
    })
}

/// Leaves a subfolder out of scanning. Its songs leave the library; the
/// files stay on disk.
pub fn exclude<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    path: &str,
) -> Result<u64, ErrorCode> {
    let gone = library.write(|library| library.exclude(Path::new(path)))?;
    library.changed();
    Ok(gone)
}

/// Looks in a subfolder again, and scans it back in.
pub fn include<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    path: &str,
) -> Result<bool, ErrorCode> {
    let back = library.write(|library| library.include(Path::new(path)))?;
    if back {
        library.refresh()?;
    }
    Ok(back)
}

/// Whether deleting a file in this folder would go to the Recycle Bin or the
/// Trash. The answer is proven rather than assumed, so it costs a moment.
pub fn delete_allowed(folder: String) -> KeptDto {
    match onsa_library::delete::trash_is_real(Path::new(&folder)) {
        Ok(()) => KeptDto {
            path: folder,
            reason: "ok".into(),
            detail: None,
        },
        Err(onsa_library::Refusal::NoTrashHere) => KeptDto {
            path: folder,
            reason: "no_trash".into(),
            detail: None,
        },
        Err(why) => KeptDto {
            path: folder,
            reason: "cannot_tell".into(),
            detail: Some(why.to_string()),
        },
    }
}

/// Sends these files to the Recycle Bin or the Trash.
pub fn delete<E: Events + Clone + Send + 'static>(
    library: &LibraryService<E>,
    tracks: &[i64],
) -> Result<DeleteDto, ErrorCode> {
    let report = library.write(|library| library.delete_files(tracks))?;
    if report.count() > 0 {
        library.changed();
    }
    Ok(report.into())
}

#[cfg(test)]
mod tests {
    use onsa_audio::wav::{write_wav, WavFormat};
    use onsa_library::Library;

    use super::*;
    use crate::events::EmitError;

    #[derive(Clone)]
    struct Quiet;

    impl Events for Quiet {
        fn emit<T: Serialize + Clone>(&self, _: &str, _: T) -> Result<(), EmitError> {
            Ok(())
        }
    }

    #[test]
    fn a_subfolder_left_out_takes_its_songs_and_comes_back() {
        let root = std::env::temp_dir().join(format!("onsa-core-folders-{}", std::process::id()));
        let music = root.join("音楽 folder");
        let sub = music.join("サブ");
        std::fs::create_dir_all(&sub).unwrap();
        write_wav(
            &sub.join("01.wav"),
            44_100,
            2,
            WavFormat::Int16,
            &vec![0.0; 8_820],
        )
        .unwrap();
        let (db, cache) = (root.join("library.db"), root.join("cache"));
        let open = || Library::open(&db, &cache).unwrap();
        let library = LibraryService::start(Quiet, open(), open()).unwrap();
        library
            .write(|library| {
                library.add_folder(&music)?;
                library.scan(|_| {})
            })
            .unwrap();

        let sub_path = sub.display().to_string();
        assert_eq!(exclude(&library, &sub_path).unwrap(), 1);
        let left_out = exclusions(&library).unwrap();
        assert_eq!(left_out.len(), 1);
        assert!(left_out[0].present);
        assert!(include(&library, &sub_path).unwrap());
        assert!(exclusions(&library).unwrap().is_empty());

        assert!(remove(&library, &music.display().to_string()).unwrap());
        drop(library);
        let _ = std::fs::remove_dir_all(&root);
    }
}
