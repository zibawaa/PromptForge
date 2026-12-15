use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

use crate::domains::DomainPack;
use crate::models::{EngineProfile, SynthesizeRequest, WordingUpgrade};

fn filler_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:um+|uh+|er+|ah+|you know|sort of|kind of|i guess|i mean|basically|honestly|literally|pretty much|like,)\b")
            .unwrap()
    })
}

fn opener_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(?:hey\s+|okay\s+|ok\s+|so\s+|well\s+|please\s+|can you\s+|could you\s+|help me\s+|i want to make a\s+|i want to build a\s+|i want to create a\s+|i want to make\s+|i want to build\s+|i wanna make\s+|i wanna build\s+|i want\s+|make me a\s+|make a\s+|build a\s+)+")
            .unwrap()
    })
}

fn multi_space_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s{2,}").unwrap())
}

pub fn clean_spoken_speech(raw: &str) -> String {
    let step1 = filler_regex().replace_all(raw.trim(), " ");
    let trimmed_step1 = step1.trim_start_matches(|c: char| c == ',' || c == '.' || c.is_whitespace());
    let step2 = opener_regex().replace_all(trimmed_step1, "");
    let collapsed = multi_space_regex().replace_all(step2.trim(), " ");
    let cleaned = collapsed
        .replace(" ,", ",")
        .replace(" .", ".")
        .trim_matches(|c: char| c == ',' || c.is_whitespace())
        .to_string();

    capitalize_first(&cleaned)
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!("{}{}", first.to_uppercase(), chars.as_str())
}

struct RewriteRule {
    pattern: &'static str,
    replacement: &'static str,
    reason: &'static str,
}

const UNSLOP_RULES: &[RewriteRule] = &[
    RewriteRule {
        pattern: "seamless",
        replacement: "atomic, zero-hitch",
        reason: "unslop: replaced hollow 'seamless' buzzword with measurable state continuity",
    },
    RewriteRule {
        pattern: "robust",
        replacement: "fault-tolerant, invariant-enforced",
        reason: "unslop: replaced vague 'robust' with explicit failure-guard precision",
    },
    RewriteRule {
        pattern: "cutting-edge",
        replacement: "production-proven",
        reason: "unslop: replaced marketing hype with concrete engineering reliability",
    },
    RewriteRule {
        pattern: "really good",
        replacement: "deterministic and high-precision",
        reason: "unslop: replaced subjective 'really good' with falsifiable engineering quality",
    },
    RewriteRule {
        pattern: "really fast",
        replacement: "low-latency with bounded frame-time overhead",
        reason: "unslop: replaced 'really fast' with bounded performance constraints",
    },
    RewriteRule {
        pattern: "super fast",
        replacement: "sub-millisecond, zero-stall",
        reason: "unslop: replaced 'super fast' with concrete latency bounds",
    },
    RewriteRule {
        pattern: "super crisp",
        replacement: "frame-accurate and tactile",
        reason: "unslop: replaced 'super crisp' with concrete responsiveness wording",
    },
    RewriteRule {
        pattern: "really responsive",
        replacement: "low-input-latency with deterministic feedback",
        reason: "unslop: replaced 'really responsive' with concrete latency discipline",
    },
    RewriteRule {
        pattern: "handle everything",
        replacement: "explicitly handle every enumerated edge state and failure boundary",
        reason: "unslop: replaced unbounded 'handle everything' with explicit state bounds",
    },
    RewriteRule {
        pattern: "doesn't lag",
        replacement: "maintains deterministic frame pacing under worst-case load",
        reason: "Wording upgrade: converted 'doesn't lag' into frame-pacing target",
    },
    RewriteRule {
        pattern: "don't lag",
        replacement: "maintain deterministic frame pacing under worst-case load",
        reason: "Wording upgrade: converted 'don't lag' into frame-pacing target",
    },
    RewriteRule {
        pattern: "make it better",
        replacement: "improve measurable correctness, latency, and structural clarity",
        reason: "pstack discipline: replaced vague 'better' with measurable axes",
    },
    RewriteRule {
        pattern: "leverage",
        replacement: "apply",
        reason: "unslop: simplified inflated verb to direct imperative phrasing",
    },
    RewriteRule {
        pattern: "delve",
        replacement: "inspect",
        reason: "unslop: replaced AI cliché 'delve' with exact technical verb",
    },
];

pub fn apply_unslop(text: &str) -> (String, Vec<WordingUpgrade>) {
    let mut current = text.to_string();
    let mut upgrades = Vec::new();

    for rule in UNSLOP_RULES {
        if let Some((next, matched_orig)) = replace_ci_boundary(&current, rule.pattern, rule.replacement) {
            upgrades.push(WordingUpgrade {
                original: matched_orig,
                upgraded: rule.replacement.to_string(),
                reason: rule.reason.to_string(),
            });
            current = next;
        }
    }

    (current, upgrades)
}

pub fn upgrade_domain_wording(
    text: &str,
    domains: &[&DomainPack],
) -> (String, Vec<WordingUpgrade>, Vec<String>) {
    let mut current = text.to_string();
    let mut upgrades = Vec::new();
    let mut triggered_keywords = Vec::new();
    let mut seen_kw = HashSet::new();

    for pack in domains {
        for rule in pack.wording_rules {
            for &pat in rule.casual_patterns {
                if let Some((next, matched_orig)) =
                    replace_ci_boundary(&current, pat, rule.upgraded_phrase)
                {
                    upgrades.push(WordingUpgrade {
                        original: matched_orig,
                        upgraded: rule.upgraded_phrase.to_string(),
                        reason: format!("{}: {}", pack.name, rule.reason),
                    });
                    for &kw in rule.keywords {
                        if seen_kw.insert(kw.to_lowercase()) {
                            triggered_keywords.push(kw.to_string());
                        }
                    }
                    current = next;
                    break;
                }
            }
        }
    }

    (current, upgrades, triggered_keywords)
}

fn replace_ci_boundary(haystack: &str, needle: &str, replacement: &str) -> Option<(String, String)> {
    let escaped = regex::escape(needle);
    let pattern = format!(r"(?i)\b{escaped}\b");
    let re = Regex::new(&pattern).ok()?;
    let mat = re.find(haystack)?;
    let matched_text = mat.as_str().to_string();
    // Avoid double-upgrading if replacement phrase is already present in text
    if haystack.to_lowercase().contains(&replacement.to_lowercase()) {
        return None;
    }
    // Avoid duplicating leading modifier words (e.g. "with overlapped Async Compute...")
    let rep_words: Vec<String> = replacement
        .split_whitespace()
        .take(3)
        .map(|w| w.to_lowercase())
        .collect();
    if let Some(first_word) = rep_words.first() {
        let prev_word = haystack[..mat.start()]
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_lowercase();
        if first_word.len() >= 4 && prev_word == *first_word {
            return None;
        }
    }
    let mut out = String::with_capacity(haystack.len() + replacement.len());
    out.push_str(&haystack[..mat.start()]);
    out.push_str(replacement);
    out.push_str(&haystack[mat.end()..]);
    Some((out, matched_text))
}

pub fn infer_complexity(
    raw: &str,
    cleaned: &str,
    domains: &[(&DomainPack, u32)],
    profile: Option<&EngineProfile>,
) -> (u8, String) {
    let lower = raw.to_lowercase();
    let word_count = cleaned.split_whitespace().count();

    let mut score: i32 = 2; // Baseline structured pro
    let mut reasons: Vec<String> = Vec::new();

    if word_count >= 18 {
        score += 1;
        reasons.push("multi-part scope".to_string());
    }
    if word_count >= 35 {
        score += 1;
        reasons.push("rich requirement density".to_string());
    }

    let advanced_cues = [
        "architecture",
        "system",
        "engine",
        "pipeline",
        "shader",
        "async",
        "cascade",
        "prediction",
        "reconciliation",
        "lag",
        "frame pacing",
        "60 fps",
        "120 fps",
        "optimi",
        "deterministic",
        "memory",
        "thread",
        "multiplayer",
        "combat",
        "parry",
        "hitstop",
    ];
    let cue_hits = advanced_cues
        .iter()
        .filter(|&&c| lower.contains(c))
        .count();

    if cue_hits >= 2 {
        score += 1;
        reasons.push(format!("{cue_hits} advanced technical cues"));
    }
    if cue_hits >= 4 {
        score += 1;
        reasons.push("deep systems-level specification cues".to_string());
    }

    if domains.len() >= 2 && domains[1].1 >= 14 {
        score += 1;
        reasons.push(format!(
            "cross-domain coupling ({} + {})",
            domains[0].0.name, domains[1].0.name
        ));
    }

    if let Some(p) = profile {
        score += 1;
        reasons.push(format!("grounded in scanned '{}' engine", p.name));
    }

    // Explicit brevity cues dial down
    if lower.contains("quick") || lower.contains("simple") || lower.contains("short") {
        score -= 1;
        reasons.push("simplicity/brevity cue".to_string());
    }

    let final_level = score.clamp(1, 5) as u8;
    let rationale = if reasons.is_empty() {
        format!("Auto-inferred Level {final_level}/5 from domain scope.")
    } else {
        format!(
            "Auto-inferred Level {final_level}/5 based on: {}.",
            reasons.join(", ")
        )
    };

    (final_level, rationale)
}

pub fn build_research_queries(
    cleaned: &str,
    domains: &[(&DomainPack, u32)],
    profile: Option<&EngineProfile>,
) -> Vec<String> {
    let stopwords: HashSet<&str> = [
        "the", "and", "for", "with", "that", "this", "from", "into", "your", "want", "build",
        "make", "create", "really", "very", "feels", "feel", "super", "good", "system", "have",
        "without", "when", "more", "like", "just", "should", "need", "help",
    ]
    .into_iter()
    .collect();

    let key_terms: Vec<String> = cleaned
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .map(|w| w.trim().to_lowercase())
        .filter(|w| w.len() >= 3 && !stopwords.contains(w.as_str()))
        .take(6)
        .collect();

    let subject = if key_terms.is_empty() {
        cleaned.chars().take(60).collect::<String>()
    } else {
        key_terms.join(" ")
    };

    let primary_domain = domains
        .first()
        .map(|(d, _)| d.name)
        .unwrap_or("Software Engineering");

    let engine_hint = profile
        .and_then(|p| p.detected_engines.first())
        .map(String::as_str)
        .unwrap_or("");

    let mut queries = vec![
        format!("{subject} {engine_hint} best practices architecture techniques").trim().to_string(),
        format!("{subject} {primary_domain} industry terminology patterns").trim().to_string(),
    ];

    if let Some((second, s_score)) = domains.get(1) {
        if *s_score >= 14 {
            queries.push(format!("{subject} {} optimization pitfalls", second.name));
        }
    }

    queries
}

pub struct ParsedRefinement {
    pub complexity_delta: i8,
    pub directive_note: String,
    pub add_keywords: Vec<String>,
    pub remove_keywords: Vec<String>,
}

pub fn parse_refinement_instruction(instruction: &str) -> ParsedRefinement {
    let trimmed = instruction.trim();
    let lower = trimmed.to_lowercase();

    let mut complexity_delta = 0i8;
    if lower.contains("shorter") || lower.contains("concise") || lower.contains("simpler") || lower.contains("brief") {
        complexity_delta -= 1;
    }
    if lower.contains("deeper")
        || lower.contains("advanced")
        || lower.contains("exhaustive")
        || lower.contains("more detail")
        || lower.contains("aaa")
    {
        complexity_delta += 1;
    }

    let mut add_keywords = Vec::new();
    let mut remove_keywords = Vec::new();

    if let Some(idx) = lower.find("add ") {
        let rest = trimmed[idx + 4..].split([',', ';']).next().unwrap_or("").trim();
        if !rest.is_empty() {
            add_keywords.push(rest.to_string());
        }
    }
    if let Some(idx) = lower.find("exclude ") {
        let rest = trimmed[idx + 8..].split([',', ';']).next().unwrap_or("").trim();
        if !rest.is_empty() {
            remove_keywords.push(rest.to_string());
        }
    }

    ParsedRefinement {
        complexity_delta,
        directive_note: trimmed.to_string(),
        add_keywords,
        remove_keywords,
    }
}

pub fn apply_refinement_to_request(req: &mut SynthesizeRequest, base_inferred_level: u8) -> Option<String> {
    let instr = req.refinement_instruction.as_deref()?.trim();
    if instr.is_empty() {
        return None;
    }

    let parsed = parse_refinement_instruction(instr);
    if parsed.complexity_delta != 0 && req.complexity_override.is_none() {
        let adjusted = (base_inferred_level as i8 + parsed.complexity_delta).clamp(1, 5) as u8;
        req.complexity_override = Some(adjusted);
    }

    for kw in parsed.add_keywords {
        if !req
            .extra_keywords
            .iter()
            .any(|k| k.eq_ignore_ascii_case(&kw))
        {
            req.extra_keywords.push(kw);
        }
    }
    for kw in parsed.remove_keywords {
        if !req
            .excluded_keywords
            .iter()
            .any(|k| k.eq_ignore_ascii_case(&kw))
        {
            req.excluded_keywords.push(kw);
        }
    }

    let lower = instr.to_lowercase();
    let slash_modifiers: &[(&str, &str, &str)] = &[
        (
            "/sharpen",
            "sharpen",
            "Apply pstack /sharpen: state what a top pro inspects first, start from rawest material, name exact tools, define external verification proof, and prototype testable options.",
        ),
        (
            "/reframe",
            "reframe",
            "Apply pstack /reframe: introduce 8-12 ranked domain terms tied to real systems, borrow analogous patterns from neighboring fields, and upgrade the spec.",
        ),
        (
            "/interrogate",
            "interrogate",
            "Apply pstack /interrogate: stress-test Adversarially to break assumptions; only keep findings backed by an executed failing test or command output.",
        ),
        (
            "/in-your-own-words",
            "in-your-own-words",
            "Apply pstack /in-your-own-words: restate the goal, invariants, and constraints in plain direct English before making any implementation edits.",
        ),
        (
            "/arena",
            "arena",
            "Apply pstack /arena: prototype competing options on the same fixture and select the winner strictly from measured outputs/screenshots.",
        ),
        (
            "/no-prose",
            "no-prose",
            "Apply pstack /no-prose: strip narrative filler and specify strict binary pass/fail Done Checks.",
        ),
        (
            "/benchmark-checklist",
            "benchmark-checklist",
            "Apply pstack /benchmark-checklist: require identical baseline vs candidate runs, warmup passes, P95/P99 timings, and variance bounds.",
        ),
        (
            "/statechart",
            "statechart",
            "Apply pstack /statechart: model all modes, guarded transitions, entry/exit actions, and illegal transitions explicitly.",
        ),
    ];

    let mut extra_directives = Vec::new();
    for &(cmd, skill_id, directive) in slash_modifiers {
        if lower.contains(cmd) {
            if !req
                .selected_skill_ids
                .iter()
                .any(|id| id.eq_ignore_ascii_case(skill_id))
            {
                req.selected_skill_ids.push(skill_id.to_string());
            }
            extra_directives.push(directive);
        }
    }

    if extra_directives.is_empty() {
        Some(parsed.directive_note)
    } else {
        Some(format!(
            "{} — {}",
            parsed.directive_note,
            extra_directives.join(" ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::classify_domains;

    #[test]
    fn cleans_spoken_fillers_and_upgrades_domain_wording() {
        let raw = "Um, I want to make a really good melee combat system with parrying and hit stop that feels tight and doesn't lag";
        let cleaned = clean_spoken_speech(raw);
        assert!(!cleaned.to_lowercase().starts_with("um"));
        assert!(!cleaned.to_lowercase().contains("i want to make a"));

        let (unslopped, unslop_diffs) = apply_unslop(&cleaned);
        assert!(!unslop_diffs.is_empty());
        assert!(!unslopped.to_lowercase().contains("really good"));

        let domains = classify_domains(raw, None);
        let domain_refs: Vec<&DomainPack> = domains.iter().map(|(d, _)| *d).collect();
        let (upgraded, domain_diffs, keywords) = upgrade_domain_wording(&unslopped, &domain_refs);
        assert!(!domain_diffs.is_empty());
        assert!(upgraded.contains("parry timing windows"));
        assert!(keywords.iter().any(|k| k.contains("hitstop") || k.contains("parry")));
    }

    #[test]
    fn infers_higher_complexity_for_deep_systems_prompt() {
        let simple_raw = "Quick button layout";
        let simple_clean = clean_spoken_speech(simple_raw);
        let simple_domains = classify_domains(simple_raw, None);
        let (lvl_simple, _) = infer_complexity(simple_raw, &simple_clean, &simple_domains, None);

        let aaa_raw = "Design a deterministic multiplayer melee combat architecture with client-side prediction, lag compensation, shadow cascade optimization, and fixed timestep hitstop for our C++ engine";
        let aaa_clean = clean_spoken_speech(aaa_raw);
        let aaa_domains = classify_domains(aaa_raw, None);
        let (lvl_aaa, _) = infer_complexity(aaa_raw, &aaa_clean, &aaa_domains, None);

        assert!(lvl_aaa > lvl_simple);
        assert!(lvl_aaa >= 4);
    }

    #[test]
    fn applies_pstack_slash_refinements_cleanly() {
        let mut req = SynthesizeRequest {
            transcript: "Build combat".to_string(),
            refinement_instruction: Some("/sharpen and /interrogate this spec".to_string()),
            ..Default::default()
        };
        let note = apply_refinement_to_request(&mut req, 3).expect("refinement note");
        assert!(req.selected_skill_ids.iter().any(|s| s == "sharpen"));
        assert!(req.selected_skill_ids.iter().any(|s| s == "interrogate"));
        assert!(note.contains("pstack /sharpen"));
        assert!(note.contains("pstack /interrogate"));
    }

    #[test]
    fn avoids_duplicating_leading_modifier_word_when_clause_already_expanded() {
        let domains = classify_domains("Render pipeline with overlapped Async Compute command queues", None);
        let domain_refs: Vec<&DomainPack> = domains.iter().map(|(d, _)| *d).collect();
        let (upgraded, _, _) = upgrade_domain_wording(
            "Render pipeline with overlapped Async Compute command queues",
            &domain_refs,
        );
        assert!(
            !upgraded.to_lowercase().contains("overlapped overlapped"),
            "unexpected duplicate prefix in: {upgraded}"
        );
    }
}
