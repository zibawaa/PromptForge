use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use chrono::Utc;
use ignore::WalkBuilder;
use regex::Regex;
use uuid::Uuid;

use crate::models::{EngineProfile, KeywordEntry};

const MAX_FILES_SCANNED: usize = 6_000;
const MAX_FILE_BYTES: u64 = 512 * 1024;

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "binaries",
    "intermediate",
    "deriveddatacache",
    "saved",
    "library",
    "temp",
    "obj",
    "build",
    "dist",
    ".vs",
    ".idea",
    "__pycache__",
];

const SOURCE_EXTENSIONS: &[&str] = &[
    "rs", "cpp", "cc", "cxx", "c", "h", "hpp", "inl", "cs", "gd", "gdshader", "hlsl", "hlsli",
    "fx", "usf", "ush", "glsl", "vert", "frag", "comp", "shader", "compute", "lua", "luau", "py",
    "ts", "tsx", "js", "jsx", "toml", "json", "uproject", "godot", "asset", "yaml", "yml", "cmake",
    "wgsl", "metal", "tscn", "unity",
];

const SHADER_EXTENSIONS: &[&str] = &[
    "hlsl", "hlsli", "fx", "usf", "ush", "glsl", "vert", "frag", "comp", "shader", "compute",
    "gdshader", "wgsl", "metal",
];

const STOPWORDS: &[&str] = &[
    "util", "utils", "helper", "helpers", "index", "main", "test", "tests", "data", "string",
    "strings", "value", "values", "item", "items", "config", "error", "errors", "result", "results",
    "option", "options", "state", "props", "args", "self", "this", "true", "false", "null", "none",
    "void", "return", "const", "public", "private", "protected", "static", "struct", "class",
    "enum", "interface", "trait", "impl", "function", "override", "virtual", "inline", "float",
    "double", "bool", "int32", "uint32", "uint64", "int64", "size_t", "include", "import", "export",
    "default", "module", "typename", "template", "namespace", "using", "typedef", "auto", "final",
    "match", "async", "await", "where", "super", "crate", "pub", "mut", "let", "var", "from",
    "into", "with", "for", "that", "have", "get", "set", "new", "init", "update", "handle", "type",
    "name", "path", "file", "list", "info", "base", "node", "core", "common", "shared", "internal",
];

const KNOWN_SUBSYSTEMS: &[&str] = &[
    "rendering",
    "renderer",
    "shaders",
    "shader",
    "graphics",
    "lighting",
    "shadows",
    "physics",
    "collision",
    "ai",
    "behavior",
    "navigation",
    "navmesh",
    "audio",
    "sound",
    "combat",
    "gameplay",
    "animation",
    "anim",
    "rigging",
    "networking",
    "network",
    "replication",
    "ecs",
    "camera",
    "input",
    "ui",
    "hud",
    "streaming",
    "world",
    "terrain",
    "vfx",
    "particles",
    "compute",
    "memory",
    "threading",
    "jobs",
    "assets",
    "tools",
    "editor",
    "postprocess",
    "dx12",
    "vulkan",
];

const DOMAIN_PHRASES: &[&str] = &[
    "async_compute",
    "shadow_cascade",
    "cascaded_shadow",
    "behavior_tree",
    "blackboard",
    "hit_detection",
    "hitbox",
    "hurtbox",
    "deferred_lighting",
    "forward_plus",
    "clustered_shading",
    "frame_pacing",
    "fixed_timestep",
    "ray_marching",
    "ray_tracing",
    "state_machine",
    "input_buffering",
    "coyote_time",
    "frustum_culling",
    "occlusion_culling",
    "render_graph",
    "frame_graph",
    "draw_indirect",
    "multi_draw_indirect",
    "root_motion",
    "inverse_kinematics",
    "spatial_hash",
    "quadtree",
    "octree",
    "bvh",
    "navmesh",
    "rollback_netcode",
    "client_prediction",
    "lag_compensation",
    "object_pool",
    "ring_buffer",
    "double_buffer",
    "command_buffer",
    "swap_chain",
    "descriptor_heap",
    "pipeline_state",
    "compute_shader",
    "vertex_buffer",
    "index_buffer",
    "constant_buffer",
    "structured_buffer",
    "rw_texture",
    "mipmap",
    "anisotropic",
    "pbr",
    "brdf",
    "ssao",
    "ssr",
    "taa",
    "dlss",
    "fsr",
    "bloom",
    "tonemap",
    "tone_mapping",
    "hdr",
    "lumen",
    "nanite",
    "ragdoll",
    "rigid_body",
    "character_controller",
    "swept_aabb",
    "gjk",
    "epa",
];

fn symbol_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:class|struct|enum|trait|interface|cbuffer|UCLASS\([^)]*\)\s*class|USTRUCT\([^)]*\)\s*struct)\s+([A-Z][A-Za-z0-9_]{2,48})").unwrap()
    })
}

fn camel_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]+){1,4})\b").unwrap())
}

fn snake_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([a-z][a-z0-9]{2,}_[a-z0-9_]{3,36})\b").unwrap())
}

pub fn scan_directory(root_path: &Path) -> Result<EngineProfile, String> {
    if !root_path.exists() || !root_path.is_dir() {
        return Err(format!(
            "Target directory does not exist or is not a folder: {}",
            root_path.display()
        ));
    }

    let stopwords: HashSet<&str> = STOPWORDS.iter().copied().collect();
    let known_subsystems: HashSet<&str> = KNOWN_SUBSYSTEMS.iter().copied().collect();

    let mut file_count: usize = 0;
    let mut shader_file_count: usize = 0;
    let mut lang_counts: HashMap<String, usize> = HashMap::new();
    let mut detected_engines: HashSet<String> = HashSet::new();
    let mut subsystems_found: HashMap<String, usize> = HashMap::new();
    let mut symbol_counts: HashMap<String, usize> = HashMap::new();
    let mut keyword_scores: HashMap<String, (String, u32)> = HashMap::new();

    let walker = WalkBuilder::new(root_path)
        .require_git(false)
        .max_depth(Some(10))
        .filter_entry(|entry| {
            if entry.depth() > 0 && entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if SKIP_DIRS.iter().any(|&skip| name == skip) {
                    return false;
                }
            }
            true
        })
        .build();

    for entry in walker {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }

        // Track subsystem folder names from relative path
        if let Ok(rel) = path.strip_prefix(root_path) {
            for comp in rel.components() {
                let seg = comp.as_os_str().to_string_lossy().to_lowercase();
                if known_subsystems.contains(seg.as_str()) {
                    *subsystems_found.entry(seg).or_insert(0) += 1;
                }
            }
        }

        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        // Engine file-extension signals even before content read
        match ext.as_str() {
            "uproject" | "usf" | "ush" => {
                detected_engines.insert("Unreal Engine".to_string());
            }
            "unity" => {
                detected_engines.insert("Unity".to_string());
            }
            "godot" | "gd" | "gdshader" | "tscn" => {
                detected_engines.insert("Godot Engine".to_string());
            }
            "rbxl" | "rbxlx" | "luau" => {
                detected_engines.insert("Roblox / Luau".to_string());
            }
            "hlsl" | "hlsli" | "fx" => {
                detected_engines.insert("HLSL / DirectX Shader Pipeline".to_string());
            }
            "glsl" | "vert" | "frag" | "comp" => {
                detected_engines.insert("GLSL / Vulkan / OpenGL Pipeline".to_string());
            }
            _ => {}
        }

        let path_str_lower = path.to_string_lossy().to_lowercase();
        if path_str_lower.contains("projectsettings") && path_str_lower.ends_with("projectversion.asset")
        {
            detected_engines.insert("Unity".to_string());
        }

        if !SOURCE_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }

        let Ok(meta) = fs::metadata(path) else { continue };
        if meta.len() > MAX_FILE_BYTES {
            continue;
        }

        file_count += 1;
        if file_count > MAX_FILES_SCANNED {
            break;
        }

        if let Some(lang) = map_ext_to_language(&ext) {
            *lang_counts.entry(lang.to_string()).or_insert(0) += 1;
        }
        if SHADER_EXTENSIONS.contains(&ext.as_str()) {
            shader_file_count += 1;
        }

        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };

        // Engine & framework heuristics from file content
        detect_engines_from_content(&ext, &content, &mut detected_engines);

        let is_shader = SHADER_EXTENSIONS.contains(&ext.as_str());
        let category_default = if is_shader { "shader" } else { "pattern" };

        // Extract explicit symbols (classes, structs, enums, traits, cbuffers)
        for cap in symbol_regex().captures_iter(&content) {
            if let Some(sym_match) = cap.get(1) {
                let sym = sym_match.as_str();
                if !stopwords.contains(sym.to_lowercase().as_str()) {
                    *symbol_counts.entry(sym.to_string()).or_insert(0) += 2;
                    bump_keyword(&mut keyword_scores, sym, "symbol", 5);
                }
            }
        }

        // Extract CamelCase identifiers
        for cap in camel_regex().captures_iter(&content) {
            if let Some(m) = cap.get(1) {
                let ident = m.as_str();
                let lower = ident.to_lowercase();
                if !stopwords.contains(lower.as_str()) && ident.len() <= 40 {
                    *symbol_counts.entry(ident.to_string()).or_insert(0) += 1;
                    let phrase = split_camel_to_phrase(ident);
                    if !phrase.is_empty() {
                        bump_keyword(&mut keyword_scores, &phrase, category_default, 2);
                    }
                }
            }
        }

        // Extract snake_case compound terms
        for cap in snake_regex().captures_iter(&content) {
            if let Some(m) = cap.get(1) {
                let term = m.as_str();
                if !stopwords.contains(term) {
                    let clean = term.replace('_', " ");
                    bump_keyword(&mut keyword_scores, &clean, category_default, 2);
                }
            }
        }

        // Check high-value domain phrases directly
        let lower_content = content.to_lowercase();
        for &phrase in DOMAIN_PHRASES {
            let spaced = phrase.replace('_', " ");
            if lower_content.contains(phrase) || lower_content.contains(&spaced) {
                let cat = if is_shader { "shader" } else { "engine" };
                bump_keyword(&mut keyword_scores, &spaced, cat, 8);
            }
        }
    }

    // Add subsystems as high-value keywords
    let mut subsystems_sorted: Vec<(String, usize)> = subsystems_found.into_iter().collect();
    subsystems_sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let subsystems: Vec<String> = subsystems_sorted
        .iter()
        .take(20)
        .map(|(s, count)| {
            bump_keyword(&mut keyword_scores, s, "subsystem", (*count as u32).min(20) + 10);
            s.clone()
        })
        .collect();

    // Add detected engines as high-weight keywords
    let mut engines_vec: Vec<String> = detected_engines.into_iter().collect();
    engines_vec.sort();
    for eng in &engines_vec {
        bump_keyword(&mut keyword_scores, eng, "engine", 45);
    }

    let mut langs_sorted: Vec<(String, usize)> = lang_counts.into_iter().collect();
    langs_sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let primary_languages: Vec<String> = langs_sorted.into_iter().take(6).map(|(l, _)| l).collect();

    let mut symbols_sorted: Vec<(String, usize)> = symbol_counts.into_iter().collect();
    symbols_sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let symbols: Vec<String> = symbols_sorted.into_iter().take(40).map(|(s, _)| s).collect();

    let mut kw_vec: Vec<KeywordEntry> = keyword_scores
        .into_iter()
        .map(|(term, (category, weight))| KeywordEntry {
            term,
            category,
            weight,
        })
        .collect();
    kw_vec.sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| a.term.cmp(&b.term)));
    kw_vec.truncate(60);

    // Normalize weights to 1..=100
    let max_w = kw_vec.first().map(|k| k.weight).unwrap_or(1).max(1);
    for k in &mut kw_vec {
        k.weight = ((k.weight as f32 / max_w as f32) * 100.0).round().clamp(1.0, 100.0) as u32;
    }

    let folder_name = root_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Scanned Engine")
        .to_string();

    let mut architecture_notes = Vec::new();
    if !engines_vec.is_empty() {
        architecture_notes.push(format!("Detected engines/runtimes: {}", engines_vec.join(", ")));
    }
    if !primary_languages.is_empty() {
        architecture_notes.push(format!("Primary languages: {}", primary_languages.join(", ")));
    }
    if shader_file_count > 0 {
        architecture_notes.push(format!(
            "Contains {shader_file_count} GPU shader/compute files"
        ));
    }
    if !subsystems.is_empty() {
        let preview: Vec<&str> = subsystems.iter().take(8).map(String::as_str).collect();
        architecture_notes.push(format!("Key subsystems: {}", preview.join(", ")));
    }

    Ok(EngineProfile {
        id: Uuid::new_v4().to_string(),
        name: folder_name,
        root_path: root_path.to_string_lossy().to_string(),
        detected_engines: engines_vec,
        primary_languages,
        file_count,
        scanned_at: Utc::now().to_rfc3339(),
        subsystems,
        keywords: kw_vec,
        symbols,
        architecture_notes,
    })
}

fn bump_keyword(
    map: &mut HashMap<String, (String, u32)>,
    term: &str,
    category: &str,
    delta: u32,
) {
    let clean = term.trim();
    if clean.len() < 3 {
        return;
    }
    let key = clean.to_lowercase();
    let entry = map
        .entry(key)
        .or_insert_with(|| (category.to_string(), 0));
    entry.1 = entry.1.saturating_add(delta);
    // Prefer stronger categories over generic pattern
    if category == "engine" || (category == "shader" && entry.0 == "pattern") {
        entry.0 = category.to_string();
    }
}

fn split_camel_to_phrase(ident: &str) -> String {
    let mut out = String::with_capacity(ident.len() + 6);
    for (i, ch) in ident.char_indices() {
        if i > 0 && ch.is_uppercase() {
            out.push(' ');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

fn map_ext_to_language(ext: &str) -> Option<&'static str> {
    match ext {
        "rs" => Some("Rust"),
        "cpp" | "cc" | "cxx" | "h" | "hpp" | "inl" => Some("C++"),
        "c" => Some("C"),
        "cs" => Some("C#"),
        "gd" => Some("GDScript"),
        "hlsl" | "hlsli" | "fx" | "usf" | "ush" => Some("HLSL"),
        "glsl" | "vert" | "frag" | "comp" | "gdshader" => Some("GLSL"),
        "wgsl" => Some("WGSL"),
        "shader" | "compute" => Some("ShaderLab / Compute"),
        "lua" | "luau" => Some("Lua / Luau"),
        "py" => Some("Python"),
        "ts" | "tsx" => Some("TypeScript"),
        "js" | "jsx" => Some("JavaScript"),
        _ => None,
    }
}

fn detect_engines_from_content(
    ext: &str,
    content: &str,
    detected_engines: &mut HashSet<String>,
) {
    if content.contains("UCLASS")
        || content.contains("UPROPERTY")
        || content.contains("FVector")
        || content.contains("UGameplayStatics")
    {
        detected_engines.insert("Unreal Engine".to_string());
    }
    if content.contains("MonoBehaviour")
        || content.contains("ScriptableObject")
        || content.contains("UnityEngine")
    {
        detected_engines.insert("Unity".to_string());
    }
    if content.contains("ID3D12") || content.contains("D3D12_") || content.contains("IDXGISwapChain")
    {
        detected_engines.insert("DirectX 12".to_string());
    }
    if content.contains("VkPipeline")
        || content.contains("VkCommandBuffer")
        || content.contains("vkCmdDispatch")
    {
        detected_engines.insert("Vulkan".to_string());
    }
    if content.contains("glDispatchCompute") || content.contains("glDrawElements") {
        detected_engines.insert("OpenGL".to_string());
    }
    if content.contains("ReplicatedStorage") || content.contains("RunService") {
        detected_engines.insert("Roblox / Luau".to_string());
    }
    if ext == "toml" {
        if content.contains("bevy") {
            detected_engines.insert("Bevy Engine".to_string());
        }
        if content.contains("wgpu") {
            detected_engines.insert("wgpu".to_string());
        }
        if content.contains("tauri") {
            detected_engines.insert("Tauri".to_string());
        }
    }
    if ext == "json" {
        if content.contains("\"react\"") || content.contains("\"next\"") {
            detected_engines.insert("React / Web App".to_string());
        }
    }
    if content.contains("rage::") || content.contains("grcDevice") || content.contains("fwEntity") {
        detected_engines.insert("RAGE / Custom C++ Engine".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn scans_game_engine_fixture_and_respects_gitignore() {
        let dir = tempdir().expect("create temp dir");
        let root = dir.path();

        fs::write(root.join(".gitignore"), "IgnoredBuild/\n*.ignored\n").unwrap();
        fs::create_dir_all(root.join("Source/Rendering")).unwrap();
        fs::create_dir_all(root.join("Source/Combat")).unwrap();
        fs::create_dir_all(root.join("Shaders")).unwrap();
        fs::create_dir_all(root.join("IgnoredBuild")).unwrap();

        fs::write(root.join("MyGame.uproject"), r#"{"EngineAssociation":"5.4"}"#).unwrap();
        fs::write(
            root.join("Source/Rendering/ShadowCascadePass.cpp"),
            r#"
#include "ShadowCascadePass.h"
UCLASS()
class UShadowCascadePass {
    // Uses async_compute and render_graph with ID3D12GraphicsCommandList
    void ExecuteShadowCascade(FRDGBuilder& GraphBuilder);
};
"#,
        )
        .unwrap();
        fs::write(
            root.join("Source/Combat/ParryStateMachine.cs"),
            r#"
public class ParryWindowController : MonoBehaviour {
    public float input_buffering_window = 0.15f;
}
"#,
        )
        .unwrap();
        fs::write(
            root.join("Shaders/DeferredLighting.hlsl"),
            r#"
cbuffer FrameConstants { float4x4 InvViewProj; };
[numthreads(8, 8, 1)]
void DeferredLightingCS() { /* async_compute brdf */ }
"#,
        )
        .unwrap();
        fs::write(
            root.join("IgnoredBuild/SecretIgnoredSymbol.cpp"),
            "class ShouldNeverAppearInScan { int x; };",
        )
        .unwrap();

        let profile = scan_directory(root).expect("scan succeeds");
        assert!(profile.detected_engines.iter().any(|e| e == "Unreal Engine"));
        assert!(profile.detected_engines.iter().any(|e| e == "Unity"));
        assert!(profile.subsystems.iter().any(|s| s == "rendering"));
        assert!(profile.subsystems.iter().any(|s| s == "combat"));
        assert!(profile.subsystems.iter().any(|s| s == "shaders"));
        assert!(profile.symbols.iter().any(|s| s == "UShadowCascadePass"));
        assert!(profile.symbols.iter().any(|s| s == "ParryWindowController"));
        assert!(!profile
            .symbols
            .iter()
            .any(|s| s.contains("ShouldNeverAppearInScan")));
        assert!(profile
            .keywords
            .iter()
            .any(|k| k.term.contains("async compute") || k.term.contains("shadow cascade")));
    }
}
