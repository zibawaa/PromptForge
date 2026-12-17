use crate::models::EngineProfile;

pub struct WordingRule {
    pub casual_patterns: &'static [&'static str],
    pub upgraded_phrase: &'static str,
    pub reason: &'static str,
    pub keywords: &'static [&'static str],
}

pub struct DomainPack {
    pub id: &'static str,
    pub name: &'static str,
    pub role_persona: &'static str,
    pub trigger_terms: &'static [&'static str],
    pub wording_rules: &'static [WordingRule],
    pub core_keywords: &'static [&'static str],
    pub techniques: &'static [&'static str],
    pub implicit_requirements: &'static [&'static str],
    pub anti_patterns: &'static [&'static str],
    pub verification_checks: &'static [&'static str],
}

const GAME_COMBAT_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["parrying", "parry"],
        upgraded_phrase: "frame-exact parry timing windows (startup, active deflection, recovery, and risk-reward posture stagger)",
        reason: "Translates casual 'parry' into frame-data and posture mechanics",
        keywords: &["parry window", "posture damage", "active frames", "deflection timing"],
    },
    WordingRule {
        casual_patterns: &["hit stop", "hitstop"],
        upgraded_phrase: "timed hitstop freeze-frame modulation with curve-driven camera impulse and hit-confirm VFX",
        reason: "Adds tactile combat juice & frame-freeze engineering vocabulary",
        keywords: &["hitstop", "hit-confirm", "freeze-frame curve", "camera impulse"],
    },
    WordingRule {
        casual_patterns: &["feels tight", "feel tight", "feels snappy", "feel snappy", "responsive melee", "super responsive", "feels responsive"],
        upgraded_phrase: "achieves responsive tactile combat feel via deterministic input buffering, early animation cancel windows, and sub-frame hit confirmation",
        reason: "Replaces subjective 'tight/snappy' feel with concrete gameplay-feel mechanisms",
        keywords: &["input buffering", "animation cancel windows", "coyote time", "frame-data responsiveness"],
    },
    WordingRule {
        casual_patterns: &["combat system", "melee combat"],
        upgraded_phrase: "state-driven melee combat architecture separating action state machines, swept hitbox/hurtbox collision, and stagger resolution",
        reason: "Frames combat as clean decoupled gameplay subsystems",
        keywords: &["combat state machine", "swept hitbox", "hurtbox priority", "stagger state"],
    },
    WordingRule {
        casual_patterns: &["enemy ai", "smart enemy", "boss fight"],
        upgraded_phrase: "utility-scored Behavior Tree / GOAP AI with attack-token coordination and readable anticipation telegraphs",
        reason: "Upgrades vague enemy AI phrasing to industry-standard combat AI patterns",
        keywords: &["Behavior Tree", "GOAP", "attack token budget", "anticipation telegraph"],
    },
    WordingRule {
        casual_patterns: &["smooth movement", "fluid movement", "parkour", "grapple"],
        upgraded_phrase: "acceleration-curve-driven character locomotion with coyote time, jump buffering, and root-motion blending",
        reason: "Specifies exact locomotion feel parameters",
        keywords: &["coyote time", "jump buffering", "root motion", "locomotion state machine"],
    },
];

const GRAPHICS_SHADER_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["shadow cascades", "shadow cascade", "shadows"],
        upgraded_phrase: "Cascaded Shadow Maps (CSM) with logarithmic/practical split partitioning, world-space texel-grid snapping, and PCF/PCSS filtering",
        reason: "Upgrades generic shadow talk to artifact-free CSM techniques",
        keywords: &["Cascaded Shadow Maps (CSM)", "texel snapping", "PCF/PCSS", "shadow bias"],
    },
    WordingRule {
        casual_patterns: &["without shimmer", "no shimmer", "flickering"],
        upgraded_phrase: "eliminating sub-pixel edge shimmer via texel-aligned frustum snapping and stable temporal reprojection clamping",
        reason: "Maps visual artifact descriptions to exact stabilization math",
        keywords: &["texel-grid snapping", "temporal stability", "neighborhood clamping"],
    },
    WordingRule {
        casual_patterns: &["async compute", "compute pass"],
        upgraded_phrase: "overlapped Async Compute command queues with explicit UAV/resource barrier synchronization and minimal occupancy stalls",
        reason: "Targets real DX12/Vulkan async compute synchronization mechanics",
        keywords: &["Async Compute", "resource barrier scheduling", "wave occupancy", "UAV synchronization"],
    },
    WordingRule {
        casual_patterns: &["locked at 60 fps", "60 fps", "120 fps", "frame pacing"],
        upgraded_phrase: "strict frame-pacing consistency (16.67 ms @ 60 Hz / 8.33 ms @ 120 Hz) eliminating CPU-GPU bubbles and presenter jitter",
        reason: "Converts FPS targets into concrete millisecond frame-time budgets",
        keywords: &["frame pacing", "frame-time budget", "GPU/CPU sync", "RenderGraph"],
    },
    WordingRule {
        casual_patterns: &["better lighting", "good lighting", "realistic lighting"],
        upgraded_phrase: "energy-conserving physically based GGX BRDF shading with Clustered/Forward+ light culling and ACES filmic tone mapping",
        reason: "Replaces vague lighting wording with modern PBR rendering vocabulary",
        keywords: &["GGX BRDF", "Clustered Forward+", "ACES tone mapping", "PBR energy conservation"],
    },
];

const NETCODE_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["lag-compensated", "lag compensated", "lag compensation"],
        upgraded_phrase: "server-authoritative rewind lag compensation interpolating historical hitbox snapshots bounded by max-ping clamping",
        reason: "Adds authoritative server rewind and ping-cap safeguards",
        keywords: &["server rewind", "lag compensation", "snapshot history ring-buffer"],
    },
    WordingRule {
        casual_patterns: &["rubberband", "rubber banding", "rubber-band"],
        upgraded_phrase: "smooth exponential client-side misprediction reconciliation rather than hard position snapping",
        reason: "Replaces 'avoid rubberbanding' with concrete reconciliation smoothing",
        keywords: &["client-side prediction", "server reconciliation", "error smoothing"],
    },
    WordingRule {
        casual_patterns: &["ping spikes", "high ping", "packet loss"],
        upgraded_phrase: "jitter-buffer adaptation, redundant input serialization, and sequence-acknowledged delta compression under packet loss",
        reason: "Maps network instability symptoms to exact netcode resilience patterns",
        keywords: &["jitter buffer", "delta bitpacking", "input redundancy", "snapshot interpolation"],
    },
];

const ENGINE_ARCH_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["fast memory", "memory optimization", "less memory", "no allocations"],
        upgraded_phrase: "cache-coherent Structure-of-Arrays (SoA) data layout backed by frame-arena and object-pool allocators (zero per-tick heap churn)",
        reason: "Translates performance/memory intent into cache-oriented engine architecture",
        keywords: &["SoA memory layout", "arena allocator", "object pool", "zero per-frame heap allocation"],
    },
    WordingRule {
        casual_patterns: &["multithreaded", "multi-threaded", "parallel", "threads"],
        upgraded_phrase: "DAG-scheduled work-stealing job system with lock-free SPSC/MPMC queues and clear phase barriers",
        reason: "Frames concurrency around deterministic engine job scheduling",
        keywords: &["job graph DAG", "work-stealing scheduler", "lock-free ring buffer", "data-race isolation"],
    },
];

const UI_APP_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["clean ui", "nice ui", "modern ui", "good ui"],
        upgraded_phrase: "high-contrast hierarchical interface with keyboard-first navigation, zero Cumulative Layout Shift, and explicit loading/error states",
        reason: "Turns subjective 'clean UI' into measurable UX and layout criteria",
        keywords: &["visual hierarchy", "keyboard accessibility", "zero layout shift", "optimistic state"],
    },
    WordingRule {
        casual_patterns: &["big list", "huge table", "scrolls smoothly"],
        upgraded_phrase: "windowed virtualization with constant-time item measurement, debounced filtering, and 60 fps scroll budget",
        reason: "Maps large-list performance to UI virtualization techniques",
        keywords: &["virtualized rendering", "scroll frame budget", "memoized selectors"],
    },
    WordingRule {
        casual_patterns: &["miro board", "mind board", "whiteboard", "mind map"],
        upgraded_phrase: "interactive infinite-canvas whiteboard with pan/zoom viewport transforms, draggable media/thought nodes, directional edge arrows, and anchored comment annotations",
        reason: "Translates Miro/mind-board references into concrete spatial-canvas UI architecture",
        keywords: &["infinite canvas", "node-and-arrow graph", "pan/zoom viewport", "anchored annotations"],
    },
    WordingRule {
        casual_patterns: &["ai agents", "ai agent", "skill installed"],
        upgraded_phrase: "structured agent-to-canvas skill/tool protocol (MCP / typed JSON actions) enabling AI agents to post image artifacts, reasoning cards, and connectors while streaming prompter review comments back to the agent",
        reason: "Frames agent-to-human visual collaboration as a deterministic tool/skill IPC contract",
        keywords: &["agent skill protocol", "typed canvas actions", "bidirectional review loop", "artifact pinning"],
    },
];

const AUDIO_DSP_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["realistic sound", "spatial sound", "3d audio"],
        upgraded_phrase: "HRTF binaural spatialization with raycast geometry occlusion filtering, early-reflection reverb sends, and voice-stealing priority",
        reason: "Translates spatial audio wording into real game-audio DSP architecture",
        keywords: &["HRTF spatialization", "occlusion low-pass", "voice stealing", "LUFS loudness normalization"],
    },
];

const DEBUG_PERF_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["fix the bug", "fix bug", "fix this", "it crashes", "keeps crashing"],
        upgraded_phrase: "construct a minimal failing reproduction test first, trace root-cause state corruption end-to-end, and enforce invariant guards",
        reason: "Enforces pstack TDD reproduction-first debugging discipline",
        keywords: &["minimal repro harness", "root-cause causal trace", "invariant assertion", "regression test"],
    },
    WordingRule {
        casual_patterns: &["make it faster", "optimize", "speed up", "too slow"],
        upgraded_phrase: "capture empirical CPU/GPU profiler baselines first, isolate the critical-path bottleneck, and verify P95/P99 improvements",
        reason: "Requires measurement-driven optimization per pstack show-me-your-work",
        keywords: &["flamegraph profiling", "critical-path isolation", "P95/P99 latency", "empirical benchmark"],
    },
];

const SEARCH_DATA_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["smart search", "good search", "find keywords"],
        upgraded_phrase: "normalized tokenization, BM25/TF-IDF weighted term scoring, URL canonicalization, and deterministic fallback ranking",
        reason: "Replaces vague search phrasing with information-retrieval fundamentals",
        keywords: &["BM25 ranking", "token normalization", "phrase n-grams", "URL deduplication"],
    },
];

const VIDEO_PRODUCTION_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["cool video", "awesome video", "good video", "make a video"],
        upgraded_phrase: "shot-planned cinema composition with motivated three-point lighting, intentional camera movement, and rhythmic editorial pacing",
        reason: "Translates vague video intent into concrete cinematography and editorial craft",
        keywords: &["motivated lighting", "camera choreography", "shot composition", "editorial pacing"],
    },
    WordingRule {
        casual_patterns: &["nice colors", "good colors", "cool colors"],
        upgraded_phrase: "deliberate color script with controlled dominant/accent palette harmony, filmic shadow roll-off, and highlight preservation",
        reason: "Replaces subjective color talk with director-level color grading vocabulary",
        keywords: &["color script", "color grading", "shadow roll-off", "palette contrast"],
    },
    WordingRule {
        casual_patterns: &["3d animation", "3d video"],
        upgraded_phrase: "3D CGI pipeline with PBR material shaders, global illumination, subsurface skin/fabric scattering, and camera depth-of-field",
        reason: "Grounds 3D video generation in lighting and shader specifications",
        keywords: &["3D CGI", "PBR shaders", "global illumination", "anamorphic bokeh"],
    },
    WordingRule {
        casual_patterns: &["2d cartoon", "2d animation", "anime video"],
        upgraded_phrase: "hand-crafted 2D keyframe animation with clean silhouette staging, smear/anticipation frames, and multi-plane parallax backgrounds",
        reason: "Grounds 2D animation prompts in classical staging and motion principles",
        keywords: &["2D keyframe animation", "multi-plane parallax", "silhouette staging", "cel shading"],
    },
    WordingRule {
        casual_patterns: &["storyboard", "shot list"],
        upgraded_phrase: "timecoded shot-by-shot storyboard specifying focal length, framing scale, subject action beats, and motivated cut/match transitions",
        reason: "Structures storyboards into actionable production beats",
        keywords: &["timecoded storyboard", "shot framing", "match cut", "visual beat sheet"],
    },
];

const WEB_DESIGN_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["modern website", "nice website", "clean website", "cool website", "good design"],
        upgraded_phrase: "editorial typography-led layout using strict semantic CSS custom property design tokens, intentional whitespace cadence, and crisp hairline borders instead of generic gradient card clutter",
        reason: "Eliminates generic AI-slop templates and locks cohesive design-system craft",
        keywords: &["semantic design tokens", "editorial hierarchy", "whitespace cadence", "anti-AI-slop restraint"],
    },
    WordingRule {
        casual_patterns: &["mobile friendly", "works on phone", "mobile support"],
        upgraded_phrase: "fluid CSS Grid & Flexbox responsive layout validated from 320px mobile to 1440px+ desktop viewports at 200% browser zoom with zero horizontal overflow",
        reason: "Replaces vague mobile requests with testable responsive viewport invariants",
        keywords: &["320px-1440px responsive grid", "zero horizontal overflow", "fluid container queries", "200% zoom legibility"],
    },
    WordingRule {
        casual_patterns: &["dark mode", "sleek theme"],
        upgraded_phrase: "high-contrast monochrome or restrained 3-role surface palette meeting WCAG 2.1 AA contrast ratios (>= 4.5:1 body, >= 3:1 UI chrome)",
        reason: "Grounds visual theme requests in explicit surface roles and contrast ratios",
        keywords: &["WCAG AA contrast", "semantic surface hierarchy", "high-contrast palette"],
    },
    WordingRule {
        casual_patterns: &["nice animations", "smooth transitions", "micro interactions"],
        upgraded_phrase: "GPU-composited transform/opacity state transitions paired with `@media (prefers-reduced-motion: reduce)` fallbacks and zero Cumulative Layout Shift",
        reason: "Prevents janky layout-thrashing animations while preserving accessibility",
        keywords: &["GPU-composited motion", "prefers-reduced-motion", "zero CLS"],
    },
    WordingRule {
        casual_patterns: &["cinematic"],
        upgraded_phrase: "cinema-grade anamorphic lens framing (shallow depth-of-field, subtle halation, motivated key-to-fill contrast ratio, and steady camera trajectory)",
        reason: "Replaces generic 'cinematic' buzzword with measurable camera & lighting specs",
        keywords: &["anamorphic framing", "shallow depth-of-field", "key-to-fill ratio", "motivated camera motion"],
    },
    WordingRule {
        casual_patterns: &["smooth camera", "camera movement"],
        upgraded_phrase: "stabilized dolly/gimbal tracking trajectory anchored cleanly to subject eye-line and momentum arcs",
        reason: "Specifies exact camera motion geometry",
        keywords: &["dolly track", "eye-line anchor", "easing curve"],
    },
    WordingRule {
        casual_patterns: &["transition", "transitions"],
        upgraded_phrase: "motivated match-on-action cuts, whip-pan momentum carries, and sonic pre-lap audio bridges between shots",
        reason: "Replaces abrupt slides with purposeful editorial transitions",
        keywords: &["match-on-action", "sonic pre-lap", "whip-pan transition"],
    },
    WordingRule {
        casual_patterns: &["music video", "trailer"],
        upgraded_phrase: "beat-locked montage Escalation cutting from atmospheric establishing hook to rhythmic kinetic climax and clean end-slate resolve",
        reason: "Frames music video / trailer structure as an escalating rhythmic arc",
        keywords: &["beat-locked montage", "establishing hook", "kinetic climax"],
    },
];

const PRESENTATIONS_DOCS_RULES: &[WordingRule] = &[
    WordingRule {
        casual_patterns: &["make the presentation", "perform a presentation", "powerpoint"],
        upgraded_phrase: "structured PowerPoint slide deck (.pptx) with a clear narrative arc, concise scannable slide copy, synchronized speaker notes, and cohesive visual hierarchy",
        reason: "Translates casual presentation/PowerPoint requests into deck architecture and narrative engineering",
        keywords: &["PowerPoint (.pptx)", "narrative arc", "speaker notes", "slide hierarchy"],
    },
    WordingRule {
        casual_patterns: &[
            "stable generic but unique",
            "generic but unique",
            "cant let the audience know",
            "can't let the audience know",
            "cant let the view know",
            "can't let the view know",
            "cant let viewers know",
            "can't let viewers know",
            "not look like ai",
            "doesn't look like ai",
        ],
        upgraded_phrase: "natural, human-crafted presentation aesthetic and editorial voice that looks genuinely custom-made (clean typography, grounded palette, authentic phrasing) with zero generic AI slide templates, stock gradient cards, or buzzword clichés",
        reason: "Replaces 'not look like AI / generic but unique' with concrete editorial visual & voice constraints",
        keywords: &["human-voiced copy", "custom slide master", "anti-AI-slop restraint", "editorial typography"],
    },
    WordingRule {
        casual_patterns: &["recorded videos", "record videos"],
        upgraded_phrase: "embedded recorded video clips with explicit playback cue points, brief lead-in context slides, and clean fallback still frames",
        reason: "Structures existing video assets as staged presentation media cues instead of generating a new video",
        keywords: &["embedded video cue points", "playback fallback", "lead-in framing"],
    },
];

pub fn find_domain_by_id_or_name(key: &str) -> Option<&'static DomainPack> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return None;
    }
    DOMAIN_PACKS
        .iter()
        .find(|d| d.id.eq_ignore_ascii_case(trimmed) || d.name.eq_ignore_ascii_case(trimmed))
}

/// Strips trailing illustrative/hypothetical example clauses (e.g. "for example I am creating a game...")
/// so secondary examples never hijack primary domain or brief detection.
pub fn strip_example_clauses(text: &str) -> String {
    let markers = [
        "for example",
        "for instance",
        "e.g.",
        "e.g ",
        "such as when",
        "like if i am",
        "like if i'm",
        "say i am",
        "say i'm",
        "imagine i am",
        "imagine i'm",
        "suppose i am",
        "suppose i'm",
    ];
    let mut kept = Vec::new();
    for sentence in text.split_inclusive(['.', '!', '?']) {
        let lower_s = sentence.to_lowercase();
        let mut earliest: Option<usize> = None;
        for m in markers {
            if let Some(pos) = find_word_boundary_pos(&lower_s, m) {
                earliest = Some(match earliest {
                    Some(cur) => cur.min(pos),
                    None => pos,
                });
            }
        }
        if let Some(cut) = earliest {
            let prefix = sentence[..cut].trim();
            if !prefix.is_empty() {
                kept.push(prefix.to_string());
            }
        } else {
            let trimmed = sentence.trim();
            if !trimmed.is_empty() {
                kept.push(trimmed.to_string());
            }
        }
    }
    let out = kept.join(" ");
    if out.trim().is_empty() {
        text.to_string()
    } else {
        out
    }
}

pub fn has_explicit_video_creation_intent(text: &str) -> bool {
    let primary = strip_example_clauses(text);
    let lower = primary.to_lowercase();
    let tokens: std::collections::HashSet<&str> = lower
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .filter(|t| !t.is_empty())
        .collect();

    let phrase_has_bounds = |needle: &str| contains_word_boundary(&lower, needle);

    // Explicit AI-video generation tool / mode signals take precedence even if mentioning websites/decks
    let explicit_ai_video_tools = ["sora", "veo", "runway", "kling", "animatic"];
    let explicit_ai_video_phrases = ["video prompt", "video director"];
    if explicit_ai_video_tools.iter().any(|t| tokens.contains(t))
        || explicit_ai_video_phrases.iter().any(|p| phrase_has_bounds(p))
    {
        return true;
    }

    // Primary non-video deliverables: if user wants a presentation, website, essay, or software bugfix
    // (even if it embeds/references videos or discusses a 3D animation studio / video player), stay out of Video Director mode.
    let non_video_phrases = [
        "slide deck",
        "google slides",
        "pitch deck",
        "term paper",
        "word doc",
        "recorded video",
        "record videos",
        "recorded videos",
        "have videos",
        "embed video",
        "video call",
        "landing page",
        "web design",
        "video player",
        "media player",
    ];
    let non_video_tokens = [
        "powerpoint",
        "presentation",
        "presentations",
        "pptx",
        "slides",
        "slide",
        "keynote",
        "essay",
        "report",
        "docx",
        "clipchamp",
        "transcript",
        "transcripts",
        "website",
        "webpage",
        "homepage",
        "storefront",
        "crash",
        "bug",
    ];
    if non_video_phrases.iter().any(|p| phrase_has_bounds(p))
        || non_video_tokens.iter().any(|t| tokens.contains(t))
    {
        return false;
    }

    let unambiguous_video_phrases = [
        "short film",
        "music video",
        "3d animation",
        "2d animation",
        "motion graphics",
        "cinematic clip",
        "promo video",
        "launch video",
        "teaser video",
        "commercial video",
        "youtube intro",
    ];
    let unambiguous_video_tokens = ["trailer", "cutscene", "storyboard", "tiktok"];
    if unambiguous_video_phrases.iter().any(|p| phrase_has_bounds(p))
        || unambiguous_video_tokens.iter().any(|t| tokens.contains(t))
    {
        return true;
    }

    let explicit_creation_phrases = [
        "make a video",
        "create a video",
        "generate a video",
        "produce a video",
        "render a video",
        "build a video",
        "film a",
        "animate a",
        "cinematic video",
        "cool video",
        "awesome video",
        "youtube video",
    ];
    if explicit_creation_phrases.iter().any(|p| phrase_has_bounds(p)) {
        return true;
    }

    let creation_verbs = [
        "make", "making", "create", "creating", "generate", "generating", "produce", "producing",
        "render", "rendering", "direct", "directing", "shoot", "shooting", "animate", "animating",
    ];
    let video_targets = ["video", "videos", "animation", "commercial", "reel", "reels"];
    creation_verbs.iter().any(|v| tokens.contains(v))
        && video_targets.iter().any(|t| tokens.contains(t))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenRole {
    Deliverable,
    Neutral,
    Context,
    Example,
}

#[derive(Clone, Copy)]
struct WordOccurrence<'a> {
    word: &'a str,
    byte_start: usize,
    role: TokenRole,
}

fn analyze_token_roles(lower: &str) -> Vec<WordOccurrence<'_>> {
    let mut occs = Vec::new();
    let goal_verbs = [
        "make", "making", "build", "building", "create", "creating", "design", "designing",
        "write", "writing", "draft", "drafting", "optimize", "optimizing", "fix", "fixing",
        "debug", "debugging", "implement", "implementing", "refactor", "refactoring",
        "generate", "generating", "perform", "performing", "prepare", "preparing", "plan",
        "planning", "port", "porting", "recompile", "audit", "review",
    ];
    let context_single = ["have", "has", "had", "using", "about", "regarding", "showcase"];

    for sentence in lower.split(['.', '!', '?']) {
        let mut in_example_sentence = false;
        for clause in sentence.split([';', ',']) {
            let base_offset = clause.as_ptr() as usize - lower.as_ptr() as usize;
            let mut raw_words: Vec<(&str, usize)> = Vec::new();
            let mut in_word = false;
            let mut w_start = 0usize;
            for (idx, ch) in clause.char_indices() {
                let is_tok = ch.is_alphanumeric() || ch == '_' || ch == '-';
                if is_tok && !in_word {
                    w_start = idx;
                    in_word = true;
                } else if !is_tok && in_word {
                    raw_words.push((&clause[w_start..idx], base_offset + w_start));
                    in_word = false;
                }
            }
            if in_word {
                raw_words.push((&clause[w_start..], base_offset + w_start));
            }

            let mut last_goal: Option<usize> = None;
            let mut last_ctx: Option<usize> = None;
            for (i, &(w, bs)) in raw_words.iter().enumerate() {
                let prev = if i > 0 { raw_words[i - 1].0 } else { "" };
                let is_example_marker = matches!(
                    (prev, w),
                    ("for", "example")
                        | ("for", "instance")
                        | ("e", "g")
                        | ("such", "as")
                        | ("like", "if")
                        | ("say", "i")
                        | ("say", "you")
                        | ("say", "we")
                        | ("imagine", "i")
                        | ("imagine", "you")
                        | ("suppose", "i")
                        | ("suppose", "you")
                ) || w == "eg"
                    || w == "hypothetical";
                if is_example_marker {
                    in_example_sentence = true;
                }

                let role = if in_example_sentence {
                    TokenRole::Example
                } else {
                    let is_bigram_ctx = matches!(
                        (prev, w),
                        ("i", "have")
                            | ("we", "have")
                            | ("from", "my")
                            | ("from", "our")
                            | ("with", "my")
                            | ("based", "on")
                    );
                    if goal_verbs.contains(&w) {
                        last_goal = Some(i);
                        TokenRole::Deliverable
                    } else if is_bigram_ctx || context_single.contains(&w) {
                        last_ctx = Some(i);
                        TokenRole::Context
                    } else {
                        let gd = last_goal
                            .map(|g| i.saturating_sub(g))
                            .filter(|&d| d > 0 && d <= 6);
                        let cd = last_ctx
                            .map(|c| i.saturating_sub(c))
                            .filter(|&d| d > 0 && d <= 5);
                        match (gd, cd) {
                            (Some(g), Some(c)) if g < c => TokenRole::Deliverable,
                            (Some(_), None) => TokenRole::Deliverable,
                            (Some(g), Some(c)) if c <= g => TokenRole::Context,
                            (None, Some(_)) => TokenRole::Context,
                            _ => TokenRole::Neutral,
                        }
                    }
                };
                occs.push(WordOccurrence {
                    word: w,
                    byte_start: bs,
                    role,
                });
            }
        }
    }
    occs
}

fn contains_word_boundary(haystack_lower: &str, needle: &str) -> bool {
    let mut start = 0usize;
    while let Some(rel) = haystack_lower[start..].find(needle) {
        let abs = start + rel;
        let end = abs + needle.len();
        let left_ok = abs == 0
            || !haystack_lower[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let right_ok = end == haystack_lower.len()
            || !haystack_lower[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());
        if left_ok && right_ok {
            return true;
        }
        start = abs + needle.len().max(1);
    }
    false
}

fn is_clean_inflection(token: &str, stem: &str) -> bool {
    if !token.starts_with(stem) || token.len() <= stem.len() {
        return false;
    }
    let suffix = &token[stem.len()..];
    matches!(suffix, "s" | "es" | "d" | "ed" | "ing" | "er" | "ly")
}

pub static DOMAIN_PACKS: &[DomainPack] = &[
    DomainPack {
        id: "game_combat",
        name: "Game Design & Combat Systems",
        role_persona: "Principal Combat & Gameplay Systems Designer",
        trigger_terms: &[
            "game", "combat", "parry", "melee", "weapon", "hitstop", "hit stop", "hitbox",
            "hurtbox", "enemy", "boss", "sekiro", "souls", "player", "movement", "dash",
            "grapple", "jump", "platformer", "rpg", "fps", "gameplay", "mechanic", "combo",
            "stamina", "posture", "dodge", "iframes", "camera", "level", "inventory",
        ],
        wording_rules: GAME_COMBAT_RULES,
        core_keywords: &[
            "input buffering", "startup / active / recovery frames", "hitstop curve",
            "swept hitbox / hurtbox", "animation cancel window", "coyote time",
            "posture & stagger state machine", "attack-token AI scheduling",
            "deterministic fixed timestep",
        ],
        techniques: &[
            "Model every combat move explicitly as Startup -> Active -> Recovery -> CancelWindow frame phases running on a fixed simulation timestep.",
            "Buffer player inputs (100-180 ms circular queue) across recovery/hitstun frames so rapid chains and defensive parries never feel dropped.",
            "Decouple visual hitstop (freeze-frame + additive hit-flash + micro camera shake) from authoritative simulation timers so physics and netcode remain deterministic.",
            "Gate multi-enemy attacks with an explicit Combat Token Manager and readable wind-up telegraphs rather than simultaneous overlapping strikes.",
        ],
        implicit_requirements: &[
            "Frame-rate independent simulation (fixed tick delta decoupled from variable render FPS)",
            "Priority resolution rules when hitbox, hurtbox, i-frames, and parry windows overlap on the same tick",
            "Interrupt / stagger / hit-reaction recovery paths so actors never deadlock in invalid animation states",
            "Designer-tunable data assets (DataTable / ScriptableObject / Resource) for frame durations and curves",
        ],
        anti_patterns: &[
            "Coupling combat timing to variable render DeltaTime without fixed-timestep sub-stepping",
            "Hardcoding damage/stagger triggers inside visual animation events without authoritative state guards",
            "Unbuffered raw input checks that silently drop button presses 1-2 frames before recovery ends",
        ],
        verification_checks: &[
            "Automated state-machine unit tests proving valid & invalid transitions (idle -> startup -> parry -> riposte, and interrupt/cancel paths).",
            "Frame-step deterministic playback verifying exact active-frame collision counts at 30, 60, and 144 FPS render rates.",
            "Telemetry log confirming input-buffer hit rate and zero stuck animation states across 1,000 randomized combat sequences.",
        ],
    },
    DomainPack {
        id: "graphics_shaders",
        name: "3D Graphics, Shaders & Rendering",
        role_persona: "Principal Graphics & Shader Pipeline Architect",
        trigger_terms: &[
            "shader", "hlsl", "glsl", "wgsl", "shadow", "cascade", "csm", "lighting", "render",
            "renderer", "pbr", "brdf", "compute", "async compute", "gpu", "dx12", "vulkan",
            "opengl", "fps", "frame pacing", "shimmer", "taa", "dlss", "fsr", "bloom",
            "tonemap", "postprocess", "culling", "lod", "nanite", "lumen", "ray", "pixel",
        ],
        wording_rules: GRAPHICS_SHADER_RULES,
        core_keywords: &[
            "Cascaded Shadow Maps (CSM)", "world-space texel snapping", "Async Compute overlap",
            "RenderGraph / FrameGraph", "UAV barrier scheduling", "Hi-Z occlusion culling",
            "Clustered Forward+ / Deferred", "GGX microfacet BRDF", "frame-pacing budget (ms)",
        ],
        techniques: &[
            "Snap shadow camera projection matrices to world-space texel increments per cascade to eliminate sub-pixel shimmering during camera rotation.",
            "Schedule independent Async Compute passes (shadow culling, SSAO, light binning) alongside geometry passes while minimizing split-barrier GPU stalls.",
            "Track per-pass GPU timestamps (RenderDoc / PIX / Tracy GPU zones) to stay strictly inside the target millisecond frame-time budget.",
            "Use depth-derivative slope-scale bias + normal-offset bias instead of large constant depth biases to prevent peter-panning.",
        ],
        implicit_requirements: &[
            "Explicit GPU resource state transitions and barrier batching (SRV/UAV/RTV/Depth)",
            "Worst-case draw-call, VRAM, and ALU/bandwidth budgets at target resolution",
            "Fallback path or dynamic resolution scaling when GPU frame time exceeds budget",
        ],
        anti_patterns: &[
            "Per-frame pipeline state object (PSO) compilation stalls on the render thread",
            "Syncing CPU-GPU every frame via unbuffered readbacks or excessive fence waits",
            "Untextured/unclamped temporal history causing ghosting or shimmering along disocclusion edges",
        ],
        verification_checks: &[
            "GPU timestamp query breakdown showing exact ms cost per pass before vs. after optimization.",
            "RenderDoc / PIX frame capture verifying zero redundant barriers, clean mip selection, and stable cascade transitions.",
            "P99 frame-time histogram across 60 seconds of camera sweeps confirming zero spikes above frame budget.",
        ],
    },
    DomainPack {
        id: "netcode_multiplayer",
        name: "Multiplayer, Netcode & Replication",
        role_persona: "Principal Multiplayer & Netcode Engineer",
        trigger_terms: &[
            "multiplayer", "netcode", "network", "replication", "lag", "ping", "rubberband",
            "prediction", "reconciliation", "rollback", "server", "client", "packet", "desync",
            "projectile", "hitscan", "lobby", "matchmaking", "snapshot", "interpolation",
        ],
        wording_rules: NETCODE_RULES,
        core_keywords: &[
            "client-side prediction", "server reconciliation", "rewind lag compensation",
            "snapshot interpolation", "fixed tick sequence IDs", "delta bitpacking",
            "jitter buffer", "error smoothing decay",
        ],
        techniques: &[
            "Stamp every client input command with a monotonic tick sequence number and replay unacknowledged inputs upon server state correction.",
            "Maintain a bounded server-side entity transform ring-buffer (e.g., 250-500 ms) for authoritative projectile/hitscan rewind lag compensation.",
            "Apply exponential visual error smoothing after reconciliation rather than snapping player transforms abruptly.",
            "Quantize and delta-compress replicated transforms/rotations (smallest-three quaternion encoding) to fit strict bandwidth caps.",
        ],
        implicit_requirements: &[
            "Server authority over hit validation, movement bounds, and cooldowns to prevent client tampering",
            "Clamped maximum rewind window so extreme-ping clients cannot unfairly hit behind cover",
            "Graceful recovery when packet loss exceeds 10% or RTT jumps by 200+ ms",
        ],
        anti_patterns: &[
            "Trusting client-reported hit positions or timestamps without server-side sanity bounds",
            "Sending full uncompressed actor state every tick regardless of network relevancy",
            "Mixing visual interpolation buffers with authoritative collision state",
        ],
        verification_checks: &[
            "Simulated network harness tests injecting 150 ms latency, 40 ms jitter, and 10% packet loss.",
            "Deterministic replay test verifying client predicted state converges to authoritative server state with zero drift.",
            "Bandwidth profiler check measuring kbps per connected client under worst-case combat density.",
        ],
    },
    DomainPack {
        id: "engine_systems",
        name: "Systems & Engine Architecture",
        role_persona: "Principal Systems & Game Engine Architect",
        trigger_terms: &[
            "engine", "architecture", "ecs", "entity", "component", "memory", "allocator",
            "thread", "job", "async", "streaming", "world", "physics", "collision", "bvh",
            "spatial", "cache", "system", "plugin", "save", "serialize", "rust", "cpp", "c++",
        ],
        wording_rules: ENGINE_ARCH_RULES,
        core_keywords: &[
            "Entity Component System (ECS)", "Structure-of-Arrays (SoA)", "arena / slab allocator",
            "work-stealing job DAG", "spatial hash / BVH", "lock-free ring buffer",
            "deterministic state serialization", "deep module seams",
        ],
        techniques: &[
            "Isolate mutable state behind deep module seams with explicit ownership and zero hidden global locks.",
            "Store hot iteration components contiguously (SoA / archetype chunks) to maximize L1/L2 cache-line utilization.",
            "Separate simulation ticks from background streaming/I/O via bounded lock-free command queues.",
            "Use generation-indexed handles instead of raw pointers to eliminate dangling references across entity despawns.",
        ],
        implicit_requirements: &[
            "Bounded per-frame CPU/memory budget with zero surprise GC or heap fragmentation",
            "Clear thread-safety contract specifying which threads may read vs. mutate state",
            "Explicit schema/versioning strategy for serialized save or asset payloads",
        ],
        anti_patterns: &[
            "Shared mutable state accessed across subsystems without synchronization invariants",
            "Pointer-heavy object graphs causing cache misses in hot per-frame loops",
            "Silent swallowing of allocation, I/O, or deserialization errors",
        ],
        verification_checks: &[
            "Unit & property tests covering boundary conditions, handle reuse after despawn, and round-trip serialization.",
            "Criterion / micro-benchmark confirming O(N) cache-contiguous throughput and zero heap allocations on hot paths.",
            "Sanitizer / concurrency stress check under multi-threaded load.",
        ],
    },
    DomainPack {
        id: "ui_app",
        name: "Application, Web & Desktop UI Engineering",
        role_persona: "Staff Frontend & Desktop UX Architect",
        trigger_terms: &[
            "ui", "ux", "tauri", "app", "application", "software", "desktop app", "web app",
            "dashboard", "modal", "form", "table", "list", "scroll", "keyboard", "shortcut",
            "accessibility", "api", "database", "auth", "hud", "menu", "inventory ui",
            "whiteboard", "miro", "mind board", "mind map", "canvas", "board", "diagram",
            "annotation", "comment", "toolbar", "tool", "tools", "workspace", "editor",
            "ai agent", "ai agents", "agent", "agents", "skill", "upload", "arrows",
            "interactive", "collaborative",
        ],
        wording_rules: UI_APP_RULES,
        core_keywords: &[
            "keyboard-first navigation", "virtualized list rendering", "optimistic state updates",
            "zero Cumulative Layout Shift", "strict TypeScript contracts", "accessible ARIA semantics",
        ],
        techniques: &[
            "Colocate ephemeral UI state cleanly and separate async transport errors from rendering logic.",
            "Virtualize large datasets (>100 rows) and debounce expensive filtering so input latency stays <16 ms.",
            "Provide explicit empty, loading, error, and partial-success UI states with actionable recovery controls.",
        ],
        implicit_requirements: &[
            "Full keyboard accessibility, visible focus indicators, and deterministic tab order",
            "Responsive behavior across compact and wide viewports without overflow clipping",
            "Clean separation between pure state reducers and side-effecting IPC/network calls",
        ],
        anti_patterns: &[
            "Prop-drilling or duplicating derived state across parallel React states",
            "Unbounded re-renders inside high-frequency event listeners (audio meters, scroll, resize)",
            "Swallowing backend errors silently without surfacing clear recovery feedback",
        ],
        verification_checks: &[
            "Strict `tsc` typecheck and production bundle build exiting with zero errors.",
            "Component/state unit tests covering loading, empty, error, and keyboard-interaction paths.",
        ],
    },
    DomainPack {
        id: "audio_dsp",
        name: "Audio Engineering, Foley & Spatial DSP",
        role_persona: "Principal Audio DSP & Game Sound Architect",
        trigger_terms: &[
            "audio", "sound", "sfx", "foley", "dsp", "reverb", "occlusion", "hrtf",
            "mixer", "music", "mic", "microphone", "whisper", "voice", "wav", "pcm", "lufs",
        ],
        wording_rules: AUDIO_DSP_RULES,
        core_keywords: &[
            "lock-free audio callback", "HRTF spatialization", "occlusion low-pass filter",
            "voice-stealing priority", "16 kHz mono PCM resampling", "LUFS loudness target",
        ],
        techniques: &[
            "Keep real-time audio callbacks strictly lock-free and allocation-free; pass commands via SPSC ring buffers.",
            "Apply distance roll-off + low-pass occlusion curves and smooth gain ramping (10-20 ms) to avoid zipper noise or clicks.",
            "Enforce voice-stealing priority pools so critical combat/player cues never drop behind ambient beds.",
        ],
        implicit_requirements: &[
            "Zero clicks, DC offset, or clipping (> 0 dBFS) across concurrent voice mixing",
            "Deterministic sample-rate conversion when hardware sample rate differs from pipeline rate",
        ],
        anti_patterns: &[
            "Allocating memory, logging, or taking blocking mutexes inside hardware audio render callbacks",
            "Hard-muting active voices instantaneously without micro fade-out envelopes",
        ],
        verification_checks: &[
            "Offline DSP buffer tests verifying zero NaNs/clipping, accurate sample-rate conversion, and clean WAV headers.",
            "Latency & xrun check ensuring callback execution stays well below buffer period.",
        ],
    },
    DomainPack {
        id: "debug_perf",
        name: "Debugging, Profiling & Reliability",
        role_persona: "Principal Debugging & Performance Engineer",
        trigger_terms: &[
            "bug", "fix", "crash", "drift", "leak", "hang", "freeze", "stutter", "trace",
            "profile", "bottleneck", "slow", "optimize", "optimization", "optimizing",
            "optimized", "test", "repro", "regression", "refactor", "broken", "fail", "debug",
        ],
        wording_rules: DEBUG_PERF_RULES,
        core_keywords: &[
            "minimal reproduction test", "root-cause causal trace", "blast-radius audit",
            "CPU/GPU flamegraph", "P95/P99 latency", "invariant guard", "regression harness",
        ],
        techniques: &[
            "Reproduce the failure deterministically inside a targeted test before modifying any production code (`pstack /tdd`).",
            "Trace the complete causal chain from trigger -> state mutation -> observable symptom, citing exact symbols and invariants.",
            "Enumerate blast radius across downstream callers, serialization formats, and concurrency seams before editing.",
        ],
        implicit_requirements: &[
            "Empirical before/after measurement (profiler trace, repro test output, memory delta)",
            "Backward-compatibility and regression checks for adjacent subsystems",
        ],
        anti_patterns: &[
            "Speculative symptom-masking (adding arbitrary sleeps, retries, or null checks without understanding root cause)",
            "Claiming a fix or speedup without observed post-edit command/test output",
        ],
        verification_checks: &[
            "Targeted failing test written first -> fails before fix -> passes after fix with zero skipped assertions.",
            "Benchmark / profiler trace comparing baseline vs. fixed build under identical workload.",
        ],
    },
    DomainPack {
        id: "search_data",
        name: "Search, Indexing & Data Pipelines",
        role_persona: "Staff Search & Data Pipeline Engineer",
        trigger_terms: &[
            "search", "index", "parse", "pipeline", "scrape", "keyword", "rank", "query",
            "dataset", "cache", "sync", "prompt", "scanner", "tokenizer", "text",
        ],
        wording_rules: SEARCH_DATA_RULES,
        core_keywords: &[
            "BM25 weighted scoring", "token normalization", "URL canonicalization",
            "atomic persistence", "graceful offline degradation", "phrase n-gram extraction",
        ],
        techniques: &[
            "Normalize casing, stop-words, and compound identifiers (`CamelCase` / `snake_case`) into uniform canonical tokens before scoring.",
            "Deduplicate sources by canonical key and degrade gracefully when external providers are offline or rate-limited.",
            "Use bounded concurrency and atomic temp-file writes to prevent partial cache corruption.",
        ],
        implicit_requirements: &[
            "Deterministic ranking order with stable tie-breaking",
            "Bounded memory/file caps when walking arbitrary external directories or documents",
        ],
        anti_patterns: &[
            "Loading unbounded files or binary blobs into text tokenizers",
            "Crashing the entire pipeline when one optional enrichment source fails",
        ],
        verification_checks: &[
            "Fixture-based parser & ranker tests validating precision, deduplication, and ignore-rule compliance.",
        ],
    },
    DomainPack {
        id: "video_production",
        name: "Video Production, Animation & Cinematography",
        role_persona: "Principal Film Director, Cinematographer & Motion Design Lead",
        trigger_terms: &[
            "video", "trailer", "animation", "short film", "commercial", "cutscene",
            "storyboard", "cinematic", "music video", "motion graphics", "3d animation",
            "2d animation", "reel", "tiktok", "youtube intro", "animatic", "sora",
            "veo", "runway", "kling", "footage", "clip",
        ],
        wording_rules: VIDEO_PRODUCTION_RULES,
        core_keywords: &[
            "3D CGI / 2D pipeline", "color script", "motivated lighting",
            "camera choreography", "shot-by-shot storyboard", "focal length & framing",
            "match-on-action cut", "24fps cinema cadence", "soundscape & foley",
        ],
        techniques: &[
            "Lock visual medium (3D CGI, 2D cel animation, or live-action cinema), color script, and lighting contrast ratio before describing individual motion beats.",
            "Give every shot explicit camera intent (dolly-in, orbital reveal, tracking shot, or locked tripod), framing scale (wide establishing -> medium -> close-up), and clear subject trajectory.",
            "Connect consecutive scenes with motivated transitions (match-on-action, whip-pan carry, occlusion wipe, or audio pre-lap) instead of static unrelated slides.",
            "Pair every visual action beat with synchronized sonic layers (room-tone bed, diegetic foley, impact risers, and rhythmic score dynamics).",
        ],
        implicit_requirements: &[
            "Explicit visual dimension & rendering medium (3D CGI vs. 2D animation vs. live-action)",
            "Cohesive color palette & lighting mood continuity across every shot",
            "Complete visual storyboard / shot-by-shot progression specifying what happens and when",
            "Consistent character/subject design continuity and camera axis direction (180-degree rule)",
        ],
        anti_patterns: &[
            "Using vague quality filler ('make it super cinematic, cool colors') without specifying palette, lighting, or lens",
            "Disjointed slideshow cuts where subject motion or camera momentum resets randomly between shots",
            "Ignoring aspect ratio, frame pacing, or audio/foley timing cues",
        ],
        verification_checks: &[
            "Confirm medium (2D/3D/live-action), exact color palette, lighting mood, camera motion, and aspect ratio/duration are explicitly locked.",
            "Verify every storyboard shot states what happens visually, framing scale, and how it transitions into the next shot.",
        ],
    },
    DomainPack {
        id: "presentations_docs",
        name: "Presentations, Slide Decks & Documents",
        role_persona: "Principal Presentation Designer & Narrative Strategist",
        trigger_terms: &[
            "presentation", "powerpoint", "pptx", "slide", "slides", "slide deck",
            "pitch deck", "keynote", "google slides", "speaker notes", "deck",
            "talking points", "transcript", "transcripts", "clipchamp", "handout",
            "school presentation", "class presentation", "capstone", "proposal",
            "briefing", "report", "essay", "document", "docx",
        ],
        wording_rules: PRESENTATIONS_DOCS_RULES,
        core_keywords: &[
            "narrative arc", "one-idea-per-slide scannability", "consistent slide master grid",
            "human-voiced speaker notes", "transcript quote synthesis", "embedded video cue points",
            "prototype walkthrough flow", "anti-AI-slop visual restraint",
        ],
        techniques: &[
            "Distill raw transcripts (such as Microsoft Clipchamp exports) into sharp 1-sentence slide takeaways and memorable spoken quotes rather than dumping raw paragraphs onto slides.",
            "Stage existing recorded video clips and prototype walkthroughs at dedicated cue slides with a 1-line setup caption before playback and a synthesis takeaway immediately after.",
            "Lock a restrained slide master grid (2 complementary fonts, high-contrast neutral canvas + 1 grounded accent, generous margins) so the deck looks custom-built and non-AI.",
            "Write natural, conversational speaker notes matched to real live delivery cadence—free of stiff transitions or AI clichés ('delve', 'testament', 'game-changer').",
        ],
        implicit_requirements: &[
            "Clear slide-by-slide outline specifying Slide Title, On-Slide Visual/Text, Media/Prototype Cue, and Natural Speaker Notes",
            "Restrained, consistent PowerPoint visual hierarchy that feels distinctive without overused generic AI templates or gradient cards",
            "Explicit integration points for pre-recorded video clips, transcript evidence, and live/recorded prototype demos",
        ],
        anti_patterns: &[
            "Cramming raw multi-sentence transcript blocks onto slides instead of punchy headlines and concrete visual cues",
            "Generic purple-glow AI SaaS themes, symmetrical clipart grids, or telltale robotic phrasing ('In today's fast-paced world', 'delve into', 'underscore')",
            "Treating existing reference videos as a request to generate an AI cinema clip instead of embedding/cueing them in the deck",
        ],
        verification_checks: &[
            "Slide-by-slide readability check verifying every slide communicates one clear point in <= 35 on-slide words.",
            "Delivery & media cue check verifying transcript quotes, recorded video timestamps, and prototype transition slides flow within the allotted time.",
            "Human-voice authenticity pass confirming speaker notes and headers read naturally aloud with zero stock AI clichés.",
        ],
    },
    DomainPack {
        id: "web_design",
        name: "Web Design, Design Systems & Frontend UI",
        role_persona: "Principal Web Designer & Frontend Design Systems Architect",
        trigger_terms: &[
            "website", "web design", "landing page", "webpage", "homepage", "portfolio site",
            "saas page", "hero section", "pricing page", "storefront", "web ui", "design system",
            "responsive", "typography", "tailwind", "navbar", "footer", "css", "grid layout",
        ],
        wording_rules: WEB_DESIGN_RULES,
        core_keywords: &[
            "semantic design tokens", "typographic hierarchy", "responsive grid (320px-1440px+)",
            "WCAG 2.1 AA contrast", "zero Cumulative Layout Shift", "prefers-reduced-motion",
            "keyboard Tab/Escape focus", "explicit empty/loading/error states",
        ],
        techniques: &[
            "Define a strict semantic token palette (background, surface, border, primary/secondary ink) and typography scale before authoring components—avoiding generic gradients or stock AI card clutter.",
            "Structure responsive Grid/Flex layouts seamlessly from 320px narrow mobile up to 1440px+ desktop viewports without horizontal scroll or clipped controls.",
            "Enforce semantic HTML landmarks, visible keyboard focus rings, full Tab/Escape navigation, and explicit loading, empty, error, and long-copy states.",
        ],
        implicit_requirements: &[
            "Cohesive visual system with restrained color roles and typographic rhythm",
            "Zero Cumulative Layout Shift (CLS) on font/image load and GPU-composited hover/focus transitions",
            "WCAG 2.1 AA contrast compliance and `@media (prefers-reduced-motion: reduce)` respect",
        ],
        anti_patterns: &[
            "Shipping generic purple/rainbow SaaS hero tropes, decorative floating badges, or unreadable low-contrast muted copy",
            "Hardcoding fixed pixel widths that overflow at 320px mobile or 200% zoom",
            "Animating layout properties (`width`, `top`, `left`) or omitting keyboard/screen-reader semantics",
        ],
        verification_checks: &[
            "Verify responsive layout integrity at 320px, 768px, and 1440px viewports plus 200% browser zoom with zero horizontal overflow.",
            "Confirm keyboard-only Tab/Shift+Tab/Enter/Escape navigation, WCAG AA contrast, and production typecheck/bundle build with zero errors.",
        ],
    },
    DomainPack {
        id: "general_adaptive",
        name: "General & Cross-Domain Prompting",
        role_persona: "Principal Domain Strategist & Prompt Architect",
        trigger_terms: &[],
        wording_rules: &[],
        core_keywords: &[
            "clear deliverable objective",
            "audience & voice calibration",
            "explicit scope & length bounds",
            "concrete examples & structure",
            "non-goals & anti-slop clarity",
            "self-verification checklist",
        ],
        techniques: &[
            "State the exact deliverable format, target audience, and length or time horizon upfront before expanding supporting details.",
            "Replace vague quality adjectives with observable criteria, step-by-step progression, and concrete real-world constraints.",
            "Separate mandatory requirements from helpful optional enhancements so the response stays focused and scannable.",
            "End with a self-verification check confirming every constraint, boundary condition, and user preference is satisfied cleanly.",
        ],
        implicit_requirements: &[
            "Explicit target audience, tone, and output format matching the user's real goal",
            "Clear quantitative boundaries (steps, timeframe, schedule, budget, or length limit)",
            "Practical edge-case handling or realistic fallback options when real-world plans deviate",
        ],
        anti_patterns: &[
            "Generic filler introductions, padded fluff paragraphs, or vague platitudes",
            "Inventing unrequested software/code/cinema assumptions outside the user's actual request",
            "Omitting concrete schedules, actionable steps, or measurable completion criteria",
        ],
        verification_checks: &[
            "Confirm every stated constraint, audience need, and practical edge case in the request is directly addressed.",
            "Verify the final output matches the requested format, length, and tone with zero generic fluff.",
        ],
    },
];

pub fn classify_domains(
    transcript: &str,
    profile: Option<&EngineProfile>,
) -> Vec<(&'static DomainPack, u32)> {
    const MIN_DOMAIN_CONFIDENCE: u32 = 18;
    let lower = transcript.to_lowercase();
    let primary_lower = strip_example_clauses(transcript).to_lowercase();
    let occs = analyze_token_roles(&lower);

    let mut engine_context = String::new();
    if let Some(p) = profile {
        engine_context = format!(
            "{} {} {} {}",
            p.detected_engines.join(" "),
            p.primary_languages.join(" "),
            p.subsystems.join(" "),
            p.keywords
                .iter()
                .take(25)
                .map(|k| k.term.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        )
        .to_lowercase();
    }
    let engine_tokens: std::collections::HashSet<&str> = engine_context
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .filter(|t| t.len() >= 2)
        .collect();

    let allow_video_pack = has_explicit_video_creation_intent(transcript);
    let semantic_scores: std::collections::HashMap<&'static str, f32> =
        crate::local_brain::semantic_domain_scores(&primary_lower)
            .unwrap_or_default()
            .into_iter()
            .collect();
    let is_port_optimization = (lower.contains("pc port")
        || lower.contains("port to pc")
        || lower.contains("xbox")
        || lower.contains("recompile"))
        && (lower.contains("fps") || lower.contains("optimiz") || lower.contains("rust"));

    let mut scored: Vec<(&'static DomainPack, u32)> = DOMAIN_PACKS
        .iter()
        .map(|pack| {
            if pack.id == "general_adaptive" {
                return (pack, 0);
            }
            if pack.id == "video_production" && !allow_video_pack {
                return (pack, 0);
            }
            let mut score: u32 = 0;
            for &trigger in pack.trigger_terms {
                if trigger.contains(' ') {
                    if let Some(pos) = find_word_boundary_pos(&lower, trigger) {
                        let role = occs
                            .iter()
                            .filter(|o| o.byte_start >= pos && o.byte_start <= pos + trigger.len())
                            .map(|o| o.role)
                            .next()
                            .unwrap_or(TokenRole::Neutral);
                        score += match role {
                            TokenRole::Deliverable => 34,
                            TokenRole::Neutral => 20,
                            TokenRole::Context => 6,
                            TokenRole::Example => 2,
                        };
                    }
                } else {
                    let best_role = occs
                        .iter()
                        .filter(|o| {
                            if trigger.len() <= 4 {
                                o.word == trigger
                            } else {
                                o.word == trigger || is_clean_inflection(o.word, trigger)
                            }
                        })
                        .map(|o| o.role)
                        .min_by_key(|r| match r {
                            TokenRole::Deliverable => 0u8,
                            TokenRole::Neutral => 1u8,
                            TokenRole::Context => 2u8,
                            TokenRole::Example => 3u8,
                        });
                    if let Some(role) = best_role {
                        let mut pts = match role {
                            TokenRole::Deliverable => 28,
                            TokenRole::Neutral => 14,
                            TokenRole::Context => 4,
                            TokenRole::Example => 2,
                        };
                        if pack.id == "game_combat"
                            && trigger == "game"
                            && is_port_optimization
                        {
                            pts = 2;
                        }
                        score += pts;
                    }
                }

                if !engine_context.is_empty() {
                    if trigger.contains(' ') {
                        if contains_word_boundary(&engine_context, trigger) {
                            score += 4;
                        }
                    } else if engine_tokens.contains(trigger) {
                        score += 4;
                    }
                }
            }
            for rule in pack.wording_rules {
                for &pat in rule.casual_patterns {
                    if contains_word_boundary(&primary_lower, pat) {
                        score += 16;
                    }
                }
            }
            if let Some(&sim) = semantic_scores.get(pack.id) {
                if sim > 0.24 {
                    score += ((sim - 0.24) * 90.0).min(42.0) as u32;
                }
            }
            (pack, score)
        })
        .collect();

    scored.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.id.cmp(b.0.id)));

    let top_score = scored.first().map(|(_, s)| *s).unwrap_or(0);
    if top_score < MIN_DOMAIN_CONFIDENCE {
        let general = DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "general_adaptive")
            .unwrap_or(&DOMAIN_PACKS[0]);
        return vec![(general, 10)];
    }

    let mut picked: Vec<(&'static DomainPack, u32)> = scored
        .into_iter()
        .filter(|(_, s)| *s >= 10)
        .take(2)
        .collect();

    if picked.is_empty() {
        let general = DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "general_adaptive")
            .unwrap_or(&DOMAIN_PACKS[0]);
        picked.push((general, 10));
    }

    picked
}

fn find_word_boundary_pos(haystack_lower: &str, needle: &str) -> Option<usize> {
    let mut start = 0usize;
    while let Some(rel) = haystack_lower[start..].find(needle) {
        let abs = start + rel;
        let end = abs + needle.len();
        let left_ok = abs == 0
            || !haystack_lower[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let right_ok = end == haystack_lower.len()
            || !haystack_lower[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());
        if left_ok && right_ok {
            return Some(abs);
        }
        start = abs + needle.len().max(1);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_game_combat_graphics_and_netcode_accurately() {
        let combat = classify_domains(
            "Make a responsive melee combat system with parrying and hit stop",
            None,
        );
        assert_eq!(combat[0].0.id, "game_combat");

        let gfx = classify_domains(
            "Optimize shadow cascades and async compute pass for 60 fps without shimmer",
            None,
        );
        assert_eq!(gfx[0].0.id, "graphics_shaders");

        let net = classify_domains(
            "Build lag-compensated projectile netcode that prevents rubberbanding on ping spikes",
            None,
        );
        assert_eq!(net[0].0.id, "netcode_multiplayer");

        let vid = classify_domains(
            "Make a 3D cinematic trailer video with neon colors and a storyboard",
            None,
        );
        assert_eq!(vid[0].0.id, "video_production");

        let web = classify_domains(
            "Design a responsive landing page website with clean typography and pricing page",
            None,
        );
        assert_eq!(web[0].0.id, "web_design");
        assert!(has_explicit_video_creation_intent(
            "Make a 3D cinematic trailer video with neon colors and a storyboard"
        ));
    }

    #[test]
    fn classifies_school_play_presentation_as_presentations_not_video() {
        let prompt = "I am in a play for my school, I need to perform a presentation, I have record videos and I have transcripts in clipchamp microsoft, I will show you what I need to make the presentation you need to include the transcript and our prototype but my play allows the use of ai but we cant let the view know that this is ai so make sure the design of the powerpoint are stable generic but unqiue";
        assert!(!has_explicit_video_creation_intent(prompt));
        let domains = classify_domains(prompt, None);
        assert_eq!(domains[0].0.id, "presentations_docs");
        assert!(domains.iter().all(|(d, _)| d.id != "video_production"));
    }

    #[test]
    fn passes_cross_domain_trap_prompt_regression_suite() {
        let t1 = "I am in a play for my school, I need to perform a presentation, I have record videos and I have transcripts in clipchamp microsoft";
        assert_eq!(classify_domains(t1, None)[0].0.id, "presentations_docs");

        let t2 = "Optimize the rust code for our xbox game pc port to run 60 fps native";
        let d2 = classify_domains(t2, None);
        assert_ne!(d2[0].0.id, "game_combat");
        assert_ne!(d2[0].0.id, "video_production");

        let t3 = "Design a website landing page to showcase my 3D animation studio and video reels";
        assert_eq!(classify_domains(t3, None)[0].0.id, "web_design");

        let t4 = "Write an essay about how multiplayer game engines handle lag";
        assert_eq!(classify_domains(t4, None)[0].0.id, "presentations_docs");

        let t5 = "Fix a crash bug in my video player component when scrubbing";
        let d5 = classify_domains(t5, None);
        assert!(d5[0].0.id == "debug_perf" || d5[0].0.id == "ui_app");
        assert!(d5.iter().all(|(p, _)| p.id != "video_production"));

        let t6 = "Plan a 4-week half-marathon training schedule with recovery days";
        assert_eq!(classify_domains(t6, None)[0].0.id, "general_adaptive");

        let t7 = "Create a 15s 3D CGI neon cyberpunk trailer video with slow dolly-in";
        assert_eq!(classify_domains(t7, None)[0].0.id, "video_production");

        let t8 = "Build a responsive melee combat system with parrying and hitstop for my game";
        assert_eq!(classify_domains(t8, None)[0].0.id, "game_combat");

        // Illustrative "for example I am creating a game" inside an app/whiteboard prompt must NOT hijack to game_combat
        let t9 = "I want to make an application, graphically I want it like the picture I uploaded, this application I want it to be like miro board for ai agents, I want agent when they have this skill installed, use it to communicate with the prompter, and they can upload images show arrows type for example I am creating a game, I want the ai to put a picture of model on the mind board and its thoughts and the prompter can comment on the model with the tools we will make.";
        let d9 = classify_domains(t9, None);
        assert_eq!(d9[0].0.id, "ui_app");
        assert!(d9.iter().all(|(p, _)| p.id != "game_combat"));

        let t10 = "Build a desktop note-taking application with tags, for example if I am making a video or designing a game";
        let d10 = classify_domains(t10, None);
        assert_eq!(d10[0].0.id, "ui_app");
        assert!(!has_explicit_video_creation_intent(t10));
    }
}
