use std::collections::HashSet;
use std::fmt::Write as _;

use chrono::Utc;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::domains::{self, DomainPack};
use crate::models::{
    AppSettings, BugBrief, CompletenessReport, ContextAttachment, DictionaryMatch, EngineProfile,
    GameBrief, IntentAnalysis, MemoryStore, MissingSlot, PipelineProgress, PresentationBrief,
    PromptBlock, PstackSkill, QualityPillar, RecommendedGitHubSkill, ResearchBrief,
    SkillEvaluation, SynthesizeRequest, SynthesizeResult, VideoBrief, WebBrief, WordingUpgrade,
};
use crate::{
    attachments, dictionary, github_skills, linter, llm_profiles, memory, pstack, repair, research,
    scanner, scrubber, storage, suggestions, wording,
};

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
    let raw_input = req.transcript.trim();
    if raw_input.is_empty() {
        return Err("Spoken or typed idea cannot be empty.".to_string());
    }

    let (scrubbed_input, mut scrub_report) = scrubber::scrub_text(raw_input);
    let raw_transcript = if settings.auto_scrub_secrets && scrub_report.had_secrets {
        scrubbed_input.as_str()
    } else {
        raw_input
    };

    let mut req_mut = req.clone();
    req_mut.transcript = raw_transcript.to_string();
    if let Some(ref mut corr) = req_mut.correction_feedback {
        let (clean_corr, corr_scrub) = scrubber::scrub_text(corr);
        if corr_scrub.had_secrets {
            scrub_report.had_secrets = true;
            scrub_report.total_redactions += corr_scrub.total_redactions;
            scrub_report.findings.extend(corr_scrub.findings);
            if settings.auto_scrub_secrets {
                *corr = clean_corr;
            }
        }
    }
    if let Some(ref mut bb) = req_mut.bug_brief {
        let (clean_err, err_scrub) = scrubber::scrub_text(&bb.error_or_stack_trace);
        if err_scrub.had_secrets {
            scrub_report.had_secrets = true;
            scrub_report.total_redactions += err_scrub.total_redactions;
            scrub_report.findings.extend(err_scrub.findings);
            if settings.auto_scrub_secrets {
                bb.error_or_stack_trace = clean_err;
            }
        }
    }
    for att in &req_mut.context_attachments {
        if att.redacted_secrets > 0 {
            scrub_report.had_secrets = true;
            scrub_report.total_redactions += att.redacted_secrets;
        }
    }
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
    if let Some(ref ov) = req_mut.domain_override {
        if let Some(ov_pack) = domains::find_domain_by_id_or_name(ov) {
            matched_domains.retain(|(d, _)| d.id != ov_pack.id);
            matched_domains.insert(0, (ov_pack, 9999));
        }
    }
    let has_explicit_override = req_mut
        .domain_override
        .as_deref()
        .and_then(domains::find_domain_by_id_or_name)
        .is_some();
    let is_video_mode = req_mut.target_mode == "video_production" || req_mut.video_brief.is_some();
    let is_web_mode =
        !is_video_mode && (req_mut.target_mode == "web_design" || req_mut.web_brief.is_some());
    let is_pres_mode = !is_video_mode
        && !is_web_mode
        && (req_mut.target_mode == "presentation"
            || req_mut.presentation_brief.as_ref().is_some_and(has_presentation_brief));
    let is_bug_mode = !is_video_mode
        && !is_web_mode
        && !is_pres_mode
        && req_mut.bug_brief.as_ref().is_some_and(has_bug_brief);
    if is_video_mode && matched_domains.first().map(|(d, _)| d.id) != Some("video_production") {
        if let Some(vid_pack) = domains::DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "video_production")
        {
            matched_domains.retain(|(d, _)| d.id != "video_production");
            matched_domains.insert(0, (vid_pack, 999));
        }
    } else if !has_explicit_override
        && is_web_mode
        && matched_domains.first().map(|(d, _)| d.id) != Some("web_design")
    {
        if let Some(web_pack) = domains::DOMAIN_PACKS.iter().find(|d| d.id == "web_design") {
            matched_domains.retain(|(d, _)| d.id != "web_design");
            matched_domains.insert(0, (web_pack, 999));
        }
    } else if !has_explicit_override
        && is_pres_mode
        && matched_domains.first().map(|(d, _)| d.id) != Some("presentations_docs")
    {
        if let Some(pres_pack) = domains::DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "presentations_docs")
        {
            matched_domains.retain(|(d, _)| d.id != "presentations_docs");
            matched_domains.insert(0, (pres_pack, 999));
        }
    } else if !has_explicit_override
        && is_bug_mode
        && matched_domains.first().map(|(d, _)| d.id) != Some("debug_perf")
    {
        if let Some(dbg_pack) = domains::DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "debug_perf")
        {
            matched_domains.retain(|(d, _)| d.id != "debug_perf");
            matched_domains.insert(0, (dbg_pack, 999));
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
    if let Some(ref wb) = req_mut.web_brief {
        let mut web_terms: Vec<&str> = vec![
            wb.site_type.as_str(),
            wb.aesthetic_style.as_str(),
            wb.color_system.as_str(),
            wb.typography.as_str(),
            wb.framework_stack.as_str(),
            wb.motion_polish.as_str(),
            wb.responsive_a11y.as_str(),
        ];
        for feat in wb.sections_features.iter().take(6) {
            web_terms.push(feat.as_str());
        }
        for term in web_terms {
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

    if let Some(ref pb) = req_mut.presentation_brief {
        let mut pres_terms: Vec<&str> = vec![
            pb.deck_format.as_str(),
            pb.slide_count.as_str(),
            pb.audience.as_str(),
            pb.visual_style.as_str(),
        ];
        for asset in pb.required_assets.iter().take(6) {
            pres_terms.push(asset.as_str());
        }
        for term in pres_terms {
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
    if let Some(ref bb) = req_mut.bug_brief {
        for term in [bb.issue_type.as_str(), bb.fix_target.as_str()] {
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
    // STAGE 2: Full cursor/plugins Skill Applicability Evaluation + Engine Symbols
    // =========================================================================
    emit_progress(
        app,
        "skills",
        "Evaluating All Cursor Plugin Skills",
        &format!(
            "Checking all {} built-in/synced skills for applicability...",
            all_skills.len()
        ),
        45,
    );

    let (matched_skills, skill_evaluations) = evaluate_all_skills_for_request(
        effective_input,
        &req_mut,
        &intent,
        effective_level,
        settings.strict_unslop,
        all_skills,
        &mem,
    );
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

    let recommended_github_skills = github_skills::match_github_skills(
        effective_input,
        primary_domain.id,
        &req_mut.target_mode,
        &req_mut.target_ai,
        active_profile,
        req_mut.game_brief.as_ref(),
        req_mut.web_brief.as_ref(),
        3,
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
        &recommended_github_skills,
        &excluded_set,
    );

    let open_suggestions = suggestions::generate_suggestions_with_memory(
        effective_input,
        active_profile,
        &req_mut.accepted_suggestion_ids,
        &req_mut.dismissed_suggestion_ids,
        &mem,
    );

    let mut completeness_text = effective_input.to_string();
    if let Some(ref pb) = req_mut.presentation_brief {
        if has_presentation_brief(pb) {
            let _ = write!(
                completeness_text,
                " {} {} {} {} {}",
                pb.deck_format,
                pb.slide_count,
                pb.audience,
                pb.visual_style,
                pb.required_assets.join(" ")
            );
        }
    }
    if let Some(ref bb) = req_mut.bug_brief {
        if has_bug_brief(bb) {
            let _ = write!(
                completeness_text,
                " {} {} {} {}",
                bb.issue_type, bb.expected_behavior, bb.actual_behavior, bb.fix_target
            );
        }
    }
    for att in &req_mut.context_attachments {
        let _ = write!(completeness_text, " {} {}", att.kind, att.name);
    }

    let has_any_brief = req_mut.game_brief.as_ref().is_some_and(has_game_brief)
        || req_mut.video_brief.is_some()
        || req_mut.web_brief.as_ref().is_some_and(has_web_brief)
        || req_mut.presentation_brief.as_ref().is_some_and(has_presentation_brief)
        || req_mut.bug_brief.as_ref().is_some_and(has_bug_brief);

    let completeness = compute_completeness_report_full(
        &completeness_text,
        primary_domain.id,
        &req_mut.target_mode,
        &req_mut.target_ai,
        active_profile,
        req_mut.game_brief.as_ref(),
        req_mut.video_brief.as_ref(),
        req_mut.web_brief.as_ref(),
        req_mut.complexity_override,
        req_mut.enable_web_research,
        has_any_brief,
        !req_mut.context_attachments.is_empty(),
        &req_mut.accepted_suggestion_ids,
        &req_mut.dismissed_suggestion_ids,
        open_suggestions.len(),
    );

    let master_prompt = join_enabled_blocks(&blocks);

    let lint_report = linter::lint_prompt(
        raw_transcript,
        &master_prompt,
        &req_mut.target_ai,
        primary_domain.id,
    );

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
            "Evaluated all {} cursor/plugins skills automatically; applied {}: {}.",
            skill_evaluations.len(),
            matched_skill_names.len(),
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

    if !recommended_github_skills.is_empty() {
        let labels: Vec<String> = recommended_github_skills
            .iter()
            .map(|s| format!("{} ({})", s.id, github_skills::format_stars(s.stars)))
            .collect();
        upgrade_summary.push(format!(
            "Attached {} star-ranked GitHub Agent Skill(s): {}.",
            recommended_github_skills.len(),
            labels.join(", ")
        ));
    }

    if scrub_report.had_secrets {
        upgrade_summary.push(format!(
            "Secret Scrubber detected and masked {} sensitive item(s) locally.",
            scrub_report.total_redactions
        ));
    }
    if !req_mut.context_attachments.is_empty() {
        upgrade_summary.push(format!(
            "Grounded prompt with {} attached context file(s).",
            req_mut.context_attachments.len()
        ));
    }
    if req_mut
        .correction_feedback
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
    {
        upgrade_summary.push(
            "Synthesized surgical AI Correction Delta prompt preserving prior invariants."
                .to_string(),
        );
    }

    let result = SynthesizeResult {
        id: Uuid::new_v4().to_string(),
        created_at: Utc::now().to_rfc3339(),
        raw_transcript: raw_transcript.to_string(),
        cleaned_transcript: cleaned_speech,
        intent,
        research: research_brief,
        matched_skills: matched_skill_names,
        skill_evaluations,
        recommended_github_skills,
        engine_keywords_used,
        injected_keywords,
        wording_upgrades: all_upgrades,
        dictionary_matches: dict_matches,
        completeness: Some(completeness),
        lint_report: Some(lint_report),
        scrub_report: Some(scrub_report),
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

fn evaluate_all_skills_for_request(
    effective_input: &str,
    req: &SynthesizeRequest,
    intent: &IntentAnalysis,
    complexity: u8,
    strict_unslop: bool,
    all_skills: &[PstackSkill],
    mem: &MemoryStore,
) -> (Vec<PstackSkill>, Vec<SkillEvaluation>) {
    let query_text = format!("{effective_input} {}", intent.sub_domain);
    pstack::evaluate_all_skills(
        &query_text,
        &intent.detected_domain,
        &req.target_mode,
        complexity,
        strict_unslop,
        req.refinement_instruction.as_deref(),
        all_skills,
        mem,
        6,
    )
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
    let primary_dom = domains.first().map(|d| d.id).unwrap_or("general");
    let mut dm_ranked: Vec<&DictionaryMatch> = dict_matches.iter().collect();
    dm_ranked.sort_by(|a, b| {
        memory::term_score_delta_for_domain(mem, &b.canonical, primary_dom)
            .cmp(&memory::term_score_delta_for_domain(mem, &a.canonical, primary_dom))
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
    github_skills_matched: &[RecommendedGitHubSkill],
    excluded_set: &HashSet<String>,
) -> Vec<PromptBlock> {
    let level = intent.inferred_complexity;
    let primary = domains[0];
    let override_is_video = req
        .domain_override
        .as_deref()
        .and_then(domains::find_domain_by_id_or_name)
        .is_some_and(|p| p.id == "video_production");
    let is_video = req.target_mode == "video_production"
        || req.video_brief.is_some()
        || override_is_video
        || (primary.id == "video_production"
            && domains::has_explicit_video_creation_intent(&req.transcript));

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
    let is_presentation =
        primary.id == "presentations_docs" || req.target_mode == "presentation";
    let is_general = primary.id == "general_adaptive";

    // 01 SCOPE (Prompting Inversion: concise functional scoping replaces theatrical persona fluff on coding/spec models)
    let mode_header = if is_presentation {
        format!(
            "Scope: {} — structure a cohesive, human-crafted slide deck grounded in the user's real source materials, transcript, and prototype with zero generic AI-template clichés.",
            primary.role_persona
        )
    } else if is_general {
        format!(
            "Scope: {} — deliver a clear, structured, verifiable response directly addressing the user's goal with zero filler or invented software assumptions.",
            primary.role_persona
        )
    } else {
        match req.target_mode.as_str() {
            "coding_agent" => format!(
                "Scope: {} — inspect relevant modules first, enforce strict invariants, and verify every change empirically.",
                primary.role_persona
            ),
            "deep_spec" => format!(
                "Scope: {} — author a crisp architectural and implementation specification with bounded module seams, data layouts, and falsifiable acceptance gates.",
                primary.role_persona
            ),
            "creative_visual" => format!(
                "Focus: {} — craft tactile responsiveness, visual/audio feedback timing curves, and concrete technical parameters.",
                primary.role_persona
            ),
            "web_design" => format!(
                "Scope: {} — establish a crisp visual hierarchy, strict semantic design tokens, responsive grid geometry, WCAG AA contrast, and interactive states without AI-slop templates.",
                primary.role_persona
            ),
            "video_production" => format!(
                "Direction: {} — lock visual dimension, art style, lens physics, color script, camera choreography, and shot continuity.",
                primary.role_persona
            ),
            _ => format!(
                "Scope: {} — deliver precision engineering guidance grounded in verified patterns and falsifiable checks.",
                primary.role_persona
            ),
        }
    };
    blocks.push(PromptBlock {
        id: "role".to_string(),
        index: "01".to_string(),
        title: "ROLE".to_string(),
        content: format!("## Role & Domain Context\n{mode_header}"),
        enabled: true,
    });

    // 02 INTENT (Primacy Anchor)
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

    // 02B GAME & ENGINE CONTEXT (only when user provided or confirmed explicit game context)
    if let Some(gb) = req.game_brief.as_ref().filter(|g| has_game_brief(g)) {
        blocks.push(PromptBlock {
            id: "game_context".to_string(),
            index: "02B".to_string(),
            title: "GAME CONTEXT".to_string(),
            content: build_game_context_block(gb),
            enabled: true,
        });
    }

    // 02C WEB DESIGN & UI BRIEF (only when populated)
    if let Some(wb) = req.web_brief.as_ref().filter(|w| has_web_brief(w)) {
        blocks.push(PromptBlock {
            id: "web_context".to_string(),
            index: "02C".to_string(),
            title: "WEB DESIGN BRIEF".to_string(),
            content: build_web_context_block(wb),
            enabled: true,
        });
    }

    // 02D PRESENTATION & DECK BRIEF (only when populated)
    if let Some(pb) = req.presentation_brief.as_ref().filter(|p| has_presentation_brief(p)) {
        blocks.push(PromptBlock {
            id: "presentation_context".to_string(),
            index: "02D".to_string(),
            title: "DECK BRIEF".to_string(),
            content: build_presentation_context_block(pb),
            enabled: true,
        });
    }

    // 02E BUG & PERFORMANCE TRIAGE BRIEF (only when populated)
    if let Some(bb) = req.bug_brief.as_ref().filter(|b| has_bug_brief(b)) {
        blocks.push(PromptBlock {
            id: "bug_context".to_string(),
            index: "02E".to_string(),
            title: "BUG TRIAGE".to_string(),
            content: build_bug_context_block(bb),
            enabled: true,
        });
    }

    // 02F ATTACHED CONTEXT FILES (transcripts, error logs, docs, code)
    if !req.context_attachments.is_empty() {
        blocks.push(PromptBlock {
            id: "attached_context".to_string(),
            index: "02F".to_string(),
            title: "ATTACHED CONTEXT".to_string(),
            content: build_attachments_block(&req.context_attachments),
            enabled: true,
        });
    }

    // 02G SURGICAL AI CORRECTION / FOLLOW-UP DELTA
    if let Some(corr) = req
        .correction_feedback
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        blocks.push(PromptBlock {
            id: "correction_delta".to_string(),
            index: "02G".to_string(),
            title: "CORRECTION DELTA".to_string(),
            content: build_correction_delta_block(corr, req.previous_prompt.as_deref()),
            enabled: true,
        });
    }

    // 03 ENGINE SYMBOLS & PAGERANK REPO MAP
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
        let repo_map = scanner::build_repo_map(p, &req.transcript, 1400);
        if !repo_map.is_empty() {
            let _ = writeln!(eng_buf, "- **Ranked Repo Map (PageRank + Co-Change):**");
            for line in repo_map {
                let _ = writeln!(eng_buf, "  - `{line}`");
            }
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
    let section_04_heading = if is_presentation {
        "## Presentation & Content Specifications"
    } else if is_general {
        "## Core Execution Plan & Quality Specifications"
    } else {
        "## Technical & Architectural Specifications"
    };
    let _ = writeln!(
        tech_buf,
        "{section_04_heading} (Depth {level}/5 — {})",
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

    // 04B APPLICABLE STAR-RANKED GITHUB AGENT SKILLS
    if !github_skills_matched.is_empty() {
        let mut gh_buf = String::from(
            "## Applicable GitHub Agent Skills (Star-Ranked)\nUse the following high-star GitHub skills corresponding to this task (follow their rules directly, or load them if available in your agent environment):\n",
        );
        for sk in github_skills_matched {
            let _ = writeln!(
                gh_buf,
                "- **`{}`** from `{}` ({} ★) — {}\n  - Skill file: {}\n  - Install: `{}`",
                sk.id,
                sk.repo,
                github_skills::format_stars(sk.stars),
                sk.reason,
                sk.url,
                sk.install_cmd
            );
        }
        blocks.push(PromptBlock {
            id: "github_skills".to_string(),
            index: "04B".to_string(),
            title: "GITHUB SKILLS".to_string(),
            content: gh_buf.trim().to_string(),
            enabled: true,
        });
    }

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

    // 06 EMPIRICAL PROOF & ADVERSARIAL EDGE-CASE COUNTEREXAMPLES (U-Shaped Recency Anchor)
    let mut proof_buf = String::new();
    let _ = writeln!(proof_buf, "## Verification & Check for Done (Empirical Proof Required)");
    let check_limit = if level >= 4 { 3 } else if level >= 2 { 2 } else { 1 };
    for pack in domains {
        for &chk in pack.verification_checks.iter().take(check_limit) {
            let _ = writeln!(proof_buf, "- {chk}");
        }
    }
    let counterexamples = build_domain_counterexamples(primary.id, &req.transcript.to_lowercase());
    if level >= 3 && !counterexamples.is_empty() {
        let _ = writeln!(proof_buf, "\n### Adversarial Edge Cases & Counterexamples to Survive");
        for edge in counterexamples {
            let _ = writeln!(proof_buf, "- Edge Case: {edge}");
        }
    }
    if is_presentation {
        let _ = writeln!(
            proof_buf,
            "- Done Gate: Confirm every slide pulls accurate details from the supplied transcript and prototype and reads naturally aloud with zero stock AI phrasing."
        );
    } else if is_general {
        let _ = writeln!(
            proof_buf,
            "- Done Gate: Verify every requirement, constraint, and practical boundary case in the request is addressed clearly with zero generic fluff."
        );
    } else if req.target_mode == "coding_agent" {
        let _ = writeln!(
            proof_buf,
            "- Done Gate: Cite exact modified files/symbols and paste observed passing test/profiler/build command outputs before marking complete."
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
    let matched_gh = github_skills::match_github_skills(
        &req.transcript,
        domains[0].id,
        &req.target_mode,
        &req.target_ai,
        profile,
        req.game_brief.as_ref(),
        req.web_brief.as_ref(),
        3,
    );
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
        &matched_gh,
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

fn has_web_brief(wb: &WebBrief) -> bool {
    !wb.site_type.trim().is_empty()
        || !wb.aesthetic_style.trim().is_empty()
        || !wb.color_system.trim().is_empty()
        || !wb.typography.trim().is_empty()
        || !wb.framework_stack.trim().is_empty()
        || !wb.sections_features.is_empty()
        || !wb.motion_polish.trim().is_empty()
        || !wb.responsive_a11y.trim().is_empty()
}

fn build_web_context_block(wb: &WebBrief) -> String {
    let mut out = String::from("## Web Design & UI Brief\n");
    if !wb.site_type.trim().is_empty() {
        let _ = writeln!(out, "- **Site Type / Format:** {}", wb.site_type.trim());
    }
    if !wb.aesthetic_style.trim().is_empty() {
        let _ = writeln!(out, "- **Visual Style & Craft:** {}", wb.aesthetic_style.trim());
    }
    if !wb.color_system.trim().is_empty() {
        let _ = writeln!(out, "- **Color Palette & Tokens:** {}", wb.color_system.trim());
    }
    if !wb.typography.trim().is_empty() {
        let _ = writeln!(out, "- **Typography System:** {}", wb.typography.trim());
    }
    if !wb.framework_stack.trim().is_empty() {
        let _ = writeln!(out, "- **Frontend Stack:** {}", wb.framework_stack.trim());
    }
    if !wb.sections_features.is_empty() {
        let _ = writeln!(out, "- **Key Sections & Flows:** {}", wb.sections_features.join(", "));
    }
    if !wb.motion_polish.trim().is_empty() {
        let _ = writeln!(out, "- **Motion & Interaction:** {}", wb.motion_polish.trim());
    }
    if !wb.responsive_a11y.trim().is_empty() {
        let _ = writeln!(out, "- **Responsive & A11y Spec:** {}", wb.responsive_a11y.trim());
    }
    out.trim().to_string()
}

fn has_presentation_brief(pb: &PresentationBrief) -> bool {
    !pb.deck_format.trim().is_empty()
        || !pb.slide_count.trim().is_empty()
        || !pb.audience.trim().is_empty()
        || !pb.visual_style.trim().is_empty()
        || !pb.narrative_arc.trim().is_empty()
        || !pb.required_assets.is_empty()
        || !pb.anti_ai_guardrails.trim().is_empty()
}

fn build_presentation_context_block(pb: &PresentationBrief) -> String {
    let mut out = String::from("## Presentation & Slide Deck Brief\n");
    if !pb.deck_format.trim().is_empty() || !pb.slide_count.trim().is_empty() {
        let _ = writeln!(
            out,
            "- **Format & Length:** {} · {}",
            if pb.deck_format.trim().is_empty() {
                "PowerPoint (.pptx)"
            } else {
                pb.deck_format.trim()
            },
            if pb.slide_count.trim().is_empty() {
                "8-10 slides"
            } else {
                pb.slide_count.trim()
            }
        );
    }
    if !pb.audience.trim().is_empty() {
        let _ = writeln!(out, "- **Audience & Setting:** {}", pb.audience.trim());
    }
    if !pb.visual_style.trim().is_empty() {
        let _ = writeln!(out, "- **Visual Design Direction:** {}", pb.visual_style.trim());
    }
    if !pb.narrative_arc.trim().is_empty() {
        let _ = writeln!(out, "- **Narrative Flow:** {}", pb.narrative_arc.trim());
    }
    if !pb.required_assets.is_empty() {
        let _ = writeln!(
            out,
            "- **Included Materials & Cues:** {}",
            pb.required_assets.join(", ")
        );
    }
    if !pb.anti_ai_guardrails.trim().is_empty() {
        let _ = writeln!(
            out,
            "- **Human Authenticity & Anti-AI Rules:** {}",
            pb.anti_ai_guardrails.trim()
        );
    }
    out.trim().to_string()
}

fn has_bug_brief(bb: &BugBrief) -> bool {
    !bb.issue_type.trim().is_empty()
        || !bb.expected_behavior.trim().is_empty()
        || !bb.actual_behavior.trim().is_empty()
        || !bb.repro_steps.trim().is_empty()
        || !bb.error_or_stack_trace.trim().is_empty()
        || !bb.fix_target.trim().is_empty()
}

fn build_bug_context_block(bb: &BugBrief) -> String {
    let mut out = String::from("## Bug & Performance Triage Brief\n");
    if !bb.issue_type.trim().is_empty() {
        let _ = writeln!(out, "- **Failure Class:** {}", bb.issue_type.trim());
    }
    if !bb.expected_behavior.trim().is_empty() {
        let _ = writeln!(out, "- **Expected Behavior:** {}", bb.expected_behavior.trim());
    }
    if !bb.actual_behavior.trim().is_empty() {
        let _ = writeln!(out, "- **Observed Failure:** {}", bb.actual_behavior.trim());
    }
    if !bb.repro_steps.trim().is_empty() {
        let _ = writeln!(out, "- **Reproduction Steps:** {}", bb.repro_steps.trim());
    }
    if !bb.fix_target.trim().is_empty() {
        let _ = writeln!(out, "- **Fix & Perf Target:** {}", bb.fix_target.trim());
    }
    if !bb.error_or_stack_trace.trim().is_empty() {
        let condensed = attachments::parse_context_attachment(
            None,
            Some(&bb.error_or_stack_trace),
            Some("stacktrace.log"),
        )
        .map(|a| a.condensed_content)
        .unwrap_or_else(|_| bb.error_or_stack_trace.trim().to_string());
        let _ = writeln!(out, "- **Captured Error / Stack Trace:**\n{condensed}");
    }
    out.trim().to_string()
}

fn build_attachments_block(items: &[ContextAttachment]) -> String {
    let mut out = String::from("## Attached Grounding Materials\n");
    for att in items.iter().take(4) {
        let _ = writeln!(
            out,
            "### {} ({} · ~{} tokens)\n{}\n",
            att.name,
            att.kind.to_uppercase(),
            att.token_estimate,
            att.condensed_content.trim()
        );
    }
    out.trim().to_string()
}

fn build_correction_delta_block(feedback: &str, previous_prompt: Option<&str>) -> String {
    let condensed_issue = attachments::parse_context_attachment(
        None,
        Some(feedback),
        Some("ai-output-issue.log"),
    )
    .map(|a| a.condensed_content)
    .unwrap_or_else(|_| feedback.trim().to_string());

    let mut out = String::from("## Surgical Follow-Up Correction (Fix What Failed)\n");
    let _ = writeln!(
        out,
        "- **Defect / Wrong AI Output Observed:**\n{condensed_issue}"
    );
    let _ = writeln!(
        out,
        "- **Patch Boundary Rule:** Preserve all working sections, architecture choices, and constraints from the prior run. Do NOT rewrite unrelated files or regress passing behavior."
    );
    let _ = writeln!(
        out,
        "- **Diagnosis Before Edit:** Identify the exact root cause behind the observed mismatch first, then apply the minimal targeted fix and prove it passes."
    );
    if let Some(prev) = previous_prompt.map(str::trim).filter(|s| !s.is_empty()) {
        let snippet: String = prev.chars().take(420).collect();
        let _ = writeln!(
            out,
            "- **Prior Spec Anchor (excerpt):** {snippet}{}",
            if prev.chars().count() > 420 { "..." } else { "" }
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
            sanitize_video_negative_language(fallback)
        } else {
            sanitize_video_negative_language(strip_trailing_punct(val))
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
    let lens = infer_video_lens_physics(&style, &camera);
    let beat_windows = parse_duration_timestamps(&duration);

    // 01 Ready-to-paste natural language prompt ("Create a ...") with lens physics & affirmative visual grounding
    let mut main_prompt = format!(
        "Create a {duration} {dimension} {style} video in {aspect} framing at {fps}. \
Open on a {lens} lens with a smooth {camera} camera movement capturing {action}. \
Render every surface shader, specular highlight, and depth plane in a cohesive {colors} color palette anchored by motivated {lighting} and tack-sharp focal clarity. \
Pair the visuals seamlessly with {audio}, carrying momentum forward cleanly into a steady, physically coherent end frame."
    );
    if let Some(ref_note) = refinement_note {
        let _ = write!(
            main_prompt,
            " Refinement focus: {}.",
            sanitize_video_negative_language(strip_trailing_punct(ref_note))
        );
    }

    // 02 Pasteable timecoded shot-by-shot prompts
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
                beat_windows
                    .get(idx)
                    .cloned()
                    .unwrap_or_else(|| format!("Beat {:02}", idx + 1))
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
                "- Shot {:02} [{ts}]: {}, captured via {lens} with {cam}.",
                idx + 1,
                sanitize_video_negative_language(strip_trailing_punct(&shot.visual_action))
            );
        }
    } else {
        let _ = writeln!(shots_buf, "Follow this timestamped 4-beat continuous progression:");
        let _ = writeln!(
            shots_buf,
            "- Shot 01 [{}]: Wide establishing frame in {dimension} {style} on {lens}, styled in {colors} with practical {lighting}; initiate {camera}.",
            beat_windows[0]
        );
        let _ = writeln!(
            shots_buf,
            "- Shot 02 [{}]: Smooth medium tracking push into subject as {action} develops with natural motion blur and physical inertia.",
            beat_windows[1]
        );
        let _ = writeln!(
            shots_buf,
            "- Shot 03 [{}]: Tight closeup highlighting tactile surface detail, shallow depth separation, and peak kinetic motion synced to {audio}.",
            beat_windows[2]
        );
        let _ = writeln!(
            shots_buf,
            "- Shot 04 [{}]: Controlled camera hold settling onto a clean, balanced {aspect} resolve frame.",
            beat_windows[3]
        );
    }

    // 03 Affirmative Continuity Directives (zero negative diffusion words)
    let continuity_buf = format!(
        "Visual Continuity:\n\
- Maintain identical hero subject geometry, costume/material silhouette, lighting direction, and {colors} color grading across every beat.\n\
- Keep camera choreography stabilized on {lens} with crisp anatomical proportions and steady flicker-free exposure.\n\
- Format any spoken dialogue after a colon so clean visuals stay free of overlay text."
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

fn sanitize_video_negative_language(input: &str) -> String {
    let mut s = input.to_string();
    let rewrites: &[(&str, &str)] = &[
        ("no blur", "tack-sharp focus"),
        ("avoid blur", "preserve tack-sharp focus"),
        ("no flicker", "steady flicker-free lighting"),
        ("avoid flicker", "keep illumination steady and flicker-free"),
        ("no warping", "physically stable geometry"),
        ("avoid warping", "preserve rigid structural proportions"),
        ("don't distort", "maintain accurate proportions"),
        ("do not distort", "maintain accurate proportions"),
        ("without shaking", "stabilized fluid motion"),
        ("avoid jitter", "smooth sub-pixel camera tracking"),
    ];
    for &(bad, good) in rewrites {
        if let Ok(re) = regex::Regex::new(&format!(r"(?i)\b{}\b", regex::escape(bad))) {
            s = re.replace_all(&s, good).to_string();
        }
    }
    s
}

fn infer_video_lens_physics(style: &str, camera: &str) -> &'static str {
    let lower = format!("{style} {camera}").to_lowercase();
    if lower.contains("aerial") || lower.contains("drone") || lower.contains("wide") {
        "18mm wide cinema prime f/2.8"
    } else if lower.contains("anime") || lower.contains("2d") || lower.contains("graphic") {
        "35mm cinema framing"
    } else if lower.contains("portrait") || lower.contains("close") || lower.contains("handheld") {
        "50mm spherical prime f/1.8"
    } else {
        "35mm anamorphic cinema lens f/2.0"
    }
}

fn parse_duration_timestamps(duration: &str) -> [String; 4] {
    let total_secs: u32 = duration
        .trim()
        .trim_end_matches(|c: char| !c.is_ascii_digit())
        .parse::<u32>()
        .ok()
        .filter(|&s| s >= 4 && s <= 300)
        .unwrap_or(15);
    let b1 = (total_secs / 4).max(1);
    let b2 = ((total_secs * 3) / 5).max(b1 + 1);
    let b3 = ((total_secs * 17) / 20).max(b2 + 1).min(total_secs.saturating_sub(1));
    [
        format!("00:00-{:02}:{:02}", b1 / 60, b1 % 60),
        format!("{:02}:{:02}-{:02}:{:02}", b1 / 60, b1 % 60, b2 / 60, b2 % 60),
        format!("{:02}:{:02}-{:02}:{:02}", b2 / 60, b2 % 60, b3 / 60, b3 % 60),
        format!("{:02}:{:02}-{:02}:{:02}", b3 / 60, b3 % 60, total_secs / 60, total_secs % 60),
    ]
}

fn build_domain_counterexamples(domain_id: &str, query_lower: &str) -> Vec<&'static str> {
    if query_lower.contains("port")
        || query_lower.contains("xbox")
        || query_lower.contains("recompile")
        || query_lower.contains("optimiz")
        || query_lower.contains("fps")
    {
        return vec![
            "Verify timing stability across 30 FPS vs 60 FPS vs unlocked frame rates without physics drift, animation speedups, or audio desync",
            "Profile worst-case frame spikes (shader/pipeline compilation, streaming asset hitch) proving 16.6 ms P99 native frame pacing without resolution downscaling",
        ];
    }

    match domain_id {
        "game_combat" => vec![
            "Parry/block input arriving on the exact same simulation tick as incoming hitbox contact must resolve deterministically",
            "Rapid attack/cancel buffering during hitstop freeze frames or a 100 ms frame delta hitch cannot drop transitions or soft-lock state",
        ],
        "graphics_shaders" => vec![
            "Rapid camera rotation and moving shadow-caster boundaries must show zero cascade shimmer or frustum-edge popping",
            "Full-screen disocclusion/motion-vector invalidation frames must preserve luminance parity with zero NaN/inf UAV corruption",
        ],
        "multiplayer_netcode" => vec![
            "Sustained 150 ms jitter + 5% packet loss + duplicate/out-of-order packets must reconcile smoothly without rubber-banding explosions",
            "Disconnect/reconnect mid-match must re-sync authoritative state cleanly without leaking entity IDs or ghost timers",
        ],
        "backend_systems" => vec![
            "Duplicate retried requests, partial mid-write crashes, and null/malformed boundary payloads must fail loudly and remain idempotent",
            "Concurrent updates to shared state cannot lose writes or bypass authorization / row-level access invariants",
        ],
        "ui_ux_desktop" | "ui_app" => vec![
            "Empty, loading, error, long-text overflow, and rapid keyboard-navigation states must render cleanly with zero layout shift",
        ],
        "web_design" => vec![
            "Narrow 320px mobile viewports and 200% browser text zoom must render cleanly with zero horizontal scrollbar or clipped buttons",
            "Keyboard-only Tab/Shift+Tab/Escape navigation and `prefers-reduced-motion: reduce` must keep every control operable and legible",
            "Unexpected long headlines, missing/slow-loading media, and empty/error states must hold grid symmetry with zero layout shift (CLS)",
        ],
        "presentations_docs" => vec![
            "No slide may exceed scannable bullet limits or copy raw unedited transcript paragraphs directly onto screen",
            "Slide headers, transitions, and speaker notes must read naturally in a student/presenter's voice without recognizable AI clichés or stock templates",
            "Recorded video clips and prototype walkthrough slides must specify exact transition cues and fallback states if live playback stalls",
        ],
        "general_adaptive" => vec![
            "Real-world schedule interruptions, resource/time constraints, and ambiguous edge cases must have explicit fallback steps",
            "Every recommendation must stay practical, concrete, and tailored to the user's real audience without generic padding",
        ],
        _ => vec![
            "Zero/empty input, malformed boundary payloads, and duplicate consecutive triggers must be handled cleanly with explicit assertions",
        ],
    }
}

/// Evaluates the 6-Pillar 100% Prompt Quality Scale & Roadmap before copying or forging.
#[allow(dead_code, clippy::too_many_arguments)]
pub fn compute_completeness_report(
    text: &str,
    domain_id: &str,
    target_mode: &str,
    profile: Option<&EngineProfile>,
    game_brief: Option<&GameBrief>,
    video_brief: Option<&VideoBrief>,
    web_brief: Option<&WebBrief>,
    complexity_override: Option<u8>,
    accepted_ids: &[String],
    dismissed_ids: &[String],
    open_suggestion_count: usize,
) -> CompletenessReport {
    let has_brief = game_brief.is_some_and(has_game_brief)
        || video_brief.is_some()
        || web_brief.is_some_and(has_web_brief);
    compute_completeness_report_full(
        text,
        domain_id,
        target_mode,
        "claude",
        profile,
        game_brief,
        video_brief,
        web_brief,
        complexity_override,
        true,
        has_brief,
        false,
        accepted_ids,
        dismissed_ids,
        open_suggestion_count,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn compute_completeness_report_full(
    text: &str,
    domain_id: &str,
    target_mode: &str,
    target_ai: &str,
    profile: Option<&EngineProfile>,
    game_brief: Option<&GameBrief>,
    video_brief: Option<&VideoBrief>,
    web_brief: Option<&WebBrief>,
    complexity_override: Option<u8>,
    enable_web_research: bool,
    has_any_brief: bool,
    has_attachments: bool,
    accepted_ids: &[String],
    dismissed_ids: &[String],
    open_suggestion_count: usize,
) -> CompletenessReport {
    let lower = text.to_lowercase();
    let word_count = text.split_whitespace().count();
    let accepted_lower: HashSet<String> = accepted_ids
        .iter()
        .map(|s| s.trim().to_lowercase())
        .collect();
    let has_acc = |ids: &[&str]| ids.iter().any(|id| accepted_lower.contains(*id));
    let any_kw = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));

    let is_video = target_mode == "video_production" || domain_id == "video_production";
    let is_web = !is_video && (target_mode == "web_design" || domain_id == "web_design");
    let is_pres = !is_video
        && !is_web
        && (target_mode == "presentation" || domain_id == "presentations_docs");
    let is_general = !is_video && !is_web && !is_pres && domain_id == "general_adaptive";
    let is_perf = !is_video
        && !is_web
        && !is_pres
        && !is_general
        && (any_kw(&["port", "fps", "optimiz", "perf"]) || domain_id == "graphics_shaders");

    // Pillar 01 (18 pts): Clear Objective & Deliverable
    let obj_ok = if is_video {
        word_count >= 5 || video_brief.is_some()
    } else {
        word_count >= 5
    };
    let obj_pts = if obj_ok {
        18
    } else if word_count > 0 {
        9
    } else {
        0
    };
    let obj_sugg = if is_video {
        Some("video_dim_3d_2d")
    } else {
        None
    };

    // Pillar 02 (18 pts): Audience, Context & Grounding
    let (aud_ok, aud_detail_ok, aud_detail_missing, aud_sugg, aud_fill): (
        bool,
        &str,
        &str,
        Option<&str>,
        &str,
    ) = if is_video {
        let ok = video_brief.is_some()
            || has_acc(&["video_camera_action"])
            || any_kw(&["dolly", "pan", "orbit", "tracking", "handheld", "lens", "mm", "camera"]);
        (
            ok,
            "Camera motion & visual grounding locked",
            "Missing camera motion & lens framing",
            Some("video_camera_action"),
            "Add a 35mm anamorphic slow dolly-in tracking camera move",
        )
    } else if is_pres {
        let ok = has_acc(&["pres_speaker_notes"])
            || any_kw(&[
                "school", "class", "play", "teacher", "client", "investors", "audience",
                "team", "judges", "speaker notes", "talking points", "cue cards",
            ]);
        (
            ok,
            "Presentation audience & speaker delivery anchored",
            "Clarify audience & whether natural speaker notes are needed",
            Some("pres_speaker_notes"),
            "Tailor tone, vocabulary, and conversational speaker notes for a live presentation audience",
        )
    } else if is_web {
        let ok = web_brief.is_some_and(has_web_brief)
            || has_acc(&["web_typography"])
            || any_kw(&[
                "typography", "font", "type scale", "saas", "portfolio", "developer",
                "audience", "users", "serif", "sans", "mono",
            ]);
        (
            ok,
            "Brand voice, audience & typography context grounded",
            "Define typography hierarchy & target visitor profile",
            Some("web_typography"),
            "Use paired editorial display and monospace typography tailored for your target visitors",
        )
    } else if is_general {
        let ok = has_acc(&["gen_audience_tone"])
            || any_kw(&[
                "audience", "tone", "beginner", "executive", "teacher", "student", "reader",
                "client", "for me", "my ", "intermediate",
            ]);
        (
            ok,
            "Target audience & voice level clear",
            "Specify who this is for and desired tone/depth",
            Some("gen_audience_tone"),
            "Tailor explanation for a practical, general audience with clear actionable framing",
        )
    } else if is_perf {
        let ok = profile.is_some()
            || any_kw(&[
                "rust", "c++", "c#", "dx12", "directx", "vulkan", "wgsl", "hlsl", "pc", "xbox",
                "unreal", "unity", "godot",
            ]);
        (
            ok,
            "Target hardware, runtime & codebase grounded",
            "Name the exact runtime, hardware, or subsystem",
            None,
            "Specify CPU/GPU runtime thread model and memory layout bounds",
        )
    } else {
        let ok = profile.is_some()
            || game_brief.is_some_and(has_game_brief)
            || has_acc(&["game_engine_stack", "game_what_game"])
            || any_kw(&[
                "rust", "typescript", "react", "c++", "c#", "python", "sql", "unreal", "unity",
                "godot", "tauri", "supabase", "api", "html", "css",
            ]);
        (
            ok,
            "Runtime, engine & domain context grounded",
            "Name the exact language, engine, or codebase context",
            Some("game_engine_stack"),
            "Target explicit module interfaces and typed boundaries in your stack",
        )
    };

    // Pillar 03 (16 pts): Scope, Scale & Quantitative Bounds
    let (scope_ok, scope_detail_ok, scope_detail_missing, scope_sugg, scope_fill): (
        bool,
        &str,
        &str,
        Option<&str>,
        &str,
    ) = if is_video {
        let ok = video_brief.is_some()
            || complexity_override.is_some()
            || has_acc(&["video_format_specs"])
            || any_kw(&["16:9", "9:16", "2.39:1", "24fps", "60fps", "seconds", "duration", "15s", "10s"]);
        (
            ok,
            "Aspect ratio, runtime & FPS cadence locked",
            "Missing aspect ratio, clip duration, or FPS target",
            Some("video_format_specs"),
            "Structure a 15s clip at 24fps Cinema in 16:9 widescreen",
        )
    } else if is_pres {
        let ok = complexity_override.is_some()
            || has_acc(&["pres_slide_count"])
            || any_kw(&[
                "minute", "minutes", "min", "slides", "slide count", "10-slide", "8-slide",
                "pacing", "sections",
            ]);
        (
            ok,
            "Slide count & presentation timing budget locked",
            "Missing target slide count and presentation minutes",
            Some("pres_slide_count"),
            "Structure into 8-10 scannable slides paced for a 5-7 minute live delivery",
        )
    } else if is_web {
        let ok = complexity_override.is_some()
            || (web_brief.is_some_and(has_web_brief)
                && web_brief.is_some_and(|w| !w.responsive_a11y.trim().is_empty()))
            || has_acc(&["web_responsive_a11y"])
            || any_kw(&["responsive", "320px", "mobile", "breakpoint", "viewport", "grid", "wcag"]);
        (
            ok,
            "Responsive breakpoints & layout geometry bounded",
            "Lock mobile-to-desktop responsive breakpoints (320px-1440px+)",
            Some("web_responsive_a11y"),
            "Validate responsive CSS Grid/Flex layout across 320px mobile, 768px tablet, and 1440px+ desktop with zero horizontal overflow",
        )
    } else if is_general {
        let ok = complexity_override.is_some()
            || has_acc(&["gen_format_length"])
            || any_kw(&[
                "table", "checklist", "bullet", "step-by-step", "week", "weeks", "day", "days",
                "page", "words", "summary", "guide", "schedule", "budget", "minutes",
            ]);
        (
            ok,
            "Output format, length & quantitative bounds set",
            "Define structure, length, or schedule bounds",
            Some("gen_format_length"),
            "Format as a concise step-by-step plan with explicit schedule and bounds",
        )
    } else if is_perf {
        let ok = complexity_override.is_some()
            || any_kw(&["fps", "hz", "ms", "latency", "p99", "budget"]);
        (
            ok,
            "Quantitative FPS / latency budget set",
            "Set exact target FPS or ms/frame budget",
            None,
            "Lock P99 frame time <= 16.6 ms (60 FPS native)",
        )
    } else {
        let ok = complexity_override.is_some()
            || has_acc(&["game_core_features"])
            || any_kw(&[
                "fps", "hz", "ms", "budget", "limit", "invariant", "must", "only", "fixed",
                "strict", "never", "timeout", "window", "buffer",
            ]);
        (
            ok,
            "Quantitative bounds & core feature scope locked",
            "Add concrete bounds, state invariants, or core feature list",
            Some("game_core_features"),
            "Enforce deterministic state invariants and bounded complexity",
        )
    };

    // Pillar 04 (16 pts): Style, Craft & Anti-Slop Constraints
    let (style_ok, style_detail_ok, style_detail_missing, style_sugg, style_fill): (
        bool,
        &str,
        &str,
        Option<&str>,
        &str,
    ) = if is_video {
        let ok = video_brief.is_some()
            || has_acc(&["video_color_script", "video_dim_3d_2d"])
            || any_kw(&[
                "3d", "2d", "cgi", "anime", "photoreal", "neon", "color", "light", "rim", "fog",
                "noir", "golden", "palette",
            ]);
        (
            ok,
            "Visual dimension, color script & lighting anchored",
            "Anchor palette, 3D/2D style, and lighting contrast",
            Some("video_color_script"),
            "Use cohesive Neon/Cinema palette with motivated Volumetric Fog & Rim Light",
        )
    } else if is_pres {
        let ok = has_acc(&["pres_anti_ai_style"])
            || any_kw(&[
                "palette", "font", "typography", "theme", "human", "unique", "minimal", "clean",
                "custom", "avoid", "can't let", "cant let", "not look like ai", "generic",
            ]);
        (
            ok,
            "Human-crafted slide aesthetic & non-AI tone guarded",
            "Enforce custom understated layout & zero AI clichés",
            Some("pres_anti_ai_style"),
            "Use custom understated 2-font PowerPoint master typography and natural human prose free of AI tropes",
        )
    } else if is_web {
        let ok = (web_brief.is_some_and(has_web_brief)
            && web_brief.is_some_and(|w| !w.color_system.trim().is_empty() || !w.aesthetic_style.trim().is_empty()))
            || has_acc(&["web_visual_tokens"])
            || any_kw(&[
                "token", "palette", "color", "editorial", "monochrome", "swiss", "brutalist",
                "minimal", "slop", "contrast", "dark",
            ]);
        (
            ok,
            "Semantic design tokens & anti-slop craft locked",
            "Define color tokens, visual style, and anti-slop restraint",
            Some("web_visual_tokens"),
            "Enforce strict semantic CSS design tokens and typography-first hierarchy with zero AI-slop gradients",
        )
    } else if is_general {
        let ok = has_acc(&["gen_constraints"])
            || any_kw(&[
                "avoid", "without", "never", "exclude", "beginner", "filler", "buzzword",
                "grounded", "under", "no ", "keep",
            ]);
        (
            ok,
            "Boundaries, exclusions & craft constraints clear",
            "State what to avoid, exclude, or strictly respect",
            Some("gen_constraints"),
            "Avoid generic AI filler, stay grounded in real constraints, and forbid scope creep",
        )
    } else if is_perf {
        let ok = any_kw(&[
            "native", "parity", "without", "no graphic", "upscal", "quality", "exact", "strict",
            "never", "preserve",
        ]);
        (
            ok,
            "Visual/behavior parity constraints explicit",
            "State what visual or gameplay quality must remain unchanged",
            None,
            "Preserve native output quality with zero resolution downscaling or timing drift",
        )
    } else {
        let ok = any_kw(&[
            "without", "avoid", "never", "no ", "error", "fail", "edge", "fallback", "timeout",
            "crash", "invalid", "retry", "invariant", "parity", "deterministic",
        ]);
        (
            ok,
            "Failure boundaries & non-goal constraints explicit",
            "Define failure modes, edge constraints, or things to avoid",
            None,
            "Handle malformed inputs, partial failures, and boundary invariants explicitly",
        )
    };

    // Pillar 05 (16 pts): Edge Cases & Verification Gate
    let (ver_ok, ver_detail_ok, ver_detail_missing, ver_sugg, ver_fill): (
        bool,
        &str,
        &str,
        Option<&str>,
        &str,
    ) = if is_video {
        let ok = video_brief.is_some()
            || has_acc(&["video_storyboard"])
            || any_kw(&["shot", "storyboard", "scene", "beat", "00:", "transition", "match-cut", "resolve"]);
        (
            ok,
            "Shot-by-shot continuity & transitions locked",
            "Structure timecoded shots & visual transitions",
            Some("video_storyboard"),
            "Structure a 4-beat timecoded shot progression with motivated transitions",
        )
    } else if is_pres {
        let ok = has_acc(&["pres_media_cues"])
            || any_kw(&[
                "cue", "transition", "fallback", "rehearse", "playback", "walkthrough", "rubric",
                "check", "verify", "stage",
            ]);
        (
            ok,
            "Clip/prototype transition cues & rehearsal check set",
            "Add explicit cue/transition checks for recorded videos & prototype",
            Some("pres_media_cues"),
            "Stage dedicated lead-in/takeaway cue slides for recorded videos and prototype walkthrough",
        )
    } else if is_web {
        let ok = (web_brief.is_some_and(has_web_brief)
            && web_brief.is_some_and(|w| !w.sections_features.is_empty()))
            || has_acc(&["web_interactive_states"])
            || any_kw(&[
                "hover", "focus", "loading", "empty", "error", "overflow", "wcag", "a11y",
                "keyboard", "tab", "aria", "reduced-motion", "verify",
            ]);
        (
            ok,
            "Interactive states, keyboard nav & edge verification set",
            "Specify loading, empty, error & overflow UI states",
            Some("web_interactive_states"),
            "Handle hover, focus-visible, loading, empty, and long-text overflow states cleanly with WCAG AA checks",
        )
    } else if is_general {
        let ok = has_acc(&["gen_success_check"])
            || any_kw(&[
                "verify", "rubric", "example", "examples", "checklist", "criteria", "recovery",
                "fallback", "missed", "adjust", "measure",
            ]);
        (
            ok,
            "Success criteria & fallback verification clear",
            "Add a self-check rubric, examples, or fallback plan",
            Some("gen_success_check"),
            "Include a final self-check rubric and practical fallback guidance if plans slip",
        )
    } else if is_perf {
        let ok = any_kw(&[
            "profile", "flamegraph", "renderdoc", "benchmark", "measure", "telemetry", "verify",
            "test", "assert", "check",
        ]);
        (
            ok,
            "Empirical profiler/benchmark verification gate set",
            "Add before/after profiling evidence requirements",
            None,
            "Benchmark baseline vs candidate via flamegraph/GPU captures",
        )
    } else {
        let ok = any_kw(&[
            "test", "verify", "assert", "check", "repro", "benchmark", "proof", "flamegraph",
            "unit", "integration", "edge case",
        ]);
        (
            ok,
            "Automated test & empirical proof gate set",
            "Specify passing test or verification command required",
            None,
            "Require automated unit/integration tests proving behavior empirically",
        )
    };

    // Build Pillars 01-05
    let mut pillars = vec![
        QualityPillar {
            id: "objective".to_string(),
            index: "01".to_string(),
            label: "Objective & Deliverable".to_string(),
            points: obj_pts,
            max_points: 18,
            passed: obj_ok,
            detail: if obj_ok {
                "Core deliverable & goal stated clearly".to_string()
            } else {
                "Expand goal beyond a few words so target output is unambiguous".to_string()
            },
            suggestion_id: obj_sugg.map(ToString::to_string),
            quick_fill: "Clarify exact deliverable and concrete goal outcome".to_string(),
        },
        QualityPillar {
            id: "audience_context".to_string(),
            index: "02".to_string(),
            label: "Audience & Grounding".to_string(),
            points: if aud_ok { 18 } else { 0 },
            max_points: 18,
            passed: aud_ok,
            detail: if aud_ok {
                aud_detail_ok.to_string()
            } else {
                aud_detail_missing.to_string()
            },
            suggestion_id: aud_sugg.map(ToString::to_string),
            quick_fill: aud_fill.to_string(),
        },
        QualityPillar {
            id: "scope_budget".to_string(),
            index: "03".to_string(),
            label: "Scope & Scale Bounds".to_string(),
            points: if scope_ok { 16 } else { 0 },
            max_points: 16,
            passed: scope_ok,
            detail: if scope_ok {
                scope_detail_ok.to_string()
            } else {
                scope_detail_missing.to_string()
            },
            suggestion_id: scope_sugg.map(ToString::to_string),
            quick_fill: scope_fill.to_string(),
        },
        QualityPillar {
            id: "style_constraints".to_string(),
            index: "04".to_string(),
            label: "Style & Constraints".to_string(),
            points: if style_ok { 16 } else { 0 },
            max_points: 16,
            passed: style_ok,
            detail: if style_ok {
                style_detail_ok.to_string()
            } else {
                style_detail_missing.to_string()
            },
            suggestion_id: style_sugg.map(ToString::to_string),
            quick_fill: style_fill.to_string(),
        },
        QualityPillar {
            id: "verification".to_string(),
            index: "05".to_string(),
            label: "Checks & Edge Cases".to_string(),
            points: if ver_ok { 16 } else { 0 },
            max_points: 16,
            passed: ver_ok,
            detail: if ver_ok {
                ver_detail_ok.to_string()
            } else {
                ver_detail_missing.to_string()
            },
            suggestion_id: ver_sugg.map(ToString::to_string),
            quick_fill: ver_fill.to_string(),
        },
    ];

    // Pillar 06 (16 pts): Every Clarification Road Visited
    let visited = accepted_ids.len() + dismissed_ids.len();
    let total_q = visited + open_suggestion_count;
    let clar_passed = open_suggestion_count == 0;
    let clar_pts: u8 = if clar_passed {
        16
    } else {
        ((visited * 16) / total_q.max(1)).min(15) as u8
    };
    pillars.push(QualityPillar {
        id: "clarifications".to_string(),
        index: "06".to_string(),
        label: "Clarifications Visited".to_string(),
        points: clar_pts,
        max_points: 16,
        passed: clar_passed,
        detail: if clar_passed {
            if total_q == 0 {
                "Zero open ambiguity popups remaining".to_string()
            } else {
                format!("All {visited}/{total_q} clarification questions visited")
            }
        } else {
            format!("{visited}/{total_q} questions visited ({open_suggestion_count} open popup)")
        },
        suggestion_id: None,
        quick_fill: String::new(),
    });

    let mut present_slots = Vec::new();
    let mut missing_slots = Vec::new();
    for p in &pillars {
        if p.passed {
            present_slots.push(p.label.clone());
        } else {
            missing_slots.push(MissingSlot {
                id: p.id.clone(),
                label: p.label.clone(),
                question: p.detail.clone(),
                quick_fill: p.quick_fill.clone(),
            });
        }
    }

    let raw_sum: u16 = pillars.iter().map(|p| p.points as u16).sum();
    let mut score = raw_sum.clamp(10, 100) as u8;

    // Strict feature-completion accounting: every PromptForge feature raises quality,
    // and missing a codebase/engine profile caps technical prompts at 9/10 (90%).
    let mut unticked_features: Vec<String> = Vec::new();
    let mut cap_reason: Option<String> = None;

    let needs_engine_or_codebase = !is_video && !is_pres && !is_general;
    if needs_engine_or_codebase && profile.is_none() {
        unticked_features.push("Engine / Codebase Profile".to_string());
        if score > 90 {
            score = 90;
        }
        cap_reason = Some(
            "Stays at 9/10 (90%) — scan a codebase or select an Engine Profile to reach 10/10."
                .to_string(),
        );
    }

    if !has_any_brief && (is_video || is_web || is_pres || domain_id == "game_combat" || domain_id == "debug_perf") {
        unticked_features.push("Domain Brief".to_string());
        score = score.saturating_sub(4).max(10);
    }

    if complexity_override.is_none() {
        unticked_features.push("Depth Level (01-05)".to_string());
        if score > 96 {
            score = 96;
        }
    }

    if target_ai.trim().is_empty() || target_ai.eq_ignore_ascii_case("other") {
        unticked_features.push("Target AI Dialect".to_string());
        score = score.saturating_sub(3).max(10);
    }

    if !enable_web_research {
        unticked_features.push("Web Research".to_string());
        score = score.saturating_sub(2).max(10);
    }

    if open_suggestion_count > 0 {
        unticked_features.push(format!("{} Popup Question{}", open_suggestion_count, if open_suggestion_count == 1 { "" } else { "s" }));
        if score > 85 {
            score = 85;
        }
        if cap_reason.is_none() {
            cap_reason = Some(format!(
                "Answer {} remaining popup question{} to raise quality.",
                open_suggestion_count,
                if open_suggestion_count == 1 { "" } else { "s" }
            ));
        }
    } else if !dismissed_ids.is_empty() && accepted_ids.is_empty() {
        unticked_features.push("Skipped Popup Questions".to_string());
        score = score.saturating_sub(5).max(10);
    }

    if !needs_engine_or_codebase && !has_attachments && !has_any_brief {
        unticked_features.push("Context Files / Brief".to_string());
        if score > 90 {
            score = 90;
        }
        if cap_reason.is_none() {
            cap_reason = Some(
                "Stays at 9/10 (90%) — fill a Domain Brief or attach reference files to reach 10/10."
                    .to_string(),
            );
        }
    }

    let score_out_of_10 = ((score as f32 / 10.0).floor() as u8).clamp(1, 10);

    let tier_label = match score {
        100 => "PERFECT PROMPT",
        85..=99 => "EXPERT SPEC",
        65..=84 => "PRODUCTION READY",
        40..=64 => "DEVELOPING",
        _ => "ROUGH DRAFT",
    }
    .to_string();

    CompletenessReport {
        score,
        score_out_of_10,
        tier_label,
        cap_reason,
        unticked_features,
        present_slots,
        missing_slots,
        pillars,
        questions_visited: visited,
        questions_total: total_q,
    }
}

fn target_mode_label(mode: &str) -> &'static str {
    match mode {
        "coding_agent" => "Coding Agent (Cursor / Claude Code / Codex)",
        "deep_spec" => "Deep Technical Architecture Spec",
        "creative_visual" => "Creative / Game Feel Direction",
        "web_design" => "Web Design & UI Specification",
        "presentation" => "Presentation / Slide Deck",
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

    #[test]
    fn evaluates_completeness_counterexamples_and_video_sanitization() {
        let rep_incomplete = compute_completeness_report(
            "Make a melee parry system",
            "game_combat",
            "coding_agent",
            None,
            None,
            None,
            None,
            None,
            &[],
            &[],
            2,
        );
        assert!(rep_incomplete.score < 100);
        assert!(!rep_incomplete.missing_slots.is_empty());
        assert_eq!(rep_incomplete.pillars.len(), 6);

        // Without a scanned Engine / Codebase profile, technical prompts cap cleanly at 90% (9/10)
        let rep_port_no_engine = compute_completeness_report(
            "Optimize our Rust PC port for native 60 FPS without upscaling and measure with flamegraph",
            "engine_systems",
            "coding_agent",
            None,
            None,
            None,
            None,
            Some(5),
            &[],
            &[],
            0,
        );
        assert_eq!(rep_port_no_engine.score, 90);
        assert_eq!(rep_port_no_engine.score_out_of_10, 9);
        assert!(rep_port_no_engine.cap_reason.is_some());

        // With an Engine / Codebase profile + explicit depth + zero open popups, reaches 100% (10/10)
        let dummy_profile = EngineProfile {
            id: "ue5-test".to_string(),
            name: "RustPort".to_string(),
            ..Default::default()
        };
        let rep_port_full = compute_completeness_report(
            "Optimize our Rust PC port for native 60 FPS without upscaling and measure with flamegraph",
            "engine_systems",
            "coding_agent",
            Some(&dummy_profile),
            None,
            None,
            None,
            Some(5),
            &[],
            &[],
            0,
        );
        assert_eq!(rep_port_full.score, 100);
        assert_eq!(rep_port_full.score_out_of_10, 10);
        assert_eq!(rep_port_full.tier_label, "PERFECT PROMPT");
        assert!(rep_port_full.cap_reason.is_none());
        assert!(rep_port_full.missing_slots.is_empty());

        let sanitized = sanitize_video_negative_language(
            "Keep camera moving with no blur and avoid flicker on wet neon surfaces",
        );
        assert!(!sanitized.to_lowercase().contains("no blur"));
        assert!(!sanitized.to_lowercase().contains("avoid flicker"));
        assert!(sanitized.contains("tack-sharp focus"));

        let edges = build_domain_counterexamples("engine_systems", "xbox to pc port 60 fps");
        assert!(edges.iter().any(|e| e.contains("30 FPS vs 60 FPS")));
    }

    #[test]
    fn synthesizes_web_design_prompt_with_web_brief() {
        let pack = domains::DOMAIN_PACKS
            .iter()
            .find(|d| d.id == "web_design")
            .expect("web_design domain exists");
        let packs = vec![pack];
        let skills = pstack::builtin_skills();
        let brief = WebBrief {
            site_type: "SaaS Landing Page".to_string(),
            aesthetic_style: "Swiss Editorial Monochrome".to_string(),
            color_system: "Obsidian #0A0A0A / Graphite #161616 / Chalk #EBEBEB".to_string(),
            typography: "Space Grotesk + JetBrains Mono".to_string(),
            framework_stack: "React + TypeScript + Tailwind v4".to_string(),
            sections_features: vec!["Hero & Value Prop".to_string(), "Pricing Tiers".to_string()],
            motion_polish: "Subtle Hardware-Accelerated Transitions".to_string(),
            responsive_a11y: "320px-1440px+ Responsive + WCAG AA + Keyboard Nav".to_string(),
        };
        let intent = IntentAnalysis {
            detected_domain: pack.name.to_string(),
            sub_domain: "design system".to_string(),
            inferred_complexity: 4,
            complexity_rationale: "test".to_string(),
            target_ai_type: "claude".to_string(),
            ..Default::default()
        };

        let claude_req = SynthesizeRequest {
            transcript: "Design a landing page website for a developer platform".to_string(),
            target_mode: "web_design".to_string(),
            target_ai: "claude".to_string(),
            web_brief: Some(brief.clone()),
            ..Default::default()
        };
        let claude_prompt = assemble_master_prompt(
            &claude_req,
            &intent,
            &claude_req.transcript,
            None,
            &packs,
            None,
            &[],
            &[],
            None,
            &skills[..2],
            &HashSet::new(),
        );
        assert!(claude_prompt.contains("<web_design_context>"));
        assert!(claude_prompt.contains("Swiss Editorial Monochrome"));

        let chatgpt_req = SynthesizeRequest {
            target_ai: "chatgpt".to_string(),
            ..claude_req
        };
        let chatgpt_prompt = assemble_master_prompt(
            &chatgpt_req,
            &intent,
            &chatgpt_req.transcript,
            None,
            &packs,
            None,
            &[],
            &[],
            None,
            &skills[..2],
            &HashSet::new(),
        );
        assert!(chatgpt_prompt.contains("# Web Design Brief"));
        assert!(chatgpt_prompt.contains("Pricing Tiers"));
    }

    #[test]
    fn embeds_applicable_github_skills_into_master_prompt() {
        let matched = domains::classify_domains(
            "Add realistic global illumination and shadow cascades for our Unreal Engine 5 game",
            None,
        );
        let packs: Vec<&DomainPack> = matched.iter().map(|(d, _)| *d).collect();
        let skills = pstack::builtin_skills();
        let intent = IntentAnalysis {
            detected_domain: packs[0].name.to_string(),
            sub_domain: "global illumination".to_string(),
            inferred_complexity: 4,
            complexity_rationale: "test".to_string(),
            target_ai_type: "claude".to_string(),
            ..Default::default()
        };

        let claude_req = SynthesizeRequest {
            transcript: "Add realistic global illumination and shadow cascades for our Unreal Engine 5 game"
                .to_string(),
            target_mode: "coding_agent".to_string(),
            target_ai: "claude".to_string(),
            ..Default::default()
        };
        let claude_prompt = assemble_master_prompt(
            &claude_req,
            &intent,
            &claude_req.transcript,
            None,
            &packs,
            None,
            &[],
            &[],
            None,
            &skills[..2],
            &HashSet::new(),
        );
        assert!(claude_prompt.contains("<applicable_github_skills>"));
        assert!(claude_prompt.contains("shader-programming"));
        assert!(claude_prompt.contains("gamedev-skills/awesome-gamedev-agent-skills"));

        let chatgpt_req = SynthesizeRequest {
            target_ai: "chatgpt".to_string(),
            ..claude_req
        };
        let chatgpt_prompt = assemble_master_prompt(
            &chatgpt_req,
            &intent,
            &chatgpt_req.transcript,
            None,
            &packs,
            None,
            &[],
            &[],
            None,
            &skills[..2],
            &HashSet::new(),
        );
        assert!(chatgpt_prompt.contains("# Applicable GitHub Skills"));
        assert!(chatgpt_prompt.contains("shader-programming"));
    }

    #[test]
    fn synthesizes_school_play_presentation_without_video_confusion() {
        let raw = "I am in a play for my school, I need to perform a presentation, I have record videos and I have transcripts in clipchamp microsoft, I will show you what I need to make the presentation you need to include the transcript and our prototype but my play allows the use of ai but we cant let the view know that this is ai so make sure the design of the powerpoint are stable generic but unqiue";
        let repaired = repair::repair_spoken_text_with_memory(raw, None, &[], &[]);
        let effective = repaired.repaired_text.as_str();
        let matched_domains = domains::classify_domains(effective, None);
        let packs: Vec<&DomainPack> = matched_domains.iter().map(|(d, _)| *d).collect();
        assert_eq!(packs[0].id, "presentations_docs");
        assert_eq!(packs[0].name, "Presentations, Slide Decks & Documents");

        let cleaned = wording::clean_spoken_speech(effective);
        let (unslopped, _) = wording::apply_unslop(&cleaned);
        let (upgraded, _, kws) = wording::upgrade_domain_wording(&unslopped, &packs);
        let intent = IntentAnalysis {
            detected_domain: packs[0].name.to_string(),
            sub_domain: "Presentation / Slide Deck".to_string(),
            inferred_complexity: 3,
            complexity_rationale: "test".to_string(),
            target_ai_type: "claude".to_string(),
            ..Default::default()
        };

        let skills = pstack::builtin_skills();
        let (matched_pstack, _) = pstack::evaluate_all_skills(
            effective,
            &intent.detected_domain,
            "coding_agent",
            3,
            true,
            None,
            &skills,
            &MemoryStore::default(),
            4,
        );
        assert!(
            !matched_pstack.iter().any(|s| s.id == "poteto-mode" || s.id == "architect"),
            "Unexpected coding skills matched for presentation: {:?}",
            matched_pstack.iter().map(|s| &s.id).collect::<Vec<_>>()
        );

        let gh_skills = github_skills::match_github_skills(
            effective,
            packs[0].id,
            "coding_agent",
            "claude",
            None,
            None,
            None,
            3,
        );
        assert!(
            gh_skills.iter().any(|s| s.id == "pptx"),
            "Expected pptx skill, got: {:?}",
            gh_skills
        );

        let req = SynthesizeRequest {
            transcript: effective.to_string(),
            target_mode: "coding_agent".to_string(),
            target_ai: "claude".to_string(),
            ..Default::default()
        };
        let prompt = assemble_master_prompt(
            &req,
            &intent,
            &upgraded,
            None,
            &packs,
            None,
            &[],
            &kws,
            None,
            &matched_pstack,
            &HashSet::new(),
        );
        assert!(!prompt.contains("3D CGI"));
        assert!(!prompt.contains("24fps"));
        assert!(prompt.contains("PowerPoint") || prompt.contains("slide"));
        assert!(prompt.contains("pptx"));
    }

    #[test]
    fn roadmap_reaches_100_percent_perfect_prompt_when_all_pillars_and_popups_visited() {
        let pres_partial = compute_completeness_report(
            "I am in a play for my school, make a PowerPoint presentation from my Clipchamp transcript",
            "presentations_docs",
            "coding_agent",
            None,
            None,
            None,
            None,
            None,
            &[],
            &[],
            4,
        );
        assert!(pres_partial.score < 100);
        assert_ne!(pres_partial.tier_label, "PERFECT PROMPT");

        let pres_capped = compute_completeness_report(
            "I am in a play for my school, make a 9-slide 6-minute PowerPoint presentation from my Clipchamp transcript with natural speaker notes, custom understated typography without AI filler, and playback transition cues for our prototype demo",
            "presentations_docs",
            "coding_agent",
            None,
            None,
            None,
            None,
            None,
            &[
                "pres_slide_count".to_string(),
                "pres_speaker_notes".to_string(),
                "pres_anti_ai_style".to_string(),
                "pres_media_cues".to_string(),
            ],
            &[],
            0,
        );
        // Without a Domain Brief, Depth, or attached files, score stays capped at 9/10 (90%)
        assert_eq!(pres_capped.score, 90);
        assert_eq!(pres_capped.score_out_of_10, 9);
        assert!(pres_capped.cap_reason.is_some());
        assert!(pres_capped.pillars.iter().all(|p| p.passed));

        // When all features (Depth, Brief/Files, Target AI, Web Research, Popups) are ticked, reaches 10/10 (100%)
        let pres_full = compute_completeness_report_full(
            "I am in a play for my school, make a 9-slide 6-minute PowerPoint presentation from my Clipchamp transcript with natural speaker notes, custom understated typography without AI filler, and playback transition cues for our prototype demo",
            "presentations_docs",
            "presentation",
            "claude",
            None,
            None,
            None,
            None,
            Some(4),
            true,
            true,
            true,
            &[
                "pres_slide_count".to_string(),
                "pres_speaker_notes".to_string(),
                "pres_anti_ai_style".to_string(),
                "pres_media_cues".to_string(),
            ],
            &[],
            0,
        );
        assert_eq!(pres_full.score, 100);
        assert_eq!(pres_full.score_out_of_10, 10);
        assert_eq!(pres_full.tier_label, "PERFECT PROMPT");
        assert!(pres_full.cap_reason.is_none());
        assert!(pres_full.unticked_features.is_empty());
        assert!(pres_full.pillars.iter().all(|p| p.passed));
        assert_eq!(pres_full.questions_visited, 4);
        assert_eq!(pres_full.questions_total, 4);

        let ov = domains::find_domain_by_id_or_name("web_design").expect("web_design override");
        assert_eq!(ov.id, "web_design");
    }

    #[test]
    fn embeds_presentation_bug_attachments_and_correction_delta_blocks() {
        let att = attachments::parse_context_attachment(
            None,
            Some("1\n00:00:01,000 --> 00:00:05,000\nDemoing our prototype on stage.\n"),
            Some("stage.srt"),
        )
        .expect("parse srt");
        let req = SynthesizeRequest {
            transcript: "Fix our presentation deck generator crash and keep human pacing".to_string(),
            target_mode: "coding_agent".to_string(),
            target_ai: "claude".to_string(),
            presentation_brief: Some(PresentationBrief {
                deck_format: "PowerPoint (.pptx)".to_string(),
                slide_count: "8-10 Slides".to_string(),
                audience: "School / Class / Play Judges".to_string(),
                visual_style: "Clean Human / Anti-AI Template".to_string(),
                narrative_arc: "Hook -> Demo -> Close".to_string(),
                required_assets: vec!["Transcript Beats".to_string()],
                anti_ai_guardrails: "No stock AI buzzwords".to_string(),
            }),
            bug_brief: Some(BugBrief {
                issue_type: "Crash / Panic".to_string(),
                expected_behavior: "Export completes cleanly".to_string(),
                actual_behavior: "Panics on empty slide note".to_string(),
                repro_steps: "Export deck without notes".to_string(),
                error_or_stack_trace: "thread 'main' panicked at src/deck.rs:42".to_string(),
                fix_target: "Minimal Surgical Patch + Regression Test".to_string(),
            }),
            context_attachments: vec![att],
            correction_feedback: Some(
                "AI rewrote the slide layout and broke speaker notes ordering.".to_string(),
            ),
            ..SynthesizeRequest::default()
        };
        let packs: Vec<&DomainPack> = domains::classify_domains(&req.transcript, None)
            .into_iter()
            .map(|(d, _)| d)
            .collect();
        let intent = IntentAnalysis {
            detected_domain: packs[0].name.to_string(),
            sub_domain: "triage".to_string(),
            inferred_complexity: 4,
            complexity_rationale: "test".to_string(),
            implicit_requirements: vec![],
            assumptions: vec![],
            suggested_queries: vec![],
            recommended_skills: vec![],
            target_ai_type: "coding_agent".to_string(),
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
            &[],
            &HashSet::new(),
        );
        assert!(prompt.contains("<presentation_brief>"));
        assert!(prompt.contains("<bug_triage>"));
        assert!(prompt.contains("<attached_context>"));
        assert!(prompt.contains("Demoing our prototype on stage."));
        assert!(prompt.contains("<correction_delta>"));
        assert!(prompt.contains("Preserve all working sections"));
    }
}
