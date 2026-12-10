//! Opus through libopus (SPEC §3.2): symphonia reads the OGG and WebM
//! containers but has no Opus decoder, so this one is added to its registry.

use std::ffi::c_int;
use std::sync::OnceLock;

use audiopus_sys as ffi;
use symphonia::core::audio::{
    AsGenericAudioBufferRef, AudioBuffer, AudioMut, AudioSpec, Channels, GenericAudioBufferRef,
    Position,
};
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
use symphonia::core::codecs::audio::{
    AudioCodecParameters, AudioDecoder, AudioDecoderOptions, FinalizeResult,
};
use symphonia::core::codecs::registry::{
    CodecRegistry, RegisterableAudioDecoder, SupportedAudioCodec,
};
use symphonia::core::codecs::CodecInfo;
use symphonia::core::errors::{decode_error, unsupported_error, Result};
use symphonia::core::packet::PacketRef;

/// Opus always decodes at 48 kHz.
const RATE: u32 = 48_000;
/// The longest Opus packet: 120 ms.
const MAX_FRAMES: usize = 5_760;

/// symphonia's codecs plus Opus.
pub(crate) fn codecs() -> &'static CodecRegistry {
    static CODECS: OnceLock<CodecRegistry> = OnceLock::new();
    CODECS.get_or_init(|| {
        let mut registry = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut registry);
        registry.register_audio_decoder::<OpusDecoder>();
        registry
    })
}

pub(crate) struct OpusDecoder {
    state: *mut ffi::OpusDecoder,
    channels: usize,
    gapless: bool,
    /// The encoder's pre-skip, from the OpusHead.
    delay: i64,
    /// The timestamp where playable audio starts, set by the first packet:
    /// 0 when the container already shifted timestamps back by the
    /// pre-skip (WebM), the pre-skip itself when it did not (OGG).
    origin: Option<i64>,
    params: AudioCodecParameters,
    pcm: Vec<f32>,
    buf: AudioBuffer<f32>,
}

// SAFETY: libopus decoder state has no thread affinity; it is only touched
// through `&mut self`, and `&self` methods never reach it.
unsafe impl Send for OpusDecoder {}
// SAFETY: as above, nothing reads the state through a shared reference.
unsafe impl Sync for OpusDecoder {}

impl OpusDecoder {
    fn try_new(params: &AudioCodecParameters, opts: &AudioDecoderOptions) -> Result<Self> {
        if params.codec != CODEC_ID_OPUS {
            return unsupported_error("opus: invalid codec");
        }
        let channels = params.channels.as_ref().map_or(2, Channels::count);
        // shortcut: mono and stereo only (mapping family 0, which is what
        // yt-dlp and every music encoder write); surround needs libopus's
        // multistream decoder.
        if !(1..=2).contains(&channels) {
            return unsupported_error("opus: only mono and stereo are supported");
        }
        let Some(position) = Position::from_count(channels as u32) else {
            return unsupported_error("opus: unknown channel layout");
        };
        Ok(OpusDecoder {
            state: create(channels)?,
            channels,
            gapless: opts.gapless,
            delay: pre_skip(params),
            origin: None,
            params: params.clone(),
            pcm: vec![0.0; MAX_FRAMES * channels],
            buf: AudioBuffer::new(
                AudioSpec::new(RATE, Channels::Positioned(position)),
                MAX_FRAMES,
            ),
        })
    }

    fn decode_inner(&mut self, packet: &PacketRef<'_>) -> Result<()> {
        self.buf.clear();
        let data = packet.data;
        let Ok(len) = c_int::try_from(data.len()) else {
            return decode_error("opus: packet too large");
        };
        // SAFETY: `state` is a live decoder; `pcm` holds MAX_FRAMES frames of
        // `channels` samples, which is the frame count passed.
        let frames = unsafe {
            ffi::opus_decode_float(
                self.state,
                data.as_ptr(),
                len,
                self.pcm.as_mut_ptr(),
                MAX_FRAMES as c_int,
                0,
            )
        };
        let Ok(frames) = usize::try_from(frames) else {
            return decode_error("opus: corrupt packet");
        };
        self.buf.render_uninit(Some(frames));
        for channel in 0..self.channels {
            let Some(plane) = self.buf.plane_mut(channel) else {
                return decode_error("opus: missing audio plane");
            };
            for (out, sample) in plane
                .iter_mut()
                .zip(self.pcm.iter().skip(channel).step_by(self.channels))
            {
                *out = *sample;
            }
        }
        if self.gapless {
            // shortcut: symphonia's WebM reader ignores DiscardPadding, so a
            // WebM track ends up to one frame (20 ms) late; yt-dlp writes OGG
            // whenever ffmpeg is there. Read DiscardPadding if WebM joins matter.
            // symphonia leaves the pre-skip in (OGG timestamps start at 0,
            // WebM ones before 0, neither trimmed), so frames before the
            // origin are dropped here. Counted from the timestamp, so it also
            // holds after a seek.
            let pts = packet.pts.get();
            let origin = *self
                .origin
                .get_or_insert(if pts < 0 { 0 } else { self.delay });
            let mut lead = packet.trim_start.get() as usize;
            if lead == 0 {
                lead = usize::try_from(origin.saturating_sub(pts)).unwrap_or(0);
            }
            self.buf
                .trim(lead.min(frames), packet.trim_end.get() as usize);
        }
        Ok(())
    }
}

/// The pre-skip from the OpusHead both OGG and WebM carry (RFC 7845 §5.1).
fn pre_skip(params: &AudioCodecParameters) -> i64 {
    match params.extra_data.as_deref() {
        Some([b'O', b'p', b'u', b's', b'H', b'e', b'a', b'd', _, _, low, high, ..]) => {
            i64::from(u16::from_le_bytes([*low, *high]))
        }
        _ => 0,
    }
}

fn create(channels: usize) -> Result<*mut ffi::OpusDecoder> {
    let mut error: c_int = 0;
    // SAFETY: plain constructor; the result is checked before use.
    let state = unsafe { ffi::opus_decoder_create(RATE as i32, channels as c_int, &mut error) };
    if state.is_null() || error != ffi::OPUS_OK as c_int {
        return unsupported_error("opus: the decoder cannot start");
    }
    Ok(state)
}

impl Drop for OpusDecoder {
    fn drop(&mut self) {
        // SAFETY: created by `opus_decoder_create` and dropped once.
        unsafe { ffi::opus_decoder_destroy(self.state) }
    }
}

impl AudioDecoder for OpusDecoder {
    fn reset(&mut self) {
        // A fresh decoder is a reset; failure keeps the old one, which only
        // costs a few milliseconds of overlap after a seek.
        if let Ok(state) = create(self.channels) {
            // SAFETY: the old state is replaced and never used again.
            unsafe { ffi::opus_decoder_destroy(self.state) };
            self.state = state;
        }
    }

    fn codec_info(&self) -> &CodecInfo {
        &OPUS[0].info
    }

    fn codec_params(&self) -> &AudioCodecParameters {
        &self.params
    }

    fn decode_ref(&mut self, packet: &PacketRef<'_>) -> Result<GenericAudioBufferRef<'_>> {
        if let Err(error) = self.decode_inner(packet) {
            self.buf.clear();
            return Err(error);
        }
        Ok(self.buf.as_generic_audio_buffer_ref())
    }

    fn finalize(&mut self) -> FinalizeResult {
        FinalizeResult::default()
    }

    fn last_decoded(&self) -> GenericAudioBufferRef<'_> {
        self.buf.as_generic_audio_buffer_ref()
    }
}

const OPUS: &[SupportedAudioCodec] = &[SupportedAudioCodec {
    id: CODEC_ID_OPUS,
    info: CodecInfo {
        short_name: "opus",
        long_name: "Opus",
        profiles: &[],
    },
}];

impl RegisterableAudioDecoder for OpusDecoder {
    fn try_registry_new(
        params: &AudioCodecParameters,
        opts: &AudioDecoderOptions,
    ) -> Result<Box<dyn AudioDecoder>> {
        Ok(Box::new(OpusDecoder::try_new(params, opts)?))
    }

    fn supported_codecs() -> &'static [SupportedAudioCodec] {
        OPUS
    }
}
