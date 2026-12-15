use chrono::Utc;

use crate::models::{BanditArm, LearnedPhrasePair, MemoryStore, SkillMemory, TermMemory};
use crate::storage;

fn upsert_bandit_arm<'a>(
    mem: &'a mut MemoryStore,
    key: &str,
    domain: &str,
) -> &'a mut BanditArm {
    let clean_key = key.trim();
    let clean_dom = if domain.trim().is_empty() {
        "general"
    } else {
        domain.trim()
    };
    if let Some(idx) = mem.bandit_arms.iter().position(|a| {
        a.key.eq_ignore_ascii_case(clean_key) && a.domain.eq_ignore_ascii_case(clean_dom)
    }) {
        return &mut mem.bandit_arms[idx];
    }
    mem.bandit_arms.push(BanditArm {
        key: clean_key.to_string(),
        domain: clean_dom.to_string(),
        alpha: 1.0,
        beta: 1.0,
    });
    let last = mem.bandit_arms.len() - 1;
    &mut mem.bandit_arms[last]
}

fn bandit_posterior_delta(mem: &MemoryStore, key: &str) -> i32 {
    let clean = key.trim();
    let mut sum_delta = 0.0f32;
    let mut count = 0usize;
    for arm in &mem.bandit_arms {
        if arm.key.eq_ignore_ascii_case(clean) {
            let total = (arm.alpha + arm.beta).max(2.0);
            let mean = arm.alpha / total;
            let evidence = (total - 2.0).min(12.0) / 12.0;
            sum_delta += (mean - 0.5) * 24.0 * (0.35 + 0.65 * evidence);
            count += 1;
        }
    }
    if count == 0 {
        0
    } else {
        (sum_delta / count as f32).round() as i32
    }
}

fn upsert_term_in<'a>(mem: &'a mut MemoryStore, term: &str, domain: &str) -> &'a mut TermMemory {
    let clean = term.trim();
    if let Some(idx) = mem
        .term_weights
        .iter()
        .position(|t| t.term.eq_ignore_ascii_case(clean))
    {
        if !domain.trim().is_empty() && mem.term_weights[idx].domain.is_empty() {
            mem.term_weights[idx].domain = domain.trim().to_string();
        }
        return &mut mem.term_weights[idx];
    }
    mem.term_weights.push(TermMemory {
        term: clean.to_string(),
        domain: if domain.trim().is_empty() {
            "general".to_string()
        } else {
            domain.trim().to_string()
        },
        accepted: 0,
        dismissed: 0,
        positive_outcomes: 0,
        copies: 0,
    });
    let last = mem.term_weights.len() - 1;
    &mut mem.term_weights[last]
}

fn upsert_skill_in<'a>(mem: &'a mut MemoryStore, skill_id: &str) -> &'a mut SkillMemory {
    let clean = skill_id.trim();
    if let Some(idx) = mem
        .skill_scores
        .iter()
        .position(|s| s.skill_id.eq_ignore_ascii_case(clean))
    {
        return &mut mem.skill_scores[idx];
    }
    mem.skill_scores.push(SkillMemory {
        skill_id: clean.to_string(),
        uses: 0,
        positive: 0,
        negative: 0,
    });
    let last = mem.skill_scores.len() - 1;
    &mut mem.skill_scores[last]
}

pub fn teach_rule_in(
    mem: &mut MemoryStore,
    pattern_type: &str,
    trigger: &str,
    replacement: &str,
    domain: &str,
    source: &str,
) {
    let ptype = pattern_type.trim();
    let trig = trigger.trim();
    let rep = replacement.trim();
    if ptype.is_empty() || trig.len() < 2 || rep.len() < 2 {
        return;
    }

    if let Some(existing) = mem.phrase_pairs.iter_mut().find(|p| {
        p.pattern_type == ptype
            && p.trigger.eq_ignore_ascii_case(trig)
            && p.replacement.eq_ignore_ascii_case(rep)
    }) {
        existing.uses = existing.uses.saturating_add(1);
        if source == "local" && existing.source == "hub" {
            existing.source = "local".to_string();
        }
        return;
    }

    mem.phrase_pairs.insert(
        0,
        LearnedPhrasePair {
            pattern_type: ptype.to_string(),
            trigger: trig.to_string(),
            replacement: rep.to_string(),
            domain: if domain.trim().is_empty() {
                "general".to_string()
            } else {
                domain.trim().to_string()
            },
            uses: 1,
            source: if source.trim().is_empty() {
                "local".to_string()
            } else {
                source.trim().to_string()
            },
        },
    );
}

pub fn record_suggestion_feedback_in(
    mem: &mut MemoryStore,
    term: &str,
    domain: &str,
    accepted: bool,
) {
    if term.trim().is_empty() {
        return;
    }
    let entry = upsert_term_in(mem, term, domain);
    if accepted {
        entry.accepted = entry.accepted.saturating_add(1);
    } else {
        entry.dismissed = entry.dismissed.saturating_add(1);
    }
    let arm_key = format!("term:{}", term.trim().to_lowercase());
    let arm = upsert_bandit_arm(mem, &arm_key, domain);
    if accepted {
        arm.alpha += 1.0;
    } else {
        arm.beta += 1.25;
    }
}

pub fn record_precision_pick_in(
    mem: &mut MemoryStore,
    weak_word: &str,
    chosen_replacement: &str,
    domain: &str,
) {
    teach_rule_in(
        mem,
        "precision_pick",
        weak_word,
        chosen_replacement,
        domain,
        "local",
    );
    let t = upsert_term_in(mem, chosen_replacement, domain);
    t.accepted = t.accepted.saturating_add(1);
}

pub fn record_prompt_outcome_in(
    mem: &mut MemoryStore,
    worked_well: bool,
    domain: &str,
    skills_used: &[String],
    keywords_used: &[String],
) {
    if worked_well {
        mem.total_positive_feedback = mem.total_positive_feedback.saturating_add(1);
    }
    for skill in skills_used {
        if skill.trim().is_empty() {
            continue;
        }
        let s = upsert_skill_in(mem, skill);
        if worked_well {
            s.positive = s.positive.saturating_add(1);
        } else {
            s.negative = s.negative.saturating_add(1);
        }
        let arm_key = format!("skill:{}", skill.trim().to_lowercase());
        let arm = upsert_bandit_arm(mem, &arm_key, domain);
        if worked_well {
            arm.alpha += 1.0;
        } else {
            arm.beta += 1.0;
        }
    }
    if worked_well {
        for kw in keywords_used.iter().take(12) {
            if kw.trim().is_empty() {
                continue;
            }
            let t = upsert_term_in(mem, kw, domain);
            t.positive_outcomes = t.positive_outcomes.saturating_add(1);
            let arm_key = format!("term:{}", kw.trim().to_lowercase());
            let arm = upsert_bandit_arm(mem, &arm_key, domain);
            arm.alpha += 0.6;
        }
    }
}

pub fn record_prompt_copied_in(
    mem: &mut MemoryStore,
    domain: &str,
    skills_used: &[String],
    keywords_used: &[String],
) {
    mem.total_copies = mem.total_copies.saturating_add(1);
    for skill in skills_used {
        if skill.trim().is_empty() {
            continue;
        }
        let s = upsert_skill_in(mem, skill);
        s.positive = s.positive.saturating_add(1);
        let arm_key = format!("skill:{}", skill.trim().to_lowercase());
        upsert_bandit_arm(mem, &arm_key, domain).alpha += 0.4;
    }
    for kw in keywords_used.iter().take(10) {
        if kw.trim().is_empty() {
            continue;
        }
        let t = upsert_term_in(mem, kw, domain);
        t.copies = t.copies.saturating_add(1);
        let arm_key = format!("term:{}", kw.trim().to_lowercase());
        upsert_bandit_arm(mem, &arm_key, domain).alpha += 0.4;
    }
}

pub fn merge_hub_learnings_in(
    mem: &mut MemoryStore,
    remote: Vec<LearnedPhrasePair>,
) -> usize {
    let mut new_or_boosted = 0usize;
    for r in remote {
        let ptype = r.pattern_type.trim();
        let trig = r.trigger.trim();
        let rep = r.replacement.trim();
        if ptype.is_empty() || trig.len() < 2 || rep.len() < 2 {
            continue;
        }
        if let Some(existing) = mem.phrase_pairs.iter_mut().find(|p| {
            p.pattern_type == ptype
                && p.trigger.eq_ignore_ascii_case(trig)
                && p.replacement.eq_ignore_ascii_case(rep)
        }) {
            if r.uses > existing.uses {
                existing.uses = r.uses;
                new_or_boosted += 1;
            }
        } else {
            mem.phrase_pairs.push(LearnedPhrasePair {
                pattern_type: ptype.to_string(),
                trigger: trig.to_string(),
                replacement: rep.to_string(),
                domain: r.domain,
                uses: r.uses.max(1),
                source: "hub".to_string(),
            });
            new_or_boosted += 1;
        }
    }
    mem.last_synced_at = Some(Utc::now().to_rfc3339());
    new_or_boosted
}

pub fn record_suggestion_feedback(
    term: &str,
    domain: &str,
    accepted: bool,
) -> Result<MemoryStore, String> {
    let mut mem = storage::load_memory();
    record_suggestion_feedback_in(&mut mem, term, domain, accepted);
    storage::save_memory(&mem)?;
    Ok(mem)
}

pub fn record_precision_pick(
    weak_word: &str,
    chosen_replacement: &str,
    domain: &str,
) -> Result<MemoryStore, String> {
    let mut mem = storage::load_memory();
    record_precision_pick_in(&mut mem, weak_word, chosen_replacement, domain);
    storage::save_memory(&mem)?;
    Ok(mem)
}

pub fn record_prompt_outcome(
    worked_well: bool,
    domain: &str,
    skills_used: &[String],
    keywords_used: &[String],
) -> Result<MemoryStore, String> {
    let mut mem = storage::load_memory();
    record_prompt_outcome_in(&mut mem, worked_well, domain, skills_used, keywords_used);
    storage::save_memory(&mem)?;
    Ok(mem)
}

pub fn record_prompt_copied(
    domain: &str,
    skills_used: &[String],
    keywords_used: &[String],
) -> Result<MemoryStore, String> {
    let mut mem = storage::load_memory();
    record_prompt_copied_in(&mut mem, domain, skills_used, keywords_used);
    storage::save_memory(&mem)?;
    Ok(mem)
}

pub fn record_forge_event(domain: &str, skills_used: &[String], keywords_used: &[String]) {
    let mut mem = storage::load_memory();
    mem.total_forges = mem.total_forges.saturating_add(1);
    let dom = if domain.trim().is_empty() {
        "general".to_string()
    } else {
        domain.trim().to_string()
    };
    *mem.domain_counts.entry(dom).or_insert(0) += 1;
    for skill in skills_used {
        if !skill.trim().is_empty() {
            let s = upsert_skill_in(&mut mem, skill);
            s.uses = s.uses.saturating_add(1);
        }
    }
    for kw in keywords_used.iter().take(8) {
        if !kw.trim().is_empty() {
            let _ = upsert_term_in(&mut mem, kw, domain);
        }
    }
    let _ = storage::save_memory(&mem);
}

pub fn teach_rule(
    pattern_type: &str,
    trigger: &str,
    replacement: &str,
    domain: &str,
    source: &str,
) -> Result<MemoryStore, String> {
    if trigger.trim().len() < 2 || replacement.trim().len() < 2 {
        return Err("Trigger and replacement must each be at least 2 characters.".to_string());
    }
    let mut mem = storage::load_memory();
    teach_rule_in(&mut mem, pattern_type, trigger, replacement, domain, source);
    storage::save_memory(&mem)?;
    Ok(mem)
}

pub fn delete_rule(trigger: &str, replacement: &str) -> Result<MemoryStore, String> {
    let mut mem = storage::load_memory();
    mem.phrase_pairs.retain(|p| {
        !(p.trigger.eq_ignore_ascii_case(trigger.trim())
            && p.replacement.eq_ignore_ascii_case(replacement.trim()))
    });
    storage::save_memory(&mem)?;
    Ok(mem)
}

pub fn reset_memory() -> Result<MemoryStore, String> {
    let fresh = MemoryStore::default();
    storage::save_memory(&fresh)?;
    Ok(fresh)
}

/// Extracts compact 1..=3 word replacement diffs between `before` and `after` strings
/// (passive Edit-Diff Mining when user edits transcripts or forged prompts before Copy).
pub fn extract_edit_diff_pairs(before: &str, after: &str) -> Vec<(String, String)> {
    let w_before: Vec<&str> = before.split_whitespace().collect();
    let w_after: Vec<&str> = after.split_whitespace().collect();
    if w_before.is_empty() || w_after.is_empty() || w_before == w_after {
        return Vec::new();
    }

    let n = w_before.len();
    let m = w_after.len();
    // Guard memory/time for huge prompts by slicing aligned lines when multiline
    if n > 280 || m > 280 {
        let mut line_pairs = Vec::new();
        for (la, lb) in before.lines().zip(after.lines()) {
            if la.trim() != lb.trim() {
                line_pairs.extend(extract_edit_diff_pairs(la, lb));
            }
            if line_pairs.len() >= 8 {
                break;
            }
        }
        return line_pairs;
    }

    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if w_before[i] == w_after[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    let mut pairs = Vec::new();
    let mut acc_orig: Vec<&str> = Vec::new();
    let mut acc_rep: Vec<&str> = Vec::new();
    let flush_pair = |orig_v: &mut Vec<&str>,
                      rep_v: &mut Vec<&str>,
                      out: &mut Vec<(String, String)>| {
        if !orig_v.is_empty()
            && !rep_v.is_empty()
            && orig_v.len() <= 3
            && rep_v.len() <= 3
        {
            let orig = orig_v
                .join(" ")
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
                .to_string();
            let rep = rep_v
                .join(" ")
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
                .to_string();
            if orig.len() >= 2 && rep.len() >= 2 && !orig.eq_ignore_ascii_case(&rep) {
                out.push((orig, rep));
            }
        }
        orig_v.clear();
        rep_v.clear();
    };

    let mut i = 0usize;
    let mut j = 0usize;
    while i < n || j < m {
        if i < n && j < m && w_before[i] == w_after[j] {
            flush_pair(&mut acc_orig, &mut acc_rep, &mut pairs);
            i += 1;
            j += 1;
        } else if j < m && (i == n || dp[i][j + 1] >= dp[i + 1][j]) {
            acc_rep.push(w_after[j]);
            j += 1;
        } else if i < n {
            acc_orig.push(w_before[i]);
            i += 1;
        }
    }
    flush_pair(&mut acc_orig, &mut acc_rep, &mut pairs);
    pairs.truncate(8);
    pairs
}

pub fn learn_from_user_edit_in(
    mem: &mut MemoryStore,
    before: &str,
    after: &str,
    domain: &str,
) -> usize {
    let pairs = extract_edit_diff_pairs(before, after);
    let mut learned = 0usize;
    for (orig, rep) in pairs {
        teach_rule_in(mem, "user_edit", &orig, &rep, domain, "local");
        let arm_key = format!("term:{}", rep.to_lowercase());
        upsert_bandit_arm(mem, &arm_key, domain).alpha += 0.8;
        learned += 1;
    }
    learned
}

pub fn learn_from_user_edit(
    before: &str,
    after: &str,
    domain: &str,
) -> Result<(MemoryStore, usize), String> {
    let mut mem = storage::load_memory();
    let count = learn_from_user_edit_in(&mut mem, before, after, domain);
    if count > 0 {
        storage::save_memory(&mem)?;
    }
    Ok((mem, count))
}

pub fn merge_hub_learnings(remote: Vec<LearnedPhrasePair>) -> Result<(MemoryStore, usize), String> {
    let mut mem = storage::load_memory();
    let count = merge_hub_learnings_in(&mut mem, remote);
    storage::save_memory(&mem)?;
    Ok((mem, count))
}

// =============================================================================
// Query Helpers Used by Intelligence Pipeline (Suggestions, Precision, Forge)
// =============================================================================

pub fn term_score_delta(mem: &MemoryStore, term: &str) -> i32 {
    let clean = term.trim();
    let base = mem
        .term_weights
        .iter()
        .find(|t| t.term.eq_ignore_ascii_case(clean))
        .map(|t| {
            (t.accepted as i32 * 8)
                + (t.positive_outcomes as i32 * 5)
                + (t.copies as i32 * 4)
                - (t.dismissed as i32 * 10)
        })
        .unwrap_or(0);
    base + bandit_posterior_delta(mem, &format!("term:{}", clean.to_lowercase()))
}

pub fn is_term_suppressed(mem: &MemoryStore, term: &str) -> bool {
    let clean = term.trim();
    mem.term_weights
        .iter()
        .find(|t| t.term.eq_ignore_ascii_case(clean))
        .is_some_and(|t| t.dismissed >= 2 && t.accepted == 0 && t.positive_outcomes == 0)
}

pub fn preferred_precision_alternatives(
    mem: &MemoryStore,
    weak_word: &str,
    defaults: &[&str],
) -> Vec<String> {
    let mut picks: Vec<(&LearnedPhrasePair, u32)> = mem
        .phrase_pairs
        .iter()
        .filter(|p| {
            p.pattern_type == "precision_pick" && p.trigger.eq_ignore_ascii_case(weak_word.trim())
        })
        .map(|p| (p, p.uses))
        .collect();
    picks.sort_by(|a, b| b.1.cmp(&a.1));

    let mut out: Vec<String> = Vec::with_capacity(defaults.len() + picks.len());
    for (p, _) in picks {
        if !out
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(&p.replacement))
        {
            out.push(p.replacement.clone());
        }
    }
    for &def in defaults {
        if !out.iter().any(|existing| existing.eq_ignore_ascii_case(def)) {
            out.push(def.to_string());
        }
    }
    out
}

pub fn skill_boost(mem: &MemoryStore, skill_id: &str) -> i32 {
    let clean = skill_id.trim();
    let base = mem
        .skill_scores
        .iter()
        .find(|s| s.skill_id.eq_ignore_ascii_case(clean))
        .map(|s| (s.positive as i32 * 6) - (s.negative as i32 * 5))
        .unwrap_or(0);
    base + bandit_posterior_delta(mem, &format!("skill:{}", clean.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestion_feedback_boosts_and_suppresses_terms_cleanly() {
        let mut mem = MemoryStore::default();
        record_suggestion_feedback_in(&mut mem, "Global Illumination (GI)", "graphics_shaders", true);
        assert!(term_score_delta(&mem, "Global Illumination (GI)") > 0);
        assert!(!is_term_suppressed(&mem, "Global Illumination (GI)"));

        record_suggestion_feedback_in(&mut mem, "Motion Blur", "graphics_shaders", false);
        assert!(!is_term_suppressed(&mem, "Motion Blur"));
        record_suggestion_feedback_in(&mut mem, "Motion Blur", "graphics_shaders", false);
        assert!(is_term_suppressed(&mem, "Motion Blur"));
        assert!(term_score_delta(&mem, "Motion Blur") < 0);
    }

    #[test]
    fn precision_picks_promote_preferred_alternative_and_hub_merge_deduplicates() {
        let mut mem = MemoryStore::default();
        record_precision_pick_in(
            &mut mem,
            "smooth",
            "60 Hz Frame Budget (<= 16.6 ms)",
            "engine_systems",
        );
        let reordered = preferred_precision_alternatives(
            &mem,
            "smooth",
            &[
                "Fixed-Timestep Interpolation",
                "60 Hz Frame Budget (<= 16.6 ms)",
                "Zero Layout Shift",
            ],
        );
        assert_eq!(reordered[0], "60 Hz Frame Budget (<= 16.6 ms)");
        assert_eq!(reordered.len(), 3);

        let inserted = merge_hub_learnings_in(
            &mut mem,
            vec![
                LearnedPhrasePair {
                    pattern_type: "precision_pick".to_string(),
                    trigger: "smooth".to_string(),
                    replacement: "60 Hz Frame Budget (<= 16.6 ms)".to_string(),
                    domain: "engine_systems".to_string(),
                    uses: 5,
                    source: "hub".to_string(),
                },
                LearnedPhrasePair {
                    pattern_type: "speech_repair".to_string(),
                    trigger: "raycast calling".to_string(),
                    replacement: "raycast culling".to_string(),
                    domain: "engine_systems".to_string(),
                    uses: 3,
                    source: "hub".to_string(),
                },
            ],
        );
        assert_eq!(inserted, 2);
        assert_eq!(mem.phrase_pairs.len(), 2);
    }

    #[test]
    fn mines_edit_diffs_and_updates_beta_bandit_arms() {
        let mut mem = MemoryStore::default();
        let before = "Optimize the render pass for smooth lighting";
        let after = "Optimize the render pass for 16.6ms P99 illumination";
        let learned = learn_from_user_edit_in(&mut mem, before, after, "graphics_shaders");
        assert!(learned >= 1);
        assert!(mem
            .phrase_pairs
            .iter()
            .any(|p| p.pattern_type == "user_edit"));

        record_prompt_outcome_in(
            &mut mem,
            true,
            "graphics_shaders",
            &["architect".to_string()],
            &["16.6ms P99".to_string()],
        );
        assert!(skill_boost(&mem, "architect") > 0);
        assert!(term_score_delta(&mem, "16.6ms P99") > 0);
    }
}
