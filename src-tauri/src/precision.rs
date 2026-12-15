use std::sync::OnceLock;

use regex::Regex;

use crate::dictionary;
use crate::domains;
use crate::memory;
use crate::models::{EngineProfile, MemoryStore, PrecisionReport, PrecisionSpan};
use crate::storage;

struct WeakPhraseSpec {
    phrase: &'static str,
    definition: &'static str,
    alternatives: &'static [&'static str],
}

const WEAK_PHRASES: &[WeakPhraseSpec] = &[
    WeakPhraseSpec {
        phrase: "handle everything",
        definition: "Unbounded catch-all phrase; agents guess missing states.",
        alternatives: &[
            "explicitly handle every enumerated edge state",
            "fail-fast with bounded error taxonomy",
            "enforce exhaustive state-machine transitions",
        ],
    },
    WeakPhraseSpec {
        phrase: "really responsive",
        definition: "Subjective feel term; specify exact frame latency and input buffering.",
        alternatives: &[
            "single-frame input-to-motion response",
            "120 ms action buffering + coyote time",
            "critically damped tactile feedback",
        ],
    },
    WeakPhraseSpec {
        phrase: "make it better",
        definition: "Lacks measurable optimization axes.",
        alternatives: &[
            "reduce P99 frame time below budget",
            "enforce deterministic state invariants",
            "eliminate structural coupling",
        ],
    },
    WeakPhraseSpec {
        phrase: "good lighting",
        definition: "Vague rendering target; name exact lighting algorithms.",
        alternatives: &[
            "Global Illumination (GI) + diffuse bounce",
            "Cascaded Shadow Maps (CSM) + SSAO",
            "PBR with ACES Filmic Tonemapping",
        ],
    },
    WeakPhraseSpec {
        phrase: "good combat",
        definition: "Unspecified melee combat mechanics.",
        alternatives: &[
            "parry timing windows + 120ms input buffer",
            "swept active-frame hitboxes + hitstop",
            "cancel-window state machine",
        ],
    },
    WeakPhraseSpec {
        phrase: "really good",
        definition: "Hollow superlative; state verifiable correctness or timing criteria.",
        alternatives: &[
            "deterministic and frame-accurate",
            "strictly invariant-enforced",
            "quantitatively benchmarked",
        ],
    },
    WeakPhraseSpec {
        phrase: "really fast",
        definition: "Unspecified performance target; give millisecond or allocation bounds.",
        alternatives: &[
            "sub-millisecond critical path (< 0.5 ms)",
            "locked 60+ FPS (<= 16.6 ms budget)",
            "zero-allocation hot path",
        ],
    },
    WeakPhraseSpec {
        phrase: "super fast",
        definition: "Unspecified speed metric; quantify latency and cache behavior.",
        alternatives: &[
            "sub-millisecond SIMD/cache-local loop",
            "zero heap allocations per tick",
            "bounded O(1) spatial hash lookup",
        ],
    },
    WeakPhraseSpec {
        phrase: "doesn't lag",
        definition: "Negative symptom instead of a concrete frame-pacing bound.",
        alternatives: &[
            "maintains <= 16.6 ms P99 frame pacing",
            "eliminates heap allocation hitches",
            "offloads heavy passes to async worker jobs",
        ],
    },
    WeakPhraseSpec {
        phrase: "don't lag",
        definition: "Negative symptom instead of a concrete frame-pacing bound.",
        alternatives: &[
            "maintain <= 16.6 ms P99 frame pacing",
            "eliminate heap allocation hitches",
            "offload heavy passes to async worker jobs",
        ],
    },
    WeakPhraseSpec {
        phrase: "smooth",
        definition: "Ambiguous motion/performance adjective.",
        alternatives: &[
            "Fixed-Timestep Interpolation",
            "Critically Damped Spring",
            "60 Hz Frame Budget (<= 16.6 ms)",
            "Zero Layout Shift",
        ],
    },
    WeakPhraseSpec {
        phrase: "fast",
        definition: "Unspecified speed constraint.",
        alternatives: &[
            "Zero-Allocation Hot Path",
            "O(1) Spatial Hash Lookup",
            "Sub-2ms Compute Pass",
            "SoA Cache-Local Layout",
        ],
    },
    WeakPhraseSpec {
        phrase: "clean",
        definition: "Unspecified structural standard.",
        alternatives: &[
            "Deep Module Seams",
            "Zero Duplicate Logic",
            "Explicit Failure Invariants",
        ],
    },
    WeakPhraseSpec {
        phrase: "optimize",
        definition: "Name the bottleneck: CPU cache, draw calls, shader ALU, or memory.",
        alternatives: &[
            "eliminate redundant draw calls & state switches",
            "cut P99 frame time below 16.6 ms",
            "coalesce GPU compute threadgroups",
        ],
    },
    WeakPhraseSpec {
        phrase: "realistic",
        definition: "Broad visual term; pick physically grounded rendering features.",
        alternatives: &[
            "PBR + ACES Filmic Tonemapping",
            "Global Illumination (GI) + SSAO",
            "Physically Grounded Microfacet BRDF",
        ],
    },
    WeakPhraseSpec {
        phrase: "responsive",
        definition: "Specify input buffering, frame latency, or layout timing.",
        alternatives: &[
            "< 1 Frame Input Latency",
            "120 ms Action Buffering",
            "Critically Damped Feedback Curve",
        ],
    },
    WeakPhraseSpec {
        phrase: "seamless",
        definition: "AI buzzword ('slop'); define exact continuity mechanism.",
        alternatives: &[
            "Atomic Zero-Hitch Transitions",
            "Async Priority Background Streaming",
            "Bounded P99 Frame Pacing",
        ],
    },
    WeakPhraseSpec {
        phrase: "robust",
        definition: "AI buzzword ('slop'); state concrete error guards.",
        alternatives: &[
            "Fault-Tolerant State Guards",
            "Invariant-Enforced Validation",
            "Explicit Boundary Recovery",
        ],
    },
    WeakPhraseSpec {
        phrase: "advanced",
        definition: "Vague depth cue; name specific architectural techniques.",
        alternatives: &[
            "Data-Oriented Architecture",
            "Deterministic Fixed-Timestep Spec",
            "Empirical Profiler Verified",
        ],
    },
    WeakPhraseSpec {
        phrase: "simple",
        definition: "Specify simplicity as minimal public surface or zero hidden state.",
        alternatives: &[
            "Minimal Public Seam (1 Entrypoint)",
            "Zero Hidden Global State",
            "Single-Responsibility Helper",
        ],
    },
    WeakPhraseSpec {
        phrase: "nice",
        definition: "Non-technical UI/feel adjective.",
        alternatives: &[
            "Crisp 1px Hairline Hierarchy",
            "Tabular-Nums Telemetry Alignment",
            "Measured Motion Timing",
        ],
    },
    WeakPhraseSpec {
        phrase: "fix it",
        definition: "Missing root-cause reproduction and verification gate.",
        alternatives: &[
            "Minimal Root-Cause Repro First",
            "Invariant Guard + Regression Test",
            "Observed Pass Verification",
        ],
    },
];

fn metrics_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b\d+(?:\.\d+)?\s*(?:fps|hz|ms|s|kb|mb|gb|px|%)\b|(?:above|over|under|below)\s+\d+\s*(?:fps|ms|hz)").unwrap()
    })
}

fn verif_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:test|tests|verify|verified|profile|profiler|benchmark|assert|invariant|repro|deterministic|p99)\b").unwrap()
    })
}

fn utf16_offset(s: &str, byte_idx: usize) -> usize {
    s[..byte_idx].encode_utf16().count()
}

fn overlaps(existing: &[(usize, usize)], start: usize, end: usize) -> bool {
    existing
        .iter()
        .any(|&(s, e)| start < e && end > s)
}

/// Computes live specificity telemetry + clickable UTF-16 spans for weak words (`"weak"`),
/// matched practitioner terms (`"technical"`), and scanned codebase symbols (`"symbol"`).
pub fn analyze_wording_precision(
    transcript: &str,
    profile: Option<&EngineProfile>,
) -> PrecisionReport {
    let mem = storage::load_memory();
    analyze_wording_precision_with_memory(transcript, profile, &mem)
}

pub fn analyze_wording_precision_with_memory(
    transcript: &str,
    profile: Option<&EngineProfile>,
    mem: &MemoryStore,
) -> PrecisionReport {
    let trimmed = transcript.trim();
    if trimmed.is_empty() {
        return PrecisionReport {
            specificity_score: 0,
            slop_count: 0,
            verifiable: false,
            spans: Vec::new(),
        };
    }

    let mut used_byte_ranges: Vec<(usize, usize)> = Vec::new();
    let mut spans: Vec<PrecisionSpan> = Vec::new();

    // 1. Weak / vague words & phrases (clickable Precision Picker)
    for spec in WEAK_PHRASES {
        let pat = format!(r"(?i)\b{}\b", regex::escape(spec.phrase));
        let Ok(re) = Regex::new(&pat) else {
            continue;
        };
        for mat in re.find_iter(transcript) {
            if overlaps(&used_byte_ranges, mat.start(), mat.end()) {
                continue;
            }
            used_byte_ranges.push((mat.start(), mat.end()));
            spans.push(PrecisionSpan {
                start: utf16_offset(transcript, mat.start()),
                end: utf16_offset(transcript, mat.end()),
                text: mat.as_str().to_string(),
                kind: "weak".to_string(),
                definition: spec.definition.to_string(),
                alternatives: memory::preferred_precision_alternatives(
                    mem,
                    spec.phrase,
                    spec.alternatives,
                ),
            });
        }
    }

    // 2. Scanned engine symbols explicitly present in transcript
    if let Some(p) = profile {
        for sym in p.symbols.iter().take(120) {
            if sym.len() < 4 {
                continue;
            }
            let pat = format!(r"\b{}\b", regex::escape(sym));
            let Ok(re) = Regex::new(&pat) else {
                continue;
            };
            for mat in re.find_iter(transcript) {
                if overlaps(&used_byte_ranges, mat.start(), mat.end()) {
                    continue;
                }
                used_byte_ranges.push((mat.start(), mat.end()));
                spans.push(PrecisionSpan {
                    start: utf16_offset(transcript, mat.start()),
                    end: utf16_offset(transcript, mat.end()),
                    text: mat.as_str().to_string(),
                    kind: "symbol".to_string(),
                    definition: format!("Verified symbol in scanned '{}' repository", p.name),
                    alternatives: Vec::new(),
                });
            }
        }
    }

    // 3. Dictionary technical matches
    let matched_domains = domains::classify_domains(trimmed, profile);
    let domain_ids: Vec<&str> = matched_domains.iter().map(|(d, _)| d.id).collect();
    let dict_matches = dictionary::match_spoken_words(trimmed, &domain_ids, profile, 12);

    for dm in &dict_matches {
        let candidate_term = if dm.spoken_token.len() >= 3 {
            dm.spoken_token.as_str()
        } else {
            dm.canonical.as_str()
        };
        let pat = format!(r"(?i)\b{}\b", regex::escape(candidate_term));
        let Ok(re) = Regex::new(&pat) else {
            continue;
        };
        for mat in re.find_iter(transcript) {
            if overlaps(&used_byte_ranges, mat.start(), mat.end()) {
                continue;
            }
            used_byte_ranges.push((mat.start(), mat.end()));
            let is_symbol = dm.match_kind == "engine_symbol";
            spans.push(PrecisionSpan {
                start: utf16_offset(transcript, mat.start()),
                end: utf16_offset(transcript, mat.end()),
                text: mat.as_str().to_string(),
                kind: if is_symbol {
                    "symbol".to_string()
                } else {
                    "technical".to_string()
                },
                definition: format!("{} — {}", dm.canonical, dm.definition),
                alternatives: Vec::new(),
            });
        }
    }

    spans.sort_by_key(|s| (s.start, s.end));

    let slop_count = spans.iter().filter(|s| s.kind == "weak").count();
    let tech_count = spans.iter().filter(|s| s.kind != "weak").count();
    let has_metrics = metrics_regex().is_match(trimmed);
    let has_verif = verif_regex().is_match(trimmed);
    let word_count = trimmed.split_whitespace().count();

    let mut score: i32 = 55;
    score += (tech_count.min(5) as i32) * 8;
    if has_metrics {
        score += 10;
    }
    if has_verif {
        score += 6;
    }
    if word_count >= 12 {
        score += 6;
    }
    score -= (slop_count.min(4) as i32) * 12;

    let specificity_score = score.clamp(12, 100) as u8;
    let verifiable = (has_metrics || has_verif || tech_count >= 2) && slop_count == 0;

    PrecisionReport {
        specificity_score,
        slop_count,
        verifiable,
        spans,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_weak_words_with_alternatives_and_scores_technical_prompts_higher() {
        let vague = analyze_wording_precision_with_memory(
            "Make a really good smooth combat system",
            None,
            &MemoryStore::default(),
        );
        assert!(vague.slop_count >= 2);
        assert!(!vague.verifiable);
        let smooth_span = vague
            .spans
            .iter()
            .find(|s| s.text.eq_ignore_ascii_case("smooth"))
            .expect("Expected 'smooth' span");
        assert_eq!(smooth_span.kind, "weak");
        assert!(smooth_span
            .alternatives
            .iter()
            .any(|a| a.contains("Fixed-Timestep Interpolation")));

        let sharp = analyze_wording_precision_with_memory(
            "Recompile this Xbox game to PC and maintain 60 FPS using fixed timestep interpolation, verify P99 frame time",
            None,
            &MemoryStore::default(),
        );
        assert_eq!(sharp.slop_count, 0);
        assert!(sharp.verifiable);
        assert!(sharp.specificity_score > vague.specificity_score);
    }

    #[test]
    fn emits_non_overlapping_utf16_spans_with_unicode_prefix() {
        let txt = "UI — make transitions smooth and deterministic";
        let rep = analyze_wording_precision_with_memory(txt, None, &MemoryStore::default());
        for pair in rep.spans.windows(2) {
            assert!(pair[0].end <= pair[1].start);
        }
        let smooth = rep
            .spans
            .iter()
            .find(|s| s.text == "smooth")
            .expect("Expected smooth span");
        let extracted: Vec<u16> = txt.encode_utf16().collect();
        let slice = String::from_utf16(&extracted[smooth.start..smooth.end]).unwrap();
        assert_eq!(slice, "smooth");
    }
}
