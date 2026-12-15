use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde::Deserialize;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::models::PstackSkill;
use crate::storage;

#[derive(Debug, Deserialize)]
struct GitTreeResponse {
    tree: Vec<GitTreeEntry>,
}

#[derive(Debug, Deserialize)]
struct GitTreeEntry {
    path: String,
    #[serde(rename = "type")]
    entry_type: String,
}

pub fn builtin_skills() -> Vec<PstackSkill> {
    vec![
        PstackSkill {
            id: "poteto-mode".to_string(),
            name: "poteto-mode".to_string(),
            description: "Master engineering dispatch framework: pairs explicit Intent with Architecture Constraints, a concrete Check for Done, and Empirical Proof.".to_string(),
            source_path: "builtin://pstack/skills/poteto-mode/SKILL.md".to_string(),
            content: "Structure every engineering directive with: (1) Clear Intent & bounded scope, (2) Architectural placement and invariants, (3) Concrete Check-for-Done acceptance gates, and (4) Required Empirical Proof (repro commands, test assertions, profiler output, or measurable telemetry). Never ship unverified assumptions.".to_string(),
            tags: vec!["dispatch".into(), "planning".into(), "verification".into(), "coding".into(), "architecture".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "architect".to_string(),
            name: "architect".to_string(),
            description: "Design deep modules with crisp seams, clear state ownership, bounded interfaces, and explicit failure-mode handling.".to_string(),
            source_path: "builtin://pstack/skills/architect/SKILL.md".to_string(),
            content: "Prioritize deep module boundaries over fragmented helpers. Define data ownership, thread/frame lifecycle, synchronization boundaries, and explicit error propagation before writing implementation code. State trade-offs and rejected alternatives clearly.".to_string(),
            tags: vec!["architecture".into(), "design".into(), "system".into(), "engine".into(), "modules".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "how".to_string(),
            name: "how".to_string(),
            description: "Subsystem investigation discipline: trace control flow, ownership, layering, and insertion points before modifying code.".to_string(),
            source_path: "builtin://pstack/skills/how/SKILL.md".to_string(),
            content: "Map the runtime execution path end-to-end: entry point, state transitions, tick/frame ordering, GPU/CPU synchronization, and owning subsystem. Cite exact symbols, pipelines, or modules where new logic belongs instead of guessing.".to_string(),
            tags: vec!["investigation".into(), "trace".into(), "codebase".into(), "engine".into(), "runtime".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "why".to_string(),
            name: "why".to_string(),
            description: "Expose underlying invariants, performance budgets, and design constraints motivating a subsystem or behavior.".to_string(),
            source_path: "builtin://pstack/skills/why/SKILL.md".to_string(),
            content: "Explain the causal invariants behind every constraint: frame-time budgets, cache locality, deterministic replication, memory layout, or player-feel responsiveness. Avoid cargo-cult patterns.".to_string(),
            tags: vec!["reasoning".into(), "invariants".into(), "performance".into(), "design".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "tdd".to_string(),
            name: "tdd".to_string(),
            description: "Strict red-green-refactor verification loop: reproduce bugs or encode specs as failing checks before implementing fixes.".to_string(),
            source_path: "builtin://pstack/skills/tdd/SKILL.md".to_string(),
            content: "Demand a failing reproduction test or deterministic harness before implementation. Implement the minimal clean solution to pass, then refactor without weakening assertions. Report exact command output and edge-case coverage.".to_string(),
            tags: vec!["testing".into(), "debug".into(), "bug".into(), "repro".into(), "verification".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "unslop".to_string(),
            name: "unslop".to_string(),
            description: "Eliminate AI filler prose, vague buzzwords, hedged phrasing, and ungrounded fluff; enforce crisp technical specificity.".to_string(),
            source_path: "builtin://pstack/skills/unslop/SKILL.md".to_string(),
            content: "Strip empty filler ('seamless', 'robust', 'crucial', 'delve', 'leverage', vague '-ing' clauses). Replace generic adjectives with measurable thresholds, concrete data structures, exact state machines, and falsifiable acceptance criteria.".to_string(),
            tags: vec!["quality".into(), "precision".into(), "clarity".into(), "prompting".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "blast-radius".to_string(),
            name: "blast-radius".to_string(),
            description: "Analyze cross-system ripple effects, shared state coupling, serialization compatibility, and regression risk.".to_string(),
            source_path: "builtin://pstack/skills/blast-radius/SKILL.md".to_string(),
            content: "Enumerate every downstream consumer, save-state/network schema, shader binding, or frame-budget dependency affected by the change. Specify targeted regression checks across adjacent subsystems.".to_string(),
            tags: vec!["refactor".into(), "safety".into(), "regression".into(), "state".into(), "compatibility".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "show-me-your-work".to_string(),
            name: "show-me-your-work".to_string(),
            description: "Require empirical verification: benchmarks, profiler captures, shader outputs, unit tests, and observable runtime evidence.".to_string(),
            source_path: "builtin://pstack/skills/show-me-your-work/SKILL.md".to_string(),
            content: "Never accept 'should work' as completion. Specify exact validation commands, profiling telemetry (ms/frame, memory MB, draw calls), or test cases and require observed output before marking done.".to_string(),
            tags: vec!["proof".into(), "benchmark".into(), "profiling".into(), "telemetry".into(), "verification".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "prompt-engineering-patterns".to_string(),
            name: "prompt-engineering-patterns".to_string(),
            description: "2026 LLM specification craft: positive declarative constraints, structured XML/Markdown framing, falsifiable acceptance criteria, and zero filler tokens.".to_string(),
            source_path: "builtin://skills.sh/wshobson/agents/prompt-engineering-patterns/SKILL.md".to_string(),
            content: "Prefer positive declarative rules stating exact target behavior and why each constraint matters rather than vague negative prohibitions. Isolate context, objective, engine symbols, and empirical verification in distinct delimited sections so reasoning models parse instructions with zero ambiguity.".to_string(),
            tags: vec!["prompt".into(), "specification".into(), "clarity".into(), "context".into(), "structure".into()],
            is_builtin: true,
        },
    ]
}

pub fn load_all_skills() -> Vec<PstackSkill> {
    let cached = storage::load_pstack_cache();
    if cached.is_empty() {
        return builtin_skills();
    }
    merge_with_builtins(cached)
}

fn merge_with_builtins(synced: Vec<PstackSkill>) -> Vec<PstackSkill> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut merged = Vec::new();
    for skill in synced {
        seen.insert(skill.id.to_lowercase());
        merged.push(skill);
    }
    for builtin in builtin_skills() {
        if !seen.contains(&builtin.id.to_lowercase()) {
            merged.push(builtin);
        }
    }
    merged
}

pub fn parse_skill_md(id: &str, source_path: &str, raw: &str, is_builtin: bool) -> PstackSkill {
    let normalized = raw.replace("\r\n", "\n");
    let mut name = id.to_string();
    let mut description = String::new();
    let mut tags: Vec<String> = Vec::new();
    let mut body = normalized.trim().to_string();

    if let Some(rest) = normalized.strip_prefix("---\n") {
        if let Some(end_idx) = rest.find("\n---") {
            let frontmatter = &rest[..end_idx];
            body = rest[end_idx + 4..].trim().to_string();

            let mut current_list_key: Option<String> = None;
            for line in frontmatter.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.starts_with("- ") && current_list_key.as_deref() == Some("tags") {
                    let val = trimmed.trim_start_matches("- ").trim().trim_matches('"').trim_matches('\'');
                    if !val.is_empty() {
                        tags.push(val.to_lowercase());
                    }
                    continue;
                }
                current_list_key = None;
                if let Some((k, v)) = trimmed.split_once(':') {
                    let key = k.trim().to_lowercase();
                    let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    match key.as_str() {
                        "name" if !val.is_empty() => name = val,
                        "description" => description = val,
                        "tags" => {
                            if val.starts_with('[') && val.ends_with(']') {
                                for item in val[1..val.len() - 1].split(',') {
                                    let t = item.trim().trim_matches('"').trim_matches('\'');
                                    if !t.is_empty() {
                                        tags.push(t.to_lowercase());
                                    }
                                }
                            } else if !val.is_empty() {
                                for item in val.split(',') {
                                    let t = item.trim();
                                    if !t.is_empty() {
                                        tags.push(t.to_lowercase());
                                    }
                                }
                            } else {
                                current_list_key = Some("tags".to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    if description.is_empty() {
        description = body
            .lines()
            .find(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with('#')
            })
            .unwrap_or("pstack engineering discipline skill")
            .trim()
            .chars()
            .take(180)
            .collect();
    }

    if tags.is_empty() {
        tags = derive_tags(&name, &description);
    }

    PstackSkill {
        id: id.to_string(),
        name,
        description,
        source_path: source_path.to_string(),
        content: body,
        tags,
        is_builtin,
    }
}

fn derive_tags(name: &str, description: &str) -> Vec<String> {
    let combined = format!("{name} {description}").to_lowercase();
    let candidates = [
        "architecture",
        "debug",
        "testing",
        "tdd",
        "performance",
        "profiling",
        "refactor",
        "review",
        "verification",
        "planning",
        "design",
        "trace",
        "slop",
        "agent",
        "prompt",
    ];
    let mut tags: Vec<String> = candidates
        .iter()
        .filter(|&&kw| combined.contains(kw))
        .map(|&s| s.to_string())
        .collect();
    for part in name.split(['-', '_']) {
        if part.len() >= 3 && !tags.iter().any(|t| t == part) {
            tags.push(part.to_lowercase());
        }
    }
    tags
}

pub async fn sync_pstack_skills(
    repo: &str,
    branch: &str,
    path: &str,
    github_token: Option<&str>,
) -> Result<Vec<PstackSkill>, String> {
    let repo_clean = repo.trim().trim_matches('/');
    let branch_clean = if branch.trim().is_empty() {
        "main"
    } else {
        branch.trim()
    };
    let path_clean = path.trim().trim_matches('/');

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed creating GitHub HTTP client: {e}"))?;

    let tree_url =
        format!("https://api.github.com/repos/{repo_clean}/git/trees/{branch_clean}?recursive=1");
    let mut req = client
        .get(&tree_url)
        .header("User-Agent", "PromptForge/0.1")
        .header("Accept", "application/vnd.github+json");

    if let Some(tok) = github_token.map(str::trim).filter(|t| !t.is_empty()) {
        req = req.bearer_auth(tok);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("GitHub API request failed: {e}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Failed reading GitHub API response: {e}"))?;

    if !status.is_success() {
        return Err(format!("GitHub API returned {status}: {body}"));
    }

    let tree: GitTreeResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Failed parsing GitHub tree JSON: {e}"))?;

    let mut prefixes = vec![path_clean.to_string()];
    if path_clean == "pstack/skills" {
        prefixes.push("plugins/pstack/skills".to_string());
    }

    let mut skill_entries: Vec<(String, String)> = Vec::new();
    for prefix in &prefixes {
        let prefix_slash = format!("{prefix}/");
        for entry in &tree.tree {
            if entry.entry_type == "blob"
                && entry.path.starts_with(&prefix_slash)
                && entry.path.to_ascii_lowercase().ends_with("/skill.md")
            {
                let rel = &entry.path[prefix_slash.len()..];
                let id = rel
                    .split('/')
                    .next()
                    .unwrap_or("skill")
                    .trim()
                    .to_string();
                if !id.is_empty() {
                    skill_entries.push((id, entry.path.clone()));
                }
            }
        }
        if !skill_entries.is_empty() {
            break;
        }
    }

    // Fallback scan for any */pstack/skills/*/SKILL.md
    if skill_entries.is_empty() {
        for entry in &tree.tree {
            if entry.entry_type == "blob"
                && entry.path.contains("pstack/skills/")
                && entry.path.to_ascii_lowercase().ends_with("/skill.md")
            {
                let parts: Vec<&str> = entry.path.split('/').collect();
                if parts.len() >= 2 {
                    let id = parts[parts.len() - 2].to_string();
                    skill_entries.push((id, entry.path.clone()));
                }
            }
        }
    }

    if skill_entries.is_empty() {
        return Err(format!(
            "No SKILL.md files found in {repo_clean}@{branch_clean} under '{path_clean}'."
        ));
    }

    let semaphore = Arc::new(Semaphore::new(8));
    let client_arc = Arc::new(client);
    let token_owned = github_token
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(ToString::to_string);

    let mut join_set = JoinSet::new();
    for (id, entry_path) in skill_entries {
        let sem = semaphore.clone();
        let cli = client_arc.clone();
        let tok = token_owned.clone();
        let raw_url = format!(
            "https://raw.githubusercontent.com/{repo_clean}/{branch_clean}/{entry_path}"
        );

        join_set.spawn(async move {
            let _permit = sem.acquire_owned().await.ok()?;
            let mut r = cli
                .get(&raw_url)
                .header("User-Agent", "PromptForge/0.1");
            if let Some(t) = tok {
                r = r.bearer_auth(t);
            }
            let res = r.send().await.ok()?;
            if !res.status().is_success() {
                return None;
            }
            let text = res.text().await.ok()?;
            Some(parse_skill_md(&id, &entry_path, &text, false))
        });
    }

    let mut synced = Vec::new();
    while let Some(joined) = join_set.join_next().await {
        if let Ok(Some(skill)) = joined {
            synced.push(skill);
        }
    }

    synced.sort_by(|a, b| a.id.cmp(&b.id));
    if synced.is_empty() {
        return Err("Found skill paths on GitHub, but failed downloading SKILL.md payloads.".to_string());
    }

    storage::save_pstack_cache(&synced)?;
    Ok(merge_with_builtins(synced))
}

#[allow(dead_code)]
pub fn match_skills(
    query_text: &str,
    domain: &str,
    skills: &[PstackSkill],
    max_count: usize,
) -> Vec<PstackSkill> {
    match_skills_for_mode(query_text, domain, "coding_agent", skills, max_count)
}

pub fn match_skills_for_mode(
    query_text: &str,
    domain: &str,
    target_mode: &str,
    skills: &[PstackSkill],
    max_count: usize,
) -> Vec<PstackSkill> {
    if skills.is_empty() || max_count == 0 {
        return Vec::new();
    }

    let stop_tokens: HashSet<&str> = ["for", "the", "and", "with", "our", "that", "this", "from", "into"]
        .into_iter()
        .collect();
    let query_lower = format!("{query_text} {domain}").to_lowercase();
    let tokens: HashSet<String> = query_lower
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .filter(|t| t.len() >= 3 && !stop_tokens.contains(t))
        .map(ToString::to_string)
        .collect();

    let mut intent_boosts: HashMap<&str, i32> = HashMap::new();
    if query_lower.contains("bug")
        || query_lower.contains("fix")
        || query_lower.contains("crash")
        || query_lower.contains("drift")
        || query_lower.contains("repro")
    {
        intent_boosts.insert("tdd", 24);
        intent_boosts.insert("how", 12);
        intent_boosts.insert("blast-radius", 10);
    }
    if query_lower.contains("design")
        || query_lower.contains("system")
        || query_lower.contains("engine")
        || query_lower.contains("architecture")
        || query_lower.contains("shader")
        || query_lower.contains("combat")
        || query_lower.contains("mechanic")
    {
        intent_boosts.insert("architect", 20);
        intent_boosts.insert("why", 10);
        intent_boosts.insert("how", 10);
    }
    if query_lower.contains("perf")
        || query_lower.contains("fps")
        || query_lower.contains("optimi")
        || query_lower.contains("slow")
        || query_lower.contains("latency")
    {
        intent_boosts.insert("show-me-your-work", 20);
        intent_boosts.insert("why", 10);
    }
    if query_lower.contains("refactor") || query_lower.contains("rewrite") {
        intent_boosts.insert("blast-radius", 20);
        intent_boosts.insert("architect", 12);
    }

    let mut scored: Vec<(i32, &PstackSkill)> = skills
        .iter()
        .map(|skill| {
            let mut score: i32 = 0;
            let id_l = skill.id.to_lowercase();
            let name_l = skill.name.to_lowercase();
            let desc_l = skill.description.to_lowercase();
            let body_l = skill.content.to_lowercase();

            if id_l == "unslop" || name_l == "unslop" {
                score += 30;
            }
            if target_mode == "coding_agent" && (id_l == "poteto-mode" || name_l == "poteto-mode") {
                score += 30;
            }
            if let Some(&boost) = intent_boosts.get(id_l.as_str()) {
                score += boost;
            }

            for tok in &tokens {
                if name_l.contains(tok) || id_l.contains(tok) {
                    score += 10;
                }
                if skill.tags.iter().any(|tag| tag == tok || tag.contains(tok)) {
                    score += 6;
                }
                if desc_l.contains(tok) {
                    score += 4;
                }
                if body_l.contains(tok) {
                    score += 1;
                }
            }

            if !skill.is_builtin {
                score += 2;
            }

            (score, skill)
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    scored
        .into_iter()
        .take(max_count)
        .map(|(_, s)| s.clone())
        .collect()
}

/// Extracts concise, actionable directive lines directly from a `SKILL.md` body without any LLM.
pub fn extract_skill_directives(skill: &PstackSkill, max_items: usize) -> Vec<String> {
    let mut directives = Vec::new();
    let mut in_code_fence = false;

    for raw_line in skill.content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence || trimmed.is_empty() || trimmed == "---" {
            continue;
        }
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") || trimmed.starts_with("![") {
            continue;
        }

        let cleaned = trimmed
            .trim_start_matches('#')
            .trim()
            .trim_start_matches("- ")
            .trim_start_matches("* ")
            .trim();

        // Strip leading numbered prefix like "1. "
        let cleaned = if let Some((num, rest)) = cleaned.split_once(". ") {
            if num.chars().all(|c| c.is_ascii_digit()) {
                rest.trim()
            } else {
                cleaned
            }
        } else {
            cleaned
        };

        if cleaned.len() < 20 || cleaned.len() > 240 {
            continue;
        }
        if !directives.iter().any(|d: &String| d.eq_ignore_ascii_case(cleaned)) {
            directives.push(cleaned.to_string());
        }
        if directives.len() >= max_items {
            break;
        }
    }

    if directives.is_empty() && !skill.description.trim().is_empty() {
        directives.push(skill.description.trim().to_string());
    }

    directives
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_skill_md_frontmatter_and_body() {
        let raw = r#"---
name: blast-radius
description: Analyze downstream state impact before editing shared modules.
tags: [refactor, safety, state]
---

# Blast Radius

Always check dependents and save schemas before changing shared structs.
"#;
        let parsed = parse_skill_md("blast-radius", "pstack/skills/blast-radius/SKILL.md", raw, false);
        assert_eq!(parsed.name, "blast-radius");
        assert_eq!(
            parsed.description,
            "Analyze downstream state impact before editing shared modules."
        );
        assert_eq!(parsed.tags, vec!["refactor", "safety", "state"]);
        assert!(parsed.content.contains("Always check dependents"));
        assert!(!parsed.is_builtin);
    }

    #[test]
    fn matches_relevant_skills_for_game_design_and_debugging() {
        let skills = builtin_skills();
        let game_matches = match_skills(
            "Design a responsive combat parry system with tight frame windows for our game engine",
            "game design",
            &skills,
            4,
        );
        let ids: Vec<&str> = game_matches.iter().map(|s| s.id.as_str()).collect();
        assert!(ids.contains(&"poteto-mode"));
        assert!(ids.contains(&"unslop"));
        assert!(ids.contains(&"architect"));

        let bug_matches = match_skills(
            "Fix a crash and reproduce the physics jitter bug on frame reset",
            "debugging",
            &skills,
            4,
        );
        let bug_ids: Vec<&str> = bug_matches.iter().map(|s| s.id.as_str()).collect();
        assert!(bug_ids.contains(&"tdd"));
    }

    #[test]
    fn extracts_actionable_directives_from_skill_md() {
        let skill = parse_skill_md(
            "tdd",
            "pstack/skills/tdd/SKILL.md",
            "---\nname: tdd\n---\n# TDD\n- Write a failing reproduction test before editing production code.\n```rust\nassert!(false);\n```\n- Verify exact passing test output after implementing the minimal fix.",
            false,
        );
        let directives = extract_skill_directives(&skill, 4);
        assert_eq!(directives.len(), 2);
        assert!(directives[0].contains("failing reproduction test"));
        assert!(!directives.iter().any(|d| d.contains("assert!")));
    }
}
