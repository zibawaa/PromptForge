use std::f32::consts::PI;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};

/// Generates a subtle, crisp mechanical Braun/TE tactile micro-tone (`[-1.0, 1.0]`).
pub fn synthesize_cue_samples(cue: &str, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate.max(8_000) as f32;
    let (dur_secs, f0, f1, amp, double_tap) = match cue {
        "arm" => (0.015f32, 840.0f32, 1320.0f32, 0.085f32, false),
        "stop" => (0.015f32, 920.0f32, 540.0f32, 0.075f32, false),
        "suggest" => (0.016f32, 1480.0f32, 1760.0f32, 0.055f32, false),
        "forge" => (0.022f32, 660.0f32, 990.0f32, 0.080f32, false),
        "copy" => (0.018f32, 1620.0f32, 1980.0f32, 0.065f32, true),
        _ => (0.012f32, 1000.0f32, 1000.0f32, 0.055f32, false),
    };

    let n = (sr * dur_secs).round().max(32.0) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;

    for i in 0..n {
        let u = i as f32 / n as f32;
        let freq = f0 + (f1 - f0) * u;
        phase += 2.0 * PI * freq / sr;

        // Fast attack (first 8%) + smooth exponential decay
        let attack = (u / 0.08).min(1.0);
        let decay = (-4.5 * u).exp();
        let tap_mod = if double_tap && (0.35..0.55).contains(&u) {
            0.15
        } else {
            1.0
        };
        let harmonic = (phase * 1.5).sin() * 0.18;
        let val = ((phase.sin() + harmonic) * amp * attack * decay * tap_mod).clamp(-0.95, 0.95);
        out.push(if val.is_finite() { val } else { 0.0 });
    }
    out
}

/// Plays a subtle non-blocking hardware micro-sound via `cpal` default output device.
pub fn play_cue_async(cue: &str, enabled: bool) {
    if !enabled {
        return;
    }
    let cue_owned = cue.trim().to_lowercase();
    thread::spawn(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            play_cue_blocking(&cue_owned);
        }));
    });
}

fn play_cue_blocking(cue: &str) {
    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        return;
    };
    let Ok(supported) = device.default_output_config() else {
        return;
    };
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let out_rate = config.sample_rate.0.max(8_000);
    let channels = config.channels.max(1) as usize;

    let mono = synthesize_cue_samples(cue, out_rate);
    let state = Arc::new(Mutex::new((mono, 0usize)));
    let state_cb = state.clone();
    let err_fn = |_| {};

    let stream = match sample_format {
        SampleFormat::F32 => device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                fill_cue_buffer(data.len(), channels, &state_cb, |i, s| data[i] = s);
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            &config,
            move |data: &mut [i16], _| {
                fill_cue_buffer(data.len(), channels, &state_cb, |i, s| {
                    data[i] = (s * i16::MAX as f32).round() as i16;
                });
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_output_stream(
            &config,
            move |data: &mut [u16], _| {
                fill_cue_buffer(data.len(), channels, &state_cb, |i, s| {
                    data[i] = ((s + 1.0) * 32768.0).clamp(0.0, 65535.0).round() as u16;
                });
            },
            err_fn,
            None,
        ),
        _ => return,
    };

    let Ok(stream) = stream else {
        return;
    };
    if stream.play().is_ok() {
        thread::sleep(Duration::from_millis(55));
    }
    drop(stream);
}

fn fill_cue_buffer<F>(
    total_len: usize,
    channels: usize,
    state: &Arc<Mutex<(Vec<f32>, usize)>>,
    mut write_sample: F,
) where
    F: FnMut(usize, f32),
{
    let Ok(mut guard) = state.try_lock() else {
        for i in 0..total_len {
            write_sample(i, 0.0);
        }
        return;
    };
    let frames = total_len / channels.max(1);
    for f in 0..frames {
        let pos = guard.1;
        let sample = guard.0.get(pos).copied().unwrap_or(0.0);
        if pos < guard.0.len() {
            guard.1 += 1;
        }
        let base = f * channels;
        for ch in 0..channels {
            write_sample(base + ch, sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesizes_finite_bounded_tactile_cues() {
        for cue in ["arm", "stop", "suggest", "forge", "copy"] {
            let pcm = synthesize_cue_samples(cue, 48_000);
            assert!(pcm.len() >= 256);
            assert!(pcm.len() <= 2_400);
            assert!(pcm.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        }
    }
}
