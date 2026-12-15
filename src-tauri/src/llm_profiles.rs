use crate::models::{IntentAnalysis, PromptBlock};

pub fn target_ai_label(id: &str) -> &'static str {
    match id.trim().to_ascii_lowercase().as_str() {
        "claude" => "Claude (Semantic XML)",
        "chatgpt" => "ChatGPT (Affirmative Markdown)",
        "gemini" => "Google Gemini (PTCF · Task-Before-Context)",
        "deepseek" => "DeepSeek (Zero-Shot Direct · No CoT Override)",
        "kimi" => "Kimi (4-Block + Edge-Case Check)",
        "video_ai" => "Video AI (Natural Shot Prose)",
        _ => "Universal / Other AI",
    }
}

fn strip_leading_heading(content: &str) -> String {
    let mut lines = content.trim().lines();
    let Some(first) = lines.next() else {
        return String::new();
    };
    if first.trim_start().starts_with('#') {
        lines.collect::<Vec<_>>().join("\n").trim().to_string()
    } else {
        content.trim().to_string()
    }
}

fn rewrite_affirmative_constraints(content: &str) -> String {
    let body = strip_leading_heading(content);
    let converted: Vec<String> = body
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("- Avoid:") {
                format!("- Ensure instead: avoid {}", rest.trim())
            } else if let Some(rest) = trimmed.strip_prefix("- Forbid / strictly avoid introducing:") {
                format!("- Keep strictly out of scope / substitute cleanly away from: {}", rest.trim())
            } else {
                line.to_string()
            }
        })
        .collect();
    converted.join("\n").trim().to_string()
}

fn find_block_body(blocks: &[PromptBlock], id: &str) -> Option<String> {
    blocks
        .iter()
        .find(|b| b.id == id && b.enabled && !b.content.trim().is_empty())
        .map(|b| strip_leading_heading(&b.content))
}

fn format_video_for_target_ai(
    ai: &str,
    blocks: Vec<PromptBlock>,
) -> Vec<PromptBlock> {
    match ai {
        "video_ai" | "other" | "" => blocks,
        "claude" => blocks
            .into_iter()
            .filter(|b| b.enabled && !b.content.trim().is_empty())
            .map(|mut b| {
                let tag = match b.id.as_str() {
                    "video_prompt" => "video_prompt",
                    "video_storyboard" => "storyboard_shots",
                    "video_continuity" => "continuity_notes",
                    other => other,
                };
                let body = strip_leading_heading(&b.content);
                b.content = format!("<{tag}>\n{body}\n</{tag}>");
                b
            })
            .collect(),
        "chatgpt" => blocks
            .into_iter()
            .filter(|b| b.enabled && !b.content.trim().is_empty())
            .map(|mut b| {
                let heading = match b.id.as_str() {
                    "video_prompt" => "# Video Prompt",
                    "video_storyboard" => "# Storyboard Shots",
                    "video_continuity" => "# Visual Continuity & Positive Constraints",
                    _ => "# Video Direction",
                };
                let body = strip_leading_heading(&b.content);
                b.content = format!("{heading}\n{body}");
                b
            })
            .collect(),
        "gemini" => {
            let mut out: Vec<PromptBlock> = blocks
                .into_iter()
                .filter(|b| b.enabled && !b.content.trim().is_empty())
                .collect();
            out.push(PromptBlock {
                id: "veo_notes".to_string(),
                index: "04".to_string(),
                title: "VEO / GEMINI VIDEO FORMATTING".to_string(),
                content: "Veo Delivery Notes: Keep dialogue written cleanly after a colon without quotation marks so subtitles do not render on screen, and anchor each clip to a single clear visual beat.".to_string(),
                enabled: true,
            });
            out
        }
        "deepseek" => blocks
            .into_iter()
            .filter(|b| b.enabled && !b.content.trim().is_empty())
            .collect(),
        "kimi" => {
            let mut out: Vec<PromptBlock> = blocks
                .into_iter()
                .filter(|b| b.enabled && !b.content.trim().is_empty())
                .map(|mut b| {
                    let heading = match b.id.as_str() {
                        "video_prompt" => "### 1. Core Video Prompt",
                        "video_storyboard" => "### 2. Shot Progression",
                        "video_continuity" => "### 3. Visual Continuity Constraints",
                        _ => "### Video Section",
                    };
                    let body = strip_leading_heading(&b.content);
                    b.content = format!("{heading}\n{body}");
                    b
                })
                .collect();
            out.push(PromptBlock {
                id: "kimi_edge".to_string(),
                index: "04".to_string(),
                title: "ASSUMPTIONS CHECK".to_string(),
                content: "### 4. Output Expectation\nBefore generating the final shot breakdown or prompt refinements, briefly note any visual continuity assumptions.".to_string(),
                enabled: true,
            });
            out
        }
        _ => blocks
            .into_iter()
            .map(|mut b| {
                if b.id == "antipatterns" && b.enabled && !b.content.trim().is_empty() {
                    let body = rewrite_affirmative_constraints(&b.content);
                    b.content = format!("## Constraints & Affirmative Guardrails\n{body}");
                }
                b
            })
            .collect(),
    }
}

pub fn format_blocks_for_target_ai(
    target_ai: &str,
    blocks: Vec<PromptBlock>,
    intent: &IntentAnalysis,
    is_video: bool,
) -> Vec<PromptBlock> {
    let ai = target_ai.trim().to_ascii_lowercase();
    if is_video {
        return format_video_for_target_ai(&ai, blocks);
    }

    match ai.as_str() {
        // Anthropic Claude: semantic XML tags + positive constraint framing
        "claude" => blocks
            .into_iter()
            .filter(|b| b.enabled && !b.content.trim().is_empty())
            .map(|mut b| {
                let tag = match b.id.as_str() {
                    "role" => "role",
                    "game_context" => "game_context",
                    "web_context" => "web_design_context",
                    "presentation_context" => "presentation_brief",
                    "bug_context" => "bug_triage",
                    "attached_context" => "attached_context",
                    "correction_delta" => "correction_delta",
                    "intent" => "objective",
                    "engine" => "codebase_context",
                    "techniques" => "technical_requirements",
                    "github_skills" => "applicable_github_skills",
                    "antipatterns" => "constraints",
                    "proof" => "verification",
                    other => other,
                };
                let body = if b.id == "antipatterns" {
                    rewrite_affirmative_constraints(&b.content)
                } else {
                    strip_leading_heading(&b.content)
                };
                b.content = format!("<{tag}>\n{body}\n</{tag}>");
                b
            })
            .collect(),

        // ChatGPT (OpenAI): Developer Markdown (# Identity / # Instructions / <context> delimiters / affirmative phrasing / no CoT forcing)
        "chatgpt" => {
            let mut out = Vec::new();
            let role = find_block_body(&blocks, "role");
            let game_ctx = find_block_body(&blocks, "game_context");
            let web_ctx = find_block_body(&blocks, "web_context");
            let pres_ctx = find_block_body(&blocks, "presentation_context");
            let bug_ctx = find_block_body(&blocks, "bug_context");
            let att_ctx = find_block_body(&blocks, "attached_context");
            let corr_ctx = find_block_body(&blocks, "correction_delta");
            let intent_body = find_block_body(&blocks, "intent");
            let engine_body = find_block_body(&blocks, "engine");
            let tech_body = find_block_body(&blocks, "techniques");
            let gh_skills_body = find_block_body(&blocks, "github_skills");
            let anti_body = blocks
                .iter()
                .find(|b| b.id == "antipatterns" && b.enabled && !b.content.trim().is_empty())
                .map(|b| rewrite_affirmative_constraints(&b.content));
            let proof_body = find_block_body(&blocks, "proof");

            if let Some(r) = role {
                out.push(PromptBlock {
                    id: "role".to_string(),
                    index: "01".to_string(),
                    title: "IDENTITY".to_string(),
                    content: format!("# Identity\n{r}"),
                    enabled: true,
                });
            }
            if let Some(g) = game_ctx {
                out.push(PromptBlock {
                    id: "game_context".to_string(),
                    index: "02B".to_string(),
                    title: "GAME CONTEXT".to_string(),
                    content: format!("# Game Context\n<context>\n{g}\n</context>"),
                    enabled: true,
                });
            }
            if let Some(w) = web_ctx {
                out.push(PromptBlock {
                    id: "web_context".to_string(),
                    index: "02C".to_string(),
                    title: "WEB DESIGN BRIEF".to_string(),
                    content: format!("# Web Design Brief\n<context>\n{w}\n</context>"),
                    enabled: true,
                });
            }
            if let Some(p) = pres_ctx {
                out.push(PromptBlock {
                    id: "presentation_context".to_string(),
                    index: "02D".to_string(),
                    title: "DECK BRIEF".to_string(),
                    content: format!("# Presentation Brief\n<context>\n{p}\n</context>"),
                    enabled: true,
                });
            }
            if let Some(bg) = bug_ctx {
                out.push(PromptBlock {
                    id: "bug_context".to_string(),
                    index: "02E".to_string(),
                    title: "BUG TRIAGE".to_string(),
                    content: format!("# Bug & Performance Triage\n<context>\n{bg}\n</context>"),
                    enabled: true,
                });
            }
            if let Some(at) = att_ctx {
                out.push(PromptBlock {
                    id: "attached_context".to_string(),
                    index: "02F".to_string(),
                    title: "ATTACHED CONTEXT".to_string(),
                    content: format!("# Attached Context\n<context>\n{at}\n</context>"),
                    enabled: true,
                });
            }
            if let Some(cd) = corr_ctx {
                out.push(PromptBlock {
                    id: "correction_delta".to_string(),
                    index: "02G".to_string(),
                    title: "CORRECTION DELTA".to_string(),
                    content: format!("# Correction & Delta Fix\n{cd}"),
                    enabled: true,
                });
            }
            if let Some(i) = intent_body {
                out.push(PromptBlock {
                    id: "intent".to_string(),
                    index: "02".to_string(),
                    title: "INSTRUCTIONS".to_string(),
                    content: format!("# Instructions\n{i}"),
                    enabled: true,
                });
            }
            if let Some(e) = engine_body {
                out.push(PromptBlock {
                    id: "engine".to_string(),
                    index: "03".to_string(),
                    title: "REFERENCE CONTEXT".to_string(),
                    content: format!("# Reference Context\n<context>\n{e}\n</context>"),
                    enabled: true,
                });
            }
            if let Some(t) = tech_body {
                out.push(PromptBlock {
                    id: "techniques".to_string(),
                    index: "04".to_string(),
                    title: "IMPLEMENTATION STANDARDS".to_string(),
                    content: format!("# Implementation Standards\n{t}"),
                    enabled: true,
                });
            }
            if let Some(gh) = gh_skills_body {
                out.push(PromptBlock {
                    id: "github_skills".to_string(),
                    index: "04B".to_string(),
                    title: "APPLICABLE GITHUB SKILLS".to_string(),
                    content: format!("# Applicable GitHub Skills\n{gh}"),
                    enabled: true,
                });
            }
            if let Some(a) = anti_body {
                out.push(PromptBlock {
                    id: "antipatterns".to_string(),
                    index: "05".to_string(),
                    title: "RULES & GUARDRAILS".to_string(),
                    content: format!("# Rules & Guardrails\n{a}"),
                    enabled: true,
                });
            }
            if let Some(p) = proof_body {
                out.push(PromptBlock {
                    id: "proof".to_string(),
                    index: "06".to_string(),
                    title: "ACCEPTANCE CRITERIA".to_string(),
                    content: format!("# Acceptance Criteria\n{p}"),
                    enabled: true,
                });
            }
            out
        }

        // Google Gemini: PTCF order — Persona -> Task -> Critical Constraints -> Grounding Context AFTER Task -> Specs -> Output Format
        "gemini" => {
            let mut out = Vec::new();
            if let Some(r) = find_block_body(&blocks, "role") {
                out.push(PromptBlock {
                    id: "role".to_string(),
                    index: "01".to_string(),
                    title: "PERSONA".to_string(),
                    content: format!("## Persona\n{r}"),
                    enabled: true,
                });
            }
            if let Some(i) = find_block_body(&blocks, "intent") {
                out.push(PromptBlock {
                    id: "intent".to_string(),
                    index: "02".to_string(),
                    title: "TASK".to_string(),
                    content: format!("## Task\n{i}"),
                    enabled: true,
                });
            }
            if let Some(a) = blocks
                .iter()
                .find(|b| b.id == "antipatterns" && b.enabled && !b.content.trim().is_empty())
                .map(|b| rewrite_affirmative_constraints(&b.content))
            {
                out.push(PromptBlock {
                    id: "antipatterns".to_string(),
                    index: "03".to_string(),
                    title: "CRITICAL CONSTRAINTS".to_string(),
                    content: format!("## Critical Constraints\n{a}"),
                    enabled: true,
                });
            }

            let mut ctx_parts = Vec::new();
            if let Some(g) = find_block_body(&blocks, "game_context") {
                ctx_parts.push(g);
            }
            if let Some(w) = find_block_body(&blocks, "web_context") {
                ctx_parts.push(w);
            }
            if let Some(p) = find_block_body(&blocks, "presentation_context") {
                ctx_parts.push(p);
            }
            if let Some(bg) = find_block_body(&blocks, "bug_context") {
                ctx_parts.push(bg);
            }
            if let Some(at) = find_block_body(&blocks, "attached_context") {
                ctx_parts.push(at);
            }
            if let Some(cd) = find_block_body(&blocks, "correction_delta") {
                ctx_parts.push(cd);
            }
            if let Some(e) = find_block_body(&blocks, "engine") {
                ctx_parts.push(e);
            }
            if !ctx_parts.is_empty() {
                out.push(PromptBlock {
                    id: "context".to_string(),
                    index: "04".to_string(),
                    title: "GROUNDING CONTEXT".to_string(),
                    content: format!("## Grounding Context\n{}", ctx_parts.join("\n\n")),
                    enabled: true,
                });
            }

            if let Some(t) = find_block_body(&blocks, "techniques") {
                out.push(PromptBlock {
                    id: "techniques".to_string(),
                    index: "05".to_string(),
                    title: "TECHNICAL SPECIFICATIONS".to_string(),
                    content: format!("## Technical Specifications\n{t}"),
                    enabled: true,
                });
            }
            if let Some(gh) = find_block_body(&blocks, "github_skills") {
                out.push(PromptBlock {
                    id: "github_skills".to_string(),
                    index: "05B".to_string(),
                    title: "RECOMMENDED GITHUB SKILLS".to_string(),
                    content: format!("## Recommended GitHub Skills\n{gh}"),
                    enabled: true,
                });
            }

            let proof = find_block_body(&blocks, "proof")
                .unwrap_or_else(|| "Provide modular implementation files plus verified test results.".to_string());
            out.push(PromptBlock {
                id: "proof".to_string(),
                index: "06".to_string(),
                title: "OUTPUT FORMAT & VERIFICATION".to_string(),
                content: format!(
                    "## Output Format & Verification ({})\nRespond with: **Architecture Plan** -> **Code / Spec Changes** -> **Verification Output**.\n{proof}",
                    intent.detected_domain
                ),
                enabled: true,
            });
            out
        }

        // DeepSeek: Direct zero-shot user message without persona fluff, few-shot examples, or manual CoT overrides
        "deepseek" => {
            let mut out = Vec::new();
            if let Some(i) = find_block_body(&blocks, "intent") {
                out.push(PromptBlock {
                    id: "intent".to_string(),
                    index: "01".to_string(),
                    title: "PROBLEM & GOAL".to_string(),
                    content: format!(
                        "## Problem & Goal ({})\n{i}",
                        intent.detected_domain
                    ),
                    enabled: true,
                });
            }
            let mut ctx_parts = Vec::new();
            if let Some(g) = find_block_body(&blocks, "game_context") {
                ctx_parts.push(g);
            }
            if let Some(w) = find_block_body(&blocks, "web_context") {
                ctx_parts.push(w);
            }
            if let Some(p) = find_block_body(&blocks, "presentation_context") {
                ctx_parts.push(p);
            }
            if let Some(bg) = find_block_body(&blocks, "bug_context") {
                ctx_parts.push(bg);
            }
            if let Some(at) = find_block_body(&blocks, "attached_context") {
                ctx_parts.push(at);
            }
            if let Some(cd) = find_block_body(&blocks, "correction_delta") {
                ctx_parts.push(cd);
            }
            if let Some(e) = find_block_body(&blocks, "engine") {
                ctx_parts.push(e);
            }
            if !ctx_parts.is_empty() {
                out.push(PromptBlock {
                    id: "context".to_string(),
                    index: "02".to_string(),
                    title: "CONTEXT".to_string(),
                    content: format!("## Context\n<context>\n{}\n</context>", ctx_parts.join("\n\n")),
                    enabled: true,
                });
            }
            let mut req_parts = Vec::new();
            if let Some(t) = find_block_body(&blocks, "techniques") {
                req_parts.push(t);
            }
            if let Some(gh) = find_block_body(&blocks, "github_skills") {
                req_parts.push(gh);
            }
            if !req_parts.is_empty() {
                out.push(PromptBlock {
                    id: "techniques".to_string(),
                    index: "03".to_string(),
                    title: "TECHNICAL REQUIREMENTS".to_string(),
                    content: format!("## Technical Requirements\n{}", req_parts.join("\n\n")),
                    enabled: true,
                });
            }
            let mut tail_parts = Vec::new();
            if let Some(a) = blocks
                .iter()
                .find(|b| b.id == "antipatterns" && b.enabled && !b.content.trim().is_empty())
                .map(|b| rewrite_affirmative_constraints(&b.content))
            {
                tail_parts.push(a);
            }
            if let Some(p) = find_block_body(&blocks, "proof") {
                tail_parts.push(p);
            }
            if !tail_parts.is_empty() {
                out.push(PromptBlock {
                    id: "proof".to_string(),
                    index: "04".to_string(),
                    title: "CONSTRAINTS & VERIFICATION".to_string(),
                    content: format!("## Constraints & Verification\n{}", tail_parts.join("\n\n")),
                    enabled: true,
                });
            }
            out
        }

        // Moonshot Kimi: 4-Block Front-Loaded Structure + Edge-Case / Assumptions Safety Valve
        "kimi" => {
            let mut out = Vec::new();
            let role_line = find_block_body(&blocks, "role").unwrap_or_default();
            let obj_body = find_block_body(&blocks, "intent").unwrap_or_default();
            let objective_combined = if role_line.is_empty() {
                obj_body
            } else {
                format!("{role_line}\n\n{obj_body}")
            };
            out.push(PromptBlock {
                id: "intent".to_string(),
                index: "01".to_string(),
                title: "OBJECTIVE".to_string(),
                content: format!("### 1. Objective\n{}", objective_combined.trim()),
                enabled: true,
            });

            let mut ctx_parts = Vec::new();
            if let Some(g) = find_block_body(&blocks, "game_context") {
                ctx_parts.push(g);
            }
            if let Some(w) = find_block_body(&blocks, "web_context") {
                ctx_parts.push(w);
            }
            if let Some(p) = find_block_body(&blocks, "presentation_context") {
                ctx_parts.push(p);
            }
            if let Some(bg) = find_block_body(&blocks, "bug_context") {
                ctx_parts.push(bg);
            }
            if let Some(at) = find_block_body(&blocks, "attached_context") {
                ctx_parts.push(at);
            }
            if let Some(cd) = find_block_body(&blocks, "correction_delta") {
                ctx_parts.push(cd);
            }
            if let Some(e) = find_block_body(&blocks, "engine") {
                ctx_parts.push(e);
            }
            if let Some(t) = find_block_body(&blocks, "techniques") {
                ctx_parts.push(t);
            }
            if let Some(gh) = find_block_body(&blocks, "github_skills") {
                ctx_parts.push(gh);
            }
            if !ctx_parts.is_empty() {
                out.push(PromptBlock {
                    id: "context".to_string(),
                    index: "02".to_string(),
                    title: "VERIFIED CONTEXT".to_string(),
                    content: format!("### 2. Verified Context\n{}", ctx_parts.join("\n\n")),
                    enabled: true,
                });
            }

            if let Some(a) = blocks
                .iter()
                .find(|b| b.id == "antipatterns" && b.enabled && !b.content.trim().is_empty())
                .map(|b| rewrite_affirmative_constraints(&b.content))
            {
                out.push(PromptBlock {
                    id: "antipatterns".to_string(),
                    index: "03".to_string(),
                    title: "CONSTRAINTS".to_string(),
                    content: format!("### 3. Constraints\n{a}"),
                    enabled: true,
                });
            }

            let proof = find_block_body(&blocks, "proof").unwrap_or_default();
            out.push(PromptBlock {
                id: "proof".to_string(),
                index: "04".to_string(),
                title: "OUTPUT SCHEMA & EDGE-CASE CHECK".to_string(),
                content: format!(
                    "### 4. Output Schema & Verification\n{proof}\n\nBefore providing the final output, briefly list your primary assumptions and any edge cases you are unsure about."
                ),
                enabled: true,
            });
            out
        }

        _ => blocks
            .into_iter()
            .map(|mut b| {
                if b.id == "antipatterns" && b.enabled && !b.content.trim().is_empty() {
                    let body = rewrite_affirmative_constraints(&b.content);
                    b.content = format!("## Constraints & Affirmative Guardrails\n{body}");
                }
                b
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_blocks() -> Vec<PromptBlock> {
        vec![
            PromptBlock {
                id: "role".to_string(),
                index: "01".to_string(),
                title: "ROLE".to_string(),
                content: "## Role & Domain Context\nAct as a Principal Combat Systems Designer."
                    .to_string(),
                enabled: true,
            },
            PromptBlock {
                id: "intent".to_string(),
                index: "02".to_string(),
                title: "INTENT".to_string(),
                content: "## Core Objective (Intent)\nBuild a responsive melee parry system."
                    .to_string(),
                enabled: true,
            },
            PromptBlock {
                id: "game_context".to_string(),
                index: "02B".to_string(),
                title: "GAME CONTEXT".to_string(),
                content: "## Game & Engine Context\n3rd-Person Action in Unreal Engine 5."
                    .to_string(),
                enabled: true,
            },
            PromptBlock {
                id: "techniques".to_string(),
                index: "04".to_string(),
                title: "TECHNIQUES".to_string(),
                content: "## Technical & Architectural Specifications\n- Use fixed timestep."
                    .to_string(),
                enabled: true,
            },
            PromptBlock {
                id: "antipatterns".to_string(),
                index: "05".to_string(),
                title: "ANTI-PATTERNS".to_string(),
                content: "## Constraints & Anti-Patterns to Forbid\n- Avoid: variable DeltaTime."
                    .to_string(),
                enabled: true,
            },
            PromptBlock {
                id: "proof".to_string(),
                index: "06".to_string(),
                title: "EMPIRICAL PROOF".to_string(),
                content: "## Verification & Check for Done\n- Run frame timeline tests."
                    .to_string(),
                enabled: true,
            },
        ]
    }

    fn join(blocks: &[PromptBlock]) -> String {
        blocks
            .iter()
            .filter(|b| b.enabled)
            .map(|b| b.content.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    #[test]
    fn formats_prompts_per_target_ai_research() {
        let intent = IntentAnalysis {
            detected_domain: "Game Design & Combat Systems".to_string(),
            inferred_complexity: 4,
            ..Default::default()
        };

        let claude = join(&format_blocks_for_target_ai("claude", sample_blocks(), &intent, false));
        assert!(claude.contains("<role>"));
        assert!(claude.contains("<game_context>"));
        assert!(claude.contains("<verification>"));

        let chatgpt = join(&format_blocks_for_target_ai("chatgpt", sample_blocks(), &intent, false));
        assert!(chatgpt.contains("# Identity"));
        assert!(chatgpt.contains("# Game Context\n<context>"));
        assert!(chatgpt.contains("Ensure instead: avoid"));

        let gemini = join(&format_blocks_for_target_ai("gemini", sample_blocks(), &intent, false));
        let task_pos = gemini.find("## Task").expect("Gemini ## Task");
        let ctx_pos = gemini.find("## Grounding Context").expect("Gemini Grounding Context");
        assert!(task_pos < ctx_pos);
        assert!(gemini.contains("## Output Format & Verification"));

        let deepseek = join(&format_blocks_for_target_ai("deepseek", sample_blocks(), &intent, false));
        assert!(deepseek.contains("## Problem & Goal"));
        assert!(!deepseek.contains("step-by-step"));
        assert!(!deepseek.contains("Act as a Principal"));

        let kimi = join(&format_blocks_for_target_ai("kimi", sample_blocks(), &intent, false));
        assert!(kimi.contains("### 1. Objective"));
        assert!(kimi.contains("Before providing the final output, briefly list your primary assumptions and any edge cases you are unsure about."));
    }

    #[test]
    fn preserves_natural_video_prompt_for_video_ai() {
        let intent = IntentAnalysis {
            detected_domain: "Video Production, Animation & Cinematography".to_string(),
            ..Default::default()
        };
        let vid_blocks = vec![PromptBlock {
            id: "video_prompt".to_string(),
            index: "01".to_string(),
            title: "VIDEO PROMPT".to_string(),
            content: "Create a 15s 3D CGI video in 16:9 at 24fps Cinema.".to_string(),
            enabled: true,
        }];
        let out = join(&format_blocks_for_target_ai("video_ai", vid_blocks, &intent, true));
        assert!(out.starts_with("Create a 15s 3D CGI video"));
    }

    #[test]
    fn uses_model_agnostic_family_labels() {
        assert!(target_ai_label("chatgpt").contains("ChatGPT"));
        for id in ["chatgpt", "deepseek", "kimi", "video_ai"] {
            let lbl = target_ai_label(id);
            for banned in ["GPT-5", "GPT-4", "o3", "R1", "V3", "K2", "Veo 3"] {
                assert!(
                    !lbl.contains(banned),
                    "target_ai_label('{id}') unexpectedly contained '{banned}': {lbl}"
                );
            }
        }
    }
}
