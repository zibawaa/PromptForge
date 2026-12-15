use crate::models::{MatchedVoiceMacro, VoiceMacro};

pub fn default_voice_macros() -> Vec<VoiceMacro> {
    vec![
        VoiceMacro {
            id: "macro-builtin-game".to_string(),
            name: "Game Dev Brief".to_string(),
            trigger_phrase: "for my game".to_string(),
            target_ai: None,
            target_mode: Some("coding_agent".to_string()),
            engine_profile_id: None,
            open_brief: Some("game".to_string()),
            extra_keywords: Vec::new(),
            is_builtin: true,
        },
        VoiceMacro {
            id: "macro-builtin-web".to_string(),
            name: "Web Design Brief".to_string(),
            trigger_phrase: "my landing page".to_string(),
            target_ai: None,
            target_mode: Some("web_design".to_string()),
            engine_profile_id: None,
            open_brief: Some("web".to_string()),
            extra_keywords: vec!["WCAG 2.1 AA".to_string()],
            is_builtin: true,
        },
        VoiceMacro {
            id: "macro-builtin-video".to_string(),
            name: "Video Director".to_string(),
            trigger_phrase: "video trailer".to_string(),
            target_ai: Some("video_ai".to_string()),
            target_mode: Some("video_production".to_string()),
            engine_profile_id: None,
            open_brief: Some("video".to_string()),
            extra_keywords: Vec::new(),
            is_builtin: true,
        },
        VoiceMacro {
            id: "macro-builtin-deck".to_string(),
            name: "Presentation Brief".to_string(),
            trigger_phrase: "my presentation".to_string(),
            target_ai: None,
            target_mode: Some("presentation".to_string()),
            engine_profile_id: None,
            open_brief: Some("presentation".to_string()),
            extra_keywords: Vec::new(),
            is_builtin: true,
        },
        VoiceMacro {
            id: "macro-builtin-bug".to_string(),
            name: "Bug & Perf Triage".to_string(),
            trigger_phrase: "fix this bug".to_string(),
            target_ai: None,
            target_mode: Some("coding_agent".to_string()),
            engine_profile_id: None,
            open_brief: Some("bug".to_string()),
            extra_keywords: vec!["root-cause reproduction test".to_string()],
            is_builtin: true,
        },
    ]
}

fn contains_phrase_ci(haystack_lower: &str, phrase_lower: &str) -> bool {
    let p = phrase_lower.trim();
    if p.len() < 2 {
        return false;
    }
    let mut start = 0usize;
    while let Some(pos) = haystack_lower[start..].find(p) {
        let abs = start + pos;
        let end = abs + p.len();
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
        start = end;
    }
    false
}

/// Evaluates user custom macros first, then built-in macros, returning matching project triggers.
pub fn match_voice_macros(text: &str, macros: &[VoiceMacro]) -> Vec<MatchedVoiceMacro> {
    let lower = text.to_lowercase();
    if lower.trim().len() < 3 {
        return Vec::new();
    }

    let mut ordered: Vec<&VoiceMacro> = macros.iter().collect();
    ordered.sort_by_key(|m| (m.is_builtin, std::cmp::Reverse(m.trigger_phrase.len())));

    let mut matched = Vec::new();
    for m in ordered {
        let trig = m.trigger_phrase.trim().to_lowercase();
        if contains_phrase_ci(&lower, &trig) {
            matched.push(MatchedVoiceMacro {
                macro_id: m.id.clone(),
                name: m.name.clone(),
                trigger_phrase: m.trigger_phrase.clone(),
                target_ai: m.target_ai.clone(),
                target_mode: m.target_mode.clone(),
                engine_profile_id: m.engine_profile_id.clone(),
                open_brief: m.open_brief.clone(),
                extra_keywords: m.extra_keywords.clone(),
            });
            if matched.len() >= 2 {
                break;
            }
        }
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_project_macro_matches_before_builtin_and_respects_boundaries() {
        let mut all = default_voice_macros();
        all.push(VoiceMacro {
            id: "macro-roblox".to_string(),
            name: "Roblox Studio Project".to_string(),
            trigger_phrase: "for my roblox game".to_string(),
            target_ai: Some("claude".to_string()),
            target_mode: Some("coding_agent".to_string()),
            engine_profile_id: Some("profile-roblox-1".to_string()),
            open_brief: Some("game".to_string()),
            extra_keywords: vec!["Luau strict mode".to_string()],
            is_builtin: false,
        });

        let hits = match_voice_macros("Build an inventory hotbar for my roblox game", &all);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].macro_id, "macro-roblox");
        assert_eq!(hits[0].engine_profile_id.as_deref(), Some("profile-roblox-1"));
        assert_eq!(hits[0].open_brief.as_deref(), Some("game"));
    }
}
