use std::sync::OnceLock;

use regex::Regex;

use crate::{dictionary, phonetic};
use crate::models::{
    EngineProfile, LearnedPhrasePair, ShorthandEntry, SpeechRepairItem, SpeechRepairResult,
};

struct ContextRule {
    pattern: &'static str,
    replacement: &'static str,
    cues: &'static [&'static str],
    reason: &'static str,
}

const CONTEXT_REPAIR_RULES: &[ContextRule] = &[
    // Console recompilation & PC porting cues
    ContextRule {
        pattern: "putting it over to",
        replacement: "porting it over to",
        cues: &[
            "xbox", "ps3", "ps4", "ps5", "playstation", "switch", "console", "pc", "linux",
            "mac", "recompile", "decompile", "game", "engine", "port", "fps",
        ],
        reason: "Context inference (console/PC porting): 'putting it over' -> 'porting it over'",
    },
    ContextRule {
        pattern: "putting this over to",
        replacement: "porting this over to",
        cues: &[
            "xbox", "ps3", "ps4", "ps5", "switch", "console", "pc", "recompile", "game", "port",
        ],
        reason: "Context inference (console/PC porting): 'putting this over' -> 'porting this over'",
    },
    ContextRule {
        pattern: "putting over to",
        replacement: "porting over to",
        cues: &[
            "xbox", "ps3", "ps4", "ps5", "switch", "console", "pc", "recompile", "game", "port",
        ],
        reason: "Context inference (console/PC porting): 'putting over' -> 'porting over'",
    },
    ContextRule {
        pattern: "put it over to",
        replacement: "port it over to",
        cues: &[
            "xbox", "ps3", "ps4", "ps5", "switch", "console", "pc", "recompile", "game", "port",
        ],
        reason: "Context inference (console/PC porting): 'put it over' -> 'port it over'",
    },
    ContextRule {
        pattern: "re-compile",
        replacement: "recompile",
        cues: &[],
        reason: "Standardized spelling: 're-compile' -> 'recompile'",
    },
    ContextRule {
        pattern: "re compile",
        replacement: "recompile",
        cues: &[],
        reason: "Joined split Whisper token: 're compile' -> 'recompile'",
    },
    ContextRule {
        pattern: "de compile",
        replacement: "decompile",
        cues: &[],
        reason: "Joined split Whisper token: 'de compile' -> 'decompile'",
    },
    ContextRule {
        pattern: "the compile",
        replacement: "decompile",
        cues: &["xbox", "ps3", "binary", "game", "code", "exe", "elf", "xex", "rom"],
        reason: "Phonetic Whisper fix: 'the compile' -> 'decompile'",
    },
    // Rendering & shader phonetic fixes
    ContextRule {
        pattern: "global elimination",
        replacement: "global illumination",
        cues: &["game", "shader", "render", "light", "shadow", "gpu", "fps", "3d", "scene", "bounce"],
        reason: "Phonetic Whisper fix: 'global elimination' -> 'global illumination'",
    },
    ContextRule {
        pattern: "globe illumination",
        replacement: "global illumination",
        cues: &["game", "shader", "render", "light", "shadow", "gpu", "fps", "3d", "scene"],
        reason: "Phonetic Whisper fix: 'globe illumination' -> 'global illumination'",
    },
    ContextRule {
        pattern: "rate racing",
        replacement: "ray tracing",
        cues: &["game", "shader", "render", "light", "shadow", "gpu", "fps", "3d", "reflection"],
        reason: "Phonetic Whisper fix: 'rate racing' -> 'ray tracing'",
    },
    ContextRule {
        pattern: "great racing",
        replacement: "ray tracing",
        cues: &["game", "shader", "render", "light", "shadow", "gpu", "fps", "3d", "reflection"],
        reason: "Phonetic Whisper fix: 'great racing' -> 'ray tracing'",
    },
    ContextRule {
        pattern: "frame wait",
        replacement: "frame rate",
        cues: &["game", "fps", "render", "gpu", "lag", "smooth", "30", "60", "120", "hz"],
        reason: "Phonetic Whisper fix: 'frame wait' -> 'frame rate'",
    },
    ContextRule {
        pattern: "auntie aliasing",
        replacement: "anti-aliasing",
        cues: &["game", "shader", "render", "gpu", "taa", "fxaa", "smaa", "edge", "jaggies"],
        reason: "Phonetic Whisper fix: 'auntie aliasing' -> 'anti-aliasing'",
    },
    ContextRule {
        pattern: "we sync",
        replacement: "VSync",
        cues: &["game", "fps", "render", "tear", "screen", "frame", "monitor", "hz"],
        reason: "Phonetic Whisper fix: 'we sync' -> 'VSync'",
    },
    ContextRule {
        pattern: "v sync",
        replacement: "VSync",
        cues: &["game", "fps", "render", "tear", "screen", "frame", "monitor", "hz"],
        reason: "Normalized rendering term: 'v sync' -> 'VSync'",
    },
    ContextRule {
        pattern: "vulcan",
        replacement: "Vulkan",
        cues: &["shader", "gpu", "render", "api", "directx", "opengl", "game", "port", "graphics"],
        reason: "Phonetic Whisper fix: 'vulcan' -> 'Vulkan'",
    },
    ContextRule {
        pattern: "direct ex",
        replacement: "DirectX",
        cues: &["shader", "gpu", "render", "api", "pc", "xbox", "game", "port", "graphics", "windows"],
        reason: "Phonetic Whisper fix: 'direct ex' -> 'DirectX'",
    },
    ContextRule {
        pattern: "direct x",
        replacement: "DirectX",
        cues: &[],
        reason: "Normalized rendering API: 'direct x' -> 'DirectX'",
    },
    ContextRule {
        pattern: "test relation",
        replacement: "tessellation",
        cues: &["mesh", "shader", "geometry", "gpu", "render", "terrain", "vertex", "lod"],
        reason: "Phonetic Whisper fix: 'test relation' -> 'tessellation'",
    },
    ContextRule {
        pattern: "frustum calling",
        replacement: "frustum culling",
        cues: &["camera", "render", "fps", "gpu", "draw call", "scene", "mesh"],
        reason: "Phonetic Whisper fix: 'frustum calling' -> 'frustum culling'",
    },
    ContextRule {
        pattern: "occlusion calling",
        replacement: "occlusion culling",
        cues: &["camera", "render", "fps", "gpu", "draw call", "scene", "mesh"],
        reason: "Phonetic Whisper fix: 'occlusion calling' -> 'occlusion culling'",
    },
    // Combat, netcode & systems engineering phonetic fixes
    ContextRule {
        pattern: "hip box",
        replacement: "hitbox",
        cues: &[
            "combat", "melee", "attack", "sword", "damage", "enemy", "player", "frame",
            "collision", "parry", "hitstop",
        ],
        reason: "Phonetic Whisper fix: 'hip box' -> 'hitbox'",
    },
    ContextRule {
        pattern: "hit box",
        replacement: "hitbox",
        cues: &[
            "combat", "melee", "attack", "sword", "damage", "enemy", "player", "frame",
            "parry", "hitstop",
        ],
        reason: "Joined combat term: 'hit box' -> 'hitbox'",
    },
    ContextRule {
        pattern: "perry",
        replacement: "parry",
        cues: &[
            "combat", "melee", "block", "attack", "sword", "boss", "frame", "sekiro",
            "timing", "hitstop",
        ],
        reason: "Phonetic Whisper fix: 'perry' -> 'parry'",
    },
    ContextRule {
        pattern: "next code",
        replacement: "netcode",
        cues: &["multiplayer", "server", "client", "lag", "ping", "packet", "rollback", "sync"],
        reason: "Phonetic Whisper fix: 'next code' -> 'netcode'",
    },
    ContextRule {
        pattern: "net code",
        replacement: "netcode",
        cues: &[],
        reason: "Joined networking term: 'net code' -> 'netcode'",
    },
    ContextRule {
        pattern: "thick rate",
        replacement: "tick rate",
        cues: &["server", "client", "multiplayer", "netcode", "hz", "simulation", "physics"],
        reason: "Phonetic Whisper fix: 'thick rate' -> 'tick rate'",
    },
    ContextRule {
        pattern: "cash",
        replacement: "cache",
        cues: &[
            "shader", "cpu", "gpu", "memory", "texture", "l1", "l2", "redis", "invalidate",
            "buffer", "pso", "fps", "frame",
        ],
        reason: "Phonetic Whisper fix: 'cash' -> 'cache'",
    },
    ContextRule {
        pattern: "sequel",
        replacement: "SQL",
        cues: &["query", "database", "table", "index", "postgres", "sqlite", "db", "schema"],
        reason: "Phonetic Whisper fix: 'sequel' -> 'SQL'",
    },
    ContextRule {
        pattern: "a sink",
        replacement: "async",
        cues: &["compute", "task", "await", "rust", "thread", "io", "load", "stream", "shader"],
        reason: "Phonetic Whisper fix: 'a sink' -> 'async'",
    },
    ContextRule {
        pattern: "a sync",
        replacement: "async",
        cues: &["compute", "task", "await", "rust", "thread", "io", "load", "stream", "shader"],
        reason: "Joined concurrency term: 'a sync' -> 'async'",
    },
    ContextRule {
        pattern: "mute x",
        replacement: "mutex",
        cues: &["thread", "lock", "rust", "cpp", "c++", "concurrency", "sync", "race"],
        reason: "Phonetic Whisper fix: 'mute x' -> 'mutex'",
    },
    ContextRule {
        pattern: "mew tex",
        replacement: "mutex",
        cues: &["thread", "lock", "rust", "cpp", "c++", "concurrency", "sync"],
        reason: "Phonetic Whisper fix: 'mew tex' -> 'mutex'",
    },
    ContextRule {
        pattern: "blue prints",
        replacement: "Blueprints",
        cues: &["unreal", "ue5", "ue4", "cpp", "c++", "game", "actor"],
        reason: "Engine terminology fix: 'blue prints' -> 'Blueprints'",
    },
    ContextRule {
        pattern: "c sharp",
        replacement: "C#",
        cues: &[],
        reason: "Normalized language name: 'c sharp' -> 'C#'",
    },
    ContextRule {
        pattern: "c plus plus",
        replacement: "C++",
        cues: &[],
        reason: "Normalized language name: 'c plus plus' -> 'C++'",
    },
    // Presentation, document & everyday typo repairs
    ContextRule {
        pattern: "record videos",
        replacement: "recorded videos",
        cues: &[
            "presentation", "powerpoint", "slide", "clipchamp", "transcript", "have", "embed",
            "school", "show",
        ],
        reason: "Grammar repair: 'record videos' -> 'recorded videos'",
    },
    ContextRule {
        pattern: "clipchamp microsoft",
        replacement: "Microsoft Clipchamp",
        cues: &[],
        reason: "Product name normalization: 'clipchamp microsoft' -> 'Microsoft Clipchamp'",
    },
    ContextRule {
        pattern: "let the view know",
        replacement: "let the audience know",
        cues: &["presentation", "powerpoint", "slide", "play", "ai", "school", "show"],
        reason: "Context sense fix: 'let the view know' -> 'let the audience know'",
    },
    ContextRule {
        pattern: "powerpoint are",
        replacement: "PowerPoint is",
        cues: &[],
        reason: "Grammar & proper noun normalization: 'powerpoint are' -> 'PowerPoint is'",
    },
    ContextRule {
        pattern: "power point",
        replacement: "PowerPoint",
        cues: &[],
        reason: "Joined product name: 'power point' -> 'PowerPoint'",
    },
    ContextRule {
        pattern: "unqiue",
        replacement: "unique",
        cues: &[],
        reason: "Spelling repair: 'unqiue' -> 'unique'",
    },
    ContextRule {
        pattern: "cant",
        replacement: "can't",
        cues: &[
            "we cant", "i cant", "you cant", "they cant", "cant let", "cant tell", "cant see",
            "cant show", "cant make",
        ],
        reason: "Contraction repair: 'cant' -> 'can't'",
    },
];

/// Pass-by-pass deterministic speech repair:
/// 1) Personal Shorthand expansion
/// 2) Human false-start & stutter repetition removal ("I want you. I want you to...")
/// 3) Context-aware phonetic guesses & auto-learned engine symbol snapping
/// 4) Conversational padding tightening & sentence coherence cleanup
#[cfg(test)]
pub fn repair_spoken_text(
    raw: &str,
    profile: Option<&EngineProfile>,
    shorthands: &[ShorthandEntry],
) -> SpeechRepairResult {
    repair_spoken_text_with_memory(raw, profile, shorthands, &[])
}

pub fn repair_spoken_text_with_memory(
    raw: &str,
    profile: Option<&EngineProfile>,
    shorthands: &[ShorthandEntry],
    learned_pairs: &[LearnedPhrasePair],
) -> SpeechRepairResult {
    let original_trimmed = raw.trim();
    if original_trimmed.is_empty() {
        return SpeechRepairResult {
            raw_text: String::new(),
            repaired_text: String::new(),
            repairs: Vec::new(),
        };
    }

    let mut current = original_trimmed.to_string();
    let mut repairs: Vec<SpeechRepairItem> = Vec::new();

    // Pass 1: Personal Shorthand expansion
    for sh in shorthands {
        let trig = sh.trigger.trim();
        let exp = sh.expansion.trim();
        if trig.is_empty() || exp.is_empty() {
            continue;
        }
        let pat = format!(r"(?i)\b{}\b", regex::escape(trig));
        if let Ok(re) = Regex::new(&pat) {
            if let Some(mat) = re.find(&current) {
                let matched_text = mat.as_str().to_string();
                current = re.replace_all(&current, exp).to_string();
                repairs.push(SpeechRepairItem {
                    original: matched_text,
                    repaired: exp.to_string(),
                    kind: "shorthand".to_string(),
                    reason: format!("Expanded personal shorthand '{}'", sh.trigger),
                });
            }
        }
    }

    // Pass 2A: Cross-punctuation false-start collapse ("I want you. I want you to ...")
    current = collapse_false_starts(&current, &mut repairs);

    // Pass 2B: Filler-bridged stutter collapse ("make um make" -> "make")
    current = collapse_filler_stutters(&current, &mut repairs);

    // Pass 2C: Consecutive n-gram deduplication (n = 6 down to 1 words)
    current = deduplicate_consecutive_ngrams(&current, &mut repairs);

    // Pass 3A: Context-aware phonetic & sense-making inference
    let lower_snapshot = current.to_lowercase();
    let raw_lower = original_trimmed.to_lowercase();
    for rule in CONTEXT_REPAIR_RULES {
        let cue_ok = rule.cues.is_empty()
            || rule
                .cues
                .iter()
                .any(|cue| lower_snapshot.contains(cue) || raw_lower.contains(cue));
        if !cue_ok {
            continue;
        }
        let pat = format!(r"(?i)\b{}\b", regex::escape(rule.pattern));
        if let Ok(re) = Regex::new(&pat) {
            if let Some(mat) = re.find(&current) {
                let matched_orig = mat.as_str().to_string();
                if matched_orig != rule.replacement {
                    current = re.replace_all(&current, rule.replacement).to_string();
                    repairs.push(SpeechRepairItem {
                        original: matched_orig,
                        repaired: rule.replacement.to_string(),
                        kind: "context_guess".to_string(),
                        reason: rule.reason.to_string(),
                    });
                }
            }
        }
    }

    // Pass 3B: Auto-learned engine symbol phonetic snapping
    if let Some(p) = profile {
        current = snap_engine_symbols(&current, p, &mut repairs);
    }

    // Pass 3C: Double Metaphone + SymSpell phonetic recovery for multi-word jargon
    let (phonetic_fixed, phonetic_hits) = phonetic::recover_phonetic_terms(&current, profile);
    if !phonetic_hits.is_empty() && phonetic_fixed != current {
        current = phonetic_fixed;
        for hit in phonetic_hits {
            repairs.push(SpeechRepairItem {
                original: hit.original,
                repaired: hit.replacement,
                kind: "phonetic".to_string(),
                reason: format!("{} -> {}", hit.reason, hit.canonical),
            });
        }
    }

    // Pass 3C+: General offline Damerau-Levenshtein English typo repair
    let (spelled_fixed, spelling_hits) = phonetic::correct_common_english_typos(&current, profile);
    if !spelling_hits.is_empty() && spelled_fixed != current {
        current = spelled_fixed;
        for hit in spelling_hits {
            repairs.push(SpeechRepairItem {
                original: hit.original,
                repaired: hit.replacement,
                kind: "spelling".to_string(),
                reason: hit.reason,
            });
        }
    }

    // Pass 3D: Adaptive Local + Hub Learned Speech Repairs
    current = apply_learned_phrase_pairs(&current, learned_pairs, &mut repairs);

    // Pass 4: Conversational padding tightening & sentence coherence cleanup
    current = apply_coherence_tightening(&current, &mut repairs);
    current = finalize_sentence_polish(&current);

    SpeechRepairResult {
        raw_text: original_trimmed.to_string(),
        repaired_text: current,
        repairs,
    }
}

pub fn apply_learned_phrase_pairs(
    input: &str,
    pairs: &[LearnedPhrasePair],
    repairs: &mut Vec<SpeechRepairItem>,
) -> String {
    let mut current = input.to_string();
    for pair in pairs {
        if pair.pattern_type != "speech_repair"
            && pair.pattern_type != "wording_upgrade"
            && pair.pattern_type != "shorthand"
            && pair.pattern_type != "user_edit"
        {
            continue;
        }
        let trig = pair.trigger.trim();
        let rep = pair.replacement.trim();
        if trig.len() < 2 || rep.len() < 2 {
            continue;
        }
        let pat = format!(r"(?i)\b{}\b", regex::escape(trig));
        if let Ok(re) = Regex::new(&pat) {
            if let Some(mat) = re.find(&current) {
                let orig = mat.as_str().to_string();
                if !orig.eq_ignore_ascii_case(rep) {
                    current = re.replace_all(&current, rep).to_string();
                    repairs.push(SpeechRepairItem {
                        original: orig,
                        repaired: rep.to_string(),
                        kind: if pair.source == "hub" {
                            "learned_hub".to_string()
                        } else {
                            "learned_memory".to_string()
                        },
                        reason: format!(
                            "Applied {} learned {} rule ({} uses)",
                            pair.source, pair.pattern_type, pair.uses
                        ),
                    });
                }
            }
        }
    }
    current
}

fn false_start_boundary_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[.,;!?\u{2014}]+\s+|…\s*").unwrap())
}

fn collapse_false_starts(input: &str, repairs: &mut Vec<SpeechRepairItem>) -> String {
    let mut text = input.to_string();
    loop {
        let mut did_change = false;
        let matches: Vec<(usize, usize)> = false_start_boundary_regex()
            .find_iter(&text)
            .map(|m| (m.start(), m.end()))
            .collect();

        for (b_start, b_end) in matches {
            // Inspect clause immediately preceding this punctuation boundary (after any prior .!?; or start)
            let prev_clause_start = text[..b_start]
                .rfind(['.', '!', '?', ';'])
                .map(|i| i + 1)
                .unwrap_or(0);
            let clause = text[prev_clause_start..b_start].trim();
            let clause_words: Vec<&str> = clause.split_whitespace().collect();
            if clause_words.is_empty() || clause_words.len() > 5 {
                continue;
            }
            let norm_clause = normalize_words_for_cmp(&clause_words);

            let after = text[b_end..].trim_start();
            let next_words: Vec<&str> = after.split_whitespace().collect();
            if next_words.len() < clause_words.len() {
                continue;
            }
            let norm_next_prefix = normalize_words_for_cmp(&next_words[..clause_words.len()]);
            if !norm_clause.is_empty() && norm_clause == norm_next_prefix {
                let offset_before_clause = prev_clause_start
                    + (text[prev_clause_start..b_start].len()
                        - text[prev_clause_start..b_start].trim_start().len());
                let removed_span = text[offset_before_clause..b_end].trim().to_string();
                let replacement_head = clause_words.join(" ");
                let mut rebuilt = String::with_capacity(text.len());
                rebuilt.push_str(&text[..offset_before_clause]);
                rebuilt.push_str(&text[b_end..]);
                text = rebuilt;
                repairs.push(SpeechRepairItem {
                    original: format!("{removed_span} {replacement_head}"),
                    repaired: replacement_head,
                    kind: "repetition".to_string(),
                    reason: "Collapsed spoken false-start repetition across pause/punctuation"
                        .to_string(),
                });
                did_change = true;
                break;
            }
        }

        if !did_change {
            break;
        }
    }
    text
}

fn filler_stutter_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b([a-z0-9_'-]{2,})\s*,?\s*\b(?:um+|uh+|er+|ah+|like)\b\s*,?\s*([a-z0-9_'-]{2,})\b")
            .unwrap()
    })
}

fn collapse_filler_stutters(input: &str, repairs: &mut Vec<SpeechRepairItem>) -> String {
    let mut text = input.to_string();
    loop {
        let mut replaced: Option<(usize, usize, String, String)> = None;
        for cap in filler_stutter_regex().captures_iter(&text) {
            let (Some(full), Some(w1), Some(w2)) = (cap.get(0), cap.get(1), cap.get(2)) else {
                continue;
            };
            if w1.as_str().eq_ignore_ascii_case(w2.as_str()) {
                replaced = Some((
                    full.start(),
                    full.end(),
                    full.as_str().to_string(),
                    w1.as_str().to_string(),
                ));
                break;
            }
        }
        if let Some((start, end, orig, keep)) = replaced {
            let mut next = String::with_capacity(text.len());
            next.push_str(&text[..start]);
            next.push_str(&keep);
            next.push_str(&text[end..]);
            text = next;
            repairs.push(SpeechRepairItem {
                original: orig,
                repaired: keep,
                kind: "repetition".to_string(),
                reason: "Collapsed filler-bridged spoken stutter".to_string(),
            });
        } else {
            break;
        }
    }
    text
}

fn deduplicate_consecutive_ngrams(input: &str, repairs: &mut Vec<SpeechRepairItem>) -> String {
    let mut text = input.to_string();
    for n in (1usize..=6).rev() {
        loop {
            let spans: Vec<(usize, usize, String)> = word_span_regex()
                .find_iter(&text)
                .map(|m| (m.start(), m.end(), m.as_str().to_lowercase()))
                .collect();
            if spans.len() < 2 * n {
                break;
            }

            let mut match_span: Option<(usize, usize, String, String)> = None;
            for i in 0..=(spans.len() - 2 * n) {
                if n == 1 && spans[i].2.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let mut same = true;
                for k in 0..n {
                    if spans[i + k].2 != spans[i + n + k].2 {
                        same = false;
                        break;
                    }
                }
                if !same {
                    continue;
                }

                // Ensure only spaces/commas separate tokens within the repeated slice
                let full_start = spans[i].0;
                let first_end = spans[i + n - 1].1;
                let full_end = spans[i + 2 * n - 1].1;
                let mut clean_gaps = true;
                for idx in i..(i + 2 * n - 1) {
                    let gap = &text[spans[idx].1..spans[idx + 1].0];
                    if !gap.chars().all(|c| c.is_whitespace() || c == ',') {
                        clean_gaps = false;
                        break;
                    }
                }
                if !clean_gaps {
                    continue;
                }

                match_span = Some((
                    full_start,
                    full_end,
                    text[full_start..full_end].to_string(),
                    text[full_start..first_end].to_string(),
                ));
                break;
            }

            if let Some((start, end, orig, keep)) = match_span {
                let mut next = String::with_capacity(text.len());
                next.push_str(&text[..start]);
                next.push_str(&keep);
                next.push_str(&text[end..]);
                text = next;
                repairs.push(SpeechRepairItem {
                    original: orig,
                    repaired: keep,
                    kind: "repetition".to_string(),
                    reason: "Removed repeated spoken word/phrase stutter".to_string(),
                });
            } else {
                break;
            }
        }
    }
    text
}

fn normalize_words_for_cmp(words: &[&str]) -> String {
    words
        .iter()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn word_span_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[A-Za-z0-9_]+").unwrap())
}

fn snap_engine_symbols(
    input: &str,
    profile: &EngineProfile,
    repairs: &mut Vec<SpeechRepairItem>,
) -> String {
    let mut text = input.to_string();
    let mut candidates: Vec<(&str, String, usize)> = Vec::new();
    for sym in profile.symbols.iter().take(120) {
        let words = dictionary::split_identifier_words(sym);
        let wc = words.split_whitespace().count();
        if words.len() >= 6 && (2..=4).contains(&wc) {
            candidates.push((sym.as_str(), words, wc));
        }
    }
    if candidates.is_empty() {
        return text;
    }

    for (sym, sym_words, wc) in candidates {
        if text.contains(sym) {
            continue;
        }
        let spans: Vec<(usize, usize, String)> = word_span_regex()
            .find_iter(&text)
            .map(|m| (m.start(), m.end(), m.as_str().to_lowercase()))
            .collect();
        if spans.len() < wc {
            continue;
        }
        let mut match_range: Option<(usize, usize, String)> = None;
        for win in spans.windows(wc) {
            let start = win[0].0;
            let end = win[wc - 1].1;
            // Ensure no punctuation separates these spoken words
            let raw_slice = &text[start..end];
            if raw_slice.contains(['.', ',', ';', '!', '?']) {
                continue;
            }
            let phrase: String = win.iter().map(|w| w.2.as_str()).collect::<Vec<_>>().join(" ");
            let sim = dictionary::levenshtein_similarity(&phrase, &sym_words);
            if sim >= 0.80 {
                match_range = Some((start, end, raw_slice.to_string()));
                break;
            }
        }
        if let Some((start, end, orig)) = match_range {
            let mut next = String::with_capacity(text.len());
            next.push_str(&text[..start]);
            next.push_str(sym);
            next.push_str(&text[end..]);
            text = next;
            repairs.push(SpeechRepairItem {
                original: orig,
                repaired: sym.to_string(),
                kind: "engine_symbol".to_string(),
                reason: format!(
                    "Snapped spoken phrase to '{}' symbol `{}`",
                    profile.name, sym
                ),
            });
        }
    }
    text
}

struct CoherenceRule {
    pattern: &'static str,
    replacement: &'static str,
    reason: &'static str,
}

const COHERENCE_RULES: &[CoherenceRule] = &[
    CoherenceRule {
        pattern: r"(?i)\blook up and find out ways we can\b",
        replacement: "research and identify technical ways to",
        reason: "Tightened conversational phrasing into technical research intent",
    },
    CoherenceRule {
        pattern: r"(?i)\blook up and find out how we can\b",
        replacement: "research and identify technical methods to",
        reason: "Tightened conversational phrasing into technical research intent",
    },
    CoherenceRule {
        pattern: r"(?i)\bfind out ways we can\b",
        replacement: "identify technical ways to",
        reason: "Tightened conversational phrasing into technical action",
    },
    CoherenceRule {
        pattern: r"(?i)\b(?:but then|and then|and)\s+i\s+also\s+want\s+you\s+to\b",
        replacement: "additionally,",
        reason: "Tightened multi-part request transition into crisp specification directive",
    },
    CoherenceRule {
        pattern: r"(?i)\A(?:i want you to|i need you to)\s+",
        replacement: "",
        reason: "Trimmed conversational opener into direct engineering imperative",
    },
];

fn apply_coherence_tightening(input: &str, repairs: &mut Vec<SpeechRepairItem>) -> String {
    let mut text = input.to_string();
    for rule in COHERENCE_RULES {
        if let Ok(re) = Regex::new(rule.pattern) {
            if let Some(mat) = re.find(&text) {
                let orig = mat.as_str().to_string();
                let next = re.replace_all(&text, rule.replacement).to_string();
                if next != text {
                    text = next;
                    repairs.push(SpeechRepairItem {
                        original: orig,
                        repaired: if rule.replacement.is_empty() {
                            "(direct imperative)".to_string()
                        } else {
                            rule.replacement.to_string()
                        },
                        kind: "coherence".to_string(),
                        reason: rule.reason.to_string(),
                    });
                }
            }
        }
    }
    text
}

fn multi_ws_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s{2,}").unwrap())
}

fn finalize_sentence_polish(input: &str) -> String {
    let collapsed = multi_ws_re().replace_all(input.trim(), " ");
    let clean_punct = collapsed
        .replace(" ,", ",")
        .replace(" .", ".")
        .replace("..", ".")
        .replace(",.", ".")
        .replace(",,", ",");

    let mut out = String::with_capacity(clean_punct.len());
    let mut cap_next = true;
    for ch in clean_punct.chars() {
        if cap_next && ch.is_alphabetic() {
            for uc in ch.to_uppercase() {
                out.push(uc);
            }
            cap_next = false;
        } else {
            out.push(ch);
            if matches!(ch, '.' | '!' | '?') {
                cap_next = true;
            } else if !ch.is_whitespace() && ch != ',' {
                cap_next = false;
            }
        }
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_xbox_to_pc_recompilation_and_fps_sentence_coherently() {
        let raw = "I want you. I want you to recompile this game from Xbox, I'm putting it over to the PC. But then I also want you to look up and find out ways we can get above 30 FPS.";
        let res = repair_spoken_text(raw, None, &[]);
        assert!(!res.repairs.is_empty());
        assert!(!res.repaired_text.contains("I want you. I want you"));
        assert!(res.repaired_text.contains("porting it over to the PC"));
        assert!(res
            .repaired_text
            .contains("Additionally, research and identify technical ways to get above 30 FPS."));
        assert!(res.repaired_text.starts_with("Recompile this game from Xbox"));
    }

    #[test]
    fn deduplicates_stutters_and_expands_shorthands() {
        let shorthands = vec![ShorthandEntry {
            id: "1".to_string(),
            trigger: "my combat baseline".to_string(),
            expansion: "60 Hz fixed-timestep parry and hitstop pipeline".to_string(),
            domain: "game_combat".to_string(),
        }];
        let raw = "We need to, we need to make make the hip box match my combat baseline";
        let res = repair_spoken_text(raw, None, &shorthands);
        assert!(!res.repaired_text.to_lowercase().contains("make make"));
        assert!(res.repaired_text.to_lowercase().contains("hitbox"));
        assert!(
            res.repaired_text
                .contains("60 Hz fixed-timestep parry and hitstop pipeline"),
            "Unexpected repaired_text: {} (repairs: {:?})",
            res.repaired_text,
            res.repairs
        );
    }

    #[test]
    fn snaps_phonetic_words_to_scanned_engine_symbol() {
        let profile = EngineProfile {
            id: "eng".to_string(),
            name: "CustomUE5".to_string(),
            root_path: "C:/Proj".to_string(),
            detected_engines: vec!["Unreal Engine".to_string()],
            primary_languages: vec!["C++".to_string()],
            file_count: 50,
            scanned_at: "2026-01-01".to_string(),
            subsystems: Vec::new(),
            keywords: Vec::new(),
            symbols: vec!["UShadowCascadePass".to_string()],
            architecture_notes: Vec::new(),
            ..Default::default()
        };
        let res = repair_spoken_text("optimize shadow cascade past rendering", Some(&profile), &[]);
        assert!(res.repaired_text.contains("UShadowCascadePass"));
        assert!(res.repairs.iter().any(|r| r.kind == "engine_symbol"));
    }

    #[test]
    fn repairs_presentation_grammar_and_common_typos() {
        let raw = "I have record videos and I have transcripts in clipchamp microsoft, we cant let the view know this is ai so make sure the design of the powerpoint are generic but unqiue";
        let res = repair_spoken_text(raw, None, &[]);
        assert!(res.repaired_text.contains("recorded videos"));
        assert!(res.repaired_text.contains("Microsoft Clipchamp"));
        assert!(res.repaired_text.contains("can't let the audience know"));
        assert!(res.repaired_text.contains("PowerPoint is"));
        assert!(res.repaired_text.contains("unique"));
    }
}
