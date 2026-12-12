//! The sleep timer (SPEC §3.5).
//!
//! Onsa can stop after a while, at the end of the track, or after a number
//! of tracks. Before it stops the volume comes down gently, then the volume
//! setting is put back, so the next play is not silent.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::events::Events;
use crate::player::{self, Player, Snapshot};

/// The timer's state, sent whenever it changes.
pub const SLEEP_EVENT: &str = "player://sleep";

/// How often the timer looks at the clock and the player.
const TICK: Duration = Duration::from_millis(500);
/// Steps the fade is made of.
const FADE_STEP: Duration = Duration::from_millis(50);
/// Where the fade ends, in dB: quiet enough to be silence.
const FADE_FLOOR: f32 = -60.0;

/// When the timer should fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum When {
    /// After this many minutes.
    Minutes {
        /// Minutes to wait.
        minutes: u32,
    },
    /// When the track that is playing ends.
    EndOfTrack,
    /// After this many more tracks.
    Tracks {
        /// Tracks to let play.
        tracks: u32,
    },
}

/// What to do once the timer fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Pause where it is.
    #[default]
    Pause,
    /// Stop and forget the position.
    Stop,
    /// Close Onsa.
    Quit,
}

/// A timer as the user set it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// When to fire.
    pub when: When,
    /// What to do then.
    pub action: Action,
    /// How long the volume takes to come down, in seconds.
    pub fade_seconds: f32,
}

/// What the interface shows about the timer.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Whether a timer is running.
    pub armed: bool,
    /// Seconds until it fires, when that can be known.
    pub seconds_left: Option<f64>,
    /// Tracks still to play, when counting tracks.
    pub tracks_left: Option<u32>,
    /// The timer as it was set.
    pub plan: Option<Plan>,
    /// Whether the volume is already coming down.
    pub fading: bool,
}

/// What the timer needs from the shell it runs in, besides somewhere to
/// send its events.
pub trait Host: Events + Clone + Send + 'static {
    /// The shell the player was started with.
    type Player: player::Host;
    /// The player, once there is one.
    fn player(&self) -> Option<Player<Self::Player>>;
    /// Closes Onsa.
    fn quit(&self);
}

/// The sleep timer in the application state. A clone is the same timer,
/// which is how the timer's own thread reaches it again when it is done.
#[derive(Default, Clone)]
pub struct SleepTimer {
    status: Arc<Mutex<Status>>,
    cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl SleepTimer {
    /// Starts a timer, replacing one already running.
    pub fn arm<H: Host>(&self, host: &H, plan: Plan) {
        self.cancel(host);
        let cancel = Arc::new(AtomicBool::new(false));
        *lock(&self.cancel) = Some(cancel.clone());
        *lock(&self.status) = Status {
            armed: true,
            seconds_left: match plan.when {
                When::Minutes { minutes } => Some(f64::from(minutes) * 60.0),
                _ => None,
            },
            tracks_left: match plan.when {
                When::Tracks { tracks } => Some(tracks),
                _ => None,
            },
            plan: Some(plan),
            fading: false,
        };
        tracing::info!(?plan, "sleep timer set");
        self.publish(host);

        let status = self.status.clone();
        let handle = host.clone();
        let timer = self.clone();
        let spawned = std::thread::Builder::new()
            .name("onsa-sleep".into())
            .spawn(move || run(handle, plan, status, cancel, timer));
        if let Err(error) = spawned {
            tracing::error!("the sleep timer cannot start: {error}");
            self.cancel(host);
        }
    }

    /// Stops a running timer.
    pub fn cancel<H: Host>(&self, host: &H) {
        {
            // Held while the engine is told, so the timer's thread cannot
            // tell it the opposite a moment later (see `hold`).
            let mut slot = lock(&self.cancel);
            if let Some(cancel) = slot.take() {
                cancel.store(true, Ordering::Relaxed);
                if let Some(player) = host.player() {
                    if let Err(code) = player.end_after(None) {
                        tracing::debug!("the end of the track not released: {code:?}");
                    }
                }
            }
        }
        *lock(&self.status) = Status::default();
    }

    /// Stops a running timer and tells the interface.
    pub fn cancel_and_publish<H: Host>(&self, host: &H) {
        self.cancel(host);
        self.publish(host);
    }

    /// What the interface shows.
    pub fn status(&self) -> Status {
        *lock(&self.status)
    }

    fn publish<E: Events>(&self, events: &E) {
        let status = self.status();
        if let Err(error) = events.emit(SLEEP_EVENT, status) {
            tracing::debug!("sleep timer state not delivered: {error}");
        }
    }
}

/// Which queue entry is playing, if any.
fn current_track<H: Host>(host: &H) -> Option<usize> {
    host.player().and_then(|player| player.snapshot().current)
}

/// Watches the clock and the player until the timer is due.
fn run<H: Host>(
    host: H,
    plan: Plan,
    status: Arc<Mutex<Status>>,
    cancel: Arc<AtomicBool>,
    timer: SleepTimer,
) {
    let started = Instant::now();
    let fade = Duration::from_secs_f32(plan.fade_seconds.clamp(0.0, 60.0));
    let mut tracks_left = match plan.when {
        When::Tracks { tracks } => tracks,
        _ => 0,
    };
    let mut last_track = current_track(&host);
    // The entry the engine was told to end after.
    let mut held = None;
    let mut ended = false;
    // Told at once, not on the first look at the clock: the closer to the
    // end the engine hears of it, the more of the next track is buffered.
    if let Some(player) = host.player() {
        if ends_with_this_track(plan.when, tracks_left) {
            held = player.snapshot().current_id;
            hold(&timer, &cancel, &player, held);
        }
    }

    loop {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        std::thread::sleep(TICK);
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let Some(player) = host.player() else {
            return;
        };
        let snapshot = player.snapshot();

        // A track change counts down the "after N tracks" timer.
        let now_track = snapshot.current;
        if now_track != last_track {
            last_track = now_track;
            tracks_left = tracks_left.saturating_sub(1);
        }

        // The engine stopped at the end of the track itself, to the sample.
        if player.take_ended_after() {
            ended = true;
            break;
        }
        if ends_with_this_track(plan.when, tracks_left) && snapshot.current_id != held {
            held = snapshot.current_id;
            hold(&timer, &cancel, &player, held);
        }

        let left = match plan.when {
            When::Minutes { minutes } => {
                let total = Duration::from_secs(u64::from(minutes) * 60);
                total.checked_sub(started.elapsed()).unwrap_or_default()
            }
            When::EndOfTrack => remaining(&snapshot),
            When::Tracks { .. } => {
                if tracks_left > 1 {
                    Duration::MAX
                } else {
                    remaining(&snapshot)
                }
            }
        };

        {
            let mut status = lock(&status);
            status.seconds_left = (left != Duration::MAX).then_some(left.as_secs_f64());
            status.tracks_left = matches!(plan.when, When::Tracks { .. }).then_some(tracks_left);
        }
        let _ = host.emit(SLEEP_EVENT, *lock(&status));

        if left <= fade {
            break;
        }
    }

    if !ended {
        lock(&status).fading = true;
        let _ = host.emit(SLEEP_EVENT, *lock(&status));
        let to_end = ends_with_this_track(plan.when, tracks_left);
        ended = fade_out(&host, fade, &cancel, to_end);
        if cancel.load(Ordering::Relaxed) {
            return;
        }
    }
    if still_to_do(plan.action, ended) {
        finish(&host, plan.action);
    } else {
        tracing::info!("sleep timer fired: the engine paused at the end of the track");
    }
    timer.cancel_and_publish(&host);
}

/// Whether the timer still has to act once it is due. The engine that
/// paused by itself at the end of the track has done the pause already,
/// and noticed up to a tick later, pausing again would stop whatever the
/// listener started meanwhile.
fn still_to_do(action: Action, ended: bool) -> bool {
    !(ended && action == Action::Pause)
}

/// Whether the track playing now is the last one the timer lets play. Then
/// the engine itself pauses at its end: a timer that only looks every half
/// second would let the next track start (or crossfade in) first.
fn ends_with_this_track(when: When, tracks_left: u32) -> bool {
    match when {
        When::EndOfTrack => true,
        When::Tracks { .. } => tracks_left <= 1,
        When::Minutes { .. } => false,
    }
}

/// Tells the engine which entry to end after, unless the timer was
/// cancelled meanwhile: the cancel takes the same lock before it releases
/// the engine, so a stale hold cannot outlive it.
fn hold<P: player::Host>(
    timer: &SleepTimer,
    cancel: &AtomicBool,
    player: &Player<P>,
    entry: Option<u64>,
) {
    let _slot = lock(&timer.cancel);
    if cancel.load(Ordering::Relaxed) {
        return;
    }
    if let Err(code) = player.end_after(entry) {
        tracing::debug!("the end of the track not held: {code:?}");
    }
}

/// How much of the current track is left.
fn remaining(snapshot: &Snapshot) -> Duration {
    match snapshot.duration {
        Some(duration) if snapshot.state != "stopped" => {
            Duration::from_secs_f64((duration - snapshot.position).max(0.0))
        }
        _ => Duration::MAX,
    }
}

/// Brings the volume down, then puts the setting back. With `to_end`, the
/// setting comes back only once the engine has stopped at the end of the
/// track, so the last moments are not heard at full volume. True when the
/// engine reported that it paused there.
fn fade_out<H: Host>(host: &H, fade: Duration, cancel: &AtomicBool, to_end: bool) -> bool {
    let Some(player) = host.player() else {
        return false;
    };
    let mut ended = false;
    let (_, _, dsp) = player.prefs();
    let from = dsp.volume_db.max(FADE_FLOOR);
    let steps = (fade.as_secs_f32() / FADE_STEP.as_secs_f32())
        .round()
        .max(1.0);
    for step in 1..=(steps as u32) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let part = step as f32 / steps;
        let mut fading = dsp.clone();
        fading.volume_db = from + (FADE_FLOOR - from) * part;
        let _ = player.set_dsp(fading);
        std::thread::sleep(FADE_STEP);
    }
    if to_end {
        // The playhead is reported ten times a second, so the fade can end
        // a little before the track does; a few seconds bound the wait.
        let left = remaining(&player.snapshot()).min(Duration::from_secs(5));
        let until = Instant::now() + left + Duration::from_secs(1);
        while !cancel.load(Ordering::Relaxed) && Instant::now() < until {
            if player.take_ended_after() {
                ended = true;
                break;
            }
            if player.snapshot().state != "playing" {
                break;
            }
            std::thread::sleep(FADE_STEP);
        }
    }
    // The listener's volume is a setting, not something a timer changes.
    let _ = player.set_dsp(dsp);
    ended
}

/// Carries out what the timer was set to do.
fn finish<H: Host>(host: &H, action: Action) {
    let Some(player) = host.player() else {
        return;
    };
    tracing::info!(?action, "sleep timer fired");
    let result = match action {
        Action::Pause => player.pause(),
        Action::Stop | Action::Quit => player.stop(),
    };
    if let Err(code) = result {
        tracing::debug!("sleep timer command ignored: {code:?}");
    }
    if action == Action::Quit {
        host.quit();
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::events::EmitError;

    /// A shell with no player yet, which writes down what it was sent.
    #[derive(Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<(String, String)>>>);

    impl Events for Recorder {
        fn emit<T: Serialize + Clone>(&self, event: &str, payload: T) -> Result<(), EmitError> {
            let json = serde_json::to_string(&payload).map_err(|e| EmitError(e.to_string()))?;
            lock(&self.0).push((event.to_string(), json));
            Ok(())
        }
    }

    impl player::Host for Recorder {
        fn now_playing(&self, _: &Snapshot) {}
        fn remember<T: Serialize>(&self, _: &str, _: &T) {}
        fn track_gone(&self, _: &Path) {}
        fn track_played(&self, _: i64, _: i64, _: i64) {}
        fn track_skipped(&self, _: i64) {}
    }

    impl Host for Recorder {
        type Player = Recorder;
        fn player(&self) -> Option<Player<Recorder>> {
            None
        }
        fn quit(&self) {}
    }

    #[test]
    fn a_pause_the_engine_already_made_is_not_made_again() {
        assert!(!still_to_do(Action::Pause, true));
        assert!(still_to_do(Action::Pause, false));
        // Stopping and quitting still happen after the engine's pause.
        assert!(still_to_do(Action::Stop, true));
        assert!(still_to_do(Action::Quit, true));
    }

    #[test]
    fn the_window_hears_a_timer_set_and_cancelled() {
        let shell = Recorder::default();
        let timer = SleepTimer::default();
        timer.arm(
            &shell,
            Plan {
                when: When::Minutes { minutes: 2 },
                action: Action::Pause,
                fade_seconds: 5.0,
            },
        );
        let armed = timer.status();
        assert!(armed.armed);
        assert_eq!(armed.seconds_left, Some(120.0));
        assert_eq!(armed.tracks_left, None);

        timer.cancel_and_publish(&shell);
        assert!(!timer.status().armed);
        let sent = lock(&shell.0).clone();
        assert_eq!(sent.len(), 2);
        assert!(sent.iter().all(|(event, _)| event == SLEEP_EVENT));
        assert!(sent[0].1.contains(r#""secondsLeft":120.0"#));
        assert_eq!(
            sent[1].1,
            r#"{"armed":false,"secondsLeft":null,"tracksLeft":null,"plan":null,"fading":false}"#
        );
    }
}
