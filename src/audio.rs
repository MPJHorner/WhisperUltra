//! Microphone capture via cpal, resampled to 16 kHz mono `i16` PCM.
//!
//! The recorder is push-to-talk: [`Recorder::start`] begins streaming into
//! an internal buffer, [`Recorder::stop`] returns the buffer and tears the
//! stream down. We deliberately keep buffers as `Vec<i16>` because that's
//! exactly what Parakeet's MLX preprocessor expects on stdin (it casts to
//! float internally).
//!
//! Resampling note: most macOS mics report 48 kHz native. We do a cheap
//! linear-interpolation downsample to 16 kHz here rather than pulling in
//! `rubato` for one filter — Parakeet is robust enough that the artefacting
//! is below the noise floor.

use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};

const TARGET_RATE: u32 = 16_000;

/// Captured-audio buffer guarded by a mutex so the cpal callback can append
/// while the GUI thread is free to call `stop()`.
type SharedBuf = Arc<Mutex<Vec<i16>>>;

pub struct Recorder {
    stream: Option<Stream>,
    buf: SharedBuf,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            stream: None,
            buf: Arc::new(Mutex::new(Vec::with_capacity(TARGET_RATE as usize * 30))),
        }
    }

    pub fn start(&mut self) -> Result<()> {
        if self.stream.is_some() {
            return Ok(()); // already recording
        }
        self.buf.lock().unwrap().clear();

        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow!("no default input device"))?;
        let config = device
            .default_input_config()
            .context("query default input config")?;
        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let format = config.sample_format();
        let stream_config: StreamConfig = config.into();

        let buf = Arc::clone(&self.buf);
        let stream = match format {
            SampleFormat::F32 => device.build_input_stream(
                &stream_config,
                move |data: &[f32], _| append_f32(&buf, data, channels, sample_rate),
                |err| tracing::error!("input stream error: {err}"),
                None,
            ),
            SampleFormat::I16 => device.build_input_stream(
                &stream_config,
                move |data: &[i16], _| append_i16(&buf, data, channels, sample_rate),
                |err| tracing::error!("input stream error: {err}"),
                None,
            ),
            SampleFormat::U16 => device.build_input_stream(
                &stream_config,
                move |data: &[u16], _| {
                    let converted: Vec<i16> = data
                        .iter()
                        .map(|s| (*s as i32 - i16::MAX as i32) as i16)
                        .collect();
                    append_i16(&buf, &converted, channels, sample_rate);
                },
                |err| tracing::error!("input stream error: {err}"),
                None,
            ),
            other => return Err(anyhow!("unsupported sample format {other:?}")),
        }
        .context("build input stream")?;

        stream.play().context("start input stream")?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn stop(&mut self) -> Vec<i16> {
        if let Some(s) = self.stream.take() {
            drop(s);
        }
        std::mem::take(&mut *self.buf.lock().unwrap())
    }
}

fn append_f32(buf: &SharedBuf, data: &[f32], channels: usize, sample_rate: u32) {
    let mono = mix_to_mono_f32(data, channels);
    let resampled = resample_linear_f32(&mono, sample_rate, TARGET_RATE);
    let mut guard = buf.lock().unwrap();
    guard.extend(
        resampled
            .iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16),
    );
}

fn append_i16(buf: &SharedBuf, data: &[i16], channels: usize, sample_rate: u32) {
    let mono_f: Vec<f32> = data
        .chunks_exact(channels)
        .map(|frame| frame.iter().map(|s| *s as f32 / 32768.0).sum::<f32>() / channels as f32)
        .collect();
    let resampled = resample_linear_f32(&mono_f, sample_rate, TARGET_RATE);
    let mut guard = buf.lock().unwrap();
    guard.extend(
        resampled
            .iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16),
    );
}

fn mix_to_mono_f32(data: &[f32], channels: usize) -> Vec<f32> {
    if channels == 1 {
        return data.to_vec();
    }
    data.chunks_exact(channels)
        .map(|frame| frame.iter().copied().sum::<f32>() / channels as f32)
        .collect()
}

/// Cheap linear-interpolation resample. Returns input unchanged when
/// `src == dst`.
fn resample_linear_f32(input: &[f32], src: u32, dst: u32) -> Vec<f32> {
    if src == dst || input.is_empty() {
        return input.to_vec();
    }
    let ratio = src as f64 / dst as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let a = input[idx];
        let b = *input.get(idx + 1).unwrap_or(&a);
        out.push(a + (b - a) * frac);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_no_op_when_rates_match() {
        let input = vec![0.1, 0.2, 0.3];
        let out = resample_linear_f32(&input, 16_000, 16_000);
        assert_eq!(out, input);
    }

    #[test]
    fn resample_halves_length_at_2x_ratio() {
        let input: Vec<f32> = (0..100).map(|i| i as f32).collect();
        let out = resample_linear_f32(&input, 32_000, 16_000);
        assert!((out.len() as i32 - 50).abs() <= 1, "got {}", out.len());
    }

    #[test]
    fn mix_to_mono_averages_channels() {
        // Stereo: [L0, R0, L1, R1]
        let stereo = vec![1.0, 0.0, 0.0, 1.0];
        let mono = mix_to_mono_f32(&stereo, 2);
        assert_eq!(mono, vec![0.5, 0.5]);
    }
}
