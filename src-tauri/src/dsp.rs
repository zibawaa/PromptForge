use std::collections::VecDeque;
use std::f32::consts::PI;

use nnnoiseless::DenoiseState;

#[derive(Debug, Clone)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn high_pass(sample_rate: f32, cutoff_hz: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let f0 = cutoff_hz.clamp(20.0, sr * 0.45);
        let w0 = 2.0 * PI * f0 / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let q = std::f32::consts::FRAC_1_SQRT_2;
        let alpha = sin_w0 / (2.0 * q);

        let a0 = 1.0 + alpha;
        let b0 = ((1.0 + cos_w0) * 0.5) / a0;
        let b1 = -(1.0 + cos_w0) / a0;
        let b2 = ((1.0 + cos_w0) * 0.5) / a0;
        let a1 = (-2.0 * cos_w0) / a0;
        let a2 = (1.0 - alpha) / a0;

        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn high_shelf(sample_rate: f32, freq_hz: f32, gain_db: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let f0 = freq_hz.clamp(200.0, sr * 0.45);
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f0 / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let slope = 0.75f32;
        let alpha = (sin_w0 * 0.5) * ((a + 1.0 / a) * (1.0 / slope - 1.0) + 2.0).max(0.01).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        let b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        let b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        let a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        let a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;

        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        if y.is_finite() {
            y
        } else {
            self.z1 = 0.0;
            self.z2 = 0.0;
            0.0
        }
    }
}

/// Real-time lock-free voice DSP processor:
/// 1) 80 Hz high-pass Butterworth biquad (removes fan hum, desk thumps, DC offset)
/// 2) Pure-Rust Xiph RNNoise recurrent neural noise suppression + neural VAD (`nnnoiseless`)
/// 3) Adaptive room noise-floor tracker + smooth downward expander gate
/// 4) Subtle vocal clarity shelf (+2.5 dB @ 2.8 kHz) + soft-knee peak limiter
pub struct VoiceNoiseSuppressor {
    sample_rate: f32,
    hpf: Biquad,
    clarity_shelf: Biquad,
    denoiser: Box<DenoiseState<'static>>,
    rn_in_buf: VecDeque<f32>,
    rn_out_buf: VecDeque<f32>,
    last_vad_prob: f32,
    noise_floor: f32,
    initialized_floor: bool,
    gate_gain: f32,
    hold_samples_left: usize,
    attack_coeff: f32,
    release_coeff: f32,
}

impl VoiceNoiseSuppressor {
    pub fn new(sample_rate: u32) -> Self {
        let sr = (sample_rate.max(8_000)) as f32;
        let attack_coeff = (-1.0 / (0.005 * sr)).exp();
        let release_coeff = (-1.0 / (0.120 * sr)).exp();
        Self {
            sample_rate: sr,
            hpf: Biquad::high_pass(sr, 80.0),
            clarity_shelf: Biquad::high_shelf(sr, 2800.0, 2.5),
            denoiser: DenoiseState::new(),
            rn_in_buf: VecDeque::with_capacity(DenoiseState::FRAME_SIZE * 2),
            rn_out_buf: VecDeque::from(vec![0.0f32; DenoiseState::FRAME_SIZE]),
            last_vad_prob: 0.0,
            noise_floor: 0.003,
            initialized_floor: false,
            gate_gain: 1.0,
            hold_samples_left: 0,
            attack_coeff,
            release_coeff,
        }
    }

    pub fn last_vad_prob(&self) -> f32 {
        self.last_vad_prob
    }

    fn run_rnnoise(&mut self, samples: &mut [f32]) {
        const RN_RATE: f64 = 48_000.0;
        let sr_f64 = self.sample_rate as f64;
        let same_rate = (sr_f64 - RN_RATE).abs() < 1.0;

        if same_rate {
            for &s in samples.iter() {
                self.rn_in_buf.push_back((s * 32767.0).clamp(-32768.0, 32767.0));
            }
            self.drain_rnnoise_frames();
            for s in samples.iter_mut() {
                let cleaned = self.rn_out_buf.pop_front().unwrap_or(0.0);
                *s = (cleaned / 32767.0).clamp(-1.0, 1.0);
            }
            return;
        }

        // Upsample chunk to 48 kHz -> run 480-sample RNNoise frames -> resample back cleanly.
        let n_48 = ((samples.len() as f64) * (RN_RATE / sr_f64)).round().max(1.0) as usize;
        let ratio_to_48 = (samples.len() as f64) / (n_48 as f64);
        for i in 0..n_48 {
            let pos = i as f64 * ratio_to_48;
            let idx = pos.floor() as usize;
            let frac = (pos - idx as f64) as f32;
            let s0 = samples.get(idx).copied().unwrap_or(0.0);
            let s1 = samples.get(idx + 1).copied().unwrap_or(s0);
            let interp = s0 + (s1 - s0) * frac;
            self.rn_in_buf.push_back((interp * 32767.0).clamp(-32768.0, 32767.0));
        }
        self.drain_rnnoise_frames();

        let mut cleaned_48 = Vec::with_capacity(n_48);
        for _ in 0..n_48 {
            let v = self.rn_out_buf.pop_front().unwrap_or(0.0);
            cleaned_48.push((v / 32767.0).clamp(-1.0, 1.0));
        }

        let ratio_back = (n_48 as f64) / (samples.len().max(1) as f64);
        for (i, out_s) in samples.iter_mut().enumerate() {
            let pos = i as f64 * ratio_back;
            let idx = pos.floor() as usize;
            let frac = (pos - idx as f64) as f32;
            let s0 = cleaned_48.get(idx).copied().unwrap_or(0.0);
            let s1 = cleaned_48.get(idx + 1).copied().unwrap_or(s0);
            *out_s = s0 + (s1 - s0) * frac;
        }
    }

    fn drain_rnnoise_frames(&mut self) {
        let mut in_frame = [0.0f32; DenoiseState::FRAME_SIZE];
        let mut out_frame = [0.0f32; DenoiseState::FRAME_SIZE];
        while self.rn_in_buf.len() >= DenoiseState::FRAME_SIZE {
            for slot in &mut in_frame {
                *slot = self.rn_in_buf.pop_front().unwrap_or(0.0);
            }
            let vad = self.denoiser.process_frame(&mut out_frame, &in_frame);
            self.last_vad_prob = self.last_vad_prob * 0.55 + vad.clamp(0.0, 1.0) * 0.45;
            for &v in &out_frame {
                self.rn_out_buf.push_back(if v.is_finite() { v } else { 0.0 });
            }
        }
    }

    pub fn process_chunk(&mut self, samples: &mut [f32]) {
        if samples.is_empty() {
            return;
        }

        // 1) Strip sub-80 Hz hum/DC first so rumble never falsely opens the gate or skews RNNoise
        for s in samples.iter_mut() {
            *s = self.hpf.process(*s);
        }

        // 2) Pure-Rust Xiph RNNoise recurrent neural noise suppressor + neural VAD probability
        self.run_rnnoise(samples);

        let sq_sum: f32 = samples.iter().map(|&s| s * s).sum();
        let chunk_rms = (sq_sum / samples.len() as f32).sqrt();

        // 3) Update adaptive background room noise floor
        if !self.initialized_floor {
            self.noise_floor = chunk_rms.clamp(0.0005, 0.02);
            self.initialized_floor = true;
        } else if chunk_rms < self.noise_floor * 1.45 {
            self.noise_floor = (self.noise_floor * 0.88 + chunk_rms * 0.12).clamp(0.0004, 0.025);
        } else {
            self.noise_floor = (self.noise_floor * 0.999 + chunk_rms * 0.001).clamp(0.0004, 0.025);
        }

        // 4) Smooth downward expander gated by both energy threshold and RNNoise neural VAD
        let open_threshold = (self.noise_floor * 2.6).max(0.006);
        let neural_active = chunk_rms >= open_threshold || self.last_vad_prob >= 0.62;
        let target_gain = if neural_active && chunk_rms >= 0.004 {
            self.hold_samples_left = (0.090 * self.sample_rate) as usize;
            1.0
        } else if self.hold_samples_left > 0 {
            self.hold_samples_left = self.hold_samples_left.saturating_sub(samples.len());
            1.0
        } else {
            let ratio = (chunk_rms / open_threshold).clamp(0.0, 1.0);
            (0.08 + 0.92 * ratio * ratio).clamp(0.08, 1.0)
        };

        // 5) Apply smoothed gate gain + vocal clarity shelf + soft limiter
        for s in samples.iter_mut() {
            let coeff = if target_gain > self.gate_gain {
                self.attack_coeff
            } else {
                self.release_coeff
            };
            self.gate_gain = coeff * self.gate_gain + (1.0 - coeff) * target_gain;

            let gated = *s * self.gate_gain;
            let clarified = self.clarity_shelf.process(gated);
            *s = soft_limit(clarified);
        }
    }
}

#[inline]
fn soft_limit(x: f32) -> f32 {
    let abs = x.abs();
    if abs <= 0.88 {
        x
    } else {
        let sign = x.signum();
        let excess = (abs - 0.88) / 0.11;
        sign * (0.88 + 0.11 * excess.tanh())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attenuates_low_frequency_hum_and_passes_clean_speech() {
        let sr = 48_000u32;
        let mut dsp = VoiceNoiseSuppressor::new(sr);

        // 40 Hz low-frequency fan/desk hum should be strongly attenuated by 80 Hz HPF
        let mut hum: Vec<f32> = (0..4800)
            .map(|i| (2.0 * PI * 40.0 * (i as f32 / sr as f32)).sin() * 0.4)
            .collect();
        let raw_hum_rms = (hum.iter().map(|s| s * s).sum::<f32>() / hum.len() as f32).sqrt();
        dsp.process_chunk(&mut hum);
        // Check steady-state second half after filter settles
        let tail = &hum[2400..];
        let proc_hum_rms = (tail.iter().map(|s| s * s).sum::<f32>() / tail.len() as f32).sqrt();
        assert!(proc_hum_rms < raw_hum_rms * 0.35);

        // Quiet steady noise floor followed by loud 1 kHz vocal tone
        let mut dsp2 = VoiceNoiseSuppressor::new(sr);
        let mut quiet_noise: Vec<f32> = (0..4800)
            .map(|i| ((i as f32 * 0.37).sin()) * 0.002)
            .collect();
        for _ in 0..8 {
            let mut chunk = quiet_noise.clone();
            dsp2.process_chunk(&mut chunk);
            quiet_noise = chunk;
        }
        let gated_rms =
            (quiet_noise.iter().map(|s| s * s).sum::<f32>() / quiet_noise.len() as f32).sqrt();
        assert!(gated_rms < 0.001);

        let mut speech: Vec<f32> = (0..4800)
            .map(|i| {
                let t = i as f32 / sr as f32;
                (2.0 * PI * 220.0 * t).sin() * 0.25
                    + (2.0 * PI * 440.0 * t).sin() * 0.20
                    + (2.0 * PI * 880.0 * t).sin() * 0.15
            })
            .collect();
        dsp2.process_chunk(&mut speech);
        let speech_rms =
            (speech[2400..].iter().map(|s| s * s).sum::<f32>() / 2400.0).sqrt();
        assert!(speech_rms > 0.10, "speech_rms too low: {speech_rms}");
        assert!(dsp2.last_vad_prob() >= 0.0 && dsp2.last_vad_prob() <= 1.0);
        assert!(speech.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    #[test]
    fn resamples_non_48k_chunks_through_rnnoise_cleanly() {
        let sr = 44_100u32;
        let mut dsp = VoiceNoiseSuppressor::new(sr);
        let mut voiced: Vec<f32> = (0..4410)
            .map(|i| {
                let t = i as f32 / sr as f32;
                (2.0 * PI * 180.0 * t).sin() * 0.3 + (2.0 * PI * 540.0 * t).sin() * 0.2
            })
            .collect();
        dsp.process_chunk(&mut voiced);
        assert_eq!(voiced.len(), 4410);
        assert!(voiced.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }
}
