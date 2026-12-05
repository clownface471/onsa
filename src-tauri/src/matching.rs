//! Finding out what a track is (SPEC §8). The run lives in
//! `onsa_core::matching`; reading fingerprints with `fpcalc` is
//! `crate::acoustid`.

pub use onsa_core::matching::{is_a_hash, Matching};
