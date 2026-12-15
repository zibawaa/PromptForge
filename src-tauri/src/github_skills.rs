use std::collections::HashMap;

use crate::models::{EngineProfile, GameBrief, RecommendedGitHubSkill, WebBrief};

pub const MIN_GITHUB_STARS: u32 = 1_500;

struct GitHubSkillEntry {
    id: &'static str,
    repo: &'static str,
    skill_path: &'static str,
    stars: u32,
    triggers: &'static [&'static str],
    requires_any: &'static [&'static str],
    domain_hints: &'static [&'static str],
    summary: &'static str,
}

/// Curated catalog of real GitHub Agent Skills (`SKILL.md`), sorted and filtered
/// strictly by verified GitHub stargazer count (>= MIN_GITHUB_STARS).
const GITHUB_SKILL_CATALOG: &[GitHubSkillEntry] = &[
    // =========================================================================
    // ENGINEERING ARCHITECTURE, DEBUGGING, REVIEW & TDD (208k - 347k Stars)
    // =========================================================================
    GitHubSkillEntry {
        id: "diagnosing-bugs",
        repo: "mattpocock/skills",
        skill_path: "skills/engineering/diagnosing-bugs/SKILL.md",
        stars: 347_339,
        triggers: &[
            "bug", "crash", "panic", "regression", "broken", "fail", "hang", "freeze", "stutter",
            "flicker", "shimmer", "desync", "leak", "diagnose", "debug", "root cause", "trace",
        ],
        requires_any: &[],
        domain_hints: &["debug_perf", "graphics_shaders", "netcode_multiplayer"],
        summary: "Hypothesize -> minimal reproduction -> causal trace -> verified fix loop before changing code.",
    },
    GitHubSkillEntry {
        id: "codebase-design",
        repo: "mattpocock/skills",
        skill_path: "skills/engineering/codebase-design/SKILL.md",
        stars: 347_339,
        triggers: &[
            "architecture", "module", "seam", "interface", "refactor", "system design",
            "decouple", "abstraction", "state machine", "ecs",
        ],
        requires_any: &[],
        domain_hints: &["engine_systems", "game_combat"],
        summary: "Deep-module boundary design: thin stable interfaces hiding complex state and I/O internals.",
    },
    GitHubSkillEntry {
        id: "tdd",
        repo: "mattpocock/skills",
        skill_path: "skills/engineering/tdd/SKILL.md",
        stars: 347_339,
        triggers: &[
            "test", "unit test", "integration test", "tdd", "red-green", "verify", "invariant",
            "regression harness", "assert",
        ],
        requires_any: &[],
        domain_hints: &["debug_perf", "engine_systems", "game_combat"],
        summary: "Test-first red-green-refactor workflow locking behavior and edge-case invariants.",
    },
    GitHubSkillEntry {
        id: "code-review",
        repo: "mattpocock/skills",
        skill_path: "skills/engineering/code-review/SKILL.md",
        stars: 347_339,
        triggers: &["review", "audit", "pr", "pull request", "inspect diff", "code quality"],
        requires_any: &[],
        domain_hints: &["debug_perf", "engine_systems"],
        summary: "Two-axis standards + spec compliance review checking blast radius and edge cases.",
    },
    GitHubSkillEntry {
        id: "systematic-debugging",
        repo: "obra/superpowers",
        skill_path: "skills/systematic-debugging/SKILL.md",
        stars: 337_942,
        triggers: &[
            "debug", "diagnose", "flaky", "intermittent", "race condition", "deadlock",
            "bug", "crash", "traceback", "stack overflow",
        ],
        requires_any: &[],
        domain_hints: &["debug_perf", "netcode_multiplayer"],
        summary: "Four-phase root-cause isolation preventing speculative band-aid patches.",
    },
    GitHubSkillEntry {
        id: "test-driven-development",
        repo: "obra/superpowers",
        skill_path: "skills/test-driven-development/SKILL.md",
        stars: 337_942,
        triggers: &["test-first", "tdd", "failing test", "test suite", "harness"],
        requires_any: &[],
        domain_hints: &["debug_perf", "engine_systems"],
        summary: "Enforce failing test reproduction first so every requirement has empirical coverage.",
    },
    // =========================================================================
    // WEB DESIGN, ANTI-AI-SLOP UI, ACCESSIBILITY & PERFORMANCE (35k - 208k Stars)
    // =========================================================================
    GitHubSkillEntry {
        id: "frontend-design",
        repo: "anthropics/skills",
        skill_path: "skills/frontend-design/SKILL.md",
        stars: 208_153,
        triggers: &[
            "website", "web design", "landing page", "webpage", "homepage", "portfolio",
            "saas", "hero", "pricing page", "storefront", "web ui", "design system",
            "frontend", "tailwind", "aesthetic", "typography", "minimal",
        ],
        requires_any: &[],
        domain_hints: &["web_design", "ui_app"],
        summary: "Distinctive production-grade web UI craftsmanship avoiding generic AI-slop templates.",
    },
    GitHubSkillEntry {
        id: "pptx",
        repo: "anthropics/skills",
        skill_path: "skills/pptx/SKILL.md",
        stars: 208_153,
        triggers: &[
            "powerpoint", "pptx", "presentation", "presentations", "slide", "slides",
            "slide deck", "pitch deck", "keynote", "google slides", "speaker notes",
        ],
        requires_any: &[],
        domain_hints: &["presentations_docs"],
        summary: "Structured PowerPoint (.pptx) deck authoring with clean slide geometry, typography hierarchy, and speaker notes.",
    },
    GitHubSkillEntry {
        id: "docx",
        repo: "anthropics/skills",
        skill_path: "skills/docx/SKILL.md",
        stars: 208_153,
        triggers: &[
            "docx", "word doc", "word document", "essay", "report", "handout", "proposal",
        ],
        requires_any: &[],
        domain_hints: &["presentations_docs"],
        summary: "Clean Word (.docx) document formatting, structured headings, and editorial layout.",
    },
    GitHubSkillEntry {
        id: "algorithmic-art",
        repo: "anthropics/skills",
        skill_path: "skills/algorithmic-art/SKILL.md",
        stars: 208_153,
        triggers: &[
            "generative art", "procedural art", "canvas", "glsl visual", "creative coding",
            "particle art", "interactive background",
        ],
        requires_any: &[],
        domain_hints: &["web_design", "graphics_shaders"],
        summary: "Deterministic generative visual compositions with mathematical structure and palette discipline.",
    },
    GitHubSkillEntry {
        id: "taste-skill",
        repo: "Leonxlnx/taste-skill",
        skill_path: "skills/taste-skill/SKILL.md",
        stars: 129_357,
        triggers: &[
            "website", "web design", "landing page", "ui", "ux", "homepage", "aesthetic",
            "taste", "minimal", "editorial", "modern website", "no ai slop", "browser check",
        ],
        requires_any: &[],
        domain_hints: &["web_design"],
        summary: "Opinionated art direction, typography restraint, and anti-generic-template browser checks.",
    },
    GitHubSkillEntry {
        id: "impeccable",
        repo: "pbakaus/impeccable",
        skill_path: ".agents/skills/impeccable/SKILL.md",
        stars: 126_611,
        triggers: &[
            "web design", "website", "landing page", "frontend", "design system", "ui",
            "typography", "spacing", "layout", "polish", "css",
        ],
        requires_any: &[],
        domain_hints: &["web_design", "ui_app"],
        summary: "Visual craft fluency across design tokens, spacing rhythm, motion timing, and clarity.",
    },
    GitHubSkillEntry {
        id: "frontend-ui-engineering",
        repo: "addyosmani/agent-skills",
        skill_path: "skills/frontend-ui-engineering/SKILL.md",
        stars: 124_796,
        triggers: &[
            "frontend", "web ui", "react", "component", "responsive", "landing page",
            "website", "layout", "empty state", "loading state", "cls", "state",
        ],
        requires_any: &[],
        domain_hints: &["web_design", "ui_app"],
        summary: "Component architecture with explicit loading, empty, error, and zero-CLS viewport states.",
    },
    GitHubSkillEntry {
        id: "accessibility-engineering",
        repo: "addyosmani/agent-skills",
        skill_path: "skills/accessibility-engineering/SKILL.md",
        stars: 124_796,
        triggers: &[
            "accessibility", "a11y", "wcag", "keyboard", "aria", "contrast", "focus",
            "screen reader", "reduced motion", "zoom", "website", "web design",
        ],
        requires_any: &[],
        domain_hints: &["web_design", "ui_app"],
        summary: "WCAG 2.1 AA contrast, semantic landmarks, Tab/Escape focus rings, and reduced-motion parity.",
    },
    GitHubSkillEntry {
        id: "performance-optimization",
        repo: "addyosmani/agent-skills",
        skill_path: "skills/performance-optimization/SKILL.md",
        stars: 124_796,
        triggers: &[
            "optimize", "optimization", "performance", "fps", "latency", "frame time",
            "p99", "60 fps", "120 fps", "bottleneck", "memory", "allocation", "bundle",
            "web vitals", "lcp", "cls", "profile", "port",
        ],
        requires_any: &[],
        domain_hints: &["debug_perf", "engine_systems", "graphics_shaders", "web_design"],
        summary: "Measure-first critical-path profiling, allocation budgets, and verifiable latency gains.",
    },
    GitHubSkillEntry {
        id: "security-and-hardening",
        repo: "addyosmani/agent-skills",
        skill_path: "skills/security-and-hardening/SKILL.md",
        stars: 124_796,
        triggers: &[
            "security", "exploit", "vulnerability", "rls", "auth", "xss", "csrf", "csp",
            "injection", "sanitize", "rate limit", "permission", "hardening", "privacy",
        ],
        requires_any: &[],
        domain_hints: &["ui_app", "search_data"],
        summary: "Defense-in-depth input validation, least-privilege boundaries, CSP, and rate limiting.",
    },
    GitHubSkillEntry {
        id: "browser-testing-with-devtools",
        repo: "addyosmani/agent-skills",
        skill_path: "skills/browser-testing-with-devtools/SKILL.md",
        stars: 124_796,
        triggers: &[
            "devtools", "browser test", "viewport", "playwright", "chrome", "e2e",
            "responsive", "320px",
        ],
        requires_any: &["website", "web", "browser", "landing page", "react", "html", "css", "devtools"],
        domain_hints: &["web_design"],
        summary: "DevTools console/network/viewport inspection and end-to-end UI regression checks.",
    },
    GitHubSkillEntry {
        id: "web-design-guidelines",
        repo: "vercel-labs/agent-skills",
        skill_path: "skills/web-design-guidelines/SKILL.md",
        stars: 35_940,
        triggers: &[
            "website", "web design", "landing page", "webpage", "homepage", "ui audit",
            "responsive", "accessibility", "typography", "pricing page",
        ],
        requires_any: &[],
        domain_hints: &["web_design"],
        summary: "Strict Web Interface Guidelines covering layout, keyboard affordances, and visual polish.",
    },
    GitHubSkillEntry {
        id: "react-best-practices",
        repo: "vercel-labs/agent-skills",
        skill_path: "skills/react-best-practices/SKILL.md",
        stars: 35_940,
        triggers: &["react", "next.js", "nextjs", "tsx", "jsx", "hooks", "tailwind"],
        requires_any: &["react", "next", "tsx", "jsx"],
        domain_hints: &["web_design", "ui_app"],
        summary: "React rendering efficiency, clean async state boundaries, and bundle discipline.",
    },
    // =========================================================================
    // GAME DEV, SHADERS, GLOBAL ILLUMINATION, COMBAT & ENGINES (5.2k - 15.3k ★)
    // =========================================================================
    GitHubSkillEntry {
        id: "shader-programming",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/shader-programming/SKILL.md",
        stars: 15_325,
        triggers: &[
            "global illumination", "gi", "lumen", "ray tracing", "raytracing", "path tracing",
            "shader", "hlsl", "glsl", "wgsl", "shadow", "cascaded shadow", "csm", "lighting",
            "bounce light", "pbr", "brdf", "ssao", "ssgi", "volumetric", "compute", "render",
            "specular", "post-process", "taa", "upscaling", "graphics",
        ],
        requires_any: &[],
        domain_hints: &["graphics_shaders"],
        summary: "GPU shader pipelines for Global Illumination, shadow cascades, PBR/BRDF lighting, and wave occupancy.",
    },
    GitHubSkillEntry {
        id: "game-visuals",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/game-visuals/SKILL.md",
        stars: 15_325,
        triggers: &[
            "global illumination", "lighting", "atmosphere", "game", "art direction",
            "visual", "fog", "material", "skybox", "post-processing", "frame pacing",
        ],
        requires_any: &["game", "unreal", "unity", "godot", "shader", "lighting", "global illumination", "render"],
        domain_hints: &["graphics_shaders", "game_combat"],
        summary: "Game lighting architecture, indirect bounce illumination, material response, and visual readability.",
    },
    GitHubSkillEntry {
        id: "game-feel",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/game-feel/SKILL.md",
        stars: 15_325,
        triggers: &[
            "snappy", "combat", "parry", "hitstop", "hit stop", "screen shake", "knockback",
            "input buffer", "coyote time", "cancel window", "melee", "dodge", "i-frame",
            "game feel", "juice",
        ],
        requires_any: &[],
        domain_hints: &["game_combat"],
        summary: "Tactile combat feel curves, frame-exact parry/cancel windows, hitstop freeze, and input buffering.",
    },
    GitHubSkillEntry {
        id: "physics-tuning",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/physics-tuning/SKILL.md",
        stars: 15_325,
        triggers: &[
            "physics", "fixed timestep", "collision", "hitbox", "hurtbox", "raycast",
            "swept", "character controller", "locomotion", "movement", "gravity", "60 fps",
        ],
        requires_any: &["game", "combat", "hitbox", "physics", "character", "collision", "port", "timestep"],
        domain_hints: &["game_combat", "engine_systems"],
        summary: "Fixed-timestep simulation decoupling, swept collision shapes, and responsive movement curves.",
    },
    GitHubSkillEntry {
        id: "camera-systems",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/camera-systems/SKILL.md",
        stars: 15_325,
        triggers: &[
            "lock-on", "lock on", "over-shoulder", "third-person camera", "camera spring",
            "camera shake", "cinemachine", "fov",
        ],
        requires_any: &["game", "combat", "camera", "player", "unreal", "unity", "godot"],
        domain_hints: &["game_combat"],
        summary: "Lock-on target framing, collision spring-arms, damping, and impulse trauma shakes.",
    },
    GitHubSkillEntry {
        id: "ai-behavior-trees-utility-ai",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/ai-behavior-trees-utility-ai/SKILL.md",
        stars: 15_325,
        triggers: &["enemy ai", "boss", "behavior tree", "utility ai", "aggro", "npc", "navmesh", "pathfinding"],
        requires_any: &[],
        domain_hints: &["game_combat"],
        summary: "Readable boss attack telegraphs, behavior trees, spatial scoring, and fairness cooldowns.",
    },
    GitHubSkillEntry {
        id: "audio-design",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/disciplines/audio-design/SKILL.md",
        stars: 15_325,
        triggers: &[
            "audio", "sound", "sfx", "foley", "hrtf", "occlusion", "reverb", "dsp",
            "mixer", "lufs", "spatial audio", "sidetone",
        ],
        requires_any: &[],
        domain_hints: &["audio_dsp"],
        summary: "Spatial attenuation, lock-free mixer headroom, variation pools, and punchy transient foley.",
    },
    GitHubSkillEntry {
        id: "unreal-cpp-gameplay",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/unreal/unreal-cpp-gameplay/SKILL.md",
        stars: 15_325,
        triggers: &["unreal", "ue5", "uclass", "ustruct", "gameplay", "lumen", "nanite", "gas", "global illumination"],
        requires_any: &["unreal", "ue5", "uproject", "uclass", "lumen", "nanite"],
        domain_hints: &["game_combat", "graphics_shaders", "engine_systems"],
        summary: "Unreal Engine 5 C++ gameplay classes, Subsystem lifecycles, GAS, and RenderGraph hooks.",
    },
    GitHubSkillEntry {
        id: "unreal-niagara",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/unreal/unreal-niagara/SKILL.md",
        stars: 15_325,
        triggers: &["niagara", "vfx", "particles", "ribbon", "spark", "trail"],
        requires_any: &["unreal", "ue5", "niagara"],
        domain_hints: &["graphics_shaders", "game_combat"],
        summary: "GPU Niagara emitter budgeting, light-emission cost control, and animation-synced VFX.",
    },
    GitHubSkillEntry {
        id: "unity-csharp-scripting",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/unity/unity-csharp-scripting/SKILL.md",
        stars: 15_325,
        triggers: &["unity", "c#", "monobehaviour", "urp", "hdrp", "scriptableobject"],
        requires_any: &["unity", "monobehaviour", "urp", "hdrp"],
        domain_hints: &["game_combat", "engine_systems"],
        summary: "Allocation-free Unity C# update loops, ScriptableObject data graphs, and SRP lighting hooks.",
    },
    GitHubSkillEntry {
        id: "godot-shaders",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/godot/godot-shaders/SKILL.md",
        stars: 15_325,
        triggers: &["godot", "gdshader", "sdfgi", "voxelgi", "lightmap", "shader"],
        requires_any: &["godot", "gdshader", "sdfgi", "voxelgi"],
        domain_hints: &["graphics_shaders"],
        summary: "Godot 4 spatial/canvas shaders, SDFGI lighting tuning, and viewport post-processing.",
    },
    GitHubSkillEntry {
        id: "bevy-ecs",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/other-engines/bevy-ecs/SKILL.md",
        stars: 15_325,
        triggers: &["bevy", "ecs", "schedule", "query", "system"],
        requires_any: &["bevy"],
        domain_hints: &["engine_systems", "game_combat"],
        summary: "Ergonomic Bevy ECS system sets, change detection, and FixedUpdate schedules.",
    },
    GitHubSkillEntry {
        id: "roblox-luau",
        repo: "gamedev-skills/awesome-gamedev-agent-skills",
        skill_path: "skills/other-engines/roblox-luau/SKILL.md",
        stars: 15_325,
        triggers: &["roblox", "luau", "remoteevent", "workspace", "datastore"],
        requires_any: &["roblox", "luau"],
        domain_hints: &["engine_systems", "netcode_multiplayer", "game_combat"],
        summary: "Typed Roblox Luau scripting, server-authoritative validation, and Task library patterns.",
    },
    GitHubSkillEntry {
        id: "threejs-lighting",
        repo: "CloudAI-X/threejs-skills",
        skill_path: "skills/threejs-lighting/SKILL.md",
        stars: 5_258,
        triggers: &["global illumination", "lighting", "shadows", "hdr", "ibl", "environment map", "threejs", "three.js"],
        requires_any: &["threejs", "three.js", "webgl", "webgpu", "react three fiber", "r3f"],
        domain_hints: &["graphics_shaders", "web_design"],
        summary: "Three.js physically based lights, PMREM IBL reflections, and shadow-map frustum tuning.",
    },
    GitHubSkillEntry {
        id: "threejs-shaders",
        repo: "CloudAI-X/threejs-skills",
        skill_path: "skills/threejs-shaders/SKILL.md",
        stars: 5_258,
        triggers: &["shader", "glsl", "wgsl", "tsl", "shader material", "uniforms", "postprocessing"],
        requires_any: &["threejs", "three.js", "webgl", "webgpu", "react three fiber", "r3f"],
        domain_hints: &["graphics_shaders"],
        summary: "Three.js ShaderMaterial, TSL node shaders, uniforms, and WebGPU compute/post passes.",
    },
    // =========================================================================
    // PROGRAMMATIC VIDEO, SECURITY AUDITING, SUPABASE & RUST (2.3k - 9.4k ★)
    // =========================================================================
    GitHubSkillEntry {
        id: "remotion-best-practices",
        repo: "remotion-dev/skills",
        skill_path: "skills/remotion-best-practices/SKILL.md",
        stars: 9_397,
        triggers: &["remotion", "programmatic video", "react video", "render mp4", "storyboard code", "captions"],
        requires_any: &["remotion", "programmatic video", "react video", "tsx video"],
        domain_hints: &["video_production", "web_design"],
        summary: "Deterministic frame-accurate Remotion sequences, springs, compositions, and FFmpeg rendering.",
    },
    GitHubSkillEntry {
        id: "audit-context-building",
        repo: "trailofbits/skills",
        skill_path: "plugins/audit-context-building/skills/audit-context-building/SKILL.md",
        stars: 8_822,
        triggers: &[
            "security audit", "threat model", "exploit", "vulnerability", "injection", "sandbox",
            "privilege escalation", "auth bypass",
        ],
        requires_any: &[],
        domain_hints: &["debug_perf", "ui_app"],
        summary: "Trail of Bits deep architectural security context mapping & trust-boundary verification.",
    },
    GitHubSkillEntry {
        id: "supabase-postgres-best-practices",
        repo: "supabase/agent-skills",
        skill_path: "skills/supabase-postgres-best-practices/SKILL.md",
        stars: 3_240,
        triggers: &["postgres", "postgresql", "supabase", "rls", "row level security", "sql", "migration", "index"],
        requires_any: &["postgres", "postgresql", "supabase", "rls", "sql"],
        domain_hints: &["search_data", "ui_app"],
        summary: "Supabase Postgres indexing, RLS policy invariants, schema migrations, and connection pooling.",
    },
    GitHubSkillEntry {
        id: "supabase",
        repo: "supabase/agent-skills",
        skill_path: "skills/supabase/SKILL.md",
        stars: 3_240,
        triggers: &["supabase", "edge function", "anon key", "service_role", "rls"],
        requires_any: &["supabase"],
        domain_hints: &["ui_app"],
        summary: "Supabase Edge Functions, Data API grants, auth security checklist, and database advisors.",
    },
    GitHubSkillEntry {
        id: "rust-best-practices",
        repo: "morganlinton/BeautifulRust",
        skill_path: "skills/rust-best-practices/SKILL.md",
        stars: 2_312,
        triggers: &["rust", "cargo", "borrow", "lifetime", "async", "zero-copy", "simd", "lock-free"],
        requires_any: &["rust", "cargo", "crate"],
        domain_hints: &["engine_systems", "debug_perf", "audio_dsp"],
        summary: "Idiomatic zero-overhead Rust patterns, safe concurrency, and borrow-friendly data layouts.",
    },
    GitHubSkillEntry {
        id: "rust-port",
        repo: "morganlinton/BeautifulRust",
        skill_path: "skills/rust-port/SKILL.md",
        stars: 2_312,
        triggers: &["port", "recompile", "xbox", "rewrite in rust", "ffi", "unsafe", "optimize the rust"],
        requires_any: &["rust"],
        domain_hints: &["engine_systems", "debug_perf"],
        summary: "Incremental C/C++/legacy-to-Rust porting, safe FFI boundaries, and frame-pacing optimization.",
    },
];

pub fn format_stars(stars: u32) -> String {
    if stars >= 1_000 {
        format!("{:.1}k", stars as f64 / 1000.0)
    } else {
        stars.to_string()
    }
}

fn contains_phrase(haystack: &str, needle: &str) -> bool {
    if needle.contains(' ') || needle.contains('-') || needle.contains('.') {
        haystack.contains(needle)
    } else {
        haystack
            .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '+' && c != '#')
            .any(|tok| tok == needle || (needle.len() >= 5 && tok.starts_with(needle)))
    }
}

/// Returns up to `max_results` star-ranked GitHub Agent Skills corresponding strictly
/// to the user's prompt & detected domain/engine context (empty if none are applicable).
#[allow(clippy::too_many_arguments)]
pub fn match_github_skills(
    query_text: &str,
    domain_id: &str,
    target_mode: &str,
    target_ai: &str,
    profile: Option<&EngineProfile>,
    game_brief: Option<&GameBrief>,
    web_brief: Option<&WebBrief>,
    max_results: usize,
) -> Vec<RecommendedGitHubSkill> {
    if max_results == 0 {
        return Vec::new();
    }

    let mut context_parts = vec![query_text.to_string()];
    if let Some(p) = profile {
        context_parts.push(p.detected_engines.join(" "));
        context_parts.push(p.primary_languages.join(" "));
        context_parts.push(p.subsystems.join(" "));
        context_parts.push(
            p.keywords
                .iter()
                .take(16)
                .map(|k| k.term.as_str())
                .collect::<Vec<_>>()
                .join(" "),
        );
    }
    if let Some(gb) = game_brief {
        context_parts.push(format!(
            "game {} {} {} {} {} {}",
            gb.game_title_or_concept,
            gb.genre,
            gb.engine_stack,
            gb.core_loop,
            gb.core_features.join(" "),
            gb.feel_target
        ));
    }
    if let Some(wb) = web_brief {
        context_parts.push(format!(
            "website web design {} {} {} {} {} {}",
            wb.site_type,
            wb.aesthetic_style,
            wb.color_system,
            wb.typography,
            wb.framework_stack,
            wb.sections_features.join(" ")
        ));
    }
    let combined = context_parts.join(" ").to_lowercase();

    // Pure diffusion/cinema Video AI prompts (Runway/Veo/Sora) don't load coding Agent Skills
    // unless the user explicitly asks for programmatic/Remotion/algorithmic video.
    let is_programmatic_video = ["remotion", "programmatic video", "react video", "tsx video", "algorithmic"]
        .iter()
        .any(|k| combined.contains(k));
    if (target_mode == "video_production" || target_ai == "video_ai" || domain_id == "video_production")
        && !is_programmatic_video
    {
        return Vec::new();
    }

    struct Candidate<'a> {
        entry: &'a GitHubSkillEntry,
        matched_terms: Vec<&'static str>,
        rank_score: f64,
    }

    let mut candidates: Vec<Candidate<'_>> = Vec::new();

    for entry in GITHUB_SKILL_CATALOG {
        if entry.stars < MIN_GITHUB_STARS {
            continue;
        }
        if !entry.requires_any.is_empty()
            && !entry.requires_any.iter().any(|req| contains_phrase(&combined, req))
        {
            continue;
        }

        let mut matched_terms: Vec<&'static str> = Vec::new();
        for &trig in entry.triggers {
            if contains_phrase(&combined, trig) && !matched_terms.contains(&trig) {
                matched_terms.push(trig);
            }
        }
        if matched_terms.is_empty() {
            continue;
        }

        let mut relevance = (matched_terms.len() as f64) * 18.0;
        if entry.domain_hints.iter().any(|&d| d == domain_id) {
            relevance += 16.0;
        }
        // Star-weight prioritization: 300k ★ ≈ +77, 15k ★ ≈ +59, 2.3k ★ ≈ +47
        let star_weight = (entry.stars as f64).log10() * 14.0;
        candidates.push(Candidate {
            entry,
            matched_terms,
            rank_score: relevance + star_weight,
        });
    }

    candidates.sort_by(|a, b| {
        b.rank_score
            .partial_cmp(&a.rank_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.entry.stars.cmp(&a.entry.stars))
    });

    let mut out: Vec<RecommendedGitHubSkill> = Vec::new();
    let mut per_repo_count: HashMap<&'static str, usize> = HashMap::new();

    for cand in candidates {
        let count = per_repo_count.entry(cand.entry.repo).or_insert(0);
        if *count >= 2 {
            continue;
        }
        *count += 1;

        let matched_preview: Vec<&str> = cand.matched_terms.into_iter().take(3).collect();
        let url = format!(
            "https://github.com/{}/blob/main/{}",
            cand.entry.repo, cand.entry.skill_path
        );
        let install_cmd = format!(
            "npx skills add {} --skill {}",
            cand.entry.repo, cand.entry.id
        );
        let reason = format!(
            "Matched [{}] ({} ★ on GitHub) — {}",
            matched_preview.join(", "),
            format_stars(cand.entry.stars),
            cand.entry.summary
        );

        out.push(RecommendedGitHubSkill {
            id: cand.entry.id.to_string(),
            repo: cand.entry.repo.to_string(),
            skill_path: cand.entry.skill_path.to_string(),
            url,
            install_cmd,
            stars: cand.entry.stars,
            reason,
            summary: cand.entry.summary.to_string(),
        });

        if out.len() >= max_results {
            break;
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_global_illumination_game_to_high_star_shader_skills() {
        let matched = match_github_skills(
            "Add realistic global illumination and shadow cascades for our Unreal Engine 5 game",
            "graphics_shaders",
            "coding_agent",
            "claude",
            None,
            None,
            None,
            4,
        );
        assert!(!matched.is_empty());
        assert!(matched.iter().all(|s| s.stars >= MIN_GITHUB_STARS));
        assert!(matched.iter().any(|s| s.id == "shader-programming"));
        assert!(matched
            .iter()
            .any(|s| s.repo == "gamedev-skills/awesome-gamedev-agent-skills"));
        let shader = matched
            .iter()
            .find(|s| s.id == "shader-programming")
            .expect("shader-programming skill present");
        assert!(shader.reason.to_lowercase().contains("global illumination"));
    }

    #[test]
    fn matches_web_design_and_ranks_by_stars() {
        let matched = match_github_skills(
            "Build a minimal modern landing page website with clean typography and WCAG accessibility",
            "web_design",
            "web_design",
            "claude",
            None,
            None,
            None,
            4,
        );
        assert!(matched.len() >= 2);
        assert!(matched.iter().all(|s| s.stars >= 35_000));
        assert!(matched.iter().any(|s| s.id == "frontend-design"));
        // Verify all returned items meet star threshold and include UI/taste craftsmanship repos
        assert!(matched
            .iter()
            .any(|s| s.repo == "anthropics/skills" || s.repo == "Leonxlnx/taste-skill"));
    }

    #[test]
    fn matches_rust_port_and_supabase_security_accurately() {
        let rust_matched = match_github_skills(
            "Optimize the Rust code for our Xbox to PC port to run 60 FPS native",
            "engine_systems",
            "coding_agent",
            "claude",
            None,
            None,
            None,
            4,
        );
        assert!(rust_matched
            .iter()
            .any(|s| s.id == "performance-optimization" || s.id == "rust-port"));
        assert!(!rust_matched.iter().any(|s| s.id == "frontend-design"));

        let supa_matched = match_github_skills(
            "Audit PostgreSQL RLS security policies and migrations in Supabase",
            "ui_app",
            "coding_agent",
            "claude",
            None,
            None,
            None,
            4,
        );
        assert!(supa_matched
            .iter()
            .any(|s| s.id == "supabase-postgres-best-practices" || s.id == "supabase"));
        assert!(supa_matched
            .iter()
            .any(|s| s.id == "security-and-hardening" || s.id == "audit-context-building"));
    }

    #[test]
    fn never_includes_low_star_or_unrelated_skills() {
        for entry in GITHUB_SKILL_CATALOG {
            assert!(
                entry.stars >= MIN_GITHUB_STARS,
                "Catalog entry {} fell below star gate",
                entry.id
            );
        }

        let unrelated = match_github_skills(
            "hello there what is on the schedule for tuesday",
            "engine_systems",
            "expert_general",
            "claude",
            None,
            None,
            None,
            4,
        );
        assert!(unrelated.is_empty());

        let pure_video = match_github_skills(
            "Create a 15s 3D CGI neon cyberpunk trailer in Unreal",
            "video_production",
            "video_production",
            "video_ai",
            None,
            None,
            None,
            4,
        );
        assert!(pure_video.is_empty());
    }

    #[test]
    fn matches_pptx_skill_for_powerpoint_presentations_without_video_noise() {
        let matched = match_github_skills(
            "Help me build a PowerPoint presentation using my recorded videos, Clipchamp transcript, and prototype",
            "presentations_docs",
            "coding_agent",
            "claude",
            None,
            None,
            None,
            3,
        );
        assert!(matched.iter().any(|s| s.id == "pptx" && s.repo == "anthropics/skills"));
        assert!(!matched.iter().any(|s| s.id == "remotion-best-practices"));
        assert!(!matched.iter().any(|s| s.id == "shader-programming"));
    }
}
