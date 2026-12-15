use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::{self as m, Config};
use flate2::write::GzEncoder;
use flate2::Compression;
use futures_util::StreamExt;
use tauri::{AppHandle, Emitter};
use tokenizers::Tokenizer;
use uuid::Uuid;

use crate::models::{
    AppSettings, EngineProfile, HardwareAccelStatus, WhisperDownloadProgress, WhisperModelStatus,
};
use crate::storage;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct ModelSpec {
    id: &'static str,
    hf_repo: &'static str,
    approx_mb: u64,
}

const WHISPER_MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "tiny.en",
        hf_repo: "openai/whisper-tiny.en",
        approx_mb: 151,
    },
    ModelSpec {
        id: "base.en",
        hf_repo: "openai/whisper-base.en",
        approx_mb: 290,
    },
    ModelSpec {
        id: "small.en",
        hf_repo: "openai/whisper-small.en",
        approx_mb: 967,
    },
    ModelSpec {
        id: "large-v3-turbo",
        hf_repo: "openai/whisper-large-v3-turbo",
        approx_mb: 1620,
    },
];

fn lookup_model_spec(model: &str) -> &'static ModelSpec {
    let clean = model.trim().to_lowercase();
    WHISPER_MODELS
        .iter()
        .find(|s| s.id == clean)
        .unwrap_or(&WHISPER_MODELS[0])
}

fn model_files_dir(model_id: &str) -> PathBuf {
    storage::whisper_models_dir().join(model_id)
}

pub fn get_whisper_model_status(model: &str) -> WhisperModelStatus {
    let spec = lookup_model_spec(model);
    let dir = model_files_dir(spec.id);
    let cfg = dir.join("config.json");
    let tok = dir.join("tokenizer.json");
    let weights = dir.join("model.safetensors");

    let downloaded = cfg.is_file() && tok.is_file() && weights.is_file();
    let size_mb = if downloaded {
        let total_bytes: u64 = [cfg, tok, weights]
            .iter()
            .filter_map(|p| fs::metadata(p).ok().map(|m| m.len()))
            .sum();
        (total_bytes / (1024 * 1024)).max(1)
    } else {
        spec.approx_mb
    };

    WhisperModelStatus {
        model: spec.id.to_string(),
        downloaded,
        size_mb,
        model_dir: dir.to_string_lossy().to_string(),
    }
}

pub async fn download_whisper_model(
    app: &AppHandle,
    model: &str,
) -> Result<WhisperModelStatus, String> {
    let spec = lookup_model_spec(model);
    let dir = model_files_dir(spec.id);
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed creating Whisper model folder {}: {e}", dir.display()))?;

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| format!("Failed creating download HTTP client: {e}"))?;

    let files = ["config.json", "tokenizer.json", "model.safetensors"];
    for file in files {
        let target_path = dir.join(file);
        if target_path.is_file() {
            continue;
        }

        let url = format!("https://huggingface.co/{}/resolve/main/{file}", spec.hf_repo);
        let resp = client
            .get(&url)
            .header("User-Agent", "PromptForge/0.1")
            .send()
            .await
            .map_err(|e| format!("Failed downloading Whisper {file}: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!(
                "Hugging Face download failed for {file} (status {})",
                resp.status()
            ));
        }

        let total_bytes = resp.content_length().unwrap_or(0);
        let tmp_path = dir.join(format!("{file}.part"));
        let mut out_file = fs::File::create(&tmp_path)
            .map_err(|e| format!("Failed creating temp file {}: {e}", tmp_path.display()))?;

        let mut downloaded_bytes: u64 = 0;
        let mut stream = resp.bytes_stream();
        let mut last_pct: u8 = 255;

        while let Some(chunk_res) = stream.next().await {
            let chunk = chunk_res.map_err(|e| format!("Stream read error for {file}: {e}"))?;
            out_file
                .write_all(&chunk)
                .map_err(|e| format!("Failed writing {file}: {e}"))?;
            downloaded_bytes += chunk.len() as u64;

            let percent = if total_bytes > 0 {
                ((downloaded_bytes as f64 / total_bytes as f64) * 100.0).round() as u8
            } else {
                0
            };

            if percent != last_pct && (percent % 2 == 0 || percent == 100) {
                last_pct = percent;
                let _ = app.emit(
                    "whisper-download-progress",
                    WhisperDownloadProgress {
                        model: spec.id.to_string(),
                        file: file.to_string(),
                        downloaded_bytes,
                        total_bytes,
                        percent,
                    },
                );
            }
        }

        out_file
            .flush()
            .map_err(|e| format!("Failed flushing {file}: {e}"))?;
        drop(out_file);

        if target_path.exists() {
            let _ = fs::remove_file(&target_path);
        }
        fs::rename(&tmp_path, &target_path)
            .map_err(|e| format!("Failed finalizing {file}: {e}"))?;
    }

    Ok(get_whisper_model_status(spec.id))
}

struct LoadedWhisper {
    model_id: String,
    whisper: m::model::Whisper,
    config: Config,
    tokenizer: Tokenizer,
    mel_filters: Vec<f32>,
    device: Device,
    prefer_gpu: bool,
}

fn select_candle_device(prefer_gpu: bool) -> Device {
    #[cfg(feature = "cuda")]
    if prefer_gpu {
        if let Ok(dev) = Device::new_cuda(0) {
            return dev;
        }
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    if prefer_gpu {
        if let Ok(dev) = Device::new_metal(0) {
            return dev;
        }
    }
    let _ = prefer_gpu;
    Device::Cpu
}

fn suppress_window(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

#[cfg(target_os = "windows")]
fn python_executable() -> &'static str {
    "python"
}

#[cfg(not(target_os = "windows"))]
fn python_executable() -> &'static str {
    "python3"
}

pub fn detect_hardware_accel() -> HardwareAccelStatus {
    static GPU_NAME_CACHE: OnceLock<Option<String>> = OnceLock::new();
    let gpu_name = GPU_NAME_CACHE
        .get_or_init(|| {
            let mut cmd = Command::new("nvidia-smi");
            cmd.args(["--query-gpu=name", "--format=csv,noheader"]);
            suppress_window(&mut cmd);
            let out = cmd.output().ok()?;
            if !out.status.success() {
                return None;
            }
            let first = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)?;
            Some(first)
        })
        .clone();

    let mut py_cmd = Command::new(python_executable());
    py_cmd.args([
        "-c",
        "import importlib.util; print('1' if importlib.util.find_spec('faster_whisper') else '0')",
    ]);
    suppress_window(&mut py_cmd);
    let faster_whisper_available = py_cmd
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "1")
        .unwrap_or(false);

    let cuda_compiled = cfg!(feature = "cuda");
    let metal_compiled = cfg!(all(target_os = "macos", target_arch = "aarch64"));
    let resolved_gpu_name = if metal_compiled {
        Some("Apple Silicon GPU (Metal)".to_string())
    } else {
        gpu_name
    };
    let active_backend = if metal_compiled {
        "Candle Metal GPU + Accelerate (Apple Silicon)".to_string()
    } else if cfg!(target_os = "macos") {
        "Candle Accelerate CPU (macOS)".to_string()
    } else if cuda_compiled && resolved_gpu_name.is_some() {
        "Candle CUDA GPU".to_string()
    } else if faster_whisper_available && resolved_gpu_name.is_some() {
        "RTX Ready (faster-whisper CUDA / Built-in Optimized CPU)".to_string()
    } else {
        "Built-in Optimized CPU".to_string()
    };

    HardwareAccelStatus {
        gpu_name: resolved_gpu_name,
        cuda_compiled: cuda_compiled || metal_compiled,
        faster_whisper_available,
        active_backend,
    }
}

pub struct LocalWhisperEngine {
    loaded: Mutex<Option<LoadedWhisper>>,
}

impl LocalWhisperEngine {
    pub fn new() -> Self {
        Self {
            loaded: Mutex::new(None),
        }
    }

    pub fn preload_if_ready(&self, settings: &AppSettings) {
        if !settings.whisper_engine.trim().eq_ignore_ascii_case("builtin") {
            return;
        }
        let spec = lookup_model_spec(&settings.whisper_model);
        if !get_whisper_model_status(spec.id).downloaded {
            return;
        }
        if let Ok(mut guard) = self.loaded.lock() {
            let needs_reload = guard
                .as_ref()
                .map(|l| l.model_id != spec.id || l.prefer_gpu != settings.whisper_prefer_gpu)
                .unwrap_or(true);
            if needs_reload {
                let dir = model_files_dir(spec.id);
                if let Ok(loaded) =
                    load_whisper_from_dir(spec.id, &dir, settings.whisper_prefer_gpu)
                {
                    *guard = Some(loaded);
                }
            }
        }
    }

    pub fn transcribe_local(
        &self,
        settings: &AppSettings,
        pcm_16khz: &[f32],
        wav_bytes: &[u8],
        initial_prompt: Option<&str>,
    ) -> Result<String, String> {
        if pcm_16khz.is_empty() || wav_bytes.len() <= 44 {
            return Err("Captured audio buffer is empty.".to_string());
        }

        let engine_mode = settings.whisper_engine.trim().to_lowercase();
        if engine_mode == "python_cli" {
            return transcribe_via_python_whisper_cli(settings, wav_bytes, initial_prompt);
        }
        if engine_mode == "faster_whisper_cuda" {
            return transcribe_via_faster_whisper_cuda(settings, wav_bytes, initial_prompt);
        }

        let spec = lookup_model_spec(&settings.whisper_model);
        let status = get_whisper_model_status(spec.id);
        if !status.downloaded {
            return Err(format!(
                "Offline OpenAI Whisper model '{}' is not downloaded yet. Click 'Download Offline Whisper' in the Mic bar (or Settings) once — no API key needed.",
                spec.id
            ));
        }

        let dir = model_files_dir(spec.id);
        let mut guard = self
            .loaded
            .lock()
            .map_err(|_| "Local Whisper engine lock poisoned".to_string())?;

        let needs_reload = guard
            .as_ref()
            .map(|l| l.model_id != spec.id || l.prefer_gpu != settings.whisper_prefer_gpu)
            .unwrap_or(true);

        if needs_reload {
            let loaded = load_whisper_from_dir(spec.id, &dir, settings.whisper_prefer_gpu)?;
            *guard = Some(loaded);
        }

        let engine = guard
            .as_mut()
            .ok_or_else(|| "Whisper model failed to initialize".to_string())?;

        run_candle_whisper_inference_limited(engine, pcm_16khz, 224, initial_prompt, None, None)
    }

    /// Non-blocking interim preview transcription while the user is actively speaking.
    /// Uses `try_lock()` so final `Stop & Transcribe` never stalls behind an in-flight preview.
    pub fn transcribe_preview_nonblocking<C, P>(
        &self,
        settings: &AppSettings,
        pcm_16khz: &[f32],
        initial_prompt: Option<&str>,
        should_cancel: C,
        on_partial: P,
    ) -> Option<String>
    where
        C: Fn() -> bool,
        P: Fn(&str),
    {
        if !settings.whisper_engine.trim().eq_ignore_ascii_case("builtin") {
            return None;
        }
        if pcm_16khz.len() < 6_400 || should_cancel() {
            return None;
        }
        let spec = lookup_model_spec(&settings.whisper_model);
        let status = get_whisper_model_status(spec.id);
        if !status.downloaded {
            return None;
        }

        let mut guard = self.loaded.try_lock().ok()?;
        let needs_reload = guard
            .as_ref()
            .map(|l| l.model_id != spec.id || l.prefer_gpu != settings.whisper_prefer_gpu)
            .unwrap_or(true);
        if needs_reload {
            if should_cancel() {
                return None;
            }
            let dir = model_files_dir(spec.id);
            let loaded = load_whisper_from_dir(spec.id, &dir, settings.whisper_prefer_gpu).ok()?;
            *guard = Some(loaded);
        }

        let engine = guard.as_mut()?;
        let raw = run_candle_whisper_inference_limited(
            engine,
            pcm_16khz,
            96,
            initial_prompt,
            Some(&should_cancel),
            Some(&on_partial),
        )
        .ok()?;
        clean_preview_text(&raw)
    }
}

/// Composes a concise domain vocabulary glossary (<= 700 chars) passed to Whisper via
/// `<|startofprev|>` so rare code/game/AI symbols spell accurately at decode time.
pub fn build_whisper_initial_prompt(
    profile: Option<&EngineProfile>,
    extra_terms: &[String],
) -> String {
    let mut terms: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut push_term = |t: &str| {
        let clean = t.trim();
        if clean.len() < 2 {
            return;
        }
        if seen.insert(clean.to_lowercase()) {
            terms.push(clean.to_string());
        }
    };

    if let Some(p) = profile {
        for eng in &p.detected_engines {
            push_term(eng);
        }
        for sym in p.symbols.iter().take(24) {
            push_term(sym);
        }
        for kw in p.keywords.iter().take(18) {
            push_term(&kw.term);
        }
        for sub in p.subsystems.iter().take(12) {
            push_term(sub);
        }
    }

    for t in extra_terms.iter().take(16) {
        push_term(t);
    }

    for core in [
        "Rust",
        "Tauri",
        "Tokio",
        "PostgreSQL",
        "Supabase",
        "HLSL",
        "WGSL",
        "Nanite",
        "Lumen",
        "Hitstop",
        "Hitbox",
        "Statechart",
        "RenderGraph",
        "Global Illumination",
        "Cascaded Shadow Maps",
        "DirectX",
        "Vulkan",
        "Unreal Engine",
        "Godot",
        "Xbox",
        "PlayStation",
    ] {
        push_term(core);
    }

    let mut out = String::new();
    for term in terms {
        let candidate = if out.is_empty() {
            term.clone()
        } else {
            format!("{out}, {term}")
        };
        if candidate.len() > 700 {
            break;
        }
        out = candidate;
    }
    out
}

pub fn gzip_compression_ratio(text: &str) -> f32 {
    if text.is_empty() {
        return 1.0;
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    if encoder.write_all(text.as_bytes()).is_err() {
        return 1.0;
    }
    let Ok(compressed) = encoder.finish() else {
        return 1.0;
    };
    text.len() as f32 / (compressed.len().max(1) as f32)
}

pub fn is_whisper_hallucination(text: &str, avg_logprob: f32) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return true;
    }
    if avg_logprob.is_finite() && avg_logprob < -1.15 && trimmed.len() >= 12 {
        return true;
    }
    if trimmed.len() >= 28 && gzip_compression_ratio(trimmed) > 2.4 {
        return true;
    }
    // Check 3-word phrase loops repeating 3+ times
    let words: Vec<String> = trimmed
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    if words.len() >= 9 {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for win in words.windows(3) {
            let key = format!("{} {} {}", win[0], win[1], win[2]);
            let c = counts.entry(key).or_insert(0);
            *c += 1;
            if *c >= 3 {
                return true;
            }
        }
    }
    false
}

/// Implements Macháček et al. LocalAgreement-2 streaming confirmation policy:
/// locks only word prefixes that agree across consecutive hypotheses to stop UI flicker.
#[derive(Debug, Default)]
pub struct LocalAgreementTracker {
    prev_words: Vec<String>,
    confirmed_words: Vec<String>,
}

impl LocalAgreementTracker {
    pub fn update(&mut self, hypothesis: &str) -> (String, String) {
        let cur_words: Vec<String> = hypothesis
            .split_whitespace()
            .map(ToString::to_string)
            .collect();
        if cur_words.is_empty() {
            return (self.confirmed_words.join(" "), String::new());
        }

        // Longest common prefix between previous hypothesis and current hypothesis
        let lcp = self
            .prev_words
            .iter()
            .zip(cur_words.iter())
            .take_while(|(a, b)| a.eq_ignore_ascii_case(b))
            .count();

        if lcp > self.confirmed_words.len() {
            // Require confirmed prefix to still align cleanly with current words
            let aligns_existing = cur_words.len() >= self.confirmed_words.len()
                && cur_words
                    .iter()
                    .zip(self.confirmed_words.iter())
                    .all(|(a, b)| a.eq_ignore_ascii_case(b));
            if self.confirmed_words.is_empty() || aligns_existing {
                self.confirmed_words = cur_words[..lcp].to_vec();
            }
        } else if !self.confirmed_words.is_empty() && cur_words.len() < self.confirmed_words.len() {
            // Window slid forward past previously confirmed prefix -> reset smoothly
            self.confirmed_words.clear();
        }

        self.prev_words = cur_words.clone();

        let confirmed_len = self.confirmed_words.len().min(cur_words.len());
        let confirmed = self.confirmed_words.join(" ");
        let tentative = if cur_words.len() > confirmed_len {
            cur_words[confirmed_len..].join(" ")
        } else {
            String::new()
        };
        (confirmed, tentative)
    }
}

const NON_SPEECH_MARKERS: &[&str] = &[
    "[blank_audio]",
    "[blank audio]",
    "[inaudible]",
    "[silence]",
    "[music]",
    "[applause]",
    "[no_speech]",
    "[no speech]",
    "[laughter]",
    "(blank_audio)",
    "(blank audio)",
    "(inaudible)",
    "(silence)",
    "(music)",
    "(applause)",
    "(no speech)",
    "(laughter)",
];

pub fn clean_preview_text(raw: &str) -> Option<String> {
    let mut cleaned = raw.trim().to_string();
    let mut lower = cleaned.to_ascii_lowercase();
    for &marker in NON_SPEECH_MARKERS {
        while let Some(idx) = lower.find(marker) {
            let end = idx + marker.len();
            cleaned.replace_range(idx..end, " ");
            lower = cleaned.to_ascii_lowercase();
        }
    }
    let collapsed: String = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let final_str = collapsed.trim().trim_matches('♪').trim();
    if final_str.is_empty() {
        None
    } else {
        Some(final_str.to_string())
    }
}

fn load_whisper_from_dir(
    model_id: &str,
    dir: &Path,
    prefer_gpu: bool,
) -> Result<LoadedWhisper, String> {
    let device = select_candle_device(prefer_gpu);
    let cfg_bytes = fs::read_to_string(dir.join("config.json"))
        .map_err(|e| format!("Failed reading Whisper config.json: {e}"))?;
    let config: Config = serde_json::from_str(&cfg_bytes)
        .map_err(|e| format!("Failed parsing Whisper config.json: {e}"))?;

    let tokenizer = Tokenizer::from_file(dir.join("tokenizer.json"))
        .map_err(|e| format!("Failed loading Whisper tokenizer.json: {e}"))?;

    let weights_path = dir.join("model.safetensors");
    let vb = unsafe {
        VarBuilder::from_mmaped_safetensors(&[weights_path], m::DTYPE, &device)
            .map_err(|e| format!("Failed loading Whisper model.safetensors: {e}"))?
    };

    let whisper = m::model::Whisper::load(&vb, config.clone())
        .map_err(|e| format!("Failed building Whisper model graph: {e}"))?;

    let mel_filters = compute_mel_filters(config.num_mel_bins);

    Ok(LoadedWhisper {
        model_id: model_id.to_string(),
        whisper,
        config,
        tokenizer,
        mel_filters,
        device,
        prefer_gpu,
    })
}

fn run_candle_whisper_inference_limited(
    engine: &mut LoadedWhisper,
    pcm_16khz: &[f32],
    max_tokens_cap: usize,
    initial_prompt: Option<&str>,
    should_cancel: Option<&dyn Fn() -> bool>,
    on_partial: Option<&dyn Fn(&str)>,
) -> Result<String, String> {
    let device = &engine.device;
    let sot_token = token_id(&engine.tokenizer, m::SOT_TOKEN)?;
    let no_timestamps_token = token_id(&engine.tokenizer, m::NO_TIMESTAMPS_TOKEN)?;
    let eot_token = token_id(&engine.tokenizer, m::EOT_TOKEN)?;
    let en_token = engine.tokenizer.token_to_id("<|en|>");
    let transcribe_token = engine.tokenizer.token_to_id(m::TRANSCRIBE_TOKEN);
    let sot_prev_token = engine.tokenizer.token_to_id("<|startofprev|>");

    let mut base_prompt = Vec::new();
    if let (Some(prev_tok), Some(prompt_text)) = (sot_prev_token, initial_prompt) {
        let trimmed_p = prompt_text.trim();
        if !trimmed_p.is_empty() {
            if let Ok(enc) = engine.tokenizer.encode(trimmed_p, false) {
                let ids = enc.get_ids();
                if !ids.is_empty() {
                    base_prompt.push(prev_tok);
                    base_prompt.extend(ids.iter().copied().take(160));
                }
            }
        }
    }
    base_prompt.push(sot_token);
    if !engine.model_id.ends_with(".en") {
        if let (Some(en), Some(tr)) = (en_token, transcribe_token) {
            base_prompt.push(en);
            base_prompt.push(tr);
        }
    }
    base_prompt.push(no_timestamps_token);

    let mut transcript_parts: Vec<String> = Vec::new();
    let max_decode_tokens = (engine.config.max_target_positions / 2)
        .min(engine.config.max_target_positions.saturating_sub(base_prompt.len() + 2))
        .min(max_tokens_cap.max(32));

    for chunk in pcm_16khz.chunks(m::N_SAMPLES) {
        if should_cancel.is_some_and(|f| f()) {
            return Err("Cancelled".to_string());
        }
        if chunk.len() < 1600 {
            continue;
        }

        let mel = m::audio::pcm_to_mel(&engine.config, chunk, &engine.mel_filters);
        let n_bins = engine.config.num_mel_bins;
        let total_frames = mel.len() / n_bins;
        let mut mel_tensor = Tensor::from_vec(mel, (1, n_bins, total_frames), device)
            .map_err(|e| format!("Failed creating mel tensor: {e}"))?;

        if total_frames > m::N_FRAMES {
            mel_tensor = mel_tensor
                .narrow(2, 0, m::N_FRAMES)
                .map_err(|e| format!("Failed slicing mel frames: {e}"))?;
        } else if total_frames < m::N_FRAMES {
            let pad = Tensor::zeros(
                (1, n_bins, m::N_FRAMES - total_frames),
                DType::F32,
                device,
            )
            .map_err(|e| format!("Failed padding mel frames: {e}"))?;
            mel_tensor = Tensor::cat(&[&mel_tensor, &pad], 2)
                .map_err(|e| format!("Failed concatenating mel frames: {e}"))?;
        }

        engine.whisper.reset_kv_cache();
        let audio_features = engine
            .whisper
            .encoder
            .forward(&mel_tensor, true)
            .map_err(|e| format!("Whisper encoder error: {e}"))?;

        // Pass 1: standard greedy decode; Pass 2 (on hallucination): retry once with repetition penalty
        let mut decoded_chunk: Option<String> = None;
        for attempt in 0..2 {
            if attempt == 1 {
                engine.whisper.reset_kv_cache();
            }
            let rep_penalty = if attempt == 0 { 1.0f32 } else { 1.18f32 };
            let mut tokens = base_prompt.clone();
            let prompt_len = tokens.len();
            let mut sum_logprob = 0.0f32;
            let mut gen_steps = 0usize;

            for step in 0..max_decode_tokens {
                if should_cancel.is_some_and(|f| f()) {
                    return Err("Cancelled".to_string());
                }
                let tokens_t = Tensor::new(tokens.as_slice(), device)
                    .and_then(|t| t.unsqueeze(0))
                    .map_err(|e| format!("Whisper token tensor error: {e}"))?;

                let ys = engine
                    .whisper
                    .decoder
                    .forward(&tokens_t, &audio_features, step == 0)
                    .map_err(|e| format!("Whisper decoder error: {e}"))?;

                let (_, seq_len, _) = ys
                    .dims3()
                    .map_err(|e| format!("Whisper decoder dims error: {e}"))?;

                let logits_t = engine
                    .whisper
                    .decoder
                    .final_linear(
                        &ys.i((..1, seq_len - 1..))
                            .map_err(|e| format!("Logits slice error: {e}"))?,
                    )
                    .and_then(|l| l.i((0, 0)))
                    .map_err(|e| format!("Whisper final projection error: {e}"))?;

                let mut logits: Vec<f32> = logits_t
                    .to_vec1()
                    .map_err(|e| format!("Logits extraction error: {e}"))?;

                for &sup in &engine.config.suppress_tokens {
                    if let Some(slot) = logits.get_mut(sup as usize) {
                        *slot = f32::NEG_INFINITY;
                    }
                }
                for &special in &[sot_token, no_timestamps_token] {
                    if let Some(slot) = logits.get_mut(special as usize) {
                        *slot = f32::NEG_INFINITY;
                    }
                }
                if let Some(prev_tok) = sot_prev_token {
                    if let Some(slot) = logits.get_mut(prev_tok as usize) {
                        *slot = f32::NEG_INFINITY;
                    }
                }
                if rep_penalty > 1.0 {
                    for &seen_tok in tokens[prompt_len..].iter().rev().take(24) {
                        if let Some(slot) = logits.get_mut(seen_tok as usize) {
                            if slot.is_finite() {
                                if *slot > 0.0 {
                                    *slot /= rep_penalty;
                                } else {
                                    *slot *= rep_penalty;
                                }
                            }
                        }
                    }
                }

                let max_logit = logits
                    .iter()
                    .copied()
                    .filter(|v| v.is_finite())
                    .fold(f32::NEG_INFINITY, f32::max);
                let (next_token, next_logit) = logits
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(idx, &val)| (idx as u32, val))
                    .unwrap_or((eot_token, 0.0));

                if next_token == eot_token {
                    break;
                }

                if max_logit.is_finite() && next_logit.is_finite() {
                    let sum_exp: f32 = logits
                        .iter()
                        .copied()
                        .filter(|v| v.is_finite())
                        .map(|v| (v - max_logit).exp())
                        .sum();
                    if sum_exp > 0.0 {
                        let log_p = next_logit - (max_logit + sum_exp.ln());
                        sum_logprob += log_p;
                        gen_steps += 1;
                    }
                }

                tokens.push(next_token);

                if attempt == 0 {
                    if let Some(cb) = on_partial {
                        let gen_count = tokens.len() - prompt_len;
                        if gen_count == 1 || gen_count % 2 == 0 {
                            if let Ok(decoded_so_far) =
                                engine.tokenizer.decode(&tokens[prompt_len..], true)
                            {
                                let partial_trimmed = decoded_so_far.trim();
                                let combined_partial = if transcript_parts.is_empty() {
                                    partial_trimmed.to_string()
                                } else if partial_trimmed.is_empty() {
                                    transcript_parts.join(" ")
                                } else {
                                    format!("{} {}", transcript_parts.join(" "), partial_trimmed)
                                };
                                if let Some(clean) = clean_preview_text(&combined_partial) {
                                    cb(&clean);
                                }
                            }
                        }
                    }
                }

                // Prevent degenerate repetition loops on silence/noise
                if tokens.len() >= prompt_len + 8 {
                    let tail = &tokens[tokens.len() - 6..];
                    if tail.windows(2).all(|w| w[0] == w[1]) {
                        break;
                    }
                }
            }

            let generated = &tokens[prompt_len..];
            let text = engine
                .tokenizer
                .decode(generated, true)
                .map_err(|e| format!("Whisper tokenizer decode error: {e}"))?;
            let trimmed = text.trim().to_string();
            let avg_lp = if gen_steps > 0 {
                sum_logprob / gen_steps as f32
            } else {
                0.0
            };

            if !trimmed.is_empty() && !is_whisper_hallucination(&trimmed, avg_lp) {
                decoded_chunk = Some(trimmed);
                break;
            }
        }

        if let Some(trimmed) = decoded_chunk {
            transcript_parts.push(trimmed);
            if let Some(cb) = on_partial {
                if let Some(clean) = clean_preview_text(&transcript_parts.join(" ")) {
                    cb(&clean);
                }
            }
        }
    }

    let combined = transcript_parts.join(" ").trim().to_string();
    if combined.is_empty() {
        return Err("No speech was detected in the audio recording.".to_string());
    }
    Ok(combined)
}

fn token_id(tokenizer: &Tokenizer, token: &str) -> Result<u32, String> {
    tokenizer
        .token_to_id(token)
        .ok_or_else(|| format!("Whisper tokenizer missing required token '{token}'"))
}

/// Computes the exact Slaney-normalized mel filterbank matrix `[n_mels, n_fft / 2 + 1]` matching
/// OpenAI Whisper (`sr=16000, n_fft=400, fmin=0, fmax=8000`).
pub fn compute_mel_filters(n_mels: usize) -> Vec<f32> {
    let sr = m::SAMPLE_RATE as f64;
    let n_fft = m::N_FFT;
    let n_freqs = n_fft / 2 + 1; // 201

    let fmin_mel = hz_to_mel_slaney(0.0);
    let fmax_mel = hz_to_mel_slaney(sr / 2.0);

    let mel_points: Vec<f64> = (0..(n_mels + 2))
        .map(|i| fmin_mel + (fmax_mel - fmin_mel) * (i as f64) / ((n_mels + 1) as f64))
        .collect();
    let hz_points: Vec<f64> = mel_points.into_iter().map(mel_to_hz_slaney).collect();
    let fft_freqs: Vec<f64> = (0..n_freqs)
        .map(|k| (k as f64) * (sr / n_fft as f64))
        .collect();

    let mut weights = vec![0.0f32; n_mels * n_freqs];

    for m_idx in 0..n_mels {
        let f_left = hz_points[m_idx];
        let f_center = hz_points[m_idx + 1];
        let f_right = hz_points[m_idx + 2];

        let width = (f_right - f_left).max(1e-12);
        let enorm = 2.0 / width;
        let denom_left = (f_center - f_left).max(1e-12);
        let denom_right = (f_right - f_center).max(1e-12);

        for (k, &freq) in fft_freqs.iter().enumerate() {
            let lower = (freq - f_left) / denom_left;
            let upper = (f_right - freq) / denom_right;
            let val = lower.min(upper).max(0.0) * enorm;
            weights[m_idx * n_freqs + k] = val as f32;
        }
    }

    weights
}

fn hz_to_mel_slaney(freq: f64) -> f64 {
    let f_sp = 200.0 / 3.0;
    let min_log_hz = 1000.0;
    let min_log_mel = min_log_hz / f_sp;
    let logstep = (6.4f64).ln() / 27.0;

    if freq >= min_log_hz {
        min_log_mel + (freq / min_log_hz).ln() / logstep
    } else {
        freq / f_sp
    }
}

fn mel_to_hz_slaney(mel: f64) -> f64 {
    let f_sp = 200.0 / 3.0;
    let min_log_hz = 1000.0;
    let min_log_mel = min_log_hz / f_sp;
    let logstep = (6.4f64).ln() / 27.0;

    if mel >= min_log_mel {
        min_log_hz * (logstep * (mel - min_log_mel)).exp()
    } else {
        mel * f_sp
    }
}

fn transcribe_via_python_whisper_cli(
    settings: &AppSettings,
    wav_bytes: &[u8],
    initial_prompt: Option<&str>,
) -> Result<String, String> {
    let temp_root = std::env::temp_dir().join(format!("promptforge-whisper-{}", Uuid::new_v4()));
    fs::create_dir_all(&temp_root)
        .map_err(|e| format!("Failed creating temp directory for Whisper CLI: {e}"))?;

    let wav_path = temp_root.join("recording.wav");
    fs::write(&wav_path, wav_bytes)
        .map_err(|e| format!("Failed writing temp WAV for Whisper CLI: {e}"))?;

    let model = lookup_model_spec(&settings.whisper_model).id;
    let mut cmd = Command::new("whisper");
    cmd.arg(&wav_path)
        .arg("--model")
        .arg(model)
        .arg("--language")
        .arg("en")
        .arg("--output_format")
        .arg("txt")
        .arg("--output_dir")
        .arg(&temp_root);

    if let Some(p) = initial_prompt.map(str::trim).filter(|p| !p.is_empty()) {
        cmd.arg(format!("--initial_prompt={p}"));
    }

    let dev = settings.whisper_python_device.trim().to_lowercase();
    if dev == "cuda" || dev == "cpu" {
        cmd.arg("--device").arg(dev);
    }

    suppress_window(&mut cmd);
    let output = cmd.output().map_err(|e| {
        let _ = fs::remove_dir_all(&temp_root);
        format!("Failed running local 'whisper' CLI (install via `pip install openai-whisper`, or switch to Built-in Rust Whisper in Settings): {e}")
    })?;

    let txt_path = temp_root.join("recording.txt");
    let transcript = fs::read_to_string(&txt_path).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let _ = fs::remove_dir_all(&temp_root);

    if !output.status.success() {
        return Err(format!("Local whisper CLI failed: {stderr}"));
    }

    let cleaned = transcript.trim().to_string();
    if cleaned.is_empty() {
        return Err("Local whisper CLI detected no speech.".to_string());
    }
    Ok(cleaned)
}

fn transcribe_via_faster_whisper_cuda(
    settings: &AppSettings,
    wav_bytes: &[u8],
    initial_prompt: Option<&str>,
) -> Result<String, String> {
    let temp_root = std::env::temp_dir().join(format!("promptforge-fw-{}", Uuid::new_v4()));
    fs::create_dir_all(&temp_root)
        .map_err(|e| format!("Failed creating temp directory for faster-whisper: {e}"))?;

    let wav_path = temp_root.join("recording.wav");
    fs::write(&wav_path, wav_bytes)
        .map_err(|e| format!("Failed writing temp WAV for faster-whisper: {e}"))?;

    let model = lookup_model_spec(&settings.whisper_model).id;
    let prompt_arg = initial_prompt.unwrap_or("").trim().to_string();
    let py_script = r#"
import sys
from faster_whisper import WhisperModel
model_name, wav_path, init_prompt = sys.argv[1], sys.argv[2], sys.argv[3]
model = WhisperModel(model_name, device="cuda", compute_type="float16")
segments, _ = model.transcribe(wav_path, language="en", beam_size=1, initial_prompt=init_prompt or None)
print(" ".join(seg.text.strip() for seg in segments if seg.text.strip()))
"#;

    let mut cmd = Command::new(python_executable());
    cmd.arg("-c")
        .arg(py_script)
        .arg(model)
        .arg(&wav_path)
        .arg(prompt_arg);
    suppress_window(&mut cmd);
    let output = cmd.output().map_err(|e| {
        let _ = fs::remove_dir_all(&temp_root);
        format!(
            "Python / faster-whisper not available ({e}). Install via `pip install faster-whisper`, or use Built-in Rust Whisper."
        )
    })?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let _ = fs::remove_dir_all(&temp_root);

    if !output.status.success() {
        if stderr.contains("No module named 'faster_whisper'") {
            return Err(
                "faster-whisper is not installed. Run `pip install faster-whisper` to enable RTX GPU float16 inference, or switch Runtime to Built-in Rust Whisper."
                    .to_string(),
            );
        }
        return Err(format!("faster-whisper CUDA error: {stderr}"));
    }

    if stdout.is_empty() {
        return Err("faster-whisper CUDA detected no speech.".to_string());
    }
    Ok(stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_valid_slaney_mel_filterbank_for_whisper() {
        let filters = compute_mel_filters(80);
        assert_eq!(filters.len(), 80 * 201);
        assert!(filters.iter().all(|v| v.is_finite() && *v >= 0.0));
        let non_zero = filters.iter().filter(|&&v| v > 0.0).count();
        assert!(non_zero > 200);
    }

    #[test]
    fn reports_whisper_model_status_safely() {
        let status = get_whisper_model_status("tiny.en");
        assert_eq!(status.model, "tiny.en");
        assert!(status.size_mb >= 1);
    }

    #[test]
    fn filters_non_speech_whisper_markers_in_live_preview() {
        assert_eq!(clean_preview_text("  [BLANK_AUDIO]  "), None);
        assert_eq!(clean_preview_text(" (silence)  (music) "), None);
        assert_eq!(clean_preview_text("[INAUDIBLE]"), None);
        assert_eq!(
            clean_preview_text(" [BLANK_AUDIO] build a melee combat system (silence)"),
            Some("build a melee combat system".to_string())
        );
    }

    #[test]
    fn suppresses_hallucinations_and_tracks_local_agreement() {
        let short_loop = "Thank you for watching. ".repeat(3);
        let long_loop = "Thank you for watching. ".repeat(10);
        assert!(gzip_compression_ratio(&long_loop) > 2.4);
        assert!(is_whisper_hallucination(&short_loop, -0.3));
        assert!(is_whisper_hallucination(&long_loop, -0.3));
        assert!(is_whisper_hallucination("normal short sentence", -1.4));
        assert!(!is_whisper_hallucination(
            "Optimize the Rust port to run cleanly at 60 FPS native",
            -0.25
        ));

        let prompt = build_whisper_initial_prompt(None, &["CombatStatechart".to_string()]);
        assert!(prompt.contains("CombatStatechart"));
        assert!(prompt.contains("Global Illumination"));
        assert!(prompt.len() <= 700);

        let mut tracker = LocalAgreementTracker::default();
        let (c1, t1) = tracker.update("Optimize the Rust");
        assert_eq!(c1, "");
        assert_eq!(t1, "Optimize the Rust");

        let (c2, t2) = tracker.update("Optimize the Rust port to 60");
        assert_eq!(c2, "Optimize the Rust");
        assert_eq!(t2, "port to 60");

        let (c3, t3) = tracker.update("Optimize the Rust port to 60 FPS native");
        assert_eq!(c3, "Optimize the Rust port to 60");
        assert_eq!(t3, "FPS native");
    }
}
