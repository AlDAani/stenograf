use rubato::{
    calculate_cutoff, Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType,
    WindowFunction,
};

use crate::core::error::{AppError, AppResult};
use crate::core::types::Pcm16k;

/// Small enough for prompt cancellation, large enough to amortize call overhead.
const CHUNK: usize = 1024;
/// 128 taps with Blackman-Harris keep aliasing far below what speech
/// recognition hears, at half the cost of 256.
const SINC_LEN: usize = 128;

/// Streaming mono resampler to 16 kHz; pass-through at 16 kHz. Output length
/// is exactly `round(n_in * 16000 / rate)`.
///
/// rubato 0.16's `SincFixedIn` already centres its output on the input:
/// output sample `i` sits at input time `i + 1 - ratio` output samples, under
/// one output sample (62.5 µs). Dropping `output_delay()` frames would shift
/// the PCM early by ~sinc_len/2 input samples, so nothing is dropped.
pub(super) struct MonoTo16k {
    rate: u32,
    sinc: Option<Sinc>,
}

struct Sinc {
    resampler: SincFixedIn<f32>,
    ratio: f64,
    /// Under CHUNK after each push.
    pending: Vec<f32>,
    out_buf: Vec<Vec<f32>>,
    total_in: u64,
    emitted: u64,
}

impl MonoTo16k {
    pub(super) fn new(rate: u32) -> AppResult<Self> {
        if rate == 0 {
            return Err(AppError::Decode("unknown sample rate".into()));
        }
        if rate == Pcm16k::RATE {
            return Ok(Self { rate, sinc: None });
        }
        let ratio = Pcm16k::RATE as f64 / rate as f64;
        let window = WindowFunction::BlackmanHarris2;
        let params = SincInterpolationParameters {
            sinc_len: SINC_LEN,
            f_cutoff: calculate_cutoff(SINC_LEN, window),
            // Two dot products per output sample instead of four (cubic).
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 256,
            window,
        };
        let resampler =
            SincFixedIn::<f32>::new(ratio, 1.0, params, CHUNK, 1).map_err(resample_err)?;
        let out_buf = resampler.output_buffer_allocate(true);
        Ok(Self {
            rate,
            sinc: Some(Sinc {
                resampler,
                ratio,
                pending: Vec::with_capacity(CHUNK * 2),
                out_buf,
                total_in: 0,
                emitted: 0,
            }),
        })
    }

    pub(super) fn input_rate(&self) -> u32 {
        self.rate
    }

    pub(super) fn push(&mut self, input: &[f32], out: &mut Vec<f32>) -> AppResult<()> {
        let Some(s) = self.sinc.as_mut() else {
            out.extend(input.iter().map(|&v| clamp_sample(v)));
            return Ok(());
        };
        s.total_in += input.len() as u64;
        s.pending.extend_from_slice(input);
        let mut pos = 0;
        while s.pending.len() - pos >= CHUNK {
            let (_, n) = s
                .resampler
                .process_into_buffer(&[&s.pending[pos..pos + CHUNK]], &mut s.out_buf, None)
                .map_err(resample_err)?;
            s.emit(n, out);
            pos += CHUNK;
        }
        s.pending.drain(..pos);
        Ok(())
    }

    /// Flushes the partial last chunk and the samples still inside the
    /// filter, then trims the output to the exact expected length.
    pub(super) fn finish(mut self, out: &mut Vec<f32>) -> AppResult<()> {
        let Some(s) = self.sinc.as_mut() else {
            return Ok(());
        };
        let expected = (s.total_in as f64 * s.ratio).round() as u64;
        if !s.pending.is_empty() {
            let rest = std::mem::take(&mut s.pending);
            let (_, n) = s
                .resampler
                .process_partial_into_buffer(Some(&[&rest[..]]), &mut s.out_buf, None)
                .map_err(resample_err)?;
            s.emit(n, out);
        }
        // Rarely needed: the padded partial chunk usually covers the tail.
        // Each call yields ~CHUNK * ratio frames; the bound is a safety net.
        let mut guard = 0;
        while s.emitted < expected && guard < 64 {
            let (_, n) = s
                .resampler
                .process_partial_into_buffer(None::<&[&[f32]]>, &mut s.out_buf, None)
                .map_err(resample_err)?;
            s.emit(n, out);
            guard += 1;
        }
        if s.emitted > expected {
            let extra = (s.emitted - expected) as usize;
            out.truncate(out.len().saturating_sub(extra));
            s.emitted = expected;
        }
        Ok(())
    }
}

impl Sinc {
    fn emit(&mut self, n: usize, out: &mut Vec<f32>) {
        let fresh = &self.out_buf[0][..n];
        out.extend(fresh.iter().map(|&v| clamp_sample(v)));
        self.emitted += n as u64;
    }
}

fn resample_err(e: impl std::fmt::Display) -> AppError {
    AppError::Decode(format!("resampler: {e}"))
}

#[inline]
fn clamp_sample(s: f32) -> f32 {
    if s.is_nan() {
        0.0
    } else {
        s.clamp(-1.0, 1.0)
    }
}
