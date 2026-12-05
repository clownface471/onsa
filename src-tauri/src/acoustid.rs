//! Reading a fingerprint out of a file with `fpcalc` (SPEC §8): through the
//! shared program manager, with an argument array, a deadline and no
//! console window. What the fingerprint is then asked about lives in
//! `onsa_core::acoustid`.
//!
//! No audio leaves the machine. A Chromaprint fingerprint is a summary of
//! how the sound changes over time; it cannot be turned back into the
//! recording.

use std::path::Path;
use std::time::Duration;

use onsa_downloader::{Program, Programs};

pub use onsa_core::acoustid::{Failure, Fingerprint, Fingerprinter};

/// How long one file may be fingerprinted for.
///
/// Reading a fingerprint means decoding the first two minutes of audio; on
/// anything but a failing disk it takes under a second. A file that is still
/// going after this is one `fpcalc` cannot make sense of.
const FINGERPRINT_TIMEOUT: Duration = Duration::from_secs(30);

/// `fpcalc`, wherever the program manager finds it.
pub struct Fpcalc(pub Programs);

impl Fingerprinter for Fpcalc {
    fn present(&self) -> bool {
        self.0.have(Program::Fpcalc)
    }

    /// A file that is not fpcalc, asked about a song, complains — and its
    /// complaint reads exactly like the song's fault. So the question is put
    /// to the program itself first, with nobody's music in it.
    fn check(&self) -> Result<(), Failure> {
        let Some(found) = self.0.find(Program::Fpcalc) else {
            return Err(Failure::NoFingerprinter);
        };
        onsa_downloader::identify(Program::Fpcalc, &found.path)
            .map(|_| ())
            .map_err(|why| Failure::BadFingerprinter(why.to_string()))
    }

    fn read(&self, path: &Path) -> Result<Fingerprint, Failure> {
        fingerprint(&self.0, path)
    }
}

/// Reads a fingerprint out of a file.
fn fingerprint(programs: &Programs, path: &Path) -> Result<Fingerprint, Failure> {
    if !programs.have(Program::Fpcalc) {
        return Err(Failure::NoFingerprinter);
    }
    let args: Vec<std::ffi::OsString> = vec![
        "-json".into(),
        // Two minutes is what AcoustID matches on; reading further is time
        // spent on audio nobody will compare.
        "-length".into(),
        "120".into(),
        path.as_os_str().to_os_string(),
    ];
    let ran = programs
        .run(Program::Fpcalc, &args, FINGERPRINT_TIMEOUT)
        .map_err(blame)?
        .ok(Program::Fpcalc)
        .map_err(blame)?;
    read_fingerprint(&ran)
}

/// Whose fault a failed run was: the fingerprinter's, or this track's.
///
/// A program that will not start is not a file that cannot be read, and the
/// two are never worth confusing. `fpcalc` complaining about a track, and
/// `fpcalc` taking longer than it is given, are about the track; everything
/// else is about the program that was supposed to be `fpcalc`.
fn blame(error: onsa_downloader::Error) -> Failure {
    use onsa_downloader::Error;
    match error {
        Error::MissingProgram(_) => Failure::NoFingerprinter,
        Error::ProgramFailed { said, .. } => Failure::Unreadable(said),
        Error::TooSlow { seconds, .. } => {
            Failure::Unreadable(format!("fpcalc was still going after {seconds}s"))
        }
        other => Failure::BadFingerprinter(other.to_string()),
    }
}

/// Reads what `fpcalc -json` printed.
fn read_fingerprint(printed: &str) -> Result<Fingerprint, Failure> {
    // Nothing that is not fpcalc's own answer says anything about the
    // track: it says the program that was run is not fpcalc.
    let answer: serde_json::Value = serde_json::from_str(printed).map_err(|_| {
        Failure::BadFingerprinter("what it printed is not what fpcalc prints".into())
    })?;
    let value = answer
        .get("fingerprint")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Failure::Unreadable("fpcalc found no fingerprint".into()))?;
    // fpcalc prints the duration as a number of seconds, sometimes with a
    // fraction. AcoustID wants whole seconds.
    let seconds = answer
        .get("duration")
        .and_then(|duration| duration.as_f64())
        .filter(|seconds| *seconds > 0.0)
        .ok_or_else(|| Failure::Unreadable("fpcalc gave no duration".into()))?;
    Ok(Fingerprint {
        seconds: seconds.round() as u32,
        value: value.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `fpcalc -json` prints, cut to the two fields that matter.
    const FPCALC: &str = r#"{"duration":215.53,"fingerprint":"AQADtEmUaEkSRZEGP8cP9AiPHz_wI_2BH-EP_Eh-4Ef6Az_SH_iR_kCP9Ad-pD_wI_2BH"}"#;

    #[test]
    fn a_fingerprint_is_read_with_its_length_in_whole_seconds() {
        let print = read_fingerprint(FPCALC).expect("fpcalc said enough");
        assert_eq!(print.seconds, 216, "215.53 rounds up");
        assert!(print.value.starts_with("AQAD"));
    }

    #[test]
    fn half_an_answer_from_fpcalc_is_a_failure_that_says_so() {
        assert!(matches!(
            read_fingerprint("{}"),
            Err(Failure::Unreadable(_))
        ));
        assert!(matches!(
            read_fingerprint(r#"{"duration":0,"fingerprint":"AQAD"}"#),
            Err(Failure::Unreadable(_))
        ));
    }

    #[test]
    fn something_that_is_not_fpcalc_is_not_the_tracks_fault() {
        // A program that is not fpcalc prints something that is not
        // fpcalc's answer. Reading that as "this song could not be read"
        // is how somebody ends up looking at a song file that was fine.
        assert!(matches!(
            read_fingerprint("not json at all"),
            Err(Failure::BadFingerprinter(_))
        ));
        assert!(matches!(
            read_fingerprint("Usage: ffmpeg [options]"),
            Err(Failure::BadFingerprinter(_))
        ));
    }

    #[test]
    fn a_failed_run_is_blamed_on_whichever_of_the_two_it_was() {
        use onsa_downloader::Error;
        assert_eq!(
            blame(Error::MissingProgram("fpcalc".into())),
            Failure::NoFingerprinter
        );
        // fpcalc ran and complained about the file: that one is the file.
        assert!(matches!(
            blame(Error::ProgramFailed {
                program: "fpcalc".into(),
                code: Some(2),
                said: "ERROR: unable to read file".into()
            }),
            Failure::Unreadable(said) if said.contains("unable to read")
        ));
        assert!(matches!(
            blame(Error::TooSlow {
                program: "fpcalc".into(),
                seconds: 30
            }),
            Failure::Unreadable(_)
        ));
        // It never started, so it never saw the file.
        assert!(matches!(
            blame(Error::CannotRun {
                program: "fpcalc".into(),
                said: "%1 is not a valid Win32 application".into()
            }),
            Failure::BadFingerprinter(_)
        ));
    }

    /// A folder with nothing runnable in it, and no system copy allowed.
    fn nothing_installed(name: &str) -> (std::path::PathBuf, Programs) {
        let dir = std::env::temp_dir().join(format!("onsa matching {} {name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder to work in");
        let programs = Programs::new(&dir).use_system(false);
        (dir, programs)
    }

    #[test]
    fn a_fingerprinter_that_is_not_there_is_not_a_fingerprinter_that_is_wrong() {
        let (dir, programs) = nothing_installed("none");
        assert_eq!(Fpcalc(programs).check(), Err(Failure::NoFingerprinter));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_fpcalc_is_the_fingerprinters_fault_and_not_a_tracks() {
        // The whole point of asking first: what is sitting where fpcalc
        // should be is not fpcalc, and the run says so about fpcalc rather
        // than about the first song it was pointed at.
        let (dir, programs) = nothing_installed("wrong");
        std::fs::write(
            dir.join(Program::Fpcalc.file_name()),
            b"not a program at all",
        )
        .expect("a file to find");
        let verdict = Fpcalc(programs).check();
        assert!(
            matches!(verdict, Err(Failure::BadFingerprinter(_))),
            "{verdict:?}"
        );
        assert_eq!(
            verdict.unwrap_err().name(),
            "badFingerprinter",
            "a word of its own, so the interface can say something else"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
