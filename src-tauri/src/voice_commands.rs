use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

use crate::dictionary;
use crate::models::VoiceCommandResult;

fn scratch_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(?:scratch that|wait no|never mind|actually no|forget that)\b")
            .unwrap()
    })
}

fn level_cmd_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:(?:make it|set(?: complexity| depth)?(?: to)?)\s+)?level\s+(one|two|three|four|five|[1-5])\b|\b(?:keep it short|make it short|make it brief)\b|\b(?:master spec|level five)\b",
        )
        .unwrap()
    })
}

fn forbid_cmd_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:[.,;]\s*|\A|\b)(?:don't use|do not use|avoid using|avoid|without using)\s+([a-z0-9_+#.-]+(?:\s+[a-z0-9_+#.-]+)?)",
        )
        .unwrap()
    })
}

fn accept_cmd_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:yes|accept|add)\s+([a-z0-9_+#()-]+(?:\s+[a-z0-9_+#()-]+){0,2})",
        )
        .unwrap()
    })
}

fn multi_ws_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\s{2,}").unwrap())
}

/// Deterministically parses natural mid-speech editing commands from spoken text:
/// - "...scratch that..." / "...wait no..." -> drops immediately preceding clause
/// - "...don't use TAA..." / "...avoid blueprints..." -> populates `excluded_keywords` + `Forbid:`
/// - "...make it level five..." / "...keep it short..." -> extracts `complexity_override`
/// - "...yes global illumination..." -> matches active suggestions / dictionary terms to accept
pub fn parse_voice_commands(text: &str, active_suggestion_terms: &[String]) -> VoiceCommandResult {
    let mut current = text.trim().to_string();
    let mut actions: Vec<String> = Vec::new();
    let mut excluded_keywords: Vec<String> = Vec::new();
    let mut complexity_override: Option<u8> = None;
    let mut accepted_terms: Vec<String> = Vec::new();

    if current.is_empty() {
        return VoiceCommandResult::default();
    }

    // 1. Scratch / Wait No / Forget That (drop preceding clause)
    loop {
        let Some(mat) = scratch_regex().find(&current) else {
            break;
        };
        let cmd_label = mat.as_str().to_string();
        let cmd_start = mat.start();
        let mut cmd_end = mat.end();
        while let Some(next_ch) = current[cmd_end..].chars().next() {
            if matches!(next_ch, ',' | '.' | ';' | '!' | ' ') {
                cmd_end += next_ch.len_utf8();
            } else {
                break;
            }
        }

        // Strip back across punctuation to start of the immediately preceding clause
        let prefix = current[..cmd_start].trim_end_matches(|c: char| {
            matches!(c, ',' | '.' | ';' | '!' | '?' | '—' | ' ')
        });
        let clause_start = prefix
            .rfind(['.', ',', ';', '!', '?', '—'])
            .map(|idx| idx + 1)
            .unwrap_or(0);

        let dropped = current[clause_start..cmd_start].trim().to_string();
        let mut next = String::with_capacity(current.len());
        next.push_str(current[..clause_start].trim_end());
        let tail = current[cmd_end..].trim_start();
        if !next.is_empty() && !tail.is_empty() {
            next.push(' ');
        }
        next.push_str(tail);
        current = next;

        if !dropped.is_empty() {
            actions.push(format!("Dropped prior clause ('{cmd_label}')"));
        } else {
            actions.push(format!("Removed command ('{cmd_label}')"));
        }
    }

    // 2. Complexity level overrides ("make it level five", "keep it short")
    while let Some(cap) = level_cmd_regex().captures(&current) {
        let Some(full) = cap.get(0) else {
            break;
        };
        let matched_lower = full.as_str().to_lowercase();
        let parsed_lvl = if matched_lower.contains("short") || matched_lower.contains("brief") {
            1
        } else if matched_lower.contains("master spec") {
            5
        } else {
            match cap.get(1).map(|m| m.as_str().to_lowercase()).as_deref() {
                Some("1" | "one") => 1,
                Some("2" | "two") => 2,
                Some("3" | "three") => 3,
                Some("4" | "four") => 4,
                Some("5" | "five") => 5,
                _ => 3,
            }
        };
        complexity_override = Some(parsed_lvl);
        actions.push(format!("Depth locked to Level {parsed_lvl}/5"));
        current = remove_span_and_punct(&current, full.start(), full.end());
    }

    // 3. Forbid / Avoid / Don't use exclusions
    let stop_tail: HashSet<&str> = [
        "and", "or", "the", "a", "an", "in", "on", "for", "with", "to", "it", "that", "this",
        "because", "please", "also", "then",
    ]
    .into_iter()
    .collect();
    let ignored_nouns: HashSet<&str> = [
        "it", "that", "this", "lag", "lags", "bugs", "errors", "issues", "stutter", "problems",
    ]
    .into_iter()
    .collect();

    loop {
        let mut found: Option<(usize, usize, String)> = None;
        for cap in forbid_cmd_regex().captures_iter(&current) {
            let (Some(full), Some(term_m)) = (cap.get(0), cap.get(1)) else {
                continue;
            };
            let words: Vec<&str> = term_m.as_str().split_whitespace().collect();
            let mut clean_words: Vec<&str> = Vec::new();
            let mut consumed_len = 0usize;
            for (i, w) in words.iter().enumerate() {
                let lw = w.to_lowercase();
                if i > 0 && stop_tail.contains(lw.as_str()) {
                    break;
                }
                clean_words.push(w);
                consumed_len = (w.as_ptr() as usize + w.len()) - term_m.as_str().as_ptr() as usize;
            }
            let term = clean_words.join(" ").trim().to_string();
            let term_l = term.to_lowercase();
            if term.len() < 2 || ignored_nouns.contains(term_l.as_str()) {
                continue;
            }
            let actual_end = term_m.start() + consumed_len.max(term.len());
            found = Some((full.start(), actual_end.min(current.len()), term));
            break;
        }
        if let Some((start, end, term)) = found {
            if !excluded_keywords
                .iter()
                .any(|k| k.eq_ignore_ascii_case(&term))
            {
                excluded_keywords.push(term.clone());
                actions.push(format!("Forbid: {term}"));
            }
            current = remove_span_and_punct(&current, start, end);
        } else {
            break;
        }
    }

    // 4. Hands-free suggestion acceptance ("yes global illumination", "accept parry")
    loop {
        let mut accepted_span: Option<(usize, usize, String)> = None;
        for cap in accept_cmd_regex().captures_iter(&current) {
            let (Some(full), Some(phrase_m)) = (cap.get(0), cap.get(1)) else {
                continue;
            };
            let spoken_l = phrase_m.as_str().trim().to_lowercase();
            if spoken_l.len() < 3 {
                continue;
            }

            let mut matched_canonical: Option<String> = None;
            for sug_term in active_suggestion_terms {
                let base = sug_term
                    .split('(')
                    .next()
                    .unwrap_or(sug_term)
                    .trim()
                    .to_lowercase();
                if spoken_l == base
                    || spoken_l == sug_term.to_lowercase()
                    || base.starts_with(&spoken_l)
                    || spoken_l.starts_with(&base)
                {
                    matched_canonical = Some(sug_term.clone());
                    break;
                }
            }

            if matched_canonical.is_none() {
                for entry in dictionary::DICTIONARY_ENTRIES {
                    let base = entry
                        .canonical
                        .split('(')
                        .next()
                        .unwrap_or(entry.canonical)
                        .trim()
                        .to_lowercase();
                    if spoken_l == base || entry.triggers.iter().any(|&t| t == spoken_l) {
                        matched_canonical = Some(entry.canonical.to_string());
                        break;
                    }
                }
            }

            if let Some(canonical) = matched_canonical {
                accepted_span = Some((full.start(), full.end(), canonical));
                break;
            }
        }

        if let Some((start, end, canonical)) = accepted_span {
            if !accepted_terms
                .iter()
                .any(|k| k.eq_ignore_ascii_case(&canonical))
            {
                accepted_terms.push(canonical.clone());
                actions.push(format!("Accepted suggestion: {canonical}"));
            }
            current = remove_span_and_punct(&current, start, end);
        } else {
            break;
        }
    }

    let cleaned = multi_ws_re()
        .replace_all(current.trim(), " ")
        .replace(" ,", ",")
        .replace(" .", ".")
        .replace(",,", ",")
        .trim_matches(|c: char| matches!(c, ',' | ';' | ' '))
        .to_string();

    VoiceCommandResult {
        cleaned_text: capitalize_sentence(&cleaned),
        actions,
        excluded_keywords,
        complexity_override,
        accepted_terms,
    }
}

fn remove_span_and_punct(input: &str, start: usize, end: usize) -> String {
    let mut left = input[..start].trim_end_matches(|c: char| matches!(c, ',' | ';' | ' '));
    let right = input[end..].trim_start_matches(|c: char| matches!(c, ',' | ';' | '.' | ' '));
    if left.ends_with('.') && right.is_empty() {
        left = left.trim_end();
    }
    if left.is_empty() {
        right.to_string()
    } else if right.is_empty() {
        left.to_string()
    } else {
        format!("{left} {right}")
    }
}

fn capitalize_sentence(s: &str) -> String {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    format!("{}{}", first.to_uppercase(), chars.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_scratch_that_forbid_complexity_and_suggestion_accept() {
        let active = vec!["Global Illumination (GI)".to_string()];
        let text = "Build a forward renderer, scratch that, build a deferred renderer, don't use TAA and avoid blueprints, yes global illumination, make it level five";
        let res = parse_voice_commands(text, &active);

        assert!(!res.cleaned_text.to_lowercase().contains("forward renderer"));
        assert!(res.cleaned_text.to_lowercase().contains("deferred renderer"));
        assert!(res
            .excluded_keywords
            .iter()
            .any(|k| k.eq_ignore_ascii_case("TAA")));
        assert!(res
            .excluded_keywords
            .iter()
            .any(|k| k.eq_ignore_ascii_case("blueprints")));
        assert_eq!(res.complexity_override, Some(5));
        assert!(res
            .accepted_terms
            .iter()
            .any(|t| t == "Global Illumination (GI)"));
    }

    #[test]
    fn handles_keep_it_short_command() {
        let res = parse_voice_commands("Refactor audio mixer, keep it short", &[]);
        assert_eq!(res.complexity_override, Some(1));
        assert_eq!(res.cleaned_text, "Refactor audio mixer");
    }
}
