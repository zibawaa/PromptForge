use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use chrono::Utc;
use ignore::WalkBuilder;
use regex::Regex;
use uuid::Uuid;

use crate::models::{CoChangeEdge, EngineProfile, FileSignatureSummary, KeywordEntry};

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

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
    "rs", "cpp", "cc", "cxx", "c", "h", "hpp", "hh", "inl", "cs", "gd", "gdshader", "hlsl", "hlsli",
    "fx", "usf", "ush", "glsl", "vert", "frag", "comp", "shader", "compute", "lua", "luau", "py",
    "ts", "tsx", "js", "jsx", "mjs", "toml", "json", "uproject", "godot", "asset", "yaml", "yml",
    "cmake", "wgsl", "metal", "tscn", "unity",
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

    struct RawFileRecord {
        rel_path: String,
        signatures: Vec<String>,
        defined_symbols: Vec<String>,
        words: HashSet<String>,
    }
    let mut raw_files: Vec<RawFileRecord> = Vec::new();
    let mut symbol_owners: HashMap<String, Vec<String>> = HashMap::new();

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

        let mut file_defined_syms: Vec<String> = Vec::new();
        let ast_parsed = parse_ast_file(&ext, &content, 8);

        if let Some((_, ref defs, _)) = ast_parsed {
            for def_name in defs {
                if def_name.len() >= 3
                    && !stopwords.contains(def_name.to_lowercase().as_str())
                {
                    *symbol_counts.entry(def_name.clone()).or_insert(0) += 2;
                    bump_keyword(&mut keyword_scores, def_name, "symbol", 6);
                    if !file_defined_syms.iter().any(|s| s == def_name) {
                        file_defined_syms.push(def_name.clone());
                    }
                }
            }
        } else {
            // Non-AST languages (HLSL/GLSL/WGSL/Luau/GDScript): extract symbols via regex
            for cap in symbol_regex().captures_iter(&content) {
                if let Some(sym_match) = cap.get(1) {
                    let sym = sym_match.as_str();
                    if !stopwords.contains(sym.to_lowercase().as_str()) {
                        *symbol_counts.entry(sym.to_string()).or_insert(0) += 2;
                        bump_keyword(&mut keyword_scores, sym, "symbol", 5);
                        if !file_defined_syms.iter().any(|s| s == sym) {
                            file_defined_syms.push(sym.to_string());
                        }
                    }
                }
            }
        }

        // Structural signatures & Repo-Map metadata (up to 350 source files)
        let (signatures, ast_refs_for_kw) = if let Some((ast_sigs, _, refs)) = ast_parsed {
            if raw_files.len() < 350 {
                let rel_path = path
                    .strip_prefix(root_path)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|| path.to_string_lossy().replace('\\', "/"));

                for sig in &ast_sigs {
                    if let Some(def_name) = extract_primary_ident_from_signature(sig) {
                        if def_name.len() >= 4
                            && !stopwords.contains(def_name.to_lowercase().as_str())
                            && !file_defined_syms.iter().any(|s| s == &def_name)
                        {
                            file_defined_syms.push(def_name);
                        }
                    }
                }
                for ds in &file_defined_syms {
                    symbol_owners
                        .entry(ds.clone())
                        .or_default()
                        .push(rel_path.clone());
                }
                let file_words: HashSet<String> = refs
                    .iter()
                    .filter(|w| w.len() >= 3)
                    .take(1500)
                    .cloned()
                    .collect();
                raw_files.push(RawFileRecord {
                    rel_path,
                    signatures: ast_sigs.clone(),
                    defined_symbols: file_defined_syms,
                    words: file_words,
                });
            }
            (ast_sigs, Some(refs))
        } else {
            let sigs = extract_file_signatures(&ext, &content, 8);
            if raw_files.len() < 350 {
                let rel_path = path
                    .strip_prefix(root_path)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|| path.to_string_lossy().replace('\\', "/"));
                for sig in &sigs {
                    if let Some(def_name) = extract_primary_ident_from_signature(sig) {
                        if def_name.len() >= 4
                            && !stopwords.contains(def_name.to_lowercase().as_str())
                            && !file_defined_syms.iter().any(|s| s == &def_name)
                        {
                            file_defined_syms.push(def_name);
                        }
                    }
                }
                for ds in &file_defined_syms {
                    symbol_owners
                        .entry(ds.clone())
                        .or_default()
                        .push(rel_path.clone());
                }
                let file_words: HashSet<String> = content
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .filter(|w| w.len() >= 4)
                    .take(1500)
                    .map(ToString::to_string)
                    .collect();
                raw_files.push(RawFileRecord {
                    rel_path,
                    signatures: sigs.clone(),
                    defined_symbols: file_defined_syms,
                    words: file_words,
                });
            }
            (sigs, None)
        };
        let _ = signatures;

        // Extract CamelCase identifiers (comment-free when AST-parsed)
        if let Some(refs) = ast_refs_for_kw {
            for ident in refs {
                let lower = ident.to_lowercase();
                if !stopwords.contains(lower.as_str()) && ident.len() <= 40 {
                    *symbol_counts.entry(ident.clone()).or_insert(0) += 1;
                    let phrase = split_camel_to_phrase(&ident);
                    if !phrase.is_empty() {
                        bump_keyword(&mut keyword_scores, &phrase, category_default, 2);
                    }
                }
            }
        } else {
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

    let (git_churn_map, co_change_edges) = collect_git_churn_and_cochanges(root_path);

    let mut file_summaries: Vec<FileSignatureSummary> = raw_files
        .into_iter()
        .map(|rec| {
            let mut refs = HashSet::new();
            for word in &rec.words {
                if let Some(owners) = symbol_owners.get(word) {
                    for owner in owners {
                        if owner != &rec.rel_path {
                            refs.insert(owner.clone());
                        }
                    }
                }
            }
            let mut referenced_files: Vec<String> = refs.into_iter().collect();
            referenced_files.sort();
            referenced_files.truncate(16);

            let git_churn = git_churn_map
                .get(&rec.rel_path)
                .copied()
                .unwrap_or(0);

            FileSignatureSummary {
                rel_path: rec.rel_path,
                signatures: rec.signatures,
                defined_symbols: rec.defined_symbols.into_iter().take(12).collect(),
                referenced_files,
                git_churn,
            }
        })
        .collect();

    file_summaries.sort_by(|a, b| {
        b.git_churn
            .cmp(&a.git_churn)
            .then_with(|| b.signatures.len().cmp(&a.signatures.len()))
            .then_with(|| a.rel_path.cmp(&b.rel_path))
    });
    file_summaries.truncate(250);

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
        file_summaries,
        co_change_edges,
    })
}

fn sig_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^\s*(?:pub(?:\([^)]*\))?\s+(?:async\s+)?(?:unsafe\s+)?(?:fn|struct|enum|trait|mod)|(?:async\s+)?fn|export\s+(?:default\s+)?(?:async\s+)?(?:function|class|interface|type)|(?:public|private|protected|internal|static|virtual|override|async|\s)*(?:class|struct|enum|trait|interface|cbuffer|void|bool|int|float|double|def|func|function)\s+[A-Za-z_][A-Za-z0-9_:<>*&\s]*\(?|\[numthreads\([^\)]+\)\])",
        )
        .unwrap()
    })
}

fn tree_sitter_language_for_ext(ext: &str) -> Option<tree_sitter::Language> {
    match ext.to_ascii_lowercase().as_str() {
        "rs" => Some(tree_sitter_rust::LANGUAGE.into()),
        "cpp" | "cc" | "cxx" | "c" | "h" | "hpp" | "hh" | "inl" => {
            Some(tree_sitter_cpp::LANGUAGE.into())
        }
        "ts" => Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        "tsx" => Some(tree_sitter_typescript::LANGUAGE_TSX.into()),
        "js" | "jsx" | "mjs" => Some(tree_sitter_javascript::LANGUAGE.into()),
        "py" => Some(tree_sitter_python::LANGUAGE.into()),
        "cs" => Some(tree_sitter_c_sharp::LANGUAGE.into()),
        _ => None,
    }
}

fn find_declarator_ident<'a>(node: tree_sitter::Node<'a>, src: &'a str) -> Option<String> {
    let mut stack = vec![node];
    while let Some(curr) = stack.pop() {
        match curr.kind() {
            "identifier" | "field_identifier" | "type_identifier" => {
                let s = curr.utf8_text(src.as_bytes()).ok()?.trim();
                if s.len() >= 3 {
                    return Some(s.to_string());
                }
            }
            _ => {
                let mut cursor = curr.walk();
                let children: Vec<_> = curr.children(&mut cursor).collect();
                for ch in children.into_iter().rev() {
                    stack.push(ch);
                }
            }
        }
    }
    None
}

fn has_descendant_kind(node: tree_sitter::Node<'_>, target: &str) -> bool {
    let mut stack = vec![node];
    let mut steps = 0usize;
    while let Some(curr) = stack.pop() {
        if curr.kind() == target {
            return true;
        }
        steps += 1;
        if steps > 40 {
            continue;
        }
        let mut cursor = curr.walk();
        for ch in curr.children(&mut cursor) {
            stack.push(ch);
        }
    }
    false
}

/// Real `tree-sitter` AST extraction for `.rs`, `.c/.cpp/.h/.hpp/.hh/.inl`,
/// `.ts/.tsx`, `.js/.jsx/.mjs`, `.py`, and `.cs`.
/// Returns `(signatures, defined_idents, referenced_idents)`, skipping comments cleanly.
pub fn parse_ast_file(
    ext: &str,
    content: &str,
    max_sigs: usize,
) -> Option<(Vec<String>, Vec<String>, Vec<String>)> {
    let lang = tree_sitter_language_for_ext(ext)?;
    let bounded = if content.len() > 256 * 1024 {
        let mut cut = 256 * 1024;
        while cut > 0 && !content.is_char_boundary(cut) {
            cut -= 1;
        }
        &content[..cut]
    } else {
        content
    };

    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&lang).ok()?;
    let tree = parser.parse(bounded, None)?;

    let mut signatures: Vec<String> = Vec::new();
    let mut defined_idents: Vec<String> = Vec::new();
    let mut referenced_set: HashSet<String> = HashSet::new();
    let mut referenced_idents: Vec<String> = Vec::new();

    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if kind.contains("comment") {
            continue;
        }

        let is_cpp_proto = kind == "declaration" && has_descendant_kind(node, "function_declarator");
        let is_def = matches!(
            kind,
            "function_item"
                | "struct_item"
                | "enum_item"
                | "trait_item"
                | "impl_item"
                | "type_item"
                | "function_definition"
                | "class_specifier"
                | "struct_specifier"
                | "enum_specifier"
                | "function_declaration"
                | "method_definition"
                | "class_declaration"
                | "interface_declaration"
                | "type_alias_declaration"
                | "enum_declaration"
                | "class_definition"
                | "struct_declaration"
                | "method_declaration"
                | "constructor_declaration"
        ) || is_cpp_proto;

        if is_def {
            // Find the body node so we extract only the header / signature line(s).
            let mut body_start = node.end_byte();
            if let Some(body) = node.child_by_field_name("body") {
                body_start = body.start_byte();
            } else {
                let mut cursor = node.walk();
                for ch in node.children(&mut cursor) {
                    if matches!(
                        ch.kind(),
                        "block"
                            | "compound_statement"
                            | "declaration_list"
                            | "field_declaration_list"
                            | "enum_variant_list"
                            | "class_body"
                            | "interface_body"
                            | "statement_block"
                            | "enumerator_list"
                    ) {
                        body_start = body_start.min(ch.start_byte());
                    }
                }
            }

            if body_start > node.start_byte() && body_start <= bounded.len() {
                let raw_hdr = &bounded[node.start_byte()..body_start];
                let clean = raw_hdr
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .trim_end_matches(|c: char| matches!(c, '{' | ';' | ':' | ' '))
                    .to_string();
                if clean.len() >= 6
                    && clean.len() <= 140
                    && !signatures.iter().any(|s| s == &clean)
                    && signatures.len() < max_sigs
                {
                    signatures.push(clean);
                }
            }

            let def_name = node
                .child_by_field_name("name")
                .and_then(|n| n.utf8_text(bounded.as_bytes()).ok())
                .map(|s| s.trim().to_string())
                .or_else(|| {
                    node.child_by_field_name("type")
                        .and_then(|n| find_declarator_ident(n, bounded))
                })
                .or_else(|| {
                    node.child_by_field_name("declarator")
                        .and_then(|n| find_declarator_ident(n, bounded))
                });

            if let Some(name) = def_name {
                if name.len() >= 3 && !defined_idents.iter().any(|d| d == &name) {
                    defined_idents.push(name);
                }
            }
        }

        if matches!(
            kind,
            "identifier" | "type_identifier" | "field_identifier" | "property_identifier"
        ) {
            if let Ok(tok) = node.utf8_text(bounded.as_bytes()) {
                let t = tok.trim();
                if t.len() >= 3
                    && t.chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    && referenced_set.insert(t.to_string())
                {
                    referenced_idents.push(t.to_string());
                }
            }
        }

        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        for ch in children.into_iter().rev() {
            stack.push(ch);
        }
    }

    Some((signatures, defined_idents, referenced_idents))
}

fn extract_file_signatures(_ext: &str, content: &str, max_sigs: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in content.lines().take(500) {
        let t = line.trim();
        if t.len() < 6 || t.len() > 140 || t.starts_with("//") || t.starts_with('#') || t.starts_with("/*") {
            continue;
        }
        if sig_line_regex().is_match(t) {
            let cleaned = t
                .trim_end_matches('{')
                .trim_end_matches(';')
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !cleaned.is_empty() && !out.iter().any(|s: &String| s == &cleaned) {
                out.push(cleaned);
                if out.len() >= max_sigs {
                    break;
                }
            }
        }
    }
    out
}

fn extract_primary_ident_from_signature(sig: &str) -> Option<String> {
    let before_paren = sig.split('(').next().unwrap_or(sig);
    let last_tok = before_paren
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .rfind(|t| t.len() >= 3)?;
    Some(last_tok.to_string())
}

fn collect_git_churn_and_cochanges(
    root_path: &Path,
) -> (HashMap<String, u32>, Vec<CoChangeEdge>) {
    let mut churn: HashMap<String, u32> = HashMap::new();
    let mut pair_weights: HashMap<(String, String), u32> = HashMap::new();

    let mut cmd = Command::new("git");
    cmd.args([
        "-C",
        &root_path.to_string_lossy(),
        "log",
        "--name-only",
        "-n",
        "100",
        "--pretty=format:---",
    ]);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let Ok(output) = cmd.output() else {
        return (churn, Vec::new());
    };
    if !output.status.success() {
        return (churn, Vec::new());
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut commit_files: Vec<String> = Vec::new();

    let flush_commit = |files: &mut Vec<String>,
                        churn_map: &mut HashMap<String, u32>,
                        pairs: &mut HashMap<(String, String), u32>| {
        files.sort();
        files.dedup();
        for f in files.iter() {
            *churn_map.entry(f.clone()).or_insert(0) += 1;
        }
        // Skip giant merge/init commits (> 18 files) so co-change reflects real coupling
        if files.len() >= 2 && files.len() <= 18 {
            for i in 0..files.len() {
                for j in (i + 1)..files.len() {
                    let key = (files[i].clone(), files[j].clone());
                    *pairs.entry(key).or_insert(0) += 1;
                }
            }
        }
        files.clear();
    };

    for raw_line in text.lines() {
        let t = raw_line.trim();
        if t == "---" {
            flush_commit(&mut commit_files, &mut churn, &mut pair_weights);
            continue;
        }
        if !t.is_empty() {
            commit_files.push(t.replace('\\', "/"));
        }
    }
    flush_commit(&mut commit_files, &mut churn, &mut pair_weights);

    let mut edges: Vec<CoChangeEdge> = pair_weights
        .into_iter()
        .map(|((file_a, file_b), weight)| CoChangeEdge {
            file_a,
            file_b,
            weight,
        })
        .collect();
    edges.sort_by(|a, b| b.weight.cmp(&a.weight).then_with(|| a.file_a.cmp(&b.file_a)));
    edges.truncate(200);
    (churn, edges)
}

/// Builds a compact Aider-style elided structural Repo Map ranked by Personalized PageRank
/// over cross-file symbol reference edges + git co-change temporal coupling edges.
pub fn build_repo_map(
    profile: &EngineProfile,
    query_text: &str,
    max_chars: usize,
) -> Vec<String> {
    if profile.file_summaries.is_empty() || max_chars < 60 {
        return Vec::new();
    }

    let n = profile.file_summaries.len();
    let idx_by_path: HashMap<&str, usize> = profile
        .file_summaries
        .iter()
        .enumerate()
        .map(|(i, fs)| (fs.rel_path.as_str(), i))
        .collect();

    let query_tokens: Vec<String> = query_text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|t| t.len() >= 3)
        .map(ToString::to_string)
        .collect();

    // Personalization vector seeded by query matches + git churn prior
    let mut pers = vec![0.1f64; n];
    for (i, fs) in profile.file_summaries.iter().enumerate() {
        let mut p = 0.1 + (fs.git_churn.min(20) as f64) * 0.05;
        let path_l = fs.rel_path.to_lowercase();
        let sym_blob = fs.defined_symbols.join(" ").to_lowercase();
        let sig_blob = fs.signatures.join(" ").to_lowercase();
        for tok in &query_tokens {
            if path_l.contains(tok) {
                p += 3.0;
            }
            if sym_blob.contains(tok) {
                p += 4.5;
            }
            if sig_blob.contains(tok) {
                p += 2.0;
            }
        }
        pers[i] = p;
    }
    let pers_sum: f64 = pers.iter().sum::<f64>().max(1e-9);
    for p in &mut pers {
        *p /= pers_sum;
    }

    // Build weighted directed/undirected adjacency list (references + co-change edges)
    let mut out_edges: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for (u, fs) in profile.file_summaries.iter().enumerate() {
        for r in &fs.referenced_files {
            if let Some(&v) = idx_by_path.get(r.as_str()) {
                if u != v {
                    out_edges[u].push((v, 2.0));
                    out_edges[v].push((u, 0.8)); // bidirectional boost for callers
                }
            }
        }
    }
    for edge in &profile.co_change_edges {
        if let (Some(&u), Some(&v)) = (
            idx_by_path.get(edge.file_a.as_str()),
            idx_by_path.get(edge.file_b.as_str()),
        ) {
            if u != v {
                let w = (edge.weight.min(10) as f64) * 0.7;
                out_edges[u].push((v, w));
                out_edges[v].push((u, w));
            }
        }
    }

    let out_weight_sum: Vec<f64> = out_edges
        .iter()
        .map(|adj| adj.iter().map(|(_, w)| *w).sum::<f64>())
        .collect();

    // 12 iterations of Personalized PageRank (alpha = 0.85)
    let alpha = 0.85f64;
    let mut rank = pers.clone();
    for _ in 0..12 {
        let mut next = vec![0.0f64; n];
        let mut dangling_mass = 0.0f64;
        for u in 0..n {
            if out_weight_sum[u] <= 0.0 {
                dangling_mass += rank[u];
                continue;
            }
            let contrib = alpha * rank[u] / out_weight_sum[u];
            for &(v, w) in &out_edges[u] {
                next[v] += contrib * w;
            }
        }
        for i in 0..n {
            next[i] += ((1.0 - alpha) + alpha * dangling_mass) * pers[i];
        }
        rank = next;
    }

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        rank[b]
            .partial_cmp(&rank[a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| profile.file_summaries[a].rel_path.cmp(&profile.file_summaries[b].rel_path))
    });

    let mut lines = Vec::new();
    let mut used_chars = 0usize;
    for idx in order {
        let fs = &profile.file_summaries[idx];
        let sig_preview = if fs.signatures.is_empty() {
            fs.defined_symbols
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            fs.signatures
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(" | ")
        };
        if sig_preview.is_empty() {
            continue;
        }
        let churn_tag = if fs.git_churn > 0 {
            format!(" (churn:{})", fs.git_churn)
        } else {
            String::new()
        };
        let line = format!("{}{churn_tag}: {sig_preview}", fs.rel_path);
        if used_chars + line.len() + 4 > max_chars && !lines.is_empty() {
            break;
        }
        used_chars += line.len() + 3;
        lines.push(line);
        if lines.len() >= 14 {
            break;
        }
    }
    lines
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

        assert!(!profile.file_summaries.is_empty());
        let map_lines = build_repo_map(&profile, "parry input buffering combat controller", 1200);
        assert!(!map_lines.is_empty());
        assert!(map_lines
            .iter()
            .any(|l| l.contains("ParryStateMachine.cs") && l.contains("ParryWindowController")));
    }

    #[test]
    fn parses_real_tree_sitter_ast_signatures_and_call_edges() {
        let dir = tempdir().expect("create temp dir");
        let root = dir.path();

        fs::create_dir_all(root.join("src/combat")).unwrap();
        fs::create_dir_all(root.join("src/input")).unwrap();
        fs::create_dir_all(root.join("scripts")).unwrap();

        fs::write(
            root.join("src/combat/parry_solver.rs"),
            r#"
// fn FakeCommentedOutFunction() {}
/* struct FakeBlockCommentStruct {} */
pub struct ParryWindowState {
    pub active_ms: f32,
}

pub fn evaluate_parry_deflection(window_ms: f32) -> bool {
    window_ms > 0.0
}
"#,
        )
        .unwrap();

        fs::write(
            root.join("src/input/combat_loop.ts"),
            r#"
// function FakeIgnoredTs() {}
export class CombatLoopDriver {
    tickParry(dt: number): boolean {
        return evaluate_parry_deflection(dt);
    }
}
"#,
        )
        .unwrap();

        fs::write(
            root.join("src/combat/hitbox_trace.cpp"),
            r#"
// class FakeCommentedCppPass {};
class HitboxSweepSolver {
public:
    bool SweepArc(float radius, ParryWindowState* state) {
        return state->active_ms > 0.0f && radius > 0.0f;
    }
};
"#,
        )
        .unwrap();

        fs::write(
            root.join("scripts/analyze_frames.py"),
            r#"
# def fake_commented_py(): pass
def summarize_parry_telemetry(samples: list[float]) -> float:
    return sum(samples) / max(len(samples), 1)
"#,
        )
        .unwrap();

        let (rs_sigs, rs_defs, rs_refs) = parse_ast_file(
            "rs",
            &fs::read_to_string(root.join("src/combat/parry_solver.rs")).unwrap(),
            8,
        )
        .expect("rust AST parse succeeds");
        assert!(rs_defs.iter().any(|d| d == "ParryWindowState"));
        assert!(rs_defs.iter().any(|d| d == "evaluate_parry_deflection"));
        assert!(!rs_defs.iter().any(|d| d.contains("FakeCommented")));
        assert!(!rs_refs.iter().any(|r| r.contains("FakeBlockComment")));
        assert!(rs_sigs.iter().any(|s| s.contains("evaluate_parry_deflection")));

        let (_, py_defs, _) = parse_ast_file(
            "py",
            &fs::read_to_string(root.join("scripts/analyze_frames.py")).unwrap(),
            8,
        )
        .expect("python AST parse succeeds");
        assert!(py_defs.iter().any(|d| d == "summarize_parry_telemetry"));
        assert!(!py_defs.iter().any(|d| d == "fake_commented_py"));

        let profile = scan_directory(root).expect("scan repo with multi-language ASTs");
        assert!(!profile.symbols.iter().any(|s| s.contains("FakeCommented")));

        let ts_summary = profile
            .file_summaries
            .iter()
            .find(|f| f.rel_path.ends_with("combat_loop.ts"))
            .expect("combat_loop.ts summary exists");
        assert!(
            ts_summary
                .referenced_files
                .iter()
                .any(|rf| rf.ends_with("parry_solver.rs")),
            "AST call reference from TypeScript to Rust symbol builds call edge"
        );
    }
}
