use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use uuid::Uuid;

use crate::models::{
    AppSettings, EngineProfile, HubPublishRequest, MemoryStore, PromptTelemetryPayload,
    PstackSkill, ShorthandEntry, StudioRecipe, SynthesizeResult, VoiceMacro,
};

const MAX_HISTORY_ITEMS: usize = 50;

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("prompt-forge")
}

pub fn whisper_models_dir() -> PathBuf {
    config_dir().join("whisper-models")
}

fn ensure_dir(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed to create config directory: {e}"))
}

fn read_json_or_default<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(bytes) = fs::read(path) else {
        return T::default();
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        ensure_dir(parent)?;
    }
    let json =
        serde_json::to_string_pretty(value).map_err(|e| format!("JSON serialization error: {e}"))?;
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("state.json");
    let tmp = path.with_file_name(format!("{}.{}.tmp", fname, Uuid::new_v4()));
    fs::write(&tmp, json).map_err(|e| format!("Failed to write file {}: {e}", tmp.display()))?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path).map_err(|e| format!("Failed to persist {}: {e}", path.display()))?;
    Ok(())
}

pub fn load_settings() -> AppSettings {
    let path = config_dir().join("settings.json");
    let existed = path.exists();
    let mut settings: AppSettings = read_json_or_default(&path);
    if settings.pstack_repo.eq_ignore_ascii_case("cursor/plugins")
        && settings.pstack_path.trim() == "pstack/skills"
    {
        settings.pstack_path = String::new();
    }
    if !settings.sidetone_migrated_off {
        settings.mic_monitor_enabled = false;
        settings.sidetone_migrated_off = true;
        if existed {
            let _ = write_json_atomic(&path, &settings);
        }
    }
    settings
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let mut to_save = settings.clone();
    to_save.sidetone_migrated_off = true;
    write_json_atomic(&config_dir().join("settings.json"), &to_save)
}

pub fn load_engine_profiles() -> Vec<EngineProfile> {
    read_json_or_default(&config_dir().join("engine_profiles.json"))
}

pub fn save_engine_profiles(profiles: &[EngineProfile]) -> Result<(), String> {
    write_json_atomic(&config_dir().join("engine_profiles.json"), profiles)
}

pub fn upsert_engine_profile(profile: EngineProfile) -> Result<Vec<EngineProfile>, String> {
    let mut profiles = load_engine_profiles();
    if let Some(existing) = profiles
        .iter_mut()
        .find(|p| p.id == profile.id || p.root_path.eq_ignore_ascii_case(&profile.root_path))
    {
        *existing = profile;
    } else {
        profiles.insert(0, profile);
    }
    save_engine_profiles(&profiles)?;
    Ok(profiles)
}

pub fn delete_engine_profile(id: &str) -> Result<Vec<EngineProfile>, String> {
    let mut profiles = load_engine_profiles();
    profiles.retain(|p| p.id != id);
    save_engine_profiles(&profiles)?;
    Ok(profiles)
}

pub fn load_pstack_cache() -> Vec<PstackSkill> {
    read_json_or_default(&config_dir().join("pstack_cache.json"))
}

pub fn save_pstack_cache(skills: &[PstackSkill]) -> Result<(), String> {
    write_json_atomic(&config_dir().join("pstack_cache.json"), skills)
}

pub fn load_history() -> Vec<SynthesizeResult> {
    read_json_or_default(&config_dir().join("history.json"))
}

pub fn append_history(item: SynthesizeResult) -> Result<Vec<SynthesizeResult>, String> {
    let mut history = load_history();
    history.retain(|entry| entry.id != item.id);
    history.insert(0, item);
    if history.len() > MAX_HISTORY_ITEMS {
        history.truncate(MAX_HISTORY_ITEMS);
    }
    write_json_atomic(&config_dir().join("history.json"), &history)?;
    Ok(history)
}

pub fn delete_history_item(id: &str) -> Result<Vec<SynthesizeResult>, String> {
    let mut history = load_history();
    history.retain(|entry| entry.id != id);
    write_json_atomic(&config_dir().join("history.json"), &history)?;
    Ok(history)
}

pub fn default_shorthands() -> Vec<ShorthandEntry> {
    vec![
        ShorthandEntry {
            id: "shorthand-combat-baseline".to_string(),
            trigger: "my combat baseline".to_string(),
            expansion: "deterministic 60 Hz fixed-timestep melee combat state machine with 120 ms input buffering, parry timing windows, hitstop freeze frames, and active-frame swept hitboxes".to_string(),
            domain: "game_combat".to_string(),
        },
        ShorthandEntry {
            id: "shorthand-frame-budget".to_string(),
            trigger: "my frame budget".to_string(),
            expansion: "locked 60+ FPS frame pacing within a strict 16.6 ms CPU+GPU frame budget, zero GC/heap allocation spikes, and profiler-verified P99 frame times".to_string(),
            domain: "engine_systems".to_string(),
        },
    ]
}

pub fn load_shorthands() -> Vec<ShorthandEntry> {
    let path = config_dir().join("shorthands.json");
    if !path.exists() {
        return default_shorthands();
    }
    read_json_or_default(&path)
}

pub fn upsert_shorthand(entry: ShorthandEntry) -> Result<Vec<ShorthandEntry>, String> {
    let mut items = load_shorthands();
    if let Some(existing) = items
        .iter_mut()
        .find(|s| s.id == entry.id || s.trigger.eq_ignore_ascii_case(&entry.trigger))
    {
        *existing = entry;
    } else {
        items.insert(0, entry);
    }
    write_json_atomic(&config_dir().join("shorthands.json"), &items)?;
    Ok(items)
}

pub fn delete_shorthand(id: &str) -> Result<Vec<ShorthandEntry>, String> {
    let mut items = load_shorthands();
    items.retain(|s| s.id != id);
    write_json_atomic(&config_dir().join("shorthands.json"), &items)?;
    Ok(items)
}

pub fn default_recipes() -> Vec<StudioRecipe> {
    vec![
        StudioRecipe {
            id: "recipe-ue5-shaders".to_string(),
            name: "UE5 SHADERS".to_string(),
            engine_profile_id: None,
            complexity_override: Some(4),
            target_mode: "coding_agent".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: true,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-combat-feel".to_string(),
            name: "COMBAT FEEL".to_string(),
            engine_profile_id: None,
            complexity_override: Some(4),
            target_mode: "creative_visual".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: true,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-rust-systems".to_string(),
            name: "RUST SYSTEMS".to_string(),
            engine_profile_id: None,
            complexity_override: Some(5),
            target_mode: "deep_spec".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: false,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-bug-repro".to_string(),
            name: "BUG REPRO + TDD".to_string(),
            engine_profile_id: None,
            complexity_override: Some(3),
            target_mode: "coding_agent".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: false,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-sharpen-reframe".to_string(),
            name: "SHARPEN & REFRAME".to_string(),
            engine_profile_id: None,
            complexity_override: Some(4),
            target_mode: "deep_spec".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: true,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-adversarial-review".to_string(),
            name: "ADVERSARIAL REVIEW".to_string(),
            engine_profile_id: None,
            complexity_override: Some(4),
            target_mode: "coding_agent".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: false,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-video-director".to_string(),
            name: "VIDEO DIRECTOR".to_string(),
            engine_profile_id: None,
            complexity_override: Some(3),
            target_mode: "video_production".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: false,
            is_builtin: true,
        },
        StudioRecipe {
            id: "recipe-web-design".to_string(),
            name: "WEB DESIGN".to_string(),
            engine_profile_id: None,
            complexity_override: Some(4),
            target_mode: "web_design".to_string(),
            skill_ids: Vec::new(),
            auto_select_skills: true,
            enable_web_research: true,
            is_builtin: true,
        },
    ]
}

pub fn load_recipes() -> Vec<StudioRecipe> {
    let path = config_dir().join("recipes.json");
    if !path.exists() {
        return default_recipes();
    }
    read_json_or_default(&path)
}

pub fn upsert_recipe(recipe: StudioRecipe) -> Result<Vec<StudioRecipe>, String> {
    let mut recipes = load_recipes();
    if let Some(existing) = recipes
        .iter_mut()
        .find(|r| r.id == recipe.id || r.name.eq_ignore_ascii_case(&recipe.name))
    {
        *existing = recipe;
    } else {
        recipes.push(recipe);
    }
    write_json_atomic(&config_dir().join("recipes.json"), &recipes)?;
    Ok(recipes)
}

pub fn delete_recipe(id: &str) -> Result<Vec<StudioRecipe>, String> {
    let mut recipes = load_recipes();
    recipes.retain(|r| r.id != id);
    write_json_atomic(&config_dir().join("recipes.json"), &recipes)?;
    Ok(recipes)
}

pub fn load_memory() -> MemoryStore {
    read_json_or_default(&config_dir().join("memory.json"))
}

pub fn save_memory(memory: &MemoryStore) -> Result<(), String> {
    write_json_atomic(&config_dir().join("memory.json"), memory)
}

pub fn load_pending_telemetry() -> Vec<PromptTelemetryPayload> {
    read_json_or_default(&config_dir().join("pending_telemetry.json"))
}

pub fn save_pending_telemetry(items: &[PromptTelemetryPayload]) -> Result<(), String> {
    let slice = if items.len() > 100 {
        &items[items.len() - 100..]
    } else {
        items
    };
    write_json_atomic(&config_dir().join("pending_telemetry.json"), &slice)
}

pub fn load_pending_prompts() -> Vec<HubPublishRequest> {
    read_json_or_default(&config_dir().join("pending_prompts.json"))
}

pub fn save_pending_prompts(items: &[HubPublishRequest]) -> Result<(), String> {
    let slice = if items.len() > 50 {
        &items[items.len() - 50..]
    } else {
        items
    };
    write_json_atomic(&config_dir().join("pending_prompts.json"), &slice)
}

pub fn load_voice_macros() -> Vec<VoiceMacro> {
    let path = config_dir().join("voice_macros.json");
    if !path.exists() {
        return crate::macros::default_voice_macros();
    }
    read_json_or_default(&path)
}

pub fn upsert_voice_macro(entry: VoiceMacro) -> Result<Vec<VoiceMacro>, String> {
    let mut list = load_voice_macros();
    if let Some(existing) = list
        .iter_mut()
        .find(|m| m.id == entry.id || m.trigger_phrase.eq_ignore_ascii_case(&entry.trigger_phrase))
    {
        *existing = entry;
    } else {
        list.push(entry);
    }
    write_json_atomic(&config_dir().join("voice_macros.json"), &list)?;
    Ok(list)
}

pub fn delete_voice_macro(id: &str) -> Result<Vec<VoiceMacro>, String> {
    let mut list = load_voice_macros();
    list.retain(|m| m.id != id);
    write_json_atomic(&config_dir().join("voice_macros.json"), &list)?;
    Ok(list)
}
