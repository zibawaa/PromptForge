use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use candle_core::quantized::gguf_file;
use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config as BertConfig, DTYPE as BERT_DTYPE};
use candle_transformers::models::quantized_qwen3::ModelWeights as Qwen3Weights;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokenizers::Tokenizer;
use uuid::Uuid;

use crate::models::{AppSettings, BrainDownloadProgress, BrainModelStatus};
use crate::storage;

pub const MODEL_MINILM: &str = "minilm-l6-v2";
pub const MODEL_QWEN3_06B: &str = "qwen3-0.6b";
pub const MODEL_QWEN3_17B: &str = "qwen3-1.7b";

struct BrainFileSpec {
    local_name: &'static str,
    url: &'static str,
}

struct BrainSpec {
    id: &'static str,
    name: &'static str,
    kind: &'static str, // "embeddings" | "slm"
    approx_mb: u64,
    files: &'static [BrainFileSpec],
}

const MINILM_FILES: &[BrainFileSpec] = &[
    BrainFileSpec {
        local_name: "config.json",
        url: "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/config.json",
    },
    BrainFileSpec {
        local_name: "tokenizer.json",
        url: "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/tokenizer.json",
    },
    BrainFileSpec {
        local_name: "model.safetensors",
        url: "https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/resolve/main/model.safetensors",
    },
];

const QWEN3_06B_FILES: &[BrainFileSpec] = &[
    BrainFileSpec {
        local_name: "tokenizer.json",
        url: "https://huggingface.co/Qwen/Qwen3-0.6B/resolve/main/tokenizer.json",
    },
    BrainFileSpec {
        local_name: "model.gguf",
        url: "https://huggingface.co/Qwen/Qwen3-0.6B-GGUF/resolve/main/Qwen3-0.6B-Q8_0.gguf",
    },
];

const QWEN3_17B_FILES: &[BrainFileSpec] = &[
    BrainFileSpec {
        local_name: "tokenizer.json",
        url: "https://huggingface.co/Qwen/Qwen3-0.6B/resolve/main/tokenizer.json",
    },
    BrainFileSpec {
        local_name: "model.gguf",
        url: "https://huggingface.co/Qwen/Qwen3-1.7B-GGUF/resolve/main/Qwen3-1.7B-Q8_0.gguf",
    },
];

const BRAIN_SPECS: &[BrainSpec] = &[
    BrainSpec {
        id: MODEL_MINILM,
        name: "all-MiniLM-L6-v2 (Semantic Embeddings)",
        kind: "embeddings",
        approx_mb: 87,
        files: MINILM_FILES,
    },
    BrainSpec {
        id: MODEL_QWEN3_06B,
        name: "Qwen3 0.6B Q8_0 (Fast Local Brain)",
        kind: "slm",
        approx_mb: 621,
        files: QWEN3_06B_FILES,
    },
    BrainSpec {
        id: MODEL_QWEN3_17B,
        name: "Qwen3 1.7B Q8_0 (Deep Local Brain)",
        kind: "slm",
        approx_mb: 1760,
        files: QWEN3_17B_FILES,
    },
];

const DOMAIN_ANCHORS: &[(&str, &str)] = &[
    (
        "ui_app",
        "Build a desktop or web software application, interactive whiteboard, Miro-like canvas, node graph tool, dashboard, AI agent collaboration workspace, plugin or skill UI with image uploads, arrows, comments, and interactive tools.",
    ),
    (
        "web_design",
        "Design a responsive website, landing page, SaaS marketing site, portfolio webpage, typography scale, CSS design system, navbar, hero section, and pricing page.",
    ),
    (
        "game_combat",
        "Design a video game combat system, melee parrying, hitstop, player character movement, boss fight AI, skill tree, level design, and gameplay mechanics for a game I am making.",
    ),
    (
        "graphics_shaders",
        "3D computer graphics, HLSL GLSL WGSL shaders, lighting, shadows, global illumination, ray tracing, PBR rendering pipeline, Vulkan DirectX12 GPU compute passes, and frame pacing.",
    ),
    (
        "netcode_multiplayer",
        "Multiplayer game netcode, server authoritative replication, client-side prediction, lag compensation, rollback netcode, ping spikes, lobbies, and packet synchronization.",
    ),
    (
        "engine_systems",
        "Low-level systems architecture, Rust C++ game engine, Entity Component System ECS, memory allocators, multithreaded job scheduler, physics collision, and binary serialization.",
    ),
    (
        "audio_dsp",
        "Audio engineering, spatial 3D sound, HRTF binaural DSP, microphone noise suppression, voice synthesis, foley sound effects, reverb, and real-time audio mixing.",
    ),
    (
        "debug_perf",
        "Debug a software bug, fix a crash or panic, inspect stack trace, profile CPU or GPU performance bottleneck, optimize slow code, memory leak, and write regression tests.",
    ),
    (
        "search_data",
        "Search engine, full-text indexing, BM25 ranking, tokenizer, web scraping, ETL data pipeline, database query optimization, and document parsing.",
    ),
    (
        "video_production",
        "Generate or direct a cinematic video, 3D animation, 2D cartoon, trailer, short film, commercial, camera dolly movement, lighting mood, and shot-by-shot storyboard.",
    ),
    (
        "presentations_docs",
        "Create a PowerPoint presentation, slide deck, pitch deck, speaker notes, school or business talk, essay, written report, or structured document from transcripts.",
    ),
];

const VALID_DOMAIN_IDS: &[&str] = &[
    "ui_app",
    "web_design",
    "game_combat",
    "graphics_shaders",
    "netcode_multiplayer",
    "engine_systems",
    "audio_dsp",
    "debug_perf",
    "search_data",
    "video_production",
    "presentations_docs",
    "general_adaptive",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainQuestion {
    pub question: String,
    pub options: Vec<String>,
    pub pillar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainAnalysis {
    pub domain_id: Option<String>,
    pub primary_goal: Option<String>,
    pub core_entities: Vec<String>,
    pub clarifying_questions: Vec<BrainQuestion>,
    pub backend_used: String,
}

struct LoadedMiniLm {
    model: BertModel,
    tokenizer: Tokenizer,
    device: Device,
    anchor_vectors: Vec<(&'static str, Vec<f32>)>,
}

struct LoadedQwen3 {
    model_id: String,
    model: Qwen3Weights,
    tokenizer: Tokenizer,
    device: Device,
    eos_token_ids: Vec<u32>,
}

static MINILM_CACHE: OnceLock<Mutex<Option<LoadedMiniLm>>> = OnceLock::new();
static QWEN3_CACHE: OnceLock<Mutex<Option<LoadedQwen3>>> = OnceLock::new();
static ANALYSIS_CACHE: OnceLock<Mutex<HashMap<String, BrainAnalysis>>> = OnceLock::new();

fn brain_root_dir() -> PathBuf {
    storage::config_dir().join("local-brain")
}

fn brain_model_dir(model_id: &str) -> PathBuf {
    brain_root_dir().join(model_id)
}

fn lookup_spec(model_id: &str) -> Option<&'static BrainSpec> {
    let clean = model_id.trim().to_lowercase();
    BRAIN_SPECS.iter().find(|s| s.id == clean)
}

pub fn get_brain_model_status(model_id: &str, settings: &AppSettings) -> Option<BrainModelStatus> {
    let spec = lookup_spec(model_id)?;
    let dir = brain_model_dir(spec.id);
    let downloaded = spec
        .files
        .iter()
        .all(|f| dir.join(f.local_name).is_file());
    let size_mb = if downloaded {
        let bytes: u64 = spec
            .files
            .iter()
            .filter_map(|f| fs::metadata(dir.join(f.local_name)).ok().map(|m| m.len()))
            .sum();
        (bytes / (1024 * 1024)).max(1)
    } else {
        spec.approx_mb
    };
    let active = downloaded
        && match spec.kind {
            "embeddings" => settings.local_embeddings_enabled,
            "slm" => settings.local_slm_enabled && settings.local_slm_model == spec.id,
            _ => false,
        };

    Some(BrainModelStatus {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        kind: spec.kind.to_string(),
        downloaded,
        size_mb,
        model_dir: dir.to_string_lossy().to_string(),
        active,
    })
}

pub fn list_brain_statuses(settings: &AppSettings) -> Vec<BrainModelStatus> {
    BRAIN_SPECS
        .iter()
        .filter_map(|s| get_brain_model_status(s.id, settings))
        .collect()
}

pub async fn download_brain_model(
    app: &AppHandle,
    model_id: &str,
    settings: &AppSettings,
) -> Result<BrainModelStatus, String> {
    let spec = lookup_spec(model_id)
        .ok_or_else(|| format!("Unknown local brain model: {model_id}"))?;
    let dir = brain_model_dir(spec.id);
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed creating local brain folder {}: {e}", dir.display()))?;

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(1200))
        .build()
        .map_err(|e| format!("Failed creating HTTP client: {e}"))?;

    for file_spec in spec.files {
        let target_path = dir.join(file_spec.local_name);
        if target_path.is_file() {
            continue;
        }
        let resp = client
            .get(file_spec.url)
            .header("User-Agent", "PromptForge/0.4")
            .send()
            .await
            .map_err(|e| format!("Failed downloading {}: {e}", file_spec.local_name))?;
        if !resp.status().is_success() {
            return Err(format!(
                "HuggingFace returned HTTP {} for {}",
                resp.status(),
                file_spec.local_name
            ));
        }

        let total = resp.content_length().unwrap_or(0);
        let tmp_path = dir.join(format!("{}.{}.part", file_spec.local_name, Uuid::new_v4()));
        let mut out = File::create(&tmp_path)
            .map_err(|e| format!("Failed creating temp file {}: {e}", tmp_path.display()))?;

        let mut downloaded: u64 = 0;
        let mut last_pct: u8 = 255;
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let data = chunk.map_err(|e| format!("Download stream interrupted: {e}"))?;
            out.write_all(&data)
                .map_err(|e| format!("Failed writing model chunk: {e}"))?;
            downloaded = downloaded.saturating_add(data.len() as u64);
            let pct = if total > 0 {
                ((downloaded as f64 / total as f64) * 100.0).min(100.0) as u8
            } else {
                0
            };
            if pct != last_pct {
                last_pct = pct;
                let _ = app.emit(
                    "brain-download-progress",
                    BrainDownloadProgress {
                        model_id: spec.id.to_string(),
                        file: file_spec.local_name.to_string(),
                        downloaded_bytes: downloaded,
                        total_bytes: total,
                        percent: pct,
                    },
                );
            }
        }
        out.flush()
            .map_err(|e| format!("Failed flushing model file: {e}"))?;
        drop(out);
        fs::rename(&tmp_path, &target_path)
            .map_err(|e| format!("Failed finalizing {}: {e}", target_path.display()))?;
    }

    // Clear in-memory caches so newly downloaded weights load cleanly
    if spec.kind == "embeddings" {
        if let Some(m) = MINILM_CACHE.get() {
            if let Ok(mut g) = m.lock() {
                *g = None;
            }
        }
    } else if let Some(m) = QWEN3_CACHE.get() {
        if let Ok(mut g) = m.lock() {
            *g = None;
        }
    }

    get_brain_model_status(spec.id, settings)
        .ok_or_else(|| "Model status unavailable after download".to_string())
}

pub fn delete_brain_model(
    model_id: &str,
    settings: &AppSettings,
) -> Result<Vec<BrainModelStatus>, String> {
    let spec = lookup_spec(model_id)
        .ok_or_else(|| format!("Unknown local brain model: {model_id}"))?;
    let dir = brain_model_dir(spec.id);
    if dir.exists() {
        fs::remove_dir_all(&dir)
            .map_err(|e| format!("Failed removing {}: {e}", dir.display()))?;
    }
    if spec.kind == "embeddings" {
        if let Some(m) = MINILM_CACHE.get() {
            if let Ok(mut g) = m.lock() {
                *g = None;
            }
        }
    } else if let Some(m) = QWEN3_CACHE.get() {
        if let Ok(mut g) = m.lock() {
            *g = None;
        }
    }
    Ok(list_brain_statuses(settings))
}

fn pick_device(prefer_gpu: bool) -> Device {
    if prefer_gpu {
        #[cfg(feature = "cuda")]
        {
            if let Ok(d) = Device::new_cuda(0) {
                return d;
            }
        }
        #[cfg(target_os = "macos")]
        {
            if let Ok(d) = Device::new_metal(0) {
                return d;
            }
        }
    }
    Device::Cpu
}

fn l2_normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-8 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

fn cosine_sim(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn embed_with_bert(
    model: &BertModel,
    tokenizer: &Tokenizer,
    device: &Device,
    text: &str,
) -> Result<Vec<f32>, String> {
    let encoding = tokenizer
        .encode(text, true)
        .map_err(|e| format!("MiniLM tokenize error: {e}"))?;
    let ids: Vec<u32> = encoding.get_ids().iter().copied().take(256).collect();
    if ids.is_empty() {
        return Err("Empty token sequence".to_string());
    }
    let len = ids.len();
    let mask: Vec<u32> = encoding
        .get_attention_mask()
        .iter()
        .copied()
        .take(len)
        .collect();
    let token_ids = Tensor::new(ids.as_slice(), device)
        .and_then(|t| t.unsqueeze(0))
        .map_err(|e| format!("Tensor error: {e}"))?;
    let token_type_ids = token_ids
        .zeros_like()
        .map_err(|e| format!("Tensor error: {e}"))?;
    let attention_mask = Tensor::new(mask.as_slice(), device)
        .and_then(|t| t.unsqueeze(0))
        .map_err(|e| format!("Tensor error: {e}"))?;

    let hidden = model
        .forward(&token_ids, &token_type_ids, Some(&attention_mask))
        .map_err(|e| format!("MiniLM forward error: {e}"))?;

    // Mean pooling over non-padding tokens
    let mask_f = attention_mask
        .to_dtype(BERT_DTYPE)
        .and_then(|m| m.unsqueeze(2))
        .map_err(|e| format!("Mask cast error: {e}"))?;
    let sum_emb = hidden
        .broadcast_mul(&mask_f)
        .and_then(|x| x.sum(1))
        .map_err(|e| format!("Pool sum error: {e}"))?;
    let denom = mask_f
        .sum(1)
        .and_then(|d| d.clamp(1e-6f64, f64::MAX))
        .map_err(|e| format!("Pool denom error: {e}"))?;
    let mean = sum_emb
        .broadcast_div(&denom)
        .and_then(|m| m.squeeze(0))
        .and_then(|m| m.to_vec1::<f32>())
        .map_err(|e| format!("Pool vec error: {e}"))?;

    let mut vec = mean;
    l2_normalize(&mut vec);
    Ok(vec)
}

fn ensure_minilm_loaded() -> Option<&'static Mutex<Option<LoadedMiniLm>>> {
    let settings = storage::load_settings();
    if !settings.local_embeddings_enabled {
        return None;
    }
    let dir = brain_model_dir(MODEL_MINILM);
    let cfg_path = dir.join("config.json");
    let tok_path = dir.join("tokenizer.json");
    let weights_path = dir.join("model.safetensors");
    if !cfg_path.is_file() || !tok_path.is_file() || !weights_path.is_file() {
        return None;
    }

    let lock = MINILM_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().ok()?;
    if guard.is_none() {
        let cfg_str = fs::read_to_string(&cfg_path).ok()?;
        let config: BertConfig = serde_json::from_str(&cfg_str).ok()?;
        let tokenizer = Tokenizer::from_file(&tok_path).ok()?;
        // MiniLM-L6-v2 is tiny (22M params) — CPU inference takes ~10-18ms and avoids GPU memory contention.
        let device = Device::Cpu;
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&[weights_path], BERT_DTYPE, &device).ok()?
        };
        let model = BertModel::load(vb, &config).ok()?;

        let mut anchor_vectors = Vec::with_capacity(DOMAIN_ANCHORS.len());
        for &(dom_id, desc) in DOMAIN_ANCHORS {
            if let Ok(vec) = embed_with_bert(&model, &tokenizer, &device, desc) {
                anchor_vectors.push((dom_id, vec));
            }
        }
        *guard = Some(LoadedMiniLm {
            model,
            tokenizer,
            device,
            anchor_vectors,
        });
    }
    drop(guard);
    Some(lock)
}

/// Tier 1: Computes local semantic cosine similarity scores against all PromptForge domains using all-MiniLM-L6-v2.
/// Returns `None` immediately (<1 us) if the model is not downloaded or disabled.
pub fn semantic_domain_scores(text: &str) -> Option<Vec<(&'static str, f32)>> {
    let trimmed = text.trim();
    if trimmed.len() < 4 {
        return None;
    }
    let lock = ensure_minilm_loaded()?;
    let guard = lock.lock().ok()?;
    let loaded = guard.as_ref()?;
    let query_vec = embed_with_bert(&loaded.model, &loaded.tokenizer, &loaded.device, trimmed).ok()?;
    let mut scores: Vec<(&'static str, f32)> = loaded
        .anchor_vectors
        .iter()
        .map(|(dom_id, anchor)| (*dom_id, cosine_sim(&query_vec, anchor)))
        .collect();
    scores.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some(scores)
}

fn cache_key(model_id: &str, text: &str) -> String {
    format!("{model_id}::{}", text.trim().to_lowercase())
}

/// Returns a cached Tier-2 Qwen3 analysis for this transcript if already computed.
pub fn get_cached_brain_analysis(text: &str) -> Option<BrainAnalysis> {
    let settings = storage::load_settings();
    if !settings.local_slm_enabled {
        return None;
    }
    let cache = ANALYSIS_CACHE.get()?;
    let guard = cache.lock().ok()?;
    guard.get(&cache_key(&settings.local_slm_model, text)).cloned()
}

fn ensure_qwen3_loaded(
    model_id: &str,
    prefer_gpu: bool,
) -> Option<&'static Mutex<Option<LoadedQwen3>>> {
    let spec = lookup_spec(model_id)?;
    if spec.kind != "slm" {
        return None;
    }
    let dir = brain_model_dir(spec.id);
    let tok_path = dir.join("tokenizer.json");
    let gguf_path = dir.join("model.gguf");
    if !tok_path.is_file() || !gguf_path.is_file() {
        return None;
    }

    let lock = QWEN3_CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().ok()?;
    let needs_load = match guard.as_ref() {
        Some(loaded) => loaded.model_id != spec.id,
        None => true,
    };
    if needs_load {
        let tokenizer = Tokenizer::from_file(&tok_path).ok()?;
        let device = pick_device(prefer_gpu);
        let mut file = File::open(&gguf_path).ok()?;
        let ct = gguf_file::Content::read(&mut file).ok()?;
        let model = Qwen3Weights::from_gguf(ct, &mut file, &device).ok()?;

        let mut eos_token_ids = Vec::new();
        for tok in ["<|im_end|>", "<|endoftext|>"] {
            if let Some(id) = tokenizer.token_to_id(tok) {
                eos_token_ids.push(id);
            }
        }
        if eos_token_ids.is_empty() {
            eos_token_ids.push(151645);
            eos_token_ids.push(151643);
        }

        *guard = Some(LoadedQwen3 {
            model_id: spec.id.to_string(),
            model,
            tokenizer,
            device,
            eos_token_ids,
        });
    }
    drop(guard);
    Some(lock)
}

fn build_qwen3_analysis_prompt(user_text: &str) -> String {
    let clipped: String = user_text.trim().chars().take(700).collect();
    format!(
        "<|im_start|>system\n\
You are a prompt intent analyzer. Read the user's request carefully. Ignore side examples (such as 'for example I am creating a game') when picking the primary domain.\n\
Valid domain IDs: ui_app, web_design, game_combat, graphics_shaders, netcode_multiplayer, engine_systems, audio_dsp, debug_perf, search_data, video_production, presentations_docs, general_adaptive.\n\
Reply ONLY with compact JSON matching:\n\
{{\"domain\":\"<id>\",\"primary_goal\":\"<1 concise sentence>\",\"core_entities\":[\"<term1>\",\"<term2>\"],\"clarifying_questions\":[{{\"question\":\"<short question>\",\"options\":[\"<opt1>\",\"<opt2>\"],\"pillar\":\"scope_budget\"}}]}}\n\
Include at most 2 high-value clarifying questions. /no_think<|im_end|>\n\
<|im_start|>user\n\
{clipped}<|im_end|>\n\
<|im_start|>assistant\n\
<think>\n\n</think>\n\n"
    )
}

/// Tier 2: Runs local quantized Qwen3 GGUF (`0.6B` or `1.7B`) to deeply analyze user intent and generate custom clarifying questions.
/// Returns `None` immediately if disabled or not downloaded.
pub fn analyze_prompt_with_qwen3(text: &str, settings: &AppSettings) -> Option<BrainAnalysis> {
    let trimmed = text.trim();
    if !settings.local_slm_enabled || trimmed.len() < 8 {
        return None;
    }
    let model_id = settings.local_slm_model.as_str();
    let key = cache_key(model_id, trimmed);

    let cache = ANALYSIS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(&key) {
            return Some(hit.clone());
        }
    }

    let lock = ensure_qwen3_loaded(model_id, settings.whisper_prefer_gpu)?;
    let mut guard = lock.lock().ok()?;
    let loaded = guard.as_mut()?;

    let prompt = build_qwen3_analysis_prompt(trimmed);
    let encoding = loaded.tokenizer.encode(prompt, true).ok()?;
    let prompt_tokens = encoding.get_ids();
    if prompt_tokens.is_empty() {
        return None;
    }

    loaded.model.clear_kv_cache();
    let input = Tensor::new(prompt_tokens, &loaded.device)
        .ok()?
        .unsqueeze(0)
        .ok()?;
    let mut logits = loaded.model.forward(&input, 0).ok()?;
    let mut pos = prompt_tokens.len();
    let mut generated: Vec<u32> = Vec::with_capacity(220);

    let max_new_tokens = 220usize;
    for _ in 0..max_new_tokens {
        let next_token = logits
            .i(0)
            .and_then(|v| v.to_dtype(DType::F32))
            .and_then(|v| v.argmax(0))
            .and_then(|t| t.to_scalar::<u32>())
            .ok()?;

        if loaded.eos_token_ids.contains(&next_token) {
            break;
        }
        generated.push(next_token);

        // Early stop as soon as balanced JSON closes
        if generated.len() >= 24 && generated.len() % 4 == 0 {
            if let Ok(partial) = loaded.tokenizer.decode(&generated, true) {
                if has_balanced_json_object(&partial) {
                    break;
                }
            }
        }

        let next_input = Tensor::new(&[next_token], &loaded.device)
            .ok()?
            .unsqueeze(0)
            .ok()?;
        logits = loaded.model.forward(&next_input, pos).ok()?;
        pos += 1;
    }
    loaded.model.clear_kv_cache();

    let raw = loaded.tokenizer.decode(&generated, true).ok()?;
    let parsed = parse_brain_json(&raw, model_id)?;

    if let Ok(mut c) = cache.lock() {
        if c.len() >= 24 {
            c.clear();
        }
        c.insert(key, parsed.clone());
    }
    Some(parsed)
}

fn has_balanced_json_object(s: &str) -> bool {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escape = false;
    let mut saw_open = false;
    for ch in s.chars() {
        if in_str {
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => {
                saw_open = true;
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if saw_open && depth == 0 {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn strip_think_blocks(raw: &str) -> String {
    let mut s = raw.to_string();
    while let Some(start) = s.find("<think>") {
        if let Some(end_rel) = s[start..].find("</think>") {
            let end = start + end_rel + "</think>".len();
            s.replace_range(start..end, "");
        } else {
            s.truncate(start);
            break;
        }
    }
    s
}

#[derive(Deserialize)]
struct RawBrainQuestion {
    #[serde(default)]
    question: String,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    pillar: String,
}

#[derive(Deserialize)]
struct RawBrainJson {
    #[serde(default)]
    domain: String,
    #[serde(default)]
    primary_goal: String,
    #[serde(default)]
    core_entities: Vec<String>,
    #[serde(default)]
    clarifying_questions: Vec<RawBrainQuestion>,
}

pub fn parse_brain_json(raw: &str, backend: &str) -> Option<BrainAnalysis> {
    let cleaned = strip_think_blocks(raw);
    let start = cleaned.find('{')?;
    let end = cleaned.rfind('}')?;
    if end <= start {
        return None;
    }
    let slice = &cleaned[start..=end];
    let parsed: RawBrainJson = serde_json::from_str(slice).ok()?;

    let dom_clean = parsed.domain.trim().to_lowercase();
    let domain_id = if VALID_DOMAIN_IDS.contains(&dom_clean.as_str()) {
        Some(dom_clean)
    } else {
        None
    };

    let primary_goal = {
        let g = parsed.primary_goal.trim();
        if g.len() >= 8 {
            Some(g.chars().take(240).collect())
        } else {
            None
        }
    };

    let core_entities: Vec<String> = parsed
        .core_entities
        .into_iter()
        .map(|e| e.trim().to_string())
        .filter(|e| e.len() >= 2 && e.len() <= 48)
        .take(6)
        .collect();

    let valid_pillars = [
        "objective",
        "audience_context",
        "scope_budget",
        "style_constraints",
        "verification",
    ];
    let clarifying_questions: Vec<BrainQuestion> = parsed
        .clarifying_questions
        .into_iter()
        .filter_map(|q| {
            let qtext = q.question.trim().to_string();
            if qtext.len() < 10 || qtext.len() > 180 {
                return None;
            }
            let opts: Vec<String> = q
                .options
                .into_iter()
                .map(|o| o.trim().to_string())
                .filter(|o| !o.is_empty() && o.len() <= 80)
                .take(4)
                .collect();
            let pillar = if valid_pillars.contains(&q.pillar.trim()) {
                q.pillar.trim().to_string()
            } else {
                "scope_budget".to_string()
            };
            Some(BrainQuestion {
                question: qtext,
                options: opts,
                pillar,
            })
        })
        .take(3)
        .collect();

    if domain_id.is_none() && primary_goal.is_none() && clarifying_questions.is_empty() {
        return None;
    }

    Some(BrainAnalysis {
        domain_id,
        primary_goal,
        core_entities,
        clarifying_questions,
        backend_used: backend.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_qwen3_json_with_think_tags_and_fences_cleanly() {
        let raw = r#"<think>User wants a Miro-like board for AI agents; game is just an example.</think>
```json
{
  "domain": "ui_app",
  "primary_goal": "Build an interactive Miro-style whiteboard application where AI agents post images and thoughts via a skill and the prompter comments with annotation tools.",
  "core_entities": ["Miro whiteboard", "AI agent skill", "image upload", "comment annotations"],
  "clarifying_questions": [
    {
      "question": "Should this board run as a local desktop app or a hosted web app?",
      "options": ["Local Desktop (Tauri)", "Web App (React)"],
      "pillar": "audience_context"
    }
  ]
}
```"#;
        let parsed = parse_brain_json(raw, MODEL_QWEN3_06B).expect("should parse JSON");
        assert_eq!(parsed.domain_id.as_deref(), Some("ui_app"));
        assert!(parsed.primary_goal.unwrap().contains("Miro-style"));
        assert_eq!(parsed.core_entities.len(), 4);
        assert_eq!(parsed.clarifying_questions.len(), 1);
        assert_eq!(parsed.clarifying_questions[0].pillar, "audience_context");
    }

    #[test]
    fn computes_cosine_similarity_and_l2_normalization_accurately() {
        let mut a = vec![3.0f32, 4.0];
        let mut b = vec![6.0f32, 8.0];
        let mut c = vec![-4.0f32, 3.0];
        l2_normalize(&mut a);
        l2_normalize(&mut b);
        l2_normalize(&mut c);
        assert!((cosine_sim(&a, &b) - 1.0).abs() < 1e-5);
        assert!(cosine_sim(&a, &c).abs() < 1e-5);
    }

    #[test]
    fn reports_brain_statuses_safely() {
        let statuses = list_brain_statuses(&AppSettings::default());
        assert_eq!(statuses.len(), 3);
        assert_eq!(statuses[0].id, MODEL_MINILM);
        assert_eq!(statuses[1].id, MODEL_QWEN3_06B);
        assert_eq!(statuses[2].id, MODEL_QWEN3_17B);
    }
}
