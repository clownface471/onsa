//! WASAPI exclusive mode (SPEC §3.4, M11): the device takes Onsa's samples
//! as they are, with no Windows mixer, no system effects and no resampling
//! in between. cpal offers only shared mode, so this talks to WASAPI itself.
//!
//! One thread owns every COM object. It negotiates the format, hands it to
//! the caller, receives the [`OutputStage`] built for that format, and then
//! runs the event-driven render loop. The loop follows the real-time rules
//! (CLAUDE.md): it only waits on the device event, asks the stage for
//! samples into a buffer allocated before the loop, and converts them.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::Arc;
use std::thread::JoinHandle;

use windows::core::{HRESULT, HSTRING};
use windows::Win32::Foundation::{CloseHandle, HANDLE, S_OK, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioClient, IAudioRenderClient, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED, AUDCLNT_SHAREMODE_EXCLUSIVE,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE, WAVEFORMATEXTENSIBLE_0,
};
use windows::Win32::Media::KernelStreaming::{KSDATAFORMAT_SUBTYPE_PCM, WAVE_FORMAT_EXTENSIBLE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, CreateEventW,
    WaitForSingleObject,
};

use super::device::DeviceFault;
use super::stage::OutputStage;
use crate::error::{Error, Result};

/// Containers and valid bits tried, widest first: a wider word holds any
/// narrower track unchanged, so the device does not have to be reopened
/// when a 16-bit track follows a 24-bit one.
const FORMATS: [(u16, u16); 4] = [(32, 32), (32, 24), (24, 24), (16, 16)];
/// A device that has not asked for audio in this long is gone.
const SILENT_DEVICE_MS: u32 = 2000;

/// What the device was opened with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Format {
    /// Sample rate.
    pub sample_rate: u32,
    /// Channel count.
    pub channels: usize,
    /// Bits each sample occupies.
    pub container: u16,
    /// Bits of each sample that carry audio.
    pub valid: u16,
}

/// A running exclusive stream. Dropping it stops the stream.
pub struct Exclusive {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Exclusive {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// An exclusive stream whose format is settled and which waits for its stage.
pub struct Starter {
    format: Format,
    stage: SyncSender<OutputStage>,
    started: Receiver<Result<()>>,
    stream: Exclusive,
}

impl Starter {
    /// The format the device took.
    pub fn format(&self) -> Format {
        self.format
    }

    /// Hands over the stage and starts the device.
    pub fn start(self, stage: OutputStage) -> Result<Exclusive> {
        self.stage
            .send(stage)
            .map_err(|_| Error::Output("the exclusive stream stopped".into()))?;
        match self.started.recv() {
            Ok(Ok(())) => Ok(self.stream),
            Ok(Err(error)) => Err(error),
            Err(_) => Err(Error::Output("the exclusive stream stopped".into())),
        }
    }
}

fn failed(what: &str, error: windows::core::Error) -> Error {
    Error::Output(format!("{what}: {error}"))
}

/// Opens `endpoint` (a WASAPI endpoint id) in exclusive mode at `rate`, or
/// at its own rate when no rate is asked for.
pub fn open(
    endpoint: String,
    rate: Option<u32>,
    on_fault: impl Fn(DeviceFault) + Send + 'static,
) -> Result<Starter> {
    let (format_tx, format_rx) = mpsc::sync_channel::<Result<Format>>(1);
    let (stage_tx, stage_rx) = mpsc::sync_channel::<OutputStage>(1);
    let (started_tx, started_rx) = mpsc::sync_channel::<Result<()>>(1);
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    let thread = std::thread::Builder::new()
        .name("onsa-wasapi".into())
        .spawn(move || {
            // SAFETY: COM is initialised on this thread for its whole life,
            // and every COM object below is created and dropped on it.
            unsafe {
                if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                    let _ = format_tx.send(Err(Error::Output("COM cannot start".into())));
                    return;
                }
                run(
                    &endpoint,
                    rate,
                    &format_tx,
                    &stage_rx,
                    &started_tx,
                    &stopping,
                    &on_fault,
                );
                CoUninitialize();
            }
        })
        .map_err(|error| Error::Output(error.to_string()))?;
    let stream = Exclusive {
        stop,
        thread: Some(thread),
    };
    match format_rx.recv() {
        Ok(Ok(format)) => Ok(Starter {
            format,
            stage: stage_tx,
            started: started_rx,
            stream,
        }),
        Ok(Err(error)) => Err(error),
        Err(_) => Err(Error::Output("the exclusive stream stopped".into())),
    }
}

/// Everything the render loop needs, set up.
struct Opened {
    client: IAudioClient,
    render: IAudioRenderClient,
    event: HANDLE,
    frames: u32,
    format: Format,
}

/// The thread's whole life: open, report, render until told to stop.
#[allow(clippy::too_many_arguments)]
unsafe fn run(
    endpoint: &str,
    rate: Option<u32>,
    format_tx: &SyncSender<Result<Format>>,
    stage_rx: &Receiver<OutputStage>,
    started_tx: &SyncSender<Result<()>>,
    stop: &AtomicBool,
    on_fault: &impl Fn(DeviceFault),
) {
    let opened = match unsafe { open_client(endpoint, rate) } {
        Ok(opened) => opened,
        Err(error) => {
            let _ = format_tx.send(Err(error));
            return;
        }
    };
    let _ = format_tx.send(Ok(opened.format));
    // The caller builds the stage for this format, or gives up.
    let Ok(mut stage) = stage_rx.recv() else {
        unsafe { close(&opened) };
        return;
    };

    let channels = opened.format.channels;
    // Allocated here, once; the loop only ever slices it.
    let mut scratch = vec![0.0f32; opened.frames as usize * channels];
    // The first buffer goes in before the device starts.
    let begun = unsafe { fill(&opened, &mut stage, &mut scratch) }
        .and_then(|()| unsafe { opened.client.Start() }.map_err(|error| error.code()));
    if let Err(code) = begun {
        let _ = started_tx.send(Err(Error::Output(format!(
            "the exclusive stream did not start: {code}"
        ))));
        unsafe { close(&opened) };
        return;
    }
    let _ = started_tx.send(Ok(()));

    let mut task = 0u32;
    let priority =
        unsafe { AvSetMmThreadCharacteristicsW(windows::core::w!("Pro Audio"), &mut task) }.ok();
    let mut lost: Option<HRESULT> = None;
    while !stop.load(Ordering::Acquire) {
        if unsafe { WaitForSingleObject(opened.event, SILENT_DEVICE_MS) } != WAIT_OBJECT_0 {
            lost = Some(HRESULT(0));
            break;
        }
        if let Err(code) = unsafe { fill(&opened, &mut stage, &mut scratch) } {
            lost = Some(code);
            break;
        }
    }
    if let Some(priority) = priority {
        let _ = unsafe { AvRevertMmThreadCharacteristics(priority) };
    }
    unsafe {
        let _ = opened.client.Stop();
        close(&opened);
    }
    // Out of the loop, so a message may be built now.
    if let Some(code) = lost.filter(|_| !stop.load(Ordering::Acquire)) {
        on_fault(DeviceFault {
            lost: true,
            message: if code == HRESULT(0) {
                "the device stopped asking for audio".into()
            } else {
                format!("the exclusive stream failed: {code}")
            },
        });
    }
}

unsafe fn close(opened: &Opened) {
    let _ = unsafe { CloseHandle(opened.event) };
}

/// Finds the device, settles a format it takes exclusively, and sets up
/// event-driven rendering.
unsafe fn open_client(endpoint: &str, rate: Option<u32>) -> Result<Opened> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|error| failed("no device enumerator", error))?;
        let device = if endpoint.is_empty() {
            enumerator.GetDefaultAudioEndpoint(eRender, eConsole)
        } else {
            enumerator.GetDevice(&HSTRING::from(endpoint))
        }
        .map_err(|error| failed("the device is gone", error))?;
        let client = activate(&device)?;

        let mix = client
            .GetMixFormat()
            .map_err(|error| failed("the device has no format", error))?;
        let (own_rate, channels) = ((*mix).nSamplesPerSec, (*mix).nChannels);
        CoTaskMemFree(Some(mix as *const _));

        // Only the rate asked for: a device that cannot run at it gets the
        // ordinary output instead, which says so, rather than exclusive mode
        // with a resampler nobody was told about.
        let rate = rate.unwrap_or(own_rate);
        let chosen = FORMATS.iter().find_map(|&(container, valid)| {
            let wave = wave_format(rate, channels, container, valid);
            let answer = client.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, &wave.Format, None);
            (answer == S_OK).then_some((wave, container, valid))
        });
        let Some((wave, container, valid)) = chosen else {
            return Err(Error::Output(format!(
                "the device takes no PCM format at {rate} Hz in exclusive mode"
            )));
        };

        let mut period = 0i64;
        client
            .GetDevicePeriod(Some(&mut period), None)
            .map_err(|error| failed("the device has no period", error))?;
        let client = match initialize(&client, period, &wave) {
            Ok(()) => client,
            // The period has to be a whole number of the device's own
            // blocks: ask for the size it suggests, on a fresh client.
            Err(error) if error.code() == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED => {
                let frames = client
                    .GetBufferSize()
                    .map_err(|error| failed("no buffer size", error))?;
                period = (10_000_000.0 * f64::from(frames) / f64::from(rate)).round() as i64;
                drop(client);
                let client = activate(&device)?;
                initialize(&client, period, &wave)
                    .map_err(|error| failed("exclusive mode refused", error))?;
                client
            }
            Err(error) => return Err(failed("exclusive mode refused", error)),
        };

        let event =
            CreateEventW(None, false, false, None).map_err(|error| failed("no event", error))?;
        if let Err(error) = client.SetEventHandle(event) {
            let _ = CloseHandle(event);
            return Err(failed("the event cannot be set", error));
        }
        let frames = client
            .GetBufferSize()
            .map_err(|error| failed("no buffer size", error))?;
        let render: IAudioRenderClient = client
            .GetService()
            .map_err(|error| failed("no render client", error))?;
        Ok(Opened {
            client,
            render,
            event,
            frames,
            format: Format {
                sample_rate: rate,
                channels: usize::from(channels),
                container,
                valid,
            },
        })
    }
}

unsafe fn activate(device: &IMMDevice) -> Result<IAudioClient> {
    unsafe { device.Activate(CLSCTX_ALL, None) }
        .map_err(|error| failed("the device cannot be opened", error))
}

unsafe fn initialize(
    client: &IAudioClient,
    period: i64,
    wave: &WAVEFORMATEXTENSIBLE,
) -> windows::core::Result<()> {
    // Event-driven exclusive mode: the buffer is one period long.
    unsafe {
        client.Initialize(
            AUDCLNT_SHAREMODE_EXCLUSIVE,
            AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
            period,
            period,
            &wave.Format,
            None,
        )
    }
}

/// Integer PCM at `rate`, `channels`, in `container` bits of which `valid`
/// carry audio.
fn wave_format(rate: u32, channels: u16, container: u16, valid: u16) -> WAVEFORMATEXTENSIBLE {
    let block = channels * container / 8;
    WAVEFORMATEXTENSIBLE {
        Format: WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_EXTENSIBLE as u16,
            nChannels: channels,
            nSamplesPerSec: rate,
            nAvgBytesPerSec: rate * u32::from(block),
            nBlockAlign: block,
            wBitsPerSample: container,
            cbSize: (std::mem::size_of::<WAVEFORMATEXTENSIBLE>()
                - std::mem::size_of::<WAVEFORMATEX>()) as u16,
        },
        Samples: WAVEFORMATEXTENSIBLE_0 {
            wValidBitsPerSample: valid,
        },
        dwChannelMask: match channels {
            1 => 0x4,
            2 => 0x3,
            _ => 0,
        },
        SubFormat: KSDATAFORMAT_SUBTYPE_PCM,
    }
}

/// One device buffer: the stage's samples, as the device's integers.
/// Real-time safe: no allocation, no lock, no logging.
unsafe fn fill(
    opened: &Opened,
    stage: &mut OutputStage,
    scratch: &mut [f32],
) -> std::result::Result<(), HRESULT> {
    let format = opened.format;
    let data = unsafe { opened.render.GetBuffer(opened.frames) }.map_err(|error| error.code())?;
    stage.process(scratch);
    let bytes = usize::from(format.container / 8);
    // SAFETY: WASAPI hands out `frames` whole frames of `block` bytes.
    let out = unsafe { std::slice::from_raw_parts_mut(data, scratch.len() * bytes) };
    let shift = u32::from(format.container - format.valid);
    for (target, &sample) in out.chunks_exact_mut(bytes).zip(scratch.iter()) {
        let value = (quantize(sample, format.valid) << shift).to_le_bytes();
        target.copy_from_slice(&value[..bytes]);
    }
    unsafe { opened.render.ReleaseBuffer(opened.frames, 0) }.map_err(|error| error.code())
}

/// A float sample as a `valid`-bit integer. A sample that came from an
/// integer file of at most `valid` bits comes back exactly as it was.
fn quantize(sample: f32, valid: u16) -> i32 {
    let scale = (1i64 << (valid - 1)) as f32;
    let top = ((1i64 << (valid - 1)) - 1) as f32;
    // `as` saturates, which covers the 32-bit top that f32 cannot spell.
    (sample * scale).round().clamp(-scale, top) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_samples_come_back_exactly() {
        for value in [-8_388_608i32, -1, 0, 1, 1234567, 8_388_607] {
            let sample = value as f32 / 8_388_608.0;
            assert_eq!(quantize(sample, 24), value);
            assert_eq!(quantize(sample, 32), value << 8);
        }
        for value in [-32768i32, -1, 0, 1, 32767] {
            assert_eq!(quantize(value as f32 / 32768.0, 16), value);
        }
    }

    #[test]
    fn full_scale_is_held_at_the_top() {
        assert_eq!(quantize(1.0, 16), 32767);
        assert_eq!(quantize(1.0, 24), 8_388_607);
        assert_eq!(quantize(1.0, 32), i32::MAX);
        assert_eq!(quantize(-1.5, 16), -32768);
    }
}
