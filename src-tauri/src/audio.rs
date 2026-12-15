use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use tauri::{AppHandle, Emitter};

use crate::dsp::VoiceNoiseSuppressor;
use crate::models::AudioLevelEvent;

const TARGET_SAMPLE_RATE: u32 = 16_000;

pub struct CapturedAudio {
    pub samples_16khz: Vec<f32>,
    pub wav_bytes: Vec<u8>,
    pub duration_secs: f32,
}

enum AudioCommand {
    Start {
        device_name: Option<String>,
        app_handle: AppHandle,
        reply: mpsc::Sender<Result<(), String>>,
    },
    Stop {
        reply: mpsc::Sender<Result<CapturedAudio, String>>,
    },
    StartPreview {
        device_name: Option<String>,
        app_handle: AppHandle,
        reply: mpsc::Sender<Result<(), String>>,
    },
    StopPreview {
        reply: mpsc::Sender<Result<(), String>>,
    },
    Snapshot {
        reply: mpsc::Sender<Option<Vec<f32>>>,
    },
}

pub struct AudioRecorder {
    tx: Mutex<mpsc::Sender<AudioCommand>>,
    monitor_enabled: Arc<AtomicBool>,
    monitor_gain_bits: Arc<AtomicU32>,
    noise_suppression_enabled: Arc<AtomicBool>,
    vad_enabled: Arc<AtomicBool>,
    vad_silence_ms: Arc<AtomicU32>,
}

struct ActiveSession {
    _stream: Stream,
    _monitor_stream: Option<Stream>,
    samples: Arc<Mutex<Vec<f32>>>,
    sample_rate: u32,
    latest_rms_bits: Arc<AtomicU32>,
    latest_vad_bits: Arc<AtomicU32>,
    started_at: Instant,
    app_handle: AppHandle,
    active_flag: Arc<AtomicBool>,
    is_preview: bool,
    speech_detected: bool,
    speech_above_count: u8,
    last_speech_at: Instant,
    vad_fired: bool,
}

impl AudioRecorder {
    pub fn new(
        monitor_enabled: bool,
        monitor_volume: f32,
        noise_suppression_enabled: bool,
        vad_enabled: bool,
        vad_silence_ms: u32,
    ) -> Self {
        let mon_enabled = Arc::new(AtomicBool::new(monitor_enabled));
        let mon_gain = Arc::new(AtomicU32::new(monitor_volume.clamp(0.0, 1.5).to_bits()));
        let ns_enabled = Arc::new(AtomicBool::new(noise_suppression_enabled));
        let vad_flag = Arc::new(AtomicBool::new(vad_enabled));
        let vad_ms = Arc::new(AtomicU32::new(vad_silence_ms.clamp(900, 6000)));

        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let worker_enabled = mon_enabled.clone();
        let worker_gain = mon_gain.clone();
        let worker_ns = ns_enabled.clone();
        let worker_vad = vad_flag.clone();
        let worker_vad_ms = vad_ms.clone();
        thread::spawn(move || {
            audio_worker_loop(
                rx,
                worker_enabled,
                worker_gain,
                worker_ns,
                worker_vad,
                worker_vad_ms,
            )
        });

        Self {
            tx: Mutex::new(tx),
            monitor_enabled: mon_enabled,
            monitor_gain_bits: mon_gain,
            noise_suppression_enabled: ns_enabled,
            vad_enabled: vad_flag,
            vad_silence_ms: vad_ms,
        }
    }

    pub fn set_vad_config(&self, enabled: bool, silence_ms: u32) {
        self.vad_enabled.store(enabled, Ordering::Relaxed);
        self.vad_silence_ms
            .store(silence_ms.clamp(900, 6000), Ordering::Relaxed);
    }

    pub fn set_monitor_config(&self, enabled: bool, volume: f32) {
        self.monitor_enabled.store(enabled, Ordering::Relaxed);
        self.monitor_gain_bits
            .store(volume.clamp(0.0, 1.5).to_bits(), Ordering::Relaxed);
    }

    pub fn set_noise_suppression(&self, enabled: bool) {
        self.noise_suppression_enabled
            .store(enabled, Ordering::Relaxed);
    }

    pub fn snapshot_pcm_16khz(&self) -> Option<Vec<f32>> {
        let (reply_tx, reply_rx) = mpsc::channel();
        {
            let guard = self.tx.lock().ok()?;
            guard.send(AudioCommand::Snapshot { reply: reply_tx }).ok()?;
        }
        reply_rx.recv().ok().flatten()
    }

    pub fn start(&self, device_name: Option<String>, app_handle: AppHandle) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        {
            let guard = self
                .tx
                .lock()
                .map_err(|_| "Audio recorder lock poisoned".to_string())?;
            guard
                .send(AudioCommand::Start {
                    device_name,
                    app_handle,
                    reply: reply_tx,
                })
                .map_err(|e| format!("Audio worker unavailable: {e}"))?;
        }
        reply_rx
            .recv()
            .map_err(|e| format!("Audio start response failed: {e}"))?
    }

    pub fn stop(&self) -> Result<CapturedAudio, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        {
            let guard = self
                .tx
                .lock()
                .map_err(|_| "Audio recorder lock poisoned".to_string())?;
            guard
                .send(AudioCommand::Stop { reply: reply_tx })
                .map_err(|e| format!("Audio worker unavailable: {e}"))?;
        }
        reply_rx
            .recv()
            .map_err(|e| format!("Audio stop response failed: {e}"))?
    }

    pub fn start_preview(
        &self,
        device_name: Option<String>,
        app_handle: AppHandle,
    ) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        {
            let guard = self
                .tx
                .lock()
                .map_err(|_| "Audio recorder lock poisoned".to_string())?;
            guard
                .send(AudioCommand::StartPreview {
                    device_name,
                    app_handle,
                    reply: reply_tx,
                })
                .map_err(|e| format!("Audio worker unavailable: {e}"))?;
        }
        reply_rx
            .recv()
            .map_err(|e| format!("Audio preview start response failed: {e}"))?
    }

    pub fn stop_preview(&self) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        {
            let guard = self
                .tx
                .lock()
                .map_err(|_| "Audio recorder lock poisoned".to_string())?;
            guard
                .send(AudioCommand::StopPreview { reply: reply_tx })
                .map_err(|e| format!("Audio worker unavailable: {e}"))?;
        }
        reply_rx
            .recv()
            .map_err(|e| format!("Audio preview stop response failed: {e}"))?
    }
}

pub fn list_input_devices() -> Result<Vec<String>, String> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|e| format!("Failed to enumerate audio input devices: {e}"))?;
    let mut names = Vec::new();
    for dev in devices {
        if let Ok(name) = dev.name() {
            names.push(name);
        }
    }
    Ok(names)
}

fn stop_active_session(active: ActiveSession) {
    active.active_flag.store(false, Ordering::Relaxed);
    drop(active._stream);
    drop(active._monitor_stream);
}

fn start_capture_session_safe(
    device_name: Option<String>,
    app_handle: AppHandle,
    is_preview: bool,
    monitor_enabled: Arc<AtomicBool>,
    monitor_gain_bits: Arc<AtomicU32>,
    noise_suppression_enabled: Arc<AtomicBool>,
) -> Result<ActiveSession, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        start_capture_session(
            device_name,
            app_handle,
            is_preview,
            monitor_enabled,
            monitor_gain_bits,
            noise_suppression_enabled,
        )
    })) {
        Ok(res) => res,
        Err(_) => Err(
            "Audio driver panicked while opening stream. Try selecting another microphone."
                .to_string(),
        ),
    }
}

fn audio_worker_loop(
    rx: mpsc::Receiver<AudioCommand>,
    monitor_enabled: Arc<AtomicBool>,
    monitor_gain_bits: Arc<AtomicU32>,
    noise_suppression_enabled: Arc<AtomicBool>,
    vad_enabled: Arc<AtomicBool>,
    vad_silence_ms: Arc<AtomicU32>,
) {
    let mut session: Option<ActiveSession> = None;

    loop {
        let cmd_result = if session.is_some() {
            match rx.recv_timeout(Duration::from_millis(35)) {
                Ok(cmd) => Some(cmd),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(ref mut active) = session {
                        let rms = f32::from_bits(active.latest_rms_bits.load(Ordering::Relaxed));
                        let level = (rms * 5.5).clamp(0.0, 1.0);
                        let elapsed_secs = active.started_at.elapsed().as_secs_f32();
                        let _ = active.app_handle.emit(
                            "audio-level",
                            AudioLevelEvent {
                                level,
                                elapsed_secs,
                            },
                        );

                        if !active.is_preview && vad_enabled.load(Ordering::Relaxed) {
                            let vad_prob =
                                f32::from_bits(active.latest_vad_bits.load(Ordering::Relaxed));
                            let ns_on = noise_suppression_enabled.load(Ordering::Relaxed);
                            let is_voiced = rms >= 0.012
                                && (!ns_on || vad_prob >= 0.38 || rms >= 0.032);
                            if is_voiced {
                                active.speech_above_count =
                                    active.speech_above_count.saturating_add(1);
                                if active.speech_above_count >= 3 {
                                    active.speech_detected = true;
                                    active.last_speech_at = Instant::now();
                                } else if active.speech_detected {
                                    active.last_speech_at = Instant::now();
                                }
                            } else {
                                active.speech_above_count = 0;
                            }

                            if active.speech_detected && !active.vad_fired {
                                let silence_ms =
                                    vad_silence_ms.load(Ordering::Relaxed).clamp(900, 6000) as u64;
                                if active.last_speech_at.elapsed()
                                    >= Duration::from_millis(silence_ms)
                                {
                                    active.vad_fired = true;
                                    let _ = active.app_handle.emit("vad-auto-stop", ());
                                }
                            }
                        }
                    }
                    continue;
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(cmd) => Some(cmd),
                Err(_) => break,
            }
        };

        let Some(cmd) = cmd_result else {
            continue;
        };

        match cmd {
            AudioCommand::Start {
                device_name,
                app_handle,
                reply,
            } => {
                if let Some(prev) = session.take() {
                    stop_active_session(prev);
                }

                let res = start_capture_session_safe(
                    device_name,
                    app_handle,
                    false,
                    monitor_enabled.clone(),
                    monitor_gain_bits.clone(),
                    noise_suppression_enabled.clone(),
                );
                match res {
                    Ok(new_session) => {
                        session = Some(new_session);
                        let _ = reply.send(Ok(()));
                    }
                    Err(err) => {
                        let _ = reply.send(Err(err));
                    }
                }
            }
            AudioCommand::StartPreview {
                device_name,
                app_handle,
                reply,
            } => {
                if let Some(prev) = session.take() {
                    stop_active_session(prev);
                }

                let res = start_capture_session_safe(
                    device_name,
                    app_handle,
                    true,
                    monitor_enabled.clone(),
                    monitor_gain_bits.clone(),
                    noise_suppression_enabled.clone(),
                );
                match res {
                    Ok(new_session) => {
                        if new_session._monitor_stream.is_none() {
                            stop_active_session(new_session);
                            let _ = reply.send(Err(
                                "No audio output speaker/headphone device available for monitoring."
                                    .to_string(),
                            ));
                        } else {
                            session = Some(new_session);
                            let _ = reply.send(Ok(()));
                        }
                    }
                    Err(err) => {
                        let _ = reply.send(Err(err));
                    }
                }
            }
            AudioCommand::StopPreview { reply } => {
                if let Some(active) = session.take() {
                    if active.is_preview {
                        stop_active_session(active);
                    } else {
                        // Put real recording back if StopPreview was called during recording
                        session = Some(active);
                    }
                }
                let _ = reply.send(Ok(()));
            }
            AudioCommand::Snapshot { reply } => {
                let snap = if let Some(ref active) = session {
                    if active.is_preview {
                        None
                    } else if let Ok(guard) = active.samples.try_lock() {
                        let min_samples = (active.sample_rate as usize * 9) / 20; // >= 0.45s
                        if guard.len() < min_samples {
                            None
                        } else {
                            // Keep latest 28 seconds so Whisper processes inside a single 30s window
                            let max_window = active.sample_rate as usize * 28;
                            let start = guard.len().saturating_sub(max_window);
                            Some(resample_chunk_linear(
                                &guard[start..],
                                active.sample_rate,
                                TARGET_SAMPLE_RATE,
                            ))
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };
                let _ = reply.send(snap);
            }
            AudioCommand::Stop { reply } => {
                let Some(active) = session.take() else {
                    let _ = reply.send(Err("No active microphone recording.".to_string()));
                    continue;
                };

                if active.is_preview {
                    stop_active_session(active);
                    let _ = reply.send(Err("No active microphone recording.".to_string()));
                    continue;
                }

                let sample_rate = active.sample_rate;
                let samples_arc = active.samples.clone();
                stop_active_session(active);

                let captured = {
                    let guard = samples_arc
                        .lock()
                        .map_err(|_| "Failed to lock audio sample buffer".to_string());
                    guard.and_then(|mono| {
                        if mono.is_empty() {
                            return Err("Captured audio buffer was empty.".to_string());
                        }
                        let duration_secs = mono.len() as f32 / sample_rate.max(1) as f32;
                        if duration_secs < 0.25 {
                            return Err(
                                "Recording was too short (<0.25s). Hold or speak a little longer."
                                    .to_string(),
                            );
                        }
                        let samples_16khz = resample_to_16khz_mono(&mono, sample_rate, 1)?;
                        let wav_bytes = encode_pcm16_wav(&samples_16khz)?;
                        Ok(CapturedAudio {
                            samples_16khz,
                            wav_bytes,
                            duration_secs,
                        })
                    })
                };

                let _ = reply.send(captured);
            }
        }
    }
}

struct MonitorOutputHandle {
    stream: Stream,
    sample_rate: u32,
    queue: Arc<Mutex<VecDeque<f32>>>,
    max_queue_samples: usize,
}

fn try_open_monitor_output(
    is_preview: bool,
    monitor_enabled: Arc<AtomicBool>,
    monitor_gain_bits: Arc<AtomicU32>,
    active_flag: Arc<AtomicBool>,
) -> Option<MonitorOutputHandle> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        try_open_monitor_output_inner(
            is_preview,
            monitor_enabled,
            monitor_gain_bits,
            active_flag,
        )
    })) {
        Ok(handle) => handle,
        Err(_) => {
            eprintln!("Audio monitor output stream panicked while opening; continuing without monitoring.");
            None
        }
    }
}

fn try_open_monitor_output_inner(
    is_preview: bool,
    monitor_enabled: Arc<AtomicBool>,
    monitor_gain_bits: Arc<AtomicU32>,
    active_flag: Arc<AtomicBool>,
) -> Option<MonitorOutputHandle> {
    let host = cpal::default_host();
    let out_device = host.default_output_device()?;
    let supported = out_device.default_output_config().ok()?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let out_rate = config.sample_rate.0.max(8_000);
    let out_channels = config.channels.max(1) as usize;

    // Cap monitor ring buffer to ~80ms to keep loopback tight and low-latency
    let max_queue_samples = ((out_rate as usize) / 12).max(1024);
    let queue = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(
        max_queue_samples,
    )));
    let q_cb = queue.clone();

    let err_fn = |err| {
        eprintln!("Audio monitor output stream error: {err}");
    };

    let stream = match sample_format {
        SampleFormat::F32 => out_device.build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                fill_monitor_output(
                    data.len(),
                    out_channels,
                    &q_cb,
                    is_preview,
                    &monitor_enabled,
                    &monitor_gain_bits,
                    &active_flag,
                    |idx, s| data[idx] = s,
                );
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => out_device.build_output_stream(
            &config,
            move |data: &mut [i16], _| {
                fill_monitor_output(
                    data.len(),
                    out_channels,
                    &q_cb,
                    is_preview,
                    &monitor_enabled,
                    &monitor_gain_bits,
                    &active_flag,
                    |idx, s| data[idx] = (s * i16::MAX as f32).round() as i16,
                );
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => out_device.build_output_stream(
            &config,
            move |data: &mut [u16], _| {
                fill_monitor_output(
                    data.len(),
                    out_channels,
                    &q_cb,
                    is_preview,
                    &monitor_enabled,
                    &monitor_gain_bits,
                    &active_flag,
                    |idx, s| data[idx] = ((s + 1.0) * 32768.0).clamp(0.0, 65535.0).round() as u16,
                );
            },
            err_fn,
            None,
        ),
        other => {
            eprintln!("Unsupported output format for mic monitoring: {other:?}");
            return None;
        }
    }
    .ok()?;

    if let Err(err) = stream.play() {
        eprintln!("Failed starting mic monitor output stream: {err}");
        return None;
    }

    Some(MonitorOutputHandle {
        stream,
        sample_rate: out_rate,
        queue,
        max_queue_samples,
    })
}

#[allow(clippy::too_many_arguments)]
fn fill_monitor_output<F>(
    total_len: usize,
    channels: usize,
    queue: &Arc<Mutex<VecDeque<f32>>>,
    is_preview: bool,
    monitor_enabled: &Arc<AtomicBool>,
    monitor_gain_bits: &Arc<AtomicU32>,
    active_flag: &Arc<AtomicBool>,
    mut write_sample: F,
) where
    F: FnMut(usize, f32),
{
    let active = active_flag.load(Ordering::Relaxed);
    let enabled = is_preview || monitor_enabled.load(Ordering::Relaxed);
    let gain = f32::from_bits(monitor_gain_bits.load(Ordering::Relaxed)).clamp(0.0, 1.5);

    if !active || !enabled || gain <= 0.001 {
        if let Ok(mut q) = queue.try_lock() {
            q.clear();
        }
        for i in 0..total_len {
            write_sample(i, 0.0);
        }
        return;
    }

    let frames = total_len / channels;
    if let Ok(mut q) = queue.try_lock() {
        for f in 0..frames {
            let sample = (q.pop_front().unwrap_or(0.0) * gain).clamp(-1.0, 1.0);
            let base = f * channels;
            for ch in 0..channels {
                write_sample(base + ch, sample);
            }
        }
    } else {
        for i in 0..total_len {
            write_sample(i, 0.0);
        }
    }
}

fn start_capture_session(
    device_name: Option<String>,
    app_handle: AppHandle,
    is_preview: bool,
    monitor_enabled: Arc<AtomicBool>,
    monitor_gain_bits: Arc<AtomicU32>,
    noise_suppression_enabled: Arc<AtomicBool>,
) -> Result<ActiveSession, String> {
    let host = cpal::default_host();

    let device = if let Some(target_name) = device_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        host.input_devices()
            .map_err(|e| format!("Failed to list input devices: {e}"))?
            .find(|d| d.name().map(|n| n == target_name).unwrap_or(false))
            .ok_or_else(|| format!("Selected microphone '{target_name}' was not found."))?
    } else {
        host.default_input_device().ok_or_else(|| {
            "No default microphone input device found on this system.".to_string()
        })?
    };

    let supported = device
        .default_input_config()
        .map_err(|e| format!("Failed to inspect microphone audio config: {e}"))?;

    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let sample_rate = config.sample_rate.0.max(8_000);
    let channels = config.channels.max(1) as usize;

    let samples = Arc::new(Mutex::new(Vec::<f32>::with_capacity(
        if is_preview { 0 } else { sample_rate as usize * 15 },
    )));
    let latest_rms_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let latest_vad_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
    let active_flag = Arc::new(AtomicBool::new(true));

    let monitor_handle = try_open_monitor_output(
        is_preview,
        monitor_enabled.clone(),
        monitor_gain_bits,
        active_flag.clone(),
    );

    let (monitor_stream, monitor_queue, monitor_rate, max_monitor_q) = match monitor_handle {
        Some(h) => (
            Some(h.stream),
            Some(h.queue),
            h.sample_rate,
            h.max_queue_samples,
        ),
        None => (None, None, sample_rate, 0),
    };

    let samples_cb = samples.clone();
    let rms_cb = latest_rms_bits.clone();
    let vad_cb = latest_vad_bits.clone();
    let flag_cb = active_flag.clone();
    let mon_flag_cb = monitor_enabled;
    let mon_q_cb = monitor_queue;
    let ns_flag_cb = noise_suppression_enabled;

    let err_fn = |err| {
        eprintln!("Audio input stream error: {err}");
    };

    let stream = match sample_format {
        SampleFormat::F32 => {
            let mut suppressor = VoiceNoiseSuppressor::new(sample_rate);
            device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    push_mono_samples(
                        data.iter().copied(),
                        channels,
                        sample_rate,
                        is_preview,
                        &samples_cb,
                        &rms_cb,
                        &vad_cb,
                        &flag_cb,
                        &mon_flag_cb,
                        &mon_q_cb,
                        monitor_rate,
                        max_monitor_q,
                        &ns_flag_cb,
                        &mut suppressor,
                    );
                },
                err_fn,
                None,
            )
        }
        SampleFormat::I16 => {
            let mut suppressor = VoiceNoiseSuppressor::new(sample_rate);
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    push_mono_samples(
                        data.iter().map(|&s| s as f32 / i16::MAX as f32),
                        channels,
                        sample_rate,
                        is_preview,
                        &samples_cb,
                        &rms_cb,
                        &vad_cb,
                        &flag_cb,
                        &mon_flag_cb,
                        &mon_q_cb,
                        monitor_rate,
                        max_monitor_q,
                        &ns_flag_cb,
                        &mut suppressor,
                    );
                },
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let mut suppressor = VoiceNoiseSuppressor::new(sample_rate);
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    push_mono_samples(
                        data.iter().map(|&s| (s as f32 / 32768.0) - 1.0),
                        channels,
                        sample_rate,
                        is_preview,
                        &samples_cb,
                        &rms_cb,
                        &vad_cb,
                        &flag_cb,
                        &mon_flag_cb,
                        &mon_q_cb,
                        monitor_rate,
                        max_monitor_q,
                        &ns_flag_cb,
                        &mut suppressor,
                    );
                },
                err_fn,
                None,
            )
        }
        other => {
            return Err(format!("Unsupported microphone sample format: {other:?}"));
        }
    }
    .map_err(|e| format!("Failed to open microphone stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start microphone capture: {e}"))?;

    Ok(ActiveSession {
        _stream: stream,
        _monitor_stream: monitor_stream,
        samples,
        sample_rate,
        latest_rms_bits,
        latest_vad_bits,
        started_at: Instant::now(),
        app_handle,
        active_flag,
        is_preview,
        speech_detected: false,
        speech_above_count: 0,
        last_speech_at: Instant::now(),
        vad_fired: false,
    })
}

#[allow(clippy::too_many_arguments)]
fn push_mono_samples<I>(
    iter: I,
    channels: usize,
    input_rate: u32,
    is_preview: bool,
    samples_buf: &Arc<Mutex<Vec<f32>>>,
    latest_rms_bits: &Arc<AtomicU32>,
    latest_vad_bits: &Arc<AtomicU32>,
    active_flag: &Arc<AtomicBool>,
    monitor_enabled: &Arc<AtomicBool>,
    monitor_queue: &Option<Arc<Mutex<VecDeque<f32>>>>,
    monitor_rate: u32,
    max_monitor_queue: usize,
    noise_suppression_enabled: &Arc<AtomicBool>,
    suppressor: &mut VoiceNoiseSuppressor,
) where
    I: Iterator<Item = f32>,
{
    if !active_flag.load(Ordering::Relaxed) {
        return;
    }

    let mut mono_chunk = Vec::new();
    let mut acc = 0.0f32;
    let mut count = 0usize;

    for sample in iter {
        acc += sample;
        count += 1;
        if count == channels {
            let m = (acc / channels as f32).clamp(-1.0, 1.0);
            mono_chunk.push(m);
            acc = 0.0;
            count = 0;
        }
    }

    if mono_chunk.is_empty() {
        return;
    }

    if noise_suppression_enabled.load(Ordering::Relaxed) {
        suppressor.process_chunk(&mut mono_chunk);
        latest_vad_bits.store(suppressor.last_vad_prob().to_bits(), Ordering::Relaxed);
    } else {
        latest_vad_bits.store(1.0f32.to_bits(), Ordering::Relaxed);
    }

    let sq_sum: f32 = mono_chunk.iter().map(|&s| s * s).sum();
    let rms = (sq_sum / mono_chunk.len() as f32).sqrt();
    latest_rms_bits.store(rms.to_bits(), Ordering::Relaxed);

    if !is_preview {
        if let Ok(mut guard) = samples_buf.lock() {
            guard.extend_from_slice(&mono_chunk);
        }
    }

    if is_preview || monitor_enabled.load(Ordering::Relaxed) {
        if let Some(ref mq) = monitor_queue {
            let to_push = resample_chunk_linear(&mono_chunk, input_rate, monitor_rate);
            if let Ok(mut q) = mq.try_lock() {
                for s in to_push {
                    if q.len() >= max_monitor_queue {
                        q.pop_front();
                    }
                    q.push_back(s);
                }
            }
        }
    }
}

/// Linear-interpolation resampler for mono PCM chunks across arbitrary sample rates.
pub fn resample_chunk_linear(input: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if input.is_empty() || src_rate == 0 || dst_rate == 0 || src_rate == dst_rate {
        return input.to_vec();
    }

    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((input.len() as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = (src_pos - idx as f64) as f32;
        let s0 = input.get(idx).copied().unwrap_or(0.0);
        let s1 = input.get(idx + 1).copied().unwrap_or(s0);
        out.push(s0 + (s1 - s0) * frac);
    }
    out
}

/// Downmixes interleaved samples to mono (if `channels > 1`) and resamples to 16 kHz via linear
/// interpolation.
pub fn resample_to_16khz_mono(
    samples: &[f32],
    src_rate: u32,
    channels: u16,
) -> Result<Vec<f32>, String> {
    if samples.is_empty() {
        return Err("Cannot encode empty audio sample slice.".to_string());
    }
    if src_rate == 0 {
        return Err("Source sample rate must be greater than zero.".to_string());
    }
    let ch = channels.max(1) as usize;

    let mono: Vec<f32> = if ch == 1 {
        samples.to_vec()
    } else {
        samples
            .chunks_exact(ch)
            .map(|frame| frame.iter().sum::<f32>() / ch as f32)
            .collect()
    };

    if mono.is_empty() {
        return Err("No complete audio frames found.".to_string());
    }

    Ok(resample_chunk_linear(&mono, src_rate, TARGET_SAMPLE_RATE))
}

/// Encodes already-resampled 16 kHz mono float PCM into a 16-bit PCM WAV byte buffer.
pub fn encode_pcm16_wav(samples_16khz: &[f32]) -> Result<Vec<u8>, String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: TARGET_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)
            .map_err(|e| format!("Failed to initialize WAV writer: {e}"))?;
        for &s in samples_16khz {
            let quantized = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
            writer
                .write_sample(quantized)
                .map_err(|e| format!("Failed writing WAV sample: {e}"))?;
        }
        writer
            .finalize()
            .map_err(|e| format!("Failed finalizing WAV buffer: {e}"))?;
    }

    Ok(cursor.into_inner())
}

/// Downmixes interleaved samples to mono (if `channels > 1`), resamples to 16 kHz via linear
/// interpolation, and encodes a valid 16-bit PCM WAV byte buffer.
#[allow(dead_code)]
pub fn encode_wav_16khz_mono(
    samples: &[f32],
    src_rate: u32,
    channels: u16,
) -> Result<Vec<u8>, String> {
    let resampled = resample_to_16khz_mono(samples, src_rate, channels)?;
    encode_pcm16_wav(&resampled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn encodes_48khz_stereo_to_16khz_mono_wav() {
        let src_rate = 48_000u32;
        let duration_secs = 1.0f32;
        let frames = (src_rate as f32 * duration_secs) as usize;
        let mut interleaved = Vec::with_capacity(frames * 2);

        for i in 0..frames {
            let t = i as f32 / src_rate as f32;
            let val = (2.0 * PI * 440.0 * t).sin() * 0.5;
            interleaved.push(val);
            interleaved.push(val);
        }

        let wav = encode_wav_16khz_mono(&interleaved, src_rate, 2).expect("WAV encoding succeeds");
        assert!(wav.starts_with(b"RIFF"));

        let reader = hound::WavReader::new(Cursor::new(wav)).expect("Valid WAV header");
        let spec = reader.spec();
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.sample_rate, 16_000);
        assert_eq!(spec.bits_per_sample, 16);

        let sample_count = reader.len();
        assert!((15_900..=16_100).contains(&sample_count));
    }

    #[test]
    fn resamples_chunks_across_device_rates_accurately() {
        let input = vec![0.1, 0.2, 0.3, 0.4];
        assert_eq!(resample_chunk_linear(&input, 48_000, 48_000), input);

        let src_48k: Vec<f32> = (0..480).map(|i| (i as f32 / 480.0).sin()).collect();
        let dst_44k = resample_chunk_linear(&src_48k, 48_000, 44_100);
        assert_eq!(dst_44k.len(), 441);
        assert!(dst_44k.iter().all(|v| v.is_finite()));
    }
}
