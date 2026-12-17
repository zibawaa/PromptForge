use crate::models::{LintIssue, LintReport};

/// Estimates token count tuned slightly per model tokenizer family.
pub fn estimate_tokens(text: &str, target_ai: &str) -> usize {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0;
    }
    let chars = trimmed.chars().count() as f32;
    let words = trimmed.split_whitespace().count() as f32;
    let chars_per_tok = match target_ai.trim().to_ascii_lowercase().as_str() {
        "claude" => 3.7,
        "chatgpt" => 3.9,
        "gemini" => 4.0,
        "deepseek" => 3.6,
        "kimi" => 3.8,
        "video_ai" => 4.1,
        _ => 3.9,
    };
    let by_chars = (chars / chars_per_tok).ceil();
    let by_words = (words * 1.32).ceil();
    ((by_chars + by_words) / 2.0).round() as usize
}

fn contains_any(lower: &str, phrases: &[&'static str]) -> Option<&'static str> {
    phrases.iter().copied().find(|p| lower.contains(*p))
}

/// Checks raw user intent + forged prompt for self-contradictions and computes token budget telemetry.
pub fn lint_prompt(
    input_text: &str,
    forged_prompt: &str,
    target_ai: &str,
    domain_id: &str,
) -> LintReport {
    let input_tokens = estimate_tokens(input_text, target_ai);
    let prompt_tokens = estimate_tokens(
        if forged_prompt.trim().is_empty() {
            input_text
        } else {
            forged_prompt
        },
        target_ai,
    );
    let prompt_chars = if forged_prompt.trim().is_empty() {
        input_text.chars().count()
    } else {
        forged_prompt.chars().count()
    };

    let budget_tier = if prompt_tokens <= 280 {
        "COMPACT"
    } else if prompt_tokens <= 750 {
        "BALANCED"
    } else if prompt_tokens <= 1500 {
        "DETAILED"
    } else {
        "HEAVY"
    }
    .to_string();

    // Evaluate contradiction pairs strictly against user input so PromptForge's own
    // injected playbook/skill wording never triggers false-positive self-contradictions.
    let combined = input_text.to_lowercase();
    let mut issues: Vec<LintIssue> = Vec::new();

    // 1. Minimal/concise vs exhaustive/full-suite scope conflict
    if let (Some(a), Some(b)) = (
        contains_any(
            &combined,
            &[
                "keep it short",
                "keeps it short",
                "keep it minimal",
                "keeps it minimal",
                "ultra minimal",
                "ultra-minimal",
                "minimalist",
                "brief summary",
                "one-file",
                "single file",
            ],
        ),
        contains_any(
            &combined,
            &[
                "exhaustive",
                "everything possible",
                "all features",
                "full enterprise",
                "20 pages",
                "30 slides",
                "dozens of animations",
            ],
        ),
    ) {
        issues.push(LintIssue {
            id: "conflict_scope".to_string(),
            severity: "warning".to_string(),
            title: "Scope contradiction (minimal vs exhaustive)".to_string(),
            detail: format!("Detected both '{a}' and '{b}', which pulls the AI in opposite directions."),
            resolution_hint: "Pick either strict minimal scope or explicit section count in your refinement bar.".to_string(),
            conflict_terms: vec![a.to_string(), b.to_string()],
        });
    }

    // 2. Native / no-upscaling vs upscaling/heavy visual change
    if let (Some(a), Some(b)) = (
        contains_any(
            &combined,
            &[
                "no upscaling",
                "without upscaling",
                "no graphic or upscaling change",
                "no visual downgrade",
                "native resolution only",
            ],
        ),
        contains_any(
            &combined,
            &[
                "enable dlss",
                "add fsr",
                "add taa upscaling",
                "lower resolution scale",
                "dynamic resolution scaling",
            ],
        ),
    ) {
        issues.push(LintIssue {
            id: "conflict_native_upscale".to_string(),
            severity: "warning".to_string(),
            title: "Native rendering vs upscaling conflict".to_string(),
            detail: format!("Requested '{a}' alongside '{b}'."),
            resolution_hint: "Exclude upscaling terms or clarify whether native rendering is a hard invariant.".to_string(),
            conflict_terms: vec![a.to_string(), b.to_string()],
        });
    }

    // 3. Monochrome vs multicolor/rainbow styling
    if let (Some(a), Some(b)) = (
        contains_any(
            &combined,
            &[
                "monochrome",
                "strictly black and white",
                "grayscale only",
                "3 monochrome",
            ],
        ),
        contains_any(
            &combined,
            &[
                "rainbow",
                "neon cyberpunk",
                "colorful gradient",
                "vibrant multi-color",
                "pastel gradients",
            ],
        ),
    ) {
        issues.push(LintIssue {
            id: "conflict_palette".to_string(),
            severity: "warning".to_string(),
            title: "Color palette conflict (monochrome vs multicolor)".to_string(),
            detail: format!("Prompt mixes '{a}' with '{b}'."),
            resolution_hint: "Lock one consistent palette in the Web/Video Brief or exclude the conflicting color term.".to_string(),
            conflict_terms: vec![a.to_string(), b.to_string()],
        });
    }

    // 4. 100% offline / zero-API-key vs cloud LLM API call
    if let (Some(a), Some(b)) = (
        contains_any(
            &combined,
            &[
                "no api key",
                "zero api key",
                "100% offline",
                "fully offline",
                "no internet",
            ],
        ),
        contains_any(
            &combined,
            &[
                "call openai api",
                "calls openai api",
                "call anthropic api",
                "calls anthropic api",
                "call gemini api",
                "calls gemini api",
                "cloud llm endpoint",
            ],
        ),
    ) {
        issues.push(LintIssue {
            id: "conflict_offline_api".to_string(),
            severity: "warning".to_string(),
            title: "Offline constraint vs external API call".to_string(),
            detail: format!("Prompt requires '{a}' while also requesting '{b}'."),
            resolution_hint: "Clarify whether external APIs are strictly forbidden or optional fallback only.".to_string(),
            conflict_terms: vec![a.to_string(), b.to_string()],
        });
    }

    // 5. 2D flat vs 3D photorealistic CGI
    if let (Some(a), Some(b)) = (
        contains_any(
            &combined,
            &[
                "2d animation",
                "2d hand-drawn",
                "flat 2d vector",
                "pixel art 2d",
            ],
        ),
        contains_any(
            &combined,
            &[
                "3d cgi photorealistic",
                "photorealistic 3d",
                "unreal engine 5 ray tracing",
            ],
        ),
    ) {
        issues.push(LintIssue {
            id: "conflict_dimension".to_string(),
            severity: "warning".to_string(),
            title: "Visual dimension conflict (2D vs photorealistic 3D)".to_string(),
            detail: format!("Mixes '{a}' with '{b}'."),
            resolution_hint: "Select either 2D Animation, 3D CGI, or Mixed Media explicitly in the Video Director Brief.".to_string(),
            conflict_terms: vec![a.to_string(), b.to_string()],
        });
    }

    // 6. Video AI token length warning (video models degrade when prompts exceed ~450 tokens)
    if (target_ai.eq_ignore_ascii_case("video_ai") || domain_id == "video_production")
        && prompt_tokens > 450
    {
        issues.push(LintIssue {
            id: "budget_video_long".to_string(),
            severity: "info".to_string(),
            title: "Video prompt is long for generative video models".to_string(),
            detail: format!("Estimated {prompt_tokens} tokens; Sora/Runway/Veo/Kling perform sharpest under ~350–400 tokens."),
            resolution_hint: "Refine with 'Shorter' or disable optional continuity notes for tighter visual adherence.".to_string(),
            conflict_terms: vec!["video_length".to_string()],
        });
    }

    // 7. Heavy prompt budget warning on general/coding prompts
    if prompt_tokens > 1800 {
        issues.push(LintIssue {
            id: "budget_heavy".to_string(),
            severity: "info".to_string(),
            title: "High token budget (>1,800 tokens)".to_string(),
            detail: format!("Estimated {prompt_tokens} tokens across prompt & context attachments."),
            resolution_hint: "Toggle off non-essential prompt blocks or trim attachments if you want faster, tighter focus.".to_string(),
            conflict_terms: vec!["token_budget".to_string()],
        });
    }

    LintReport {
        input_tokens,
        prompt_tokens,
        prompt_chars,
        target_ai: target_ai.to_string(),
        budget_tier,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_scope_palette_and_offline_contradictions() {
        let rep = lint_prompt(
            "Build a strictly monochrome 100% offline app with vibrant multi-color rainbow gradients that calls openai api and keeps it minimal with exhaustive everything possible.",
            "",
            "claude",
            "web_design",
        );
        let ids: Vec<&str> = rep.issues.iter().map(|i| i.id.as_str()).collect();
        assert!(ids.contains(&"conflict_scope"));
        assert!(ids.contains(&"conflict_palette"));
        assert!(ids.contains(&"conflict_offline_api"));
        assert!(rep.input_tokens > 15);
    }

    #[test]
    fn reports_clean_balanced_budget_for_coherent_prompt() {
        let rep = lint_prompt(
            "Build a 6-slide school play presentation grounded in our transcript with clean typography.",
            "## Role\nPresentation Coach\n## Objective\nDesign a 6-slide human-crafted deck.",
            "gemini",
            "presentations_docs",
        );
        assert!(rep.issues.is_empty());
        assert_eq!(rep.budget_tier, "COMPACT");
    }
}
