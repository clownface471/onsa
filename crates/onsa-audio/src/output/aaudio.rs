//! AAudio output with wide sample formats (SPEC §15 A6). cpal offers only
//! 16-bit and float on Android; bit-perfect playback needs 24 and 32 bits,
//! and the stream must match what the Android 14 bit-perfect mixer takes.
//!
//! The platform half (the Kotlin plugin) decides where a bit-perfect stream
//! goes: it is handed in once through [`set_router`], and asked again each
//! time the device is opened, since the mixer is set per sample rate.
//!
//! The data callback follows the real-time rules (CLAUDE.md): it takes the
//! stage through a lock-free slot, renders into a buffer allocated before
//! the stream starts, and converts the samples.

use std::ffi::c_void;
use std::sync::{Arc, OnceLock};

use ndk::audio::{
    AudioCallbackResult, AudioContentType, AudioDirection, AudioFormat, AudioSharingMode,
    AudioStream, AudioStreamBuilder, AudioUsage,
};
use rtrb::RingBuffer;

use super::device::DeviceFault;
use super::pcm::quantize;
use super::stage::OutputStage;
use crate::error::{Error, Result};

/// Largest number of frames rendered in one pass of the callback.
const MAX_PASS_FRAMES: usize = 8192;
/// AAudio format codes ndk 0.9 has no names for (API 31).
const PCM_I24_PACKED: i32 = 3;
const PCM_I32: i32 = 4;

/// What the platform says about a bit-perfect stream at one sample rate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Route {
    /// The device to play on, when the platform picked one.
    pub device_id: Option<i32>,
    /// Its name, for the signal path.
    pub name: Option<String>,
    /// The mixer passes samples through unchanged at the asked rate.
    pub direct: bool,
    /// Bits per sample the mixer takes (0 for float), when `direct`.
    pub bits: Option<u32>,
    /// Why not, when not: `android` (older than 14), `noDac`, `rate`, or
    /// `mixer` (the bit-perfect mixer refused the stream).
    pub reason: Option<&'static str>,
}

type Router = Box<dyn Fn(u32) -> Route + Send + Sync>;
static ROUTER: OnceLock<Router> = OnceLock::new();

/// Hands in the platform half that prepares a bit-perfect stream for a
/// sample rate. Called once, at start; later calls are ignored.
pub fn set_router(router: impl Fn(u32) -> Route + Send + Sync + 'static) {
    let _ = ROUTER.set(Box::new(router));
}

/// Asks the platform where a bit-perfect stream at `rate` goes.
pub fn route(rate: Option<u32>) -> Route {
    match (ROUTER.get(), rate) {
        (Some(router), Some(rate)) => router(rate),
        _ => Route::default(),
    }
}

/// How samples are written for the stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sample {
    I16,
    I24,
    I32,
    Float,
}

impl Sample {
    /// Widest first: a wider word holds a narrower track unchanged.
    const ALL: [Sample; 4] = [Sample::I32, Sample::I24, Sample::Float, Sample::I16];

    fn from_bits(bits: u32) -> Option<Self> {
        match bits {
            0 => Some(Sample::Float),
            16 => Some(Sample::I16),
            24 => Some(Sample::I24),
            32 => Some(Sample::I32),
            _ => None,
        }
    }

    fn format(self) -> AudioFormat {
        match self {
            Sample::I16 => AudioFormat::PCM_I16,
            Sample::I24 => AudioFormat::from(PCM_I24_PACKED),
            Sample::I32 => AudioFormat::from(PCM_I32),
            Sample::Float => AudioFormat::PCM_Float,
        }
    }

    fn from_format(format: AudioFormat) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|sample| sample.format() == format)
    }

    fn bytes(self) -> usize {
        match self {
            Sample::I16 => 2,
            Sample::I24 => 3,
            Sample::I32 | Sample::Float => 4,
        }
    }

    /// Bits that carry audio; `None` for float.
    fn bits(self) -> Option<u32> {
        match self {
            Sample::I16 => Some(16),
            Sample::I24 => Some(24),
            Sample::I32 => Some(32),
            Sample::Float => None,
        }
    }
}

/// A running AAudio stream. Dropping it closes the stream.
pub struct Stream {
    _stream: AudioStream,
}

// SAFETY: the stream is only held and then dropped (closed), never used
// otherwise. AAudio allows closing a stream from any thread but its own
// callback, and ndk leaves `AudioStream` unmarked only for its raw pointer.
unsafe impl Send for Stream {}

/// The stream as it was opened, waiting for its stage.
pub struct Opened {
    stream: AudioStream,
    stage: rtrb::Producer<OutputStage>,
    /// Sample rate the stream runs at.
    pub sample_rate: u32,
    /// Channel count.
    pub channels: usize,
    /// Bits of each sample that carry audio; `None` for float.
    pub bits: Option<u32>,
    /// The bit-perfect mixer takes the stream unchanged.
    pub direct: bool,
    /// Why the stream is not bit-perfect, when the platform said.
    pub reason: Option<&'static str>,
    /// Name of the device, when the platform reported it.
    pub name: Option<String>,
}

impl Opened {
    /// Hands the stream its stage and starts it.
    pub fn start(mut self, stage: OutputStage) -> Result<Stream> {
        self.stage
            .push(stage)
            .map_err(|_| Error::Output("the stream already has a stage".into()))?;
        self.stream
            .request_start()
            .map_err(|error| Error::Output(error.to_string()))?;
        Ok(Stream {
            _stream: self.stream,
        })
    }
}

/// Opens a stream for bit-perfect playback of a track at `rate`.
///
/// When the platform has a bit-perfect mixer for that rate, the stream goes
/// to it with exactly its format. Otherwise the stream runs at the device's
/// own rate, so that Android's mixer never resamples out of sight: the
/// conversion is Onsa's, and the engine says why.
pub fn open(rate: Option<u32>, on_fault: Arc<dyn Fn(DeviceFault) + Send + Sync>) -> Result<Opened> {
    let route = route(rate);
    let wanted = match route.direct.then(|| route.bits.and_then(Sample::from_bits)) {
        Some(Some(sample)) => vec![sample],
        _ => Sample::ALL.to_vec(),
    };
    let mut last = None;
    for sample in wanted {
        match open_one(sample, &route, rate, on_fault.clone()) {
            Ok(opened) => return Ok(opened),
            Err(error) => last = Some(error),
        }
    }
    if route.direct {
        // The bit-perfect mixer would not take the stream: say so, and
        // play through the ordinary mixer at its own rate.
        tracing::warn!("the bit-perfect stream did not open: {last:?}");
        let ordinary = Route {
            direct: false,
            bits: None,
            reason: Some("mixer"),
            ..route
        };
        for sample in Sample::ALL {
            match open_one(sample, &ordinary, rate, on_fault.clone()) {
                Ok(opened) => return Ok(opened),
                Err(error) => last = Some(error),
            }
        }
    }
    Err(last.unwrap_or_else(|| Error::Output("no AAudio format opened".into())))
}

fn open_one(
    sample: Sample,
    route: &Route,
    rate: Option<u32>,
    on_fault: Arc<dyn Fn(DeviceFault) + Send + Sync>,
) -> Result<Opened> {
    let channels = 2usize;
    let (stage_tx, mut stage_rx) = RingBuffer::<OutputStage>::new(1);
    let mut stage: Option<OutputStage> = None;
    let mut scratch = vec![0.0f32; MAX_PASS_FRAMES * channels];

    let output = |error: ndk::audio::AudioError| Error::Output(error.to_string());
    let mut builder = AudioStreamBuilder::new()
        .map_err(output)?
        .direction(AudioDirection::Output)
        .sharing_mode(AudioSharingMode::Shared)
        .usage(AudioUsage::Media)
        .content_type(AudioContentType::Music)
        .channel_count(channels as i32)
        .format(sample.format());
    if route.direct {
        // Only the mixer's own rate keeps the samples as they are.
        if let Some(rate) = rate {
            builder = builder.sample_rate(rate as i32);
        }
    }
    if let Some(id) = route.device_id {
        builder = builder.device_id(id);
    }
    let stream = builder
        .data_callback(Box::new(move |_, data: *mut c_void, frames: i32| {
            if stage.is_none() {
                stage = stage_rx.pop().ok();
            }
            let frames = usize::try_from(frames).unwrap_or(0);
            let bytes = sample.bytes();
            // SAFETY: AAudio hands out `frames` frames of the format the
            // stream was opened with, `channels` samples of `bytes` each.
            let out = unsafe {
                std::slice::from_raw_parts_mut(data.cast::<u8>(), frames * channels * bytes)
            };
            for chunk in out.chunks_mut(scratch.len() * bytes) {
                let pass = &mut scratch[..chunk.len() / bytes];
                match stage.as_mut() {
                    Some(stage) => {
                        stage.process(pass);
                    }
                    None => pass.fill(0.0),
                }
                write(sample, pass, chunk);
            }
            AudioCallbackResult::Continue
        }))
        .error_callback(Box::new(move |_, error| {
            on_fault(DeviceFault {
                lost: true,
                message: error.to_string(),
            });
        }))
        .open_stream()
        .map_err(output)?;

    // The stream may come back with another format than asked; write that.
    let Some(got) = Sample::from_format(stream.format()) else {
        return Err(Error::Output(format!(
            "AAudio opened an unknown format {:?}",
            stream.format()
        )));
    };
    if got != sample {
        return Err(Error::Output(format!("AAudio gave {got:?} for {sample:?}")));
    }
    let sample_rate = u32::try_from(stream.sample_rate()).unwrap_or(48_000);
    let direct = route.direct && rate == Some(sample_rate);
    Ok(Opened {
        sample_rate,
        channels: usize::try_from(stream.channel_count()).unwrap_or(channels),
        bits: sample.bits(),
        direct,
        reason: if direct {
            None
        } else {
            route.reason.or(Some("rate"))
        },
        name: route.name.clone(),
        stage: stage_tx,
        stream,
    })
}

/// Writes float samples as the stream's format, little-endian.
fn write(sample: Sample, from: &[f32], to: &mut [u8]) {
    let bytes = sample.bytes();
    for (target, &value) in to.chunks_exact_mut(bytes).zip(from) {
        match sample {
            Sample::Float => target.copy_from_slice(&value.to_le_bytes()),
            Sample::I16 => target.copy_from_slice(&(quantize(value, 16) as i16).to_le_bytes()),
            Sample::I24 => target.copy_from_slice(&quantize(value, 24).to_le_bytes()[..3]),
            Sample::I32 => target.copy_from_slice(&quantize(value, 32).to_le_bytes()),
        }
    }
}
