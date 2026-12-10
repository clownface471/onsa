//! Output to a real audio device through cpal (SPEC §3.4).

use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    Device, ErrorKind, FromSample, OutputCallbackInfo, SampleFormat, SizedSample, Stream,
    StreamConfig, SupportedStreamConfig,
};
use rtrb::{Producer, RingBuffer};

use super::stage::{dsp_plumbing, DspPort, OutputStage, Shared};
use crate::dsp::chain::ChainParams;
use crate::error::{Error, Result};

/// Largest callback the stage handles in one pass; bigger callbacks are
/// served in several passes over the same preallocated scratch buffer.
const MAX_PASS_FRAMES: usize = 8192;

/// Which device to play on.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DeviceChoice {
    /// The system default, following it when it changes.
    #[default]
    SystemDefault,
    /// A specific device, by the identifier [`list_devices`] reports.
    Id(String),
}

/// Which sample rate to open the device at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputRate {
    /// Whatever the device is set to (SPEC §3.4 default).
    #[default]
    FollowDevice,
    /// The rate of the track being played, when the device supports it. The
    /// engine reopens the output when a track needs another rate, so nothing
    /// is resampled that does not have to be (SPEC §3.4).
    MatchSource,
    /// A fixed rate, when the device supports it; otherwise the device rate.
    Fixed(u32),
}

/// An output device as reported to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    /// Stable identifier, usable with [`DeviceChoice::Id`].
    pub id: String,
    /// Human readable name.
    pub name: String,
    /// Whether this is the current system default.
    pub is_default: bool,
    /// Default sample rate of the device.
    pub sample_rate: u32,
    /// Default channel count of the device.
    pub channels: u16,
}

/// Something went wrong with a running stream.
#[derive(Debug, Clone)]
pub struct DeviceFault {
    /// Whether the stream is gone and has to be rebuilt.
    pub lost: bool,
    /// What the backend reported.
    pub message: String,
}

/// What keeps a device stream running; held, never read.
#[allow(dead_code)]
enum Running {
    Shared(Stream),
    #[cfg(windows)]
    Exclusive(super::wasapi::Exclusive),
    #[cfg(target_os = "android")]
    Wide(super::aaudio::Stream),
}

/// A running device stream. Dropping it stops the stream.
pub struct DeviceOutput {
    _stream: Running,
    /// Name of the device.
    pub name: String,
    /// Identifier of the device, when the backend reports one.
    pub id: Option<String>,
    /// Sample rate the stream runs at.
    pub sample_rate: u32,
    /// Channel count of the stream.
    pub channels: usize,
    /// Sample format the device takes.
    pub sample_format: SampleFormat,
    /// Bits of each sample that carry audio; `None` for float.
    pub bits: Option<u32>,
    /// Nothing sits between Onsa and the hardware: WASAPI exclusive mode,
    /// an ALSA `hw:` device, or Android's bit-perfect mixer.
    pub direct: bool,
    /// Why a bit-perfect output is not direct, when the platform said.
    pub reason: Option<&'static str>,
}

/// Lists the output devices of the default host.
pub fn list_devices() -> Result<Vec<DeviceInfo>> {
    let host = cpal::default_host();
    let default_id = host
        .default_output_device()
        .and_then(|device| device.id().ok())
        .map(|id| id.to_string());
    let devices = host
        .output_devices()
        .map_err(|error| Error::Output(error.to_string()))?;
    let mut list = Vec::new();
    for device in devices {
        let Ok(config) = device.default_output_config() else {
            continue;
        };
        let id = device.id().map(|id| id.to_string()).unwrap_or_default();
        let name = device
            .description()
            .map(|description| description.to_string())
            .unwrap_or_else(|_| id.clone());
        list.push(DeviceInfo {
            is_default: default_id.as_deref() == Some(id.as_str()),
            id,
            name,
            sample_rate: config.sample_rate(),
            channels: config.channels(),
        });
    }
    Ok(list)
}

/// Identifier of the current system default output device.
pub fn default_device_id() -> Option<String> {
    cpal::default_host()
        .default_output_device()
        .and_then(|device| device.id().ok())
        .map(|id| id.to_string())
}

/// Width of an integer sample format, `None` for float formats. Decides
/// whether dither is needed (SPEC §3.4).
pub fn integer_bits(format: SampleFormat) -> Option<u32> {
    match format {
        SampleFormat::I8 | SampleFormat::U8 => Some(8),
        SampleFormat::I16 | SampleFormat::U16 => Some(16),
        SampleFormat::I24 | SampleFormat::U24 => Some(24),
        SampleFormat::I32 | SampleFormat::U32 => Some(32),
        SampleFormat::I64 | SampleFormat::U64 => Some(64),
        _ => None,
    }
}

/// Opens a stream on the chosen device. A chosen device that no longer
/// exists falls back to the system default.
///
/// `buffer_seconds` sizes the ring buffer between the engine and the
/// callback; `params` are the DSP settings the stream starts with.
/// `on_fault` runs on a backend thread, never inside the audio callback.
///
/// `bit_perfect` asks for the most direct way to the device: exclusive mode
/// on Windows (shared mode when the device refuses it), and the widest
/// format the device takes everywhere.
#[allow(clippy::too_many_arguments)]
pub fn open_device(
    choice: &DeviceChoice,
    rate: OutputRate,
    bit_perfect: bool,
    buffer_seconds: f32,
    params: impl Fn(u32) -> ChainParams,
    shared: Arc<Shared>,
    on_fault: impl Fn(DeviceFault) + Send + Sync + 'static,
) -> Result<(DeviceOutput, Producer<f32>, DspPort)> {
    let host = cpal::default_host();
    let device = match choice {
        DeviceChoice::SystemDefault => None,
        DeviceChoice::Id(id) => id
            .parse()
            .ok()
            .and_then(|id| host.device_by_id(&id))
            .or_else(|| {
                tracing::warn!(device = %id, "chosen output device is gone, using the default");
                None
            }),
    }
    .or_else(|| host.default_output_device())
    .ok_or(Error::NoOutputDevice)?;
    let name = device
        .description()
        .map(|description| description.to_string())
        .unwrap_or_else(|_| "unknown device".to_string());
    let id = device.id().ok().map(|id| id.to_string());
    let on_fault = Arc::new(on_fault);

    #[cfg(windows)]
    if bit_perfect {
        let endpoint = id
            .as_deref()
            .and_then(|id| id.strip_prefix("wasapi:"))
            .unwrap_or_default()
            .to_string();
        let wanted = match rate {
            OutputRate::Fixed(rate) => Some(rate),
            _ => None,
        };
        let faults = on_fault.clone();
        match super::wasapi::open(endpoint, wanted, move |fault| faults(fault)) {
            Ok(starter) => {
                let format = starter.format();
                let bits = u32::from(format.valid);
                let (stage, producer, port) = plumbing(
                    format.sample_rate,
                    format.channels,
                    Some(bits),
                    buffer_seconds,
                    &params,
                    shared.clone(),
                );
                match starter.start(stage) {
                    Ok(stream) => {
                        return Ok((
                            DeviceOutput {
                                _stream: Running::Exclusive(stream),
                                name,
                                id,
                                sample_rate: format.sample_rate,
                                channels: format.channels,
                                sample_format: if format.container == 16 {
                                    SampleFormat::I16
                                } else if format.container == 24 {
                                    SampleFormat::I24
                                } else {
                                    SampleFormat::I32
                                },
                                bits: Some(bits),
                                direct: true,
                                reason: None,
                            },
                            producer,
                            port,
                        ))
                    }
                    Err(error) => {
                        tracing::warn!("exclusive mode did not start ({error}); using shared mode")
                    }
                }
            }
            Err(error) => {
                tracing::warn!("exclusive mode is not available ({error}); using shared mode")
            }
        }
    }

    #[cfg(target_os = "android")]
    if bit_perfect {
        let wanted = match rate {
            OutputRate::Fixed(rate) => Some(rate),
            _ => None,
        };
        let opened = super::aaudio::open(wanted, on_fault)?;
        let (stage, producer, port) = plumbing(
            opened.sample_rate,
            opened.channels,
            opened.bits,
            buffer_seconds,
            &params,
            shared,
        );
        let device = DeviceOutput {
            name: opened.name.clone().unwrap_or(name),
            id,
            sample_rate: opened.sample_rate,
            channels: opened.channels,
            sample_format: match opened.bits {
                Some(16) => SampleFormat::I16,
                Some(24) => SampleFormat::I24,
                Some(_) => SampleFormat::I32,
                None => SampleFormat::F32,
            },
            bits: opened.bits,
            direct: opened.direct,
            reason: opened.reason,
            _stream: Running::Wide(opened.start(stage)?),
        };
        return Ok((device, producer, port));
    }

    // Exclusive mode was refused. The system mixer would take any rate and
    // convert it out of sight, so the ordinary output runs at the device's
    // own rate instead: the conversion is Onsa's, and the engine says so.
    #[cfg(windows)]
    let rate = if bit_perfect {
        OutputRate::FollowDevice
    } else {
        rate
    };
    let config = pick_config(&device, rate, bit_perfect)?;
    let sample_rate = config.sample_rate();
    let channels = usize::from(config.channels());
    let sample_format = config.sample_format();
    let (stage, producer, port) = plumbing(
        sample_rate,
        channels,
        integer_bits(sample_format),
        buffer_seconds,
        &params,
        shared,
    );
    let on_fault = move |fault| on_fault(fault);

    let stream_config: StreamConfig = config.config();
    let stream = match sample_format {
        SampleFormat::F32 => build::<f32>(&device, stream_config, stage, on_fault),
        SampleFormat::F64 => build::<f64>(&device, stream_config, stage, on_fault),
        SampleFormat::I16 => build::<i16>(&device, stream_config, stage, on_fault),
        SampleFormat::I32 => build::<i32>(&device, stream_config, stage, on_fault),
        SampleFormat::I24 => build::<cpal::I24>(&device, stream_config, stage, on_fault),
        SampleFormat::U16 => build::<u16>(&device, stream_config, stage, on_fault),
        SampleFormat::U8 => build::<u8>(&device, stream_config, stage, on_fault),
        SampleFormat::I8 => build::<i8>(&device, stream_config, stage, on_fault),
        other => Err(Error::Output(format!("unsupported sample format {other}"))),
    }?;
    stream
        .play()
        .map_err(|error| Error::Output(error.to_string()))?;

    // An ALSA `hw:` device is the card itself; anything else may mix.
    let direct = id.as_deref().is_some_and(|id| id.starts_with("alsa:hw:"));
    Ok((
        DeviceOutput {
            _stream: Running::Shared(stream),
            name,
            id,
            sample_rate,
            channels,
            sample_format,
            bits: integer_bits(sample_format),
            direct,
            reason: None,
        },
        producer,
        port,
    ))
}

/// The ring buffer, the DSP plumbing and the stage of one output.
fn plumbing(
    sample_rate: u32,
    channels: usize,
    integer_bits: Option<u32>,
    buffer_seconds: f32,
    params: &impl Fn(u32) -> ChainParams,
    shared: Arc<Shared>,
) -> (OutputStage, Producer<f32>, DspPort) {
    let capacity = ((sample_rate as f32 * buffer_seconds) as usize).max(1024) * channels;
    let (producer, consumer) = RingBuffer::new(capacity);
    let (dsp, port) = dsp_plumbing(sample_rate, channels, integer_bits, params(sample_rate));
    let stage = OutputStage::new(consumer, shared, channels, sample_rate, dsp);
    (stage, producer, port)
}

/// Formats preferred for bit-perfect playback, widest first: a 24-bit track
/// fits in any of the first three unchanged.
const WIDE: [SampleFormat; 4] = [
    SampleFormat::I32,
    SampleFormat::I24,
    SampleFormat::F32,
    SampleFormat::I16,
];

fn pick_config(device: &Device, rate: OutputRate, wide: bool) -> Result<SupportedStreamConfig> {
    let default = device
        .default_output_config()
        .map_err(|error| Error::Output(error.to_string()))?;
    let wanted = match rate {
        OutputRate::Fixed(wanted) => wanted,
        _ if wide => default.sample_rate(),
        _ => return Ok(default),
    };
    if default.sample_rate() == wanted && !wide {
        return Ok(default);
    }
    let ranges: Vec<_> = device
        .supported_output_configs()
        .map_err(|error| Error::Output(error.to_string()))?
        .filter(|range| range.channels() == default.channels())
        .collect();
    let formats: Vec<SampleFormat> = if wide {
        WIDE.to_vec()
    } else {
        vec![default.sample_format()]
    };
    let matching = formats.iter().find_map(|format| {
        ranges
            .iter()
            .filter(|range| range.sample_format() == *format)
            .find_map(|range| range.try_with_sample_rate(wanted))
    });
    if matching.is_none() && default.sample_rate() == wanted {
        return Ok(default);
    }
    Ok(matching.unwrap_or_else(|| {
        tracing::warn!(
            rate = wanted,
            "device cannot run at the fixed rate, using its own"
        );
        default
    }))
}

fn build<T>(
    device: &Device,
    config: StreamConfig,
    mut stage: OutputStage,
    on_fault: impl Fn(DeviceFault) + Send + 'static,
) -> Result<Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels).max(1);
    // Allocated here, once; the callback only ever slices it.
    let mut scratch = vec![0.0f32; MAX_PASS_FRAMES * channels];

    let data = move |data: &mut [T], _: &OutputCallbackInfo| {
        for chunk in data.chunks_mut(scratch.len()) {
            let pass = &mut scratch[..chunk.len()];
            stage.process(pass);
            for (sample, value) in chunk.iter_mut().zip(pass.iter()) {
                *sample = T::from_sample(*value);
            }
        }
    };
    let error = move |error: cpal::Error| {
        let lost = !matches!(
            error.kind(),
            ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied
        );
        on_fault(DeviceFault {
            lost,
            message: error.to_string(),
        });
    };
    device
        .build_output_stream(config, data, error, None)
        .map_err(|error| Error::Output(error.to_string()))
}
