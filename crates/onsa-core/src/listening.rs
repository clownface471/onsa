//! When a song counts as played: heard for half its length or four minutes,
//! whichever comes first (decision 2026-12-08). Only time actually heard
//! counts; a seek forward is not listening.
//!
//! And when it counts as skipped (decision 2026-12-12): the listener moved
//! on to another song by hand before it counted as played. Stop, Previous,
//! the queue running out and the sleep timer are not skips.

/// Four minutes, the most a song asks for.
const ENOUGH_MS: i64 = 4 * 60 * 1000;
/// A playhead step longer than this is a jump, not listening. Positions
/// arrive about ten times a second.
const LONGEST_STEP: f64 = 2.0;

/// One song being listened to.
#[derive(Debug, Clone, PartialEq)]
pub struct Listen {
    /// The library's id of the song.
    pub track_id: i64,
    /// The engine's index of the song, to tell its positions from another's.
    pub index: usize,
    /// When it started, in milliseconds since 1970.
    pub started_at: i64,
    /// How long it must be heard to count.
    need_ms: i64,
    heard: f64,
    last: f64,
    counted: bool,
}

impl Listen {
    /// A song starting at `at` seconds, `duration` long when that is known.
    pub fn new(
        track_id: i64,
        index: usize,
        started_at: i64,
        at: f64,
        duration: Option<f64>,
    ) -> Self {
        let need_ms = duration
            .filter(|seconds| *seconds > 0.0)
            .map_or(ENOUGH_MS, |seconds| {
                ((seconds * 500.0) as i64).min(ENOUGH_MS)
            });
        Self {
            track_id,
            index,
            started_at,
            need_ms,
            heard: 0.0,
            last: at,
            counted: false,
        }
    }

    /// The listener moved by hand from this song to `to` (another song,
    /// or `None` when that is not known yet, as with Next); `stopped` when
    /// nothing was playing or paused. True when that counts as a skip.
    pub fn skipped_for(&self, stopped: bool, to: Option<i64>) -> bool {
        !stopped && !self.counted && to != Some(self.track_id)
    }

    /// How long it has been heard, in milliseconds.
    pub fn heard_ms(&self) -> i64 {
        (self.heard * 1000.0) as i64
    }

    /// The playhead of song `index` is at `seconds`; `seeked` when it was
    /// moved there. True once, the moment the song has been heard enough.
    pub fn position(&mut self, index: usize, seconds: f64, seeked: bool) -> bool {
        if index != self.index {
            return false;
        }
        let step = seconds - self.last;
        self.last = seconds;
        if !seeked && step > 0.0 && step <= LONGEST_STEP {
            self.heard += step;
        }
        if !self.counted && self.heard_ms() >= self.need_ms {
            self.counted = true;
            return true;
        }
        false
    }
}

/// Milliseconds since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(listen: &mut Listen, from: f64, to: f64) -> usize {
        let mut counted = 0;
        let mut at = from;
        while at < to {
            at += 0.1;
            counted += usize::from(listen.position(0, at, false));
        }
        counted
    }

    #[test]
    fn half_a_short_song_counts_once() {
        let mut listen = Listen::new(1, 0, 0, 0.0, Some(180.0));
        assert_eq!(play(&mut listen, 0.0, 89.0), 0);
        assert_eq!(
            play(&mut listen, 89.0, 180.0),
            1,
            "counted once, at the half"
        );
    }

    #[test]
    fn four_minutes_of_a_long_song_count() {
        let mut listen = Listen::new(1, 0, 0, 0.0, Some(3600.0));
        assert_eq!(play(&mut listen, 0.0, 239.0), 0);
        assert_eq!(play(&mut listen, 239.0, 241.0), 1);
        let mut unknown = Listen::new(1, 0, 0, 0.0, None);
        assert_eq!(play(&mut unknown, 0.0, 241.0), 1);
    }

    #[test]
    fn seeking_is_not_listening() {
        let mut listen = Listen::new(1, 0, 0, 0.0, Some(200.0));
        assert_eq!(play(&mut listen, 0.0, 10.0), 0);
        assert!(!listen.position(0, 150.0, true));
        assert!(
            !listen.position(0, 190.0, false),
            "a jump without a seek event"
        );
        assert_eq!(play(&mut listen, 190.0, 200.0), 0);
        assert!(listen.heard_ms() < 25_000);
    }

    #[test]
    fn moving_on_by_hand_before_it_counts_is_a_skip() {
        let mut listen = Listen::new(7, 0, 0, 0.0, Some(200.0));
        play(&mut listen, 0.0, 30.0);
        assert!(listen.skipped_for(false, None), "Next");
        assert!(listen.skipped_for(false, Some(8)), "another song chosen");
        assert!(!listen.skipped_for(false, Some(7)), "the same song again");
        assert!(!listen.skipped_for(true, Some(8)), "nothing was playing");
        play(&mut listen, 30.0, 101.0);
        assert!(
            !listen.skipped_for(false, None),
            "already counted as played"
        );
    }

    #[test]
    fn another_songs_playhead_is_ignored() {
        let mut listen = Listen::new(1, 3, 0, 0.0, Some(10.0));
        for step in 1..100 {
            assert!(!listen.position(2, f64::from(step) * 0.1, false));
        }
        assert_eq!(listen.heard_ms(), 0);
    }
}
