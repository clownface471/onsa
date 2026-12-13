//! What a song sounds like, for taste and mood (SPEC §15 M19): tempo,
//! loudness, brightness (spectral centroid) and dynamics, from a few
//! excerpts of the file. Plain signal measures, no trained model.
//!
//! This runs on a background thread, never in the output callback. The
//! caller is asked between blocks whether to go on, so it can slow the work
//! down, or stop it when power is being saved.

use std::path::Path;
use std::sync::Arc;

use realfft::{RealFftPlanner, RealToComplex};

use crate::error::Result;
use crate::source::FileSource;

/// Bumped whenever the measures change, so stored results get redone.
pub const FEATURES_VERSION: u32 = 1;

/// Length of one excerpt.
const EXCERPT_SECONDS: f64 = 30.0;
/// Where the excerpts are taken, as a share of the song.
const EXCERPTS_AT: [f64; 3] = [0.25, 0.5, 0.75];
/// Frames below this level count as silence.
const SILENCE_DB: f32 = -60.0;
/// Tempo range searched.
const SLOWEST_BPM: f32 = 60.0;
const FASTEST_BPM: f32 = 200.0;
/// A beat this much weaker than the signal itself is no beat at all.
const MIN_BEAT_STRENGTH: f32 = 0.1;
/// Bins below this carry no onsets worth listening for.
const LOWEST_ONSET_HZ: f32 = 100.0;
/// Onset strength the louder tenth of hops must reach for a beat to be
/// heard: a held note wobbles well below it, a drum hit lies far above.
const MIN_ONSET: f32 = 10.0;
/// Blocks the dynamics are measured over.
const BLOCK_SECONDS: f32 = 0.4;

/// What a song sounds like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundFeatures {
    /// Beats a minute, when there is a beat to find.
    pub tempo_bpm: Option<f32>,
    /// Average level of the sounding parts, in dBFS.
    pub loudness_db: f32,
    /// Spectral centroid of the sounding parts, in Hz: dark is low.
    pub brightness_hz: f32,
    /// How far loud and quiet passages lie apart, in dB.
    pub dynamics_db: f32,
}

/// Analyses a file. `go_on` is called between blocks; when it answers
/// false the work stops and `None` comes back. `None` also comes back for
/// a file that is silent from end to end.
pub fn analyze_file(path: &Path, go_on: &mut dyn FnMut() -> bool) -> Result<Option<SoundFeatures>> {
    let mut source = FileSource::open(path, 1)?;
    let rate = source.info().sample_rate;
    let total = source.info().total_frames;
    let excerpt = (EXCERPT_SECONDS * f64::from(rate)) as u64;
    let starts: Vec<u64> = match total {
        Some(total) if total > excerpt * EXCERPTS_AT.len() as u64 => EXCERPTS_AT
            .iter()
            .map(|at| ((total as f64 * at) as u64).saturating_sub(excerpt / 2))
            .collect(),
        // Short or of unknown length: the opening, as far as three excerpts go.
        _ => vec![0],
    };
    let length = if starts.len() == 1 {
        excerpt * EXCERPTS_AT.len() as u64
    } else {
        excerpt
    };

    let mut measure = Measure::new(rate);
    let mut buffer = vec![0.0f32; 8192];
    for start in starts {
        if start > 0 {
            source.seek(start)?;
        }
        measure.next_excerpt();
        let mut left = length;
        while left > 0 {
            if !go_on() {
                return Ok(None);
            }
            let wanted = buffer
                .len()
                .min(usize::try_from(left).unwrap_or(usize::MAX));
            let read = source.read(&mut buffer[..wanted])?;
            if read == 0 {
                break;
            }
            measure.push(&buffer[..read]);
            left = left.saturating_sub(read as u64);
        }
    }
    Ok(measure.finish())
}

/// The measures, fed mono samples an excerpt at a time.
pub struct Measure {
    rate: f32,
    size: usize,
    hop: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    input: Vec<f32>,
    frame: Vec<f32>,
    spectrum: Vec<realfft::num_complex::Complex<f32>>,
    scratch: Vec<realfft::num_complex::Complex<f32>>,
    previous: Vec<f32>,
    fresh: bool,
    /// Onset strength of the current excerpt, one value a hop.
    onsets: Vec<f32>,
    /// Tempo found in each excerpt so far.
    tempos: Vec<f32>,
    /// Mean square of each sounding frame.
    powers: Vec<f32>,
    /// Centroid weighted by power, summed, and the weights.
    centroid_sum: f64,
    weight_sum: f64,
    /// Mean square of each block, for the dynamics.
    blocks: Vec<f32>,
    block_sum: f32,
    block_frames: usize,
    frames_per_block: usize,
}

impl Measure {
    /// Prepares the measures for a sample rate.
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate.max(1) as f32;
        // About 46 ms a frame, whatever the rate.
        let size = ((rate * 0.046) as usize).next_power_of_two().max(512);
        let hop = size / 2;
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(size);
        let window = (0..size)
            .map(|n| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * n as f32 / size as f32).cos())
            .collect();
        let spectrum = fft.make_output_vec();
        let scratch = fft.make_scratch_vec();
        let bins = spectrum.len();
        Self {
            rate,
            size,
            hop,
            fft,
            window,
            input: Vec::with_capacity(size * 2),
            frame: vec![0.0; size],
            spectrum,
            scratch,
            previous: vec![0.0; bins],
            fresh: true,
            onsets: Vec::new(),
            tempos: Vec::new(),
            powers: Vec::new(),
            centroid_sum: 0.0,
            weight_sum: 0.0,
            blocks: Vec::new(),
            block_sum: 0.0,
            block_frames: 0,
            frames_per_block: ((BLOCK_SECONDS * rate / hop as f32) as usize).max(1),
        }
    }

    /// Starts a new excerpt: the beat is looked for in each one alone.
    pub fn next_excerpt(&mut self) {
        self.close_excerpt();
        self.input.clear();
        self.fresh = true;
    }

    /// Adds mono samples.
    pub fn push(&mut self, samples: &[f32]) {
        self.input.extend_from_slice(samples);
        let mut start = 0;
        while self.input.len() - start >= self.size {
            self.frame
                .copy_from_slice(&self.input[start..start + self.size]);
            self.analyse_frame();
            start += self.hop;
        }
        self.input.drain(..start);
    }

    fn analyse_frame(&mut self) {
        let power = self.frame.iter().map(|s| s * s).sum::<f32>() / self.size as f32;
        for (sample, weight) in self.frame.iter_mut().zip(&self.window) {
            *sample *= weight;
        }
        if self
            .fft
            .process_with_scratch(&mut self.frame, &mut self.spectrum, &mut self.scratch)
            .is_err()
        {
            return;
        }
        let bin_hz = self.rate / self.size as f32;
        let mut flux = 0.0;
        let mut weighted = 0.0;
        let mut total = 0.0;
        for (bin, value) in self.spectrum.iter().enumerate() {
            let magnitude = value.norm();
            let level = (1.0 + 100.0 * magnitude).ln();
            // Small wobbles of a held note are not onsets, and neither is
            // the window's own leak into the lowest bins.
            if bin_hz * bin as f32 >= LOWEST_ONSET_HZ {
                flux += (level - self.previous[bin] - 0.1).max(0.0);
            }
            self.previous[bin] = level;
            weighted += bin as f32 * bin_hz * magnitude;
            total += magnitude;
        }
        // The first frame of an excerpt rises from nothing: no onset.
        self.onsets.push(if self.fresh { 0.0 } else { flux });
        self.fresh = false;

        self.block_sum += power;
        self.block_frames += 1;
        if self.block_frames == self.frames_per_block {
            self.blocks.push(self.block_sum / self.block_frames as f32);
            self.block_sum = 0.0;
            self.block_frames = 0;
        }
        if db(power) > SILENCE_DB && total > 0.0 {
            self.powers.push(power);
            self.centroid_sum += f64::from(weighted / total) * f64::from(power);
            self.weight_sum += f64::from(power);
        }
    }

    fn close_excerpt(&mut self) {
        let rate = self.rate / self.hop as f32;
        if let Some(tempo) = tempo(&self.onsets, rate) {
            self.tempos.push(tempo);
        }
        self.onsets.clear();
    }

    /// The result; `None` when everything was silent.
    pub fn finish(mut self) -> Option<SoundFeatures> {
        self.close_excerpt();
        if self.powers.is_empty() || self.weight_sum <= 0.0 {
            return None;
        }
        let mean = self.powers.iter().sum::<f32>() / self.powers.len() as f32;
        let mut blocks: Vec<f32> = self
            .blocks
            .iter()
            .map(|power| db(*power))
            .filter(|level| *level > SILENCE_DB)
            .collect();
        blocks.sort_by(f32::total_cmp);
        let dynamics = if blocks.is_empty() {
            0.0
        } else {
            percentile(&blocks, 0.95) - percentile(&blocks, 0.10)
        };
        self.tempos.sort_by(f32::total_cmp);
        Some(SoundFeatures {
            tempo_bpm: (!self.tempos.is_empty()).then(|| percentile(&self.tempos, 0.5)),
            loudness_db: db(mean),
            brightness_hz: (self.centroid_sum / self.weight_sum) as f32,
            dynamics_db: dynamics,
        })
    }
}

fn db(power: f32) -> f32 {
    10.0 * power.max(1e-12).log10()
}

/// The value at `share` of a sorted, non-empty list.
fn percentile(sorted: &[f32], share: f32) -> f32 {
    let at = ((sorted.len() - 1) as f32 * share).round() as usize;
    sorted[at.min(sorted.len() - 1)]
}

/// The beat in an onset-strength curve sampled `rate` times a second, by
/// autocorrelation, leaning towards tempos near 120 as listeners do.
fn tempo(onsets: &[f32], rate: f32) -> Option<f32> {
    if onsets.len() < (rate * 4.0) as usize {
        return None;
    }
    // Take away the slow swell, so only the beats are left.
    let span = ((rate * 0.5) as usize).max(1);
    let mut sum: f32 = 0.0;
    let mut curve = Vec::with_capacity(onsets.len());
    for (index, value) in onsets.iter().enumerate() {
        sum += value;
        if index >= span {
            sum -= onsets[index - span];
        }
        let local = sum / (index + 1).min(span) as f32;
        curve.push((value - local).max(0.0));
    }
    // Soften each beat over a few hops, so a beat that falls between two
    // hops still lines up with itself.
    let curve: Vec<f32> = (0..curve.len())
        .map(|index| {
            let at = |offset: isize| {
                index
                    .checked_add_signed(offset)
                    .and_then(|i| curve.get(i))
                    .copied()
                    .unwrap_or(0.0)
            };
            (at(-2) + 2.0 * at(-1) + 3.0 * at(0) + 2.0 * at(1) + at(2)) / 9.0
        })
        .collect();
    let energy: f32 = curve.iter().map(|v| v * v).sum();
    let mut sorted = curve.clone();
    sorted.sort_by(f32::total_cmp);
    if energy <= 0.0 || percentile(&sorted, 0.9) < MIN_ONSET {
        return None;
    }
    let shortest = (60.0 * rate / FASTEST_BPM).floor().max(1.0) as usize;
    let longest = ((60.0 * rate / SLOWEST_BPM).ceil() as usize).min(curve.len() / 2);
    if shortest >= longest {
        return None;
    }
    let correlation = |lag: usize| -> f32 {
        curve[lag..]
            .iter()
            .zip(&curve)
            .map(|(a, b)| a * b)
            .sum::<f32>()
            / energy
    };
    let values: Vec<f32> = (shortest - 1..=longest + 1)
        .map(|lag| correlation(lag.max(1)))
        .collect();
    let mut best = None;
    let mut best_score = 0.0;
    for lag in shortest..=longest {
        let value = values[lag - shortest + 1];
        let bpm = 60.0 * rate / lag as f32;
        let lean = (-0.5 * ((bpm / 120.0).log2()).powi(2)).exp();
        let score = value * lean;
        if score > best_score {
            best_score = score;
            best = Some(lag);
        }
    }
    let lag = best?;
    let (before, here, after) = (
        values[lag - shortest],
        values[lag - shortest + 1],
        values[lag - shortest + 2],
    );
    if here < MIN_BEAT_STRENGTH {
        return None;
    }
    // Between two lags, where the peak really is.
    let bend = before - 2.0 * here + after;
    let shift = if bend < 0.0 {
        (0.5 * (before - after) / bend).clamp(-0.5, 0.5)
    } else {
        0.0
    };
    Some(60.0 * rate / (lag as f32 + shift))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    fn measure(samples: &[f32]) -> Option<SoundFeatures> {
        let mut measure = Measure::new(RATE);
        measure.next_excerpt();
        measure.push(samples);
        measure.finish()
    }

    fn noise(seconds: f32, seed: &mut u32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize)
            .map(|_| {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (*seed >> 8) as f32 / (1 << 24) as f32 * 2.0 - 1.0
            })
            .collect()
    }

    fn clicks(bpm: f32, seconds: f32) -> Vec<f32> {
        let mut seed = 7;
        let every = (60.0 / bpm * RATE as f32) as usize;
        let mut samples = vec![0.0; (seconds * RATE as f32) as usize];
        for start in (0..samples.len()).step_by(every) {
            for (offset, value) in noise(0.03, &mut seed).into_iter().enumerate() {
                if let Some(sample) = samples.get_mut(start + offset) {
                    *sample = value * 0.8;
                }
            }
        }
        samples
    }

    fn sine(hz: f32, level: f32, seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize)
            .map(|n| level * (2.0 * std::f32::consts::PI * hz * n as f32 / RATE as f32).sin())
            .collect()
    }

    #[test]
    fn a_click_track_has_its_tempo() {
        for bpm in [90.0, 120.0, 140.0] {
            let found = measure(&clicks(bpm, 20.0))
                .and_then(|features| features.tempo_bpm)
                .expect("a tempo");
            assert!((found - bpm).abs() < 3.0, "{bpm} BPM read as {found}");
        }
    }

    #[test]
    fn a_steady_tone_has_no_beat() {
        let features = measure(&sine(440.0, 0.5, 20.0)).expect("features");
        assert_eq!(features.tempo_bpm, None);
    }

    #[test]
    fn noise_is_brighter_than_a_low_tone() {
        let low = measure(&sine(150.0, 0.5, 10.0)).expect("features");
        let bright = measure(&noise(10.0, &mut 3)).expect("features");
        assert!(low.brightness_hz < 400.0, "{}", low.brightness_hz);
        assert!(bright.brightness_hz > 5_000.0, "{}", bright.brightness_hz);
    }

    #[test]
    fn a_louder_song_is_louder_and_silence_is_nothing() {
        let quiet = measure(&sine(440.0, 0.05, 10.0)).expect("features");
        let loud = measure(&sine(440.0, 0.8, 10.0)).expect("features");
        assert!((loud.loudness_db - quiet.loudness_db - 24.1).abs() < 0.5);
        assert_eq!(measure(&vec![0.0; RATE as usize * 5]), None);
    }

    #[test]
    fn quiet_and_loud_passages_make_dynamics() {
        let even = measure(&sine(440.0, 0.5, 20.0)).expect("features");
        let mut changing = sine(440.0, 0.03, 10.0);
        changing.extend(sine(440.0, 0.6, 10.0));
        let changing = measure(&changing).expect("features");
        assert!(even.dynamics_db < 1.0, "{}", even.dynamics_db);
        assert!(changing.dynamics_db > 20.0, "{}", changing.dynamics_db);
    }

    #[test]
    fn a_file_is_read_in_excerpts_and_can_be_stopped() {
        let dir = std::env::temp_dir().join(format!("onsa-features-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("ビート 120.wav");
        let mono = clicks(120.0, 100.0);
        let stereo: Vec<f32> = mono.iter().flat_map(|s| [*s, *s]).collect();
        crate::wav::write_wav(&path, RATE, 2, crate::wav::WavFormat::Float32, &stereo)
            .expect("fixture");
        let features = analyze_file(&path, &mut || true)
            .expect("read")
            .expect("features");
        let tempo = features.tempo_bpm.expect("a tempo");
        assert!((tempo - 120.0).abs() < 3.0, "{tempo}");
        let mut asked = 0;
        let stopped = analyze_file(&path, &mut || {
            asked += 1;
            asked < 3
        })
        .expect("read");
        assert_eq!(stopped, None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
