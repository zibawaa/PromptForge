use std::collections::HashSet;
use std::fmt::Write as _;

use chrono::Utc;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::domains::{self, DomainPack};
use crate::models::{
    AppSettings, DictionaryMatch, EngineProfile, GameBrief, IntentAnalysis, MemoryStore,
    PipelineProgress, PromptBlock, PstackSkill, ResearchBrief, SynthesizeRequest, SynthesizeResult,
    VideoBrief, WordingUpgrade,
};
use crate::{dictionary, llm_profiles, memory, pstack, repair, research, storage, wording};

fn emit_progress(app: &AppHandle, stage: &str, label: &str, detail: &str, percent: u8) {
    let _ = app.emit(
        "pipeline-progress",
        PipelineProgress {
            stage: stage.to_string(),
            label: label.to_string(),
            detail: detail.to_string(),
            percent,
        },
    );
}

pub async fn synthesize_prompt(
    app: &AppHandle,
    settings: &AppSettings,
    req: &SynthesizeRequest,
    profiles: &[EngineProfile],
    all_skills: &[PstackSkill],
) -> Result<SynthesizeResult, String> {
    let raw_transcript = req.transcript.trim();
    if raw_transcript.is_empty() {
        return Err("Spoken or typed idea cannot be empty.".to_string());
    }

    let mut req_mut = req.clone();
    let active_profile = req_mut
        .engine_profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id));

    // =========================================================================
    // STAGE 1: Human Speech Error Repair, Domain Inference & Wording Upgrade
    // =========================================================================
    emit_progress(
        app,
        "intent",
        "Repairing Speech & Analyzing Domain",
        "Removing stutters, inferring context, inferring complexity, and applying unslop...",
        20,
    );

    let shorthands = storage::load_shorthands();
    let mem = storage::load_memory();
    let repair_res = if settings.auto_repair_speech {
        repair::repair_spoken_text_with_memory(
            raw_transcript,
            active_profile,
            &shorthands,
            &mem.phrase_pairs,
        )
    } else {
        crate::models::SpeechRepairResult {
            raw_text: raw_transcript.to_string(),
            repaired_text: raw_transcript.to_string(),
            repairs: Vec::new(),
        }
    };
    let effective_input = repair_res.repaired_text.as_str();

    let cleaned_speech = wording::clean_spoken_speech(effective_input);
    let mut matched_domains = domains::classify_domains(effective_input, active_profile);
    let is_video_mode = req_mut.target_mode == "video_production" || req_mut.video_brief.is_some();
    if is_video_mode && matched_domains.first().map(|(d, _)| d.id) != Some("video_production") {
        if let Some(vid_pack) = domains::DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "video_production")
        {
            matched_domains.retain(|(d, _)| d.id != "video_production");
            matched_domains.insert(0, (vid_pack, 999));
        }
    }
    let domain_packs: Vec<&DomainPack> = matched_domains.iter().map(|(d, _)| *d).collect();
    let primary_domain = domain_packs[0];

    let (inferred_level, inferred_rationale) = wording::infer_complexity(
        effective_input,
        &cleaned_speech,
        &matched_domains,
        active_profile,
    );

    let refinement_note = wording::apply_refinement_to_request(&mut req_mut, inferred_level);
    let effective_level = req_mut.complexity_override.unwrap_or(inferred_level).clamp(1, 5);
    let rationale = if let Some(ov) = req_mut.complexity_override {
        format!(
            "Level {ov}/5 ({}) — locked by control/refinement (auto-inferred was {inferred_level}/5).",
            complexity_label(ov)
        )
    } else {
        inferred_rationale
    };

    let mut all_upgrades: Vec<WordingUpgrade> = Vec::new();
    for r in &repair_res.repairs {
        all_upgrades.push(WordingUpgrade {
            original: r.original.clone(),
            upgraded: r.repaired.clone(),
            reason: format!("Speech repair ({}): {}", r.kind, r.reason),
        });
    }
    let base_for_domain = if settings.strict_unslop {
        let (unslopped, unslop_diffs) = wording::apply_unslop(&cleaned_speech);
        all_upgrades.extend(unslop_diffs);
        unslopped
    } else {
        cleaned_speech.clone()
    };

    let (upgraded_objective, domain_diffs, mut triggered_keywords) =
        wording::upgrade_domain_wording(&base_for_domain, &domain_packs);
    all_upgrades.extend(domain_diffs);
    if let Some(ref vb) = req_mut.video_brief {
        for field in [
            vb.dimension.as_str(),
            vb.visual_style.as_str(),
            vb.color_palette.as_str(),
            vb.lighting_mood.as_str(),
            vb.camera_motion.as_str(),
            vb.aspect_ratio.as_str(),
            vb.fps_pacing.as_str(),
        ] {
            let clean_f = field.trim();
            if !clean_f.is_empty()
                && !triggered_keywords
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(clean_f))
            {
                triggered_keywords.push(clean_f.to_string());
            }
        }
    }
    if let Some(ref gb) = req_mut.game_brief {
        let mut game_terms: Vec<&str> = vec![
            gb.genre.as_str(),
            gb.engine_stack.as_str(),
            gb.feel_target.as_str(),
        ];
        for feat in gb.core_features.iter().take(6) {
            game_terms.push(feat.as_str());
        }
        for term in game_terms {
            let clean_t = term.trim();
            if !clean_t.is_empty()
                && !triggered_keywords
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(clean_t))
            {
                triggered_keywords.push(clean_t.to_string());
            }
        }
    }

    let domain_ids: Vec<&str> = domain_packs.iter().map(|d| d.id).collect();
    let dict_matches = dictionary::match_spoken_words(effective_input, &domain_ids, active_profile, 12);
    for dm in &dict_matches {
        if (dm.match_kind == "fuzzy" || !dm.spoken_token.eq_ignore_ascii_case(&dm.canonical))
            && !all_upgrades
                .iter()
                .any(|u| u.original.eq_ignore_ascii_case(&dm.spoken_token))
        {
            all_upgrades.push(WordingUpgrade {
                original: dm.spoken_token.clone(),
                upgraded: dm.prompt_phrase.clone(),
                reason: format!("Dictionary ({} • {}): {}", dm.match_kind, dm.domain, dm.definition),
            });
        }
    }

    let queries = wording::build_research_queries(&cleaned_speech, &matched_domains, active_profile);

    let mut implicit_reqs: Vec<String> = Vec::new();
    let mut seen_req = HashSet::new();
    for pack in &domain_packs {
        for &r in pack.implicit_requirements {
            if seen_req.insert(r.to_lowercase()) {
                implicit_reqs.push(r.to_string());
            }
        }
    }

    let mut assumptions: Vec<String> = vec![
        format!("Primary domain focus: {}", primary_domain.name),
        format!("Target output format: {}", target_mode_label(&req_mut.target_mode)),
        format!("Target AI formatting profile: {}", llm_profiles::target_ai_label(&req_mut.target_ai)),
    ];
    if let Some(p) = active_profile {
        assumptions.push(format!(
            "Grounded against local scanned engine '{}' ({} files)",
            p.name, p.file_count
        ));
    }

    let intent = IntentAnalysis {
        detected_domain: primary_domain.name.to_string(),
        sub_domain: domain_packs
            .get(1)
            .map(|d| d.name.to_string())
            .unwrap_or_else(|| target_mode_label(&req_mut.target_mode).to_string()),
        inferred_complexity: effective_level,
        complexity_rationale: rationale,
        implicit_requirements: implicit_reqs,
        assumptions,
        suggested_queries: queries.clone(),
        recommended_skills: Vec::new(),
        target_ai_type: target_mode_label(&req_mut.target_mode).to_string(),
    };

    // =========================================================================
    // STAGE 2: pstack Skill Matching + Engine Symbol Selection
    // =========================================================================
    emit_progress(
        app,
        "skills",
        "Matching pstack Playbooks & Engine Symbols",
        "Extracting directives from pstack/skills and matching local engine keywords...",
        45,
    );

    let matched_skills = select_skills(&req_mut, &intent, all_skills, &mem);
    let matched_skill_names: Vec<String> = matched_skills.iter().map(|s| s.id.clone()).collect();

    let excluded_set: HashSet<String> = req_mut
        .excluded_keywords
        .iter()
        .map(|k| k.trim().to_lowercase())
        .filter(|k| !k.is_empty())
        .collect();

    let engine_keywords_used =
        select_engine_keywords(active_profile, effective_input, &intent, &excluded_set);

    // =========================================================================
    // STAGE 3: Live Zero-Key DuckDuckGo Web Research & Phrase Mining
    // =========================================================================
    let research_brief: Option<ResearchBrief> = if req_mut.enable_web_research {
        emit_progress(
            app,
            "research",
            "Researching Best Practitioner Terms (Zero-Key)",
            "Querying live web sources and mining pro terminology without any API keys...",
            68,
        );

        match research::run_web_research(&queries).await {
            Ok(findings) if !findings.is_empty() => {
                let hint_terms: Vec<&str> = domain_packs
                    .iter()
                    .flat_map(|d| d.trigger_terms.iter().copied())
                    .collect();
                Some(research::extract_research_brief(&findings, &hint_terms))
            }
            Ok(_) => None,
            Err(err) => {
                emit_progress(
                    app,
                    "research",
                    "Offline Fallback Active",
                    &format!("Web search skipped ({err}); using built-in domain lexicon."),
                    74,
                );
                None
            }
        }
    } else {
        None
    };

    // =========================================================================
    // STAGE 4: Deterministic Master Prompt Forge
    // =========================================================================
    emit_progress(
        app,
        "synthesize",
        "Forging Structured Master Prompt",
        "Composing domain-expert prompt with pstack constraints and verification checks...",
        92,
    );

    let injected_keywords = collect_injected_keywords(
        effective_level,
        &req_mut.extra_keywords,
        &triggered_keywords,
        &dict_matches,
        &engine_keywords_used,
        research_brief.as_ref(),
        &domain_packs,
        &excluded_set,
        &mem,
    );

    let blocks = assemble_prompt_blocks(
        &req_mut,
        &intent,
        &upgraded_objective,
        refinement_note.as_deref(),
        &domain_packs,
        active_profile,
        &engine_keywords_used,
        &injected_keywords,
        research_brief.as_ref(),
        &matched_skills,
        &excluded_set,
    );

    let master_prompt = join_enabled_blocks(&blocks);

    let poteto_wrapped_prompt = build_poteto_wrapped_prompt(&master_prompt, &matched_skill_names);

    let mut upgrade_summary = vec![
        format!(
            "Repaired {} human speech disfluencies and applied {} total wording/unslop upgrades.",
            repair_res.repairs.len(),
            all_upgrades.len()
        ),
        format!(
            "Classified domain as '{}' at Complexity {}/5 ({}).",
            intent.detected_domain,
            effective_level,
            complexity_label(effective_level)
        ),
        format!(
            "Injected {} high-signal domain keywords & phrases.",
            injected_keywords.len()
        ),
        format!(
            "Applied pstack engineering playbooks: {}.",
            matched_skill_names.join(", ")
        ),
    ];

    if let Some(p) = active_profile {
        upgrade_summary.push(format!(
            "Grounded prompt with {} real symbols/subsystems from '{}'.",
            engine_keywords_used.len(),
            p.name
        ));
    }
    if let Some(ref rb) = research_brief {
        upgrade_summary.push(format!(
            "Mined {} live web sources for {} pro terms & {} practitioner techniques.",
            rb.sources.len(),
            rb.pro_keywords.len(),
            rb.techniques.len()
        ));
    }

    let result = SynthesizeResult {
        id: Uuid::new_v4().to_string(),
        created_at: Utc::now().to_rfc3339(),
        raw_transcript: raw_transcript.to_string(),
        cleaned_transcript: cleaned_speech,
        intent,
        research: research_brief,
        matched_skills: matched_skill_names,
        engine_keywords_used,
        injected_keywords,
        wording_upgrades: all_upgrades,
        dictionary_matches: dict_matches,
        master_prompt,
        poteto_wrapped_prompt,
        upgrade_summary,
        blocks,
        speech_repairs: repair_res.repairs,
    };

    let _ = storage::append_history(result.clone());
    memory::record_forge_event(
        &result.intent.detected_domain,
        &result.matched_skills,
        &result.injected_keywords,
    );

    emit_progress(
        app,
        "done",
        "Master Prompt Ready",
        "Forged locally in milliseconds with zero API keys.",
        100,
    );

    Ok(result)
}

fn select_skills(
    req: &SynthesizeRequest,
    intent: &IntentAnalysis,
    all_skills: &[PstackSkill],
    mem: &MemoryStore,
) -> Vec<PstackSkill> {
    if !req.auto_select_skills && !req.selected_skill_ids.is_empty() {
        let wanted: HashSet<String> = req
            .selected_skill_ids
            .iter()
            .map(|s| s.to_lowercase())
            .collect();
        return all_skills
            .iter()
            .filter(|s| wanted.contains(&s.id.to_lowercase()))
            .cloned()
            .collect();
    }

    let refinement_str = req.refinement_instruction.as_deref().unwrap_or("");
    let refinement_lower = refinement_str.to_lowercase();
    let combined_query = format!(
        "{} {} {} {}",
        req.transcript,
        intent.sub_domain,
        intent.implicit_requirements.join(" "),
        refinement_str
    );
    let mut candidates = pstack::match_skills_for_mode(
        &combined_query,
        &intent.detected_domain,
        &req.target_mode,
        all_skills,
        8,
    );
    candidates.sort_by(|a, b| {
        memory::skill_boost(mem, &b.id).cmp(&memory::skill_boost(mem, &a.id))
    });

    // Force-include any pstack skill invoked explicitly via slash command in refinement_instruction
    if !refinement_lower.is_empty() {
        let mut forced = Vec::new();
        for skill in all_skills {
            let cmd = format!("/{}", skill.id.to_lowercase());
            if refinement_lower.contains(&cmd)
                && !forced.iter().any(|s: &PstackSkill| s.id == skill.id)
            {
                forced.push(skill.clone());
            }
        }
        for c in candidates {
            if !forced.iter().any(|s| s.id == c.id) {
                forced.push(c);
            }
        }
        candidates = forced;
    }

    candidates.truncate(5);
    candidates
}

fn select_engine_keywords(
    profile: Option<&EngineProfile>,
    transcript: &str,
    intent: &IntentAnalysis,
    excluded_set: &HashSet<String>,
) -> Vec<String> {
    let Some(p) = profile else {
        return Vec::new();
    };

    let context_text = format!(
        "{} {} {} {}",
        transcript,
        intent.detected_domain,
        intent.sub_domain,
        intent.implicit_requirements.join(" ")
    )
    .to_lowercase();

    let query_tokens: HashSet<&str> = context_text
        .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
        .filter(|t| t.len() >= 3)
        .collect();

    let mut scored: Vec<(u32, String)> = Vec::new();
    let mut seen = HashSet::new();

    for kw in &p.keywords {
        let lower = kw.term.to_lowercase();
        if excluded_set.contains(&lower) || !seen.insert(lower) {
            continue;
        }
        let mut score = kw.weight;
        if kw.category == "engine" || kw.category == "subsystem" || kw.category == "shader" {
            score += 35;
        }
        for tok in &query_tokens {
            if kw.term.to_lowercase().contains(tok) {
                score += 60;
            }
        }
        scored.push((score, kw.term.clone()));
    }

    for sym in &p.symbols {
        let lower = sym.to_lowercase();
        if excluded_set.contains(&lower) || !seen.insert(lower) {
            continue;
        }
        let mut score = 20u32;
        for tok in &query_tokens {
            if sym.to_lowercase().contains(tok) {
                score += 80;
            }
        }
        scored.push((score, sym.clone()));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().take(20).map(|(_, term)| term).collect()
}

#[allow(clippy::too_many_arguments)]
fn collect_injected_keywords(
    level: u8,
    extra_keywords: &[String],
    triggered_keywords: &[String],
    dict_matches: &[DictionaryMatch],
    engine_keywords_used: &[String],
    research: Option<&ResearchBrief>,
    domains: &[&DomainPack],
    excluded_set: &HashSet<String>,
    mem: &MemoryStore,
) -> Vec<String> {
    let max_kw = match level {
        1 => 8,
        2 => 14,
        3 => 20,
        4 => 26,
        _ => 32,
    };

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut push_unique = |term: &str| {
        if out.len() >= max_kw {
            return;
        }
        let clean = term.trim();
        let lower = clean.to_lowercase();
        if !clean.is_empty()
            && !excluded_set.contains(&lower)
            && !memory::is_term_suppressed(mem, clean)
            && seen.insert(lower)
        {
            out.push(clean.to_string());
        }
    };

    for kw in extra_keywords {
        push_unique(kw);
    }
    for kw in triggered_keywords {
        push_unique(kw);
    }
    let mut dm_ranked: Vec<&DictionaryMatch> = dict_matches.iter().collect();
    dm_ranked.sort_by(|a, b| {
        memory::term_score_delta(mem, &b.canonical).cmp(&memory::term_score_delta(mem, &a.canonical))
    });
    for dm in dm_ranked {
        push_unique(&dm.canonical);
    }
    for pair in &mem.phrase_pairs {
        if pair.pattern_type == "technique"
            && domains
                .iter()
                .any(|d| d.id.eq_ignore_ascii_case(&pair.domain) || pair.domain == "general")
        {
            push_unique(&pair.replacement);
        }
    }
    for kw in engine_keywords_used.iter().take(10) {
        push_unique(kw);
    }
    if let Some(rb) = research {
        for kw in &rb.pro_keywords {
            push_unique(kw);
        }
    }
    for pack in domains {
        for &kw in pack.core_keywords {
            push_unique(kw);
        }
    }

    out
}

#[allow(clippy::too_many_arguments)]
fn assemble_prompt_blocks(
    req: &SynthesizeRequest,
    intent: &IntentAnalysis,
    upgraded_objective: &str,
    refinement_note: Option<&str>,
    domains: &[&DomainPack],
    profile: Option<&EngineProfile>,
    engine_keywords_used: &[String],
    injected_keywords: &[String],
    research: Option<&ResearchBrief>,
    skills: &[PstackSkill],
    excluded_set: &HashSet<String>,
) -> Vec<PromptBlock> {
    let level = intent.inferred_complexity;
    let primary = domains[0];
    let is_video = req.target_mode == "video_production"
        || req.video_brief.is_some()
        || primary.id == "video_production";

    if is_video {
        let video_blocks =
            assemble_video_prompt_blocks(req, upgraded_objective, refinement_note);
        return llm_profiles::format_blocks_for_target_ai(
            &req.target_ai,
            video_blocks,
            intent,
            true,
        );
    }

    let mut blocks: Vec<PromptBlock> = Vec::new();

    // 01 ROLE
    let mode_header = match req.target_mode.as_str() {
        "coding_agent" => format!(
            "Act as a {} operating as a rigorous autonomous coding agent. Inspect relevant modules first, define strict invariants, and verify every change empirically.",
            primary.role_persona
        ),
        "deep_spec" => format!(
            "Act as a {}. Author an exhaustive architectural and implementation specification with crisp module seams, data layouts, and falsifiable acceptance gates.",
            primary.role_persona
        ),
        "creative_visual" => format!(
            "Act as a {} focused on tactile craft, responsiveness, visual/audio feedback timing curves, and concrete technical parameters.",
            primary.role_persona
        ),
        "video_production" => format!(
            "Act as a {} directing an end-to-end visual production. Lock visual dimension, art style, color script, camera choreography, pacing, and shot-by-shot storyboard continuity with zero generic filler.",
            primary.role_persona
        ),
        _ => format!(
            "Act as a {}. Deliver precision engineering guidance grounded in industry-standard patterns and verifiable criteria.",
            primary.role_persona
        ),
    };
    blocks.push(PromptBlock {
        id: "role".to_string(),
        index: "01".to_string(),
        title: "ROLE".to_string(),
        content: format!("## Role & Domain Context\n{mode_header}"),
        enabled: true,
    });

    // 02 INTENT
    let mut intent_buf = String::new();
    let _ = writeln!(intent_buf, "## Core Objective (Intent)");
    let _ = writeln!(intent_buf, "{upgraded_objective}");
    if let Some(ref_note) = refinement_note {
        let _ = writeln!(intent_buf, "\n**Refinement Directive:** {ref_note}");
    }
    blocks.push(PromptBlock {
        id: "intent".to_string(),
        index: "02".to_string(),
        title: "INTENT".to_string(),
        content: intent_buf.trim().to_string(),
        enabled: true,
    });

    // 02B GAME & ENGINE CONTEXT (when GameBrief has details)
    if let Some(gb) = req.game_brief.as_ref().filter(|g| has_game_brief(g)) {
        blocks.push(PromptBlock {
            id: "game_context".to_string(),
            index: "02B".to_string(),
            title: "GAME CONTEXT".to_string(),
            content: build_game_context_block(gb),
            enabled: true,
        });
    }

    // 03 ENGINE SYMBOLS & TERMINOLOGY
    let mut eng_buf = String::new();
    if !injected_keywords.is_empty() {
        let _ = writeln!(
            eng_buf,
            "## Target Domain Terminology & Concepts\nIncorporate and reason explicitly in terms of: {}",
            injected_keywords.join(", ")
        );
    }
    if let Some(p) = profile {
        if !eng_buf.is_empty() {
            let _ = writeln!(eng_buf);
        }
        let _ = writeln!(eng_buf, "## Local Engine / Codebase Grounding (`{}`)", p.name);
        if !p.detected_engines.is_empty() {
            let _ = writeln!(eng_buf, "- **Detected Engines / Pipelines:** {}", p.detected_engines.join(", "));
        }
        if !p.primary_languages.is_empty() {
            let _ = writeln!(eng_buf, "- **Languages:** {}", p.primary_languages.join(", "));
        }
        if !p.subsystems.is_empty() {
            let _ = writeln!(
                eng_buf,
                "- **Scanned Subsystems:** {}",
                p.subsystems.iter().take(10).cloned().collect::<Vec<_>>().join(", ")
            );
        }
        if !engine_keywords_used.is_empty() {
            let _ = writeln!(
                eng_buf,
                "- **Relevant Symbols & Engine Terms:** `{}`",
                engine_keywords_used.join("`, `")
            );
        }
    }
    if !eng_buf.trim().is_empty() {
        blocks.push(PromptBlock {
            id: "engine".to_string(),
            index: "03".to_string(),
            title: "ENGINE SYMBOLS".to_string(),
            content: eng_buf.trim().to_string(),
            enabled: true,
        });
    }

    // 04 TECHNIQUES & PSTACK DISCIPLINE
    let mut tech_buf = String::new();
    let _ = writeln!(
        tech_buf,
        "## Technical & Architectural Specifications (Depth {level}/5 — {})",
        complexity_label(level)
    );
    let tech_limit = match level {
        1 => 2,
        2 => 3,
        3 => 4,
        _ => 6,
    };
    let mut tech_items: Vec<String> = Vec::new();
    for pack in domains {
        for &t in pack.techniques {
            if !excluded_set.iter().any(|ex| t.to_lowercase().contains(ex)) {
                tech_items.push(t.to_string());
            }
        }
    }
    if let Some(rb) = research {
        for t in &rb.techniques {
            if !excluded_set.iter().any(|ex| t.to_lowercase().contains(ex))
                && !tech_items.iter().any(|existing| existing.eq_ignore_ascii_case(t))
            {
                tech_items.push(format!("[Web Research] {t}"));
            }
        }
    }
    for item in tech_items.into_iter().take(tech_limit) {
        let _ = writeln!(tech_buf, "- {item}");
    }
    if level >= 2 && !intent.implicit_requirements.is_empty() {
        let req_limit = if level >= 4 { 6 } else { 3 };
        let _ = writeln!(tech_buf, "\n### Implicit Practitioner Requirements");
        for r in intent.implicit_requirements.iter().take(req_limit) {
            let _ = writeln!(tech_buf, "- {r}");
        }
    }
    if level >= 2 && !skills.is_empty() {
        let _ = writeln!(tech_buf, "\n## pstack Engineering Discipline");
        let directives_per_skill = if level >= 4 { 2 } else { 1 };
        for skill in skills {
            let directives = pstack::extract_skill_directives(skill, directives_per_skill);
            let _ = writeln!(tech_buf, "- **`/{}`** — {}", skill.name, skill.description);
            for d in directives {
                if !d.eq_ignore_ascii_case(&skill.description) {
                    let _ = writeln!(tech_buf, "  - {d}");
                }
            }
        }
    }
    blocks.push(PromptBlock {
        id: "techniques".to_string(),
        index: "04".to_string(),
        title: "TECHNIQUES".to_string(),
        content: tech_buf.trim().to_string(),
        enabled: true,
    });

    // 05 ANTI-PATTERNS
    let mut ap_buf = String::new();
    let _ = writeln!(ap_buf, "## Constraints & Anti-Patterns to Forbid");
    for pack in domains {
        for &ap in pack.anti_patterns.iter().take(if level >= 4 { 3 } else { 2 }) {
            let _ = writeln!(ap_buf, "- Avoid: {ap}");
        }
    }
    if let Some(rb) = research {
        for ap in rb.anti_patterns.iter().take(2) {
            let _ = writeln!(ap_buf, "- [Web Research Pitfall] {ap}");
        }
    }
    if !req.excluded_keywords.is_empty() {
        let _ = writeln!(
            ap_buf,
            "- Forbid / strictly avoid introducing: {}",
            req.excluded_keywords.join(", ")
        );
    }
    blocks.push(PromptBlock {
        id: "antipatterns".to_string(),
        index: "05".to_string(),
        title: "ANTI-PATTERNS".to_string(),
        content: ap_buf.trim().to_string(),
        enabled: level >= 3 || !req.excluded_keywords.is_empty(),
    });

    // 06 EMPIRICAL PROOF
    let mut proof_buf = String::new();
    let _ = writeln!(proof_buf, "## Verification & Check for Done (Empirical Proof Required)");
    let check_limit = if level >= 4 { 3 } else if level >= 2 { 2 } else { 1 };
    for pack in domains {
        for &chk in pack.verification_checks.iter().take(check_limit) {
            let _ = writeln!(proof_buf, "- {chk}");
        }
    }
    if req.target_mode == "coding_agent" {
        let _ = writeln!(
            proof_buf,
            "- Cite exact modified files/symbols and paste observed passing test/profiler/build command outputs before marking complete."
        );
    }
    blocks.push(PromptBlock {
        id: "proof".to_string(),
        index: "06".to_string(),
        title: "EMPIRICAL PROOF".to_string(),
        content: proof_buf.trim().to_string(),
        enabled: true,
    });

    llm_profiles::format_blocks_for_target_ai(&req.target_ai, blocks, intent, false)
}

fn join_enabled_blocks(blocks: &[PromptBlock]) -> String {
    blocks
        .iter()
        .filter(|b| b.enabled && !b.content.trim().is_empty())
        .map(|b| b.content.trim())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn assemble_master_prompt(
    req: &SynthesizeRequest,
    intent: &IntentAnalysis,
    upgraded_objective: &str,
    refinement_note: Option<&str>,
    domains: &[&DomainPack],
    profile: Option<&EngineProfile>,
    engine_keywords_used: &[String],
    injected_keywords: &[String],
    research: Option<&ResearchBrief>,
    skills: &[PstackSkill],
    excluded_set: &HashSet<String>,
) -> String {
    let blocks = assemble_prompt_blocks(
        req,
        intent,
        upgraded_objective,
        refinement_note,
        domains,
        profile,
        engine_keywords_used,
        injected_keywords,
        research,
        skills,
        excluded_set,
    );
    join_enabled_blocks(&blocks)
}

fn build_poteto_wrapped_prompt(master_prompt: &str, matched_skills: &[String]) -> String {
    let trimmed = master_prompt.trim();
    if trimmed.starts_with("/poteto-mode") {
        return trimmed.to_string();
    }
    let skills_note = if matched_skills.is_empty() {
        "poteto-mode, unslop, show-me-your-work".to_string()
    } else {
        matched_skills.join(", ")
    };
    format!(
        "/poteto-mode Execute the specification below rigorously using [{skills_note}]. Inspect/trace relevant subsystems first, enforce all invariants, and provide empirical verification output before finishing.\n\n{trimmed}"
    )
}

fn has_game_brief(gb: &GameBrief) -> bool {
    !gb.game_title_or_concept.trim().is_empty()
        || !gb.genre.trim().is_empty()
        || !gb.perspective_camera.trim().is_empty()
        || !gb.engine_stack.trim().is_empty()
        || !gb.core_loop.trim().is_empty()
        || !gb.core_features.is_empty()
        || !gb.feel_target.trim().is_empty()
        || !gb.platform_perf.trim().is_empty()
}

fn build_game_context_block(gb: &GameBrief) -> String {
    let mut out = String::from("## Game & Engine Context\n");
    if !gb.game_title_or_concept.trim().is_empty() {
        let _ = writeln!(out, "- **Game Concept:** {}", gb.game_title_or_concept.trim());
    }
    if !gb.genre.trim().is_empty() || !gb.perspective_camera.trim().is_empty() {
        let _ = writeln!(
            out,
            "- **Genre & Camera:** {} ({})",
            if gb.genre.trim().is_empty() { "Action Game" } else { gb.genre.trim() },
            if gb.perspective_camera.trim().is_empty() { "3rd-Person" } else { gb.perspective_camera.trim() }
        );
    }
    if !gb.engine_stack.trim().is_empty() {
        let _ = writeln!(out, "- **Engine & Stack:** {}", gb.engine_stack.trim());
    }
    if !gb.core_loop.trim().is_empty() {
        let _ = writeln!(out, "- **What Player Does (Core Loop):** {}", gb.core_loop.trim());
    }
    if !gb.core_features.is_empty() {
        let _ = writeln!(out, "- **Core Features:** {}", gb.core_features.join(", "));
    }
    if !gb.feel_target.trim().is_empty() || !gb.platform_perf.trim().is_empty() {
        let _ = writeln!(
            out,
            "- **Feel & Performance Target:** {} · {}",
            if gb.feel_target.trim().is_empty() { "Snappy & responsive" } else { gb.feel_target.trim() },
            if gb.platform_perf.trim().is_empty() { "Locked 60 FPS" } else { gb.platform_perf.trim() }
        );
    }
    out.trim().to_string()
}

fn strip_trailing_punct(s: &str) -> &str {
    s.trim().trim_end_matches(&['.', '!', '?'][..]).trim()
}

fn assemble_video_prompt_blocks(
    req: &SynthesizeRequest,
    upgraded_objective: &str,
    refinement_note: Option<&str>,
) -> Vec<PromptBlock> {
    let defaults = VideoBrief {
        dimension: "3D CGI".to_string(),
        visual_style: "Photorealistic Cinema".to_string(),
        color_palette: "Teal & Orange".to_string(),
        lighting_mood: "Volumetric Fog & Rim Light".to_string(),
        what_happens: strip_trailing_punct(upgraded_objective).to_string(),
        camera_motion: "Slow Dolly-In".to_string(),
        aspect_ratio: "16:9".to_string(),
        duration: "15s".to_string(),
        fps_pacing: "24fps Cinema".to_string(),
        audio_direction: "Cinematic Score + Foley".to_string(),
        has_storyboard: false,
        auto_generate_storyboard: true,
        storyboard_shots: Vec::new(),
    };
    let vb = req.video_brief.as_ref().unwrap_or(&defaults);
    let pick = |val: &str, fallback: &str| {
        if val.trim().is_empty() {
            fallback.to_string()
        } else {
            strip_trailing_punct(val).to_string()
        }
    };

    let dimension = pick(&vb.dimension, &defaults.dimension);
    let style = pick(&vb.visual_style, &defaults.visual_style);
    let colors = pick(&vb.color_palette, &defaults.color_palette);
    let lighting = pick(&vb.lighting_mood, &defaults.lighting_mood);
    let action = pick(&vb.what_happens, strip_trailing_punct(upgraded_objective));
    let camera = pick(&vb.camera_motion, &defaults.camera_motion);
    let aspect = pick(&vb.aspect_ratio, &defaults.aspect_ratio);
    let duration = pick(&vb.duration, &defaults.duration);
    let fps = pick(&vb.fps_pacing, &defaults.fps_pacing);
    let audio = pick(&vb.audio_direction, &defaults.audio_direction);

    // 01 Ready-to-paste natural language prompt ("Create a ...")
    let mut main_prompt = format!(
        "Create a {duration} {dimension} {style} video in {aspect} framing at {fps}. \
Open with a smooth {camera} camera movement capturing {action}. \
Render every environment detail, surface shader, and atmosphere in a cohesive {colors} color palette with {lighting}, highlighting realistic motion physics and depth of field. \
Pair the visuals seamlessly with {audio}, carrying motion forward cleanly into a steady final hero frame."
    );
    if let Some(ref_note) = refinement_note {
        let _ = write!(main_prompt, " Refinement focus: {}.", strip_trailing_punct(ref_note));
    }

    // 02 Pasteable shot-by-shot prompts
    let mut shots_buf = String::new();
    let non_empty_shots: Vec<_> = vb
        .storyboard_shots
        .iter()
        .filter(|s| !s.visual_action.trim().is_empty())
        .collect();

    if vb.has_storyboard && !non_empty_shots.is_empty() {
        let _ = writeln!(shots_buf, "Follow this exact shot progression:");
        for (idx, shot) in non_empty_shots.iter().enumerate() {
            let ts = if shot.timestamp.trim().is_empty() {
                format!("Beat {:02}", idx + 1)
            } else {
                shot.timestamp.trim().to_string()
            };
            let cam = if shot.camera_transition.trim().is_empty() {
                camera.as_str()
            } else {
                strip_trailing_punct(&shot.camera_transition)
            };
            let _ = writeln!(
                shots_buf,
                "- Shot {:02} [{ts}]: {}, captured with {cam}.",
                idx + 1,
                strip_trailing_punct(&shot.visual_action)
            );
        }
    } else {
        let _ = writeln!(shots_buf, "Use this 4-beat continuous shot progression:");
        let _ = writeln!(
            shots_buf,
            "- Shot 01 (Opening Hook): Wide establishing view in {dimension} {style} styled in {colors} with {lighting}; glide smoothly via {camera}."
        );
        let _ = writeln!(
            shots_buf,
            "- Shot 02 (Action Escalation): Push smoothly into medium tracking framing as {action} unfolds with crisp physical momentum."
        );
        let _ = writeln!(
            shots_buf,
            "- Shot 03 (Hero Climax): Tight close-up highlighting material textures, eye-line focus, and peak kinetic motion synced to {audio}."
        );
        let _ = writeln!(
            shots_buf,
            "- Shot 04 (Resolve): Settle smoothly onto a composed, balanced end frame framed for {aspect} ({duration} total)."
        );
    }

    // 03 Positive Continuity Directives
    let continuity_buf = format!(
        "Visual Continuity:\n\
- Preserve identical subject design, proportions, lighting direction, and {colors} grading across all shots.\n\
- Keep camera motion stabilized and fluid with natural depth of field.\n\
- Format any spoken dialogue after a colon without on-screen caption text boxes."
    );

    vec![
        PromptBlock {
            id: "video_prompt".to_string(),
            index: "01".to_string(),
            title: "VIDEO PROMPT".to_string(),
            content: main_prompt.trim().to_string(),
            enabled: true,
        },
        PromptBlock {
            id: "video_storyboard".to_string(),
            index: "02".to_string(),
            title: "STORYBOARD SHOTS".to_string(),
            content: shots_buf.trim().to_string(),
            enabled: true,
        },
        PromptBlock {
            id: "video_continuity".to_string(),
            index: "03".to_string(),
            title: "STYLE & CONTINUITY".to_string(),
            content: continuity_buf,
            enabled: true,
        },
    ]
}

fn target_mode_label(mode: &str) -> &'static str {
    match mode {
        "coding_agent" => "Coding Agent (Cursor / Claude Code / Codex)",
        "deep_spec" => "Deep Technical Architecture Spec",
        "creative_visual" => "Creative / Game Feel Direction",
        "video_production" => "Video Director & Storyboard Prompt",
        _ => "Expert Domain Assistant",
    }
}

fn complexity_label(level: u8) -> &'static str {
    match level {
        1 => "Crisp & Focused",
        2 => "Structured Pro",
        3 => "Senior Engineer",
        4 => "Principal Architect",
        _ => "Master-Class Production Spec",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesizes_deterministic_master_prompt_offline_without_llm() {
        let settings = AppSettings::default();
        let req = SynthesizeRequest {
            transcript: "Um I want to make a really good melee combat system with parrying and hit stop that feels tight".to_string(),
            enable_web_research: false,
            ..Default::default()
        };
        let skills = pstack::builtin_skills();
        let cleaned = wording::clean_spoken_speech(&req.transcript);
        let matched = domains::classify_domains(&req.transcript, None);
        let packs: Vec<&DomainPack> = matched.iter().map(|(d, _)| *d).collect();
        let (unslopped, _) = wording::apply_unslop(&cleaned);
        let (upgraded, diffs, kws) = wording::upgrade_domain_wording(&unslopped, &packs);
        assert!(!diffs.is_empty());
        assert!(!kws.is_empty());

        let intent = IntentAnalysis {
            detected_domain: packs[0].name.to_string(),
            inferred_complexity: 4,
            ..Default::default()
        };
        let injected = collect_injected_keywords(
            4,
            &[],
            &kws,
            &[],
            &[],
            None,
            &packs,
            &HashSet::new(),
            &MemoryStore::default(),
        );
        let prompt = assemble_master_prompt(
            &req,
            &intent,
            &upgraded,
            None,
            &packs,
            None,
            &[],
            &injected,
            None,
            &skills[..3],
            &HashSet::new(),
        );
        assert!(prompt.contains("## Role & Domain Context"));
        assert!(prompt.contains("parry timing windows"));
        assert!(prompt.contains("## Verification & Check for Done"));
        assert!(settings.strict_unslop);
    }

    #[test]
    fn synthesizes_video_director_prompt_with_storyboard_and_styles() {
        use crate::models::StoryboardShot;

        let req = SynthesizeRequest {
            transcript: "Create a sci-fi mech hangar reveal trailer video".to_string(),
            target_mode: "video_production".to_string(),
            enable_web_research: false,
            video_brief: Some(VideoBrief {
                dimension: "3D CGI".to_string(),
                visual_style: "Unreal Engine 5".to_string(),
                color_palette: "Neon Cyberpunk".to_string(),
                lighting_mood: "Volumetric Fog & Rim Light".to_string(),
                what_happens: "Bay doors part as a heavy bipedal mech powers up its visor".to_string(),
                camera_motion: "Slow Dolly-In".to_string(),
                aspect_ratio: "2.39:1".to_string(),
                duration: "15s".to_string(),
                fps_pacing: "24fps Cinema".to_string(),
                audio_direction: "Cinematic Score + Sub-Bass".to_string(),
                has_storyboard: true,
                auto_generate_storyboard: false,
                storyboard_shots: vec![
                    StoryboardShot {
                        timestamp: "00:00-00:05".to_string(),
                        visual_action: "Rain drips off hangar blast doors as warning beacons strobe".to_string(),
                        camera_transition: "Low-angle Push-In -> Match cut on hydraulic hiss".to_string(),
                    },
                    StoryboardShot {
                        timestamp: "00:05-00:15".to_string(),
                        visual_action: "Doors slide open revealing towering mech silhouette igniting eye optic".to_string(),
                        camera_transition: "Orbital crane rise into title hold".to_string(),
                    },
                ],
            }),
            ..Default::default()
        };

        let skills = pstack::builtin_skills();
        let matched = domains::classify_domains(&req.transcript, None);
        let packs: Vec<&DomainPack> = matched.iter().map(|(d, _)| *d).collect();
        let intent = IntentAnalysis {
            detected_domain: "Video Production, Animation & Cinematography".to_string(),
            inferred_complexity: 4,
            ..Default::default()
        };
        let prompt = assemble_master_prompt(
            &req,
            &intent,
            &req.transcript,
            None,
            &packs,
            None,
            &[],
            &["3D CGI".to_string(), "Neon Cyberpunk".to_string()],
            None,
            &skills[..2],
            &HashSet::new(),
        );
        assert!(prompt.starts_with("Create a 15s 3D CGI Unreal Engine 5 video"));
        assert!(prompt.contains("Neon Cyberpunk"));
        assert!(prompt.contains("Shot 01 [00:00-00:05]"));
        assert!(prompt.contains("hydraulic hiss"));
        assert!(!prompt.contains("## Visual Format, Dimension & Style"));
    }

    #[test]
    fn synthesizes_claude_xml_prompt_with_game_brief() {
        let req = SynthesizeRequest {
            transcript: "Build a snappy melee combat parry system".to_string(),
            target_ai: "claude".to_string(),
            enable_web_research: false,
            game_brief: Some(GameBrief {
                game_title_or_concept: "Dark fantasy boss-rush action game".to_string(),
                genre: "3rd-Person Action / Soulslike".to_string(),
                perspective_camera: "3rd-Person Over-Shoulder".to_string(),
                engine_stack: "Unreal Engine 5 (C++)".to_string(),
                core_loop: "Read boss telegraphs, deflect attacks, break posture".to_string(),
                core_features: vec!["Melee Parrying".to_string(), "Hitstop".to_string()],
                feel_target: "Snappy & Frame-Exact".to_string(),
                platform_perf: "PC · Locked 60 FPS".to_string(),
            }),
            ..Default::default()
        };
        let skills = pstack::builtin_skills();
        let matched = domains::classify_domains(&req.transcript, None);
        let packs: Vec<&DomainPack> = matched.iter().map(|(d, _)| *d).collect();
        let intent = IntentAnalysis {
            detected_domain: packs[0].name.to_string(),
            inferred_complexity: 4,
            ..Default::default()
        };
        let prompt = assemble_master_prompt(
            &req,
            &intent,
            &req.transcript,
            None,
            &packs,
            None,
            &[],
            &[],
            None,
            &skills[..2],
            &HashSet::new(),
        );
        assert!(prompt.contains("<role>"));
        assert!(prompt.contains("<game_context>"));
        assert!(prompt.contains("Dark fantasy boss-rush action game"));
        assert!(prompt.contains("Unreal Engine 5 (C++)"));
        assert!(prompt.contains("<verification>"));
    }
}
