use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use regex::Regex;
use uuid::Uuid;

use crate::models::ContextAttachment;
use crate::scrubber;

const MAX_ATTACHMENT_READ_BYTES: u64 = 2 * 1024 * 1024; // 2 MiB guard
const MAX_CONDENSED_CHARS: usize = 3_600;

fn extension_lower(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

fn looks_like_subtitle(ext: &str, text: &str) -> bool {
    if matches!(ext, "srt" | "vtt" | "sbv") {
        return true;
    }
    text.contains("-->")
        || text.trim_start().starts_with("WEBVTT")
        || text
            .lines()
            .take(15)
            .filter(|l| {
                let t = l.trim();
                t.len() >= 5
                    && t.chars().take(2).all(|c| c.is_ascii_digit())
                    && t.contains(':')
            })
            .count()
            >= 3
}

fn looks_like_error_log(ext: &str, text: &str) -> bool {
    if matches!(ext, "log" | "err" | "out" | "trace") {
        return true;
    }
    let lower = text.to_lowercase();
    let markers = [
        "traceback (most recent call last)",
        "panicked at",
        "stack backtrace",
        "unhandled exception",
        "error[e",
        "fatal error",
        "segmentation fault",
        "typeerror:",
        "referenceerror:",
        "nullpointerexception",
    ];
    markers.iter().any(|m| lower.contains(m))
}

fn looks_like_code(ext: &str) -> bool {
    matches!(
        ext,
        "rs" | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "mjs"
            | "py"
            | "cpp"
            | "cc"
            | "cxx"
            | "c"
            | "h"
            | "hpp"
            | "cs"
            | "go"
            | "java"
            | "kt"
            | "swift"
            | "lua"
            | "luau"
            | "gd"
            | "wgsl"
            | "hlsl"
            | "glsl"
            | "sql"
            | "toml"
            | "yaml"
            | "yml"
            | "json"
            | "html"
            | "css"
    )
}

fn condense_subtitle_transcript(raw: &str) -> (String, String) {
    let ts_re = Regex::new(
        r"(\d{1,2}:\d{2}(?::\d{2})?(?:[.,]\d{1,3})?)\s*-->\s*(\d{1,2}:\d{2}(?::\d{2})?(?:[.,]\d{1,3})?)",
    )
    .unwrap();
    let tag_re = Regex::new(r"<[^>]+>").unwrap();

    let mut beats: Vec<(Option<String>, String)> = Vec::new();
    let mut active_ts: Option<String> = None;
    let mut last_line_lower = String::new();

    for raw_line in raw.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("WEBVTT")
            || trimmed.starts_with("Kind:")
            || trimmed.starts_with("Language:")
            || trimmed.chars().all(|c| c.is_ascii_digit())
        {
            continue;
        }
        if let Some(caps) = ts_re.captures(trimmed) {
            let start = caps
                .get(1)
                .map(|m| m.as_str().split([',', '.']).next().unwrap_or(m.as_str()))
                .unwrap_or("00:00");
            active_ts = Some(start.to_string());
            continue;
        }
        let cleaned = tag_re
            .replace_all(trimmed, "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if cleaned.is_empty() {
            continue;
        }
        let lower = cleaned.to_lowercase();
        if lower == last_line_lower {
            continue;
        }
        last_line_lower = lower;

        if let Some((last_ts, last_text)) = beats.last_mut() {
            if last_text.len() < 180 && (active_ts.is_none() || *last_ts == active_ts) {
                last_text.push(' ');
                last_text.push_str(&cleaned);
                continue;
            }
        }
        beats.push((active_ts.clone(), cleaned));
    }

    let beat_count = beats.len();
    let mut out = String::new();
    for (ts, text) in beats {
        let line = match ts {
            Some(t) => format!("- [{t}] {text}\n"),
            None => format!("- {text}\n"),
        };
        if out.len() + line.len() > MAX_CONDENSED_CHARS {
            out.push_str("- [... additional transcript beats truncated for token budget ...]\n");
            break;
        }
        out.push_str(&line);
    }

    let summary = format!(
        "Parsed {} deduplicated transcript beat(s) (stripped cue numbers & caption noise)",
        beat_count
    );
    (out.trim().to_string(), summary)
}

fn condense_error_log(raw: &str) -> (String, String) {
    let mut high_signal: Vec<String> = Vec::new();
    let mut seen_counts: HashMap<String, usize> = HashMap::new();
    let mut ordered_unique: Vec<String> = Vec::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        let is_important = lower.contains("error")
            || lower.contains("panic")
            || lower.contains("exception")
            || lower.contains("fatal")
            || lower.contains("failed")
            || lower.contains("traceback")
            || lower.contains("warn")
            || trimmed.starts_with("at ")
            || trimmed.starts_with("File \"")
            || trimmed.contains("--> ");
        if is_important {
            let entry = seen_counts.entry(trimmed.to_string()).or_insert(0);
            if *entry == 0 {
                ordered_unique.push(trimmed.to_string());
            }
            *entry += 1;
        } else if high_signal.len() < 8 {
            high_signal.push(trimmed.to_string());
        }
    }

    let mut out = String::new();
    let total_unique = ordered_unique.len();
    for line in ordered_unique.into_iter().take(40) {
        let count = seen_counts.get(&line).copied().unwrap_or(1);
        let formatted = if count > 1 {
            format!("- {line} (repeated {count}x)\n")
        } else {
            format!("- {line}\n")
        };
        if out.len() + formatted.len() > MAX_CONDENSED_CHARS {
            break;
        }
        out.push_str(&formatted);
    }

    if out.is_empty() {
        for line in raw.lines().map(str::trim).filter(|l| !l.is_empty()).take(35) {
            let formatted = format!("- {line}\n");
            if out.len() + formatted.len() > MAX_CONDENSED_CHARS {
                break;
            }
            out.push_str(&formatted);
        }
    }

    let summary = format!(
        "Extracted {} unique error/stack lines (collapsed duplicate log floods)",
        total_unique.max(1)
    );
    (out.trim().to_string(), summary)
}

fn condense_code_or_doc(raw: &str, is_code: bool) -> (String, String) {
    let mut lines_out: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    let mut total_chars = 0usize;
    let total_lines = raw.lines().count();

    for raw_line in raw.lines() {
        let line = raw_line.trim_end();
        if line.trim().is_empty() {
            if lines_out.last().is_some_and(|l: &String| !l.is_empty()) {
                lines_out.push(String::new());
            }
            continue;
        }
        // Avoid endless duplicated filler lines
        if !is_code && line.len() > 24 && !seen.insert(line.trim().to_lowercase()) {
            continue;
        }
        if total_chars + line.len() + 1 > MAX_CONDENSED_CHARS {
            lines_out.push("[... truncated to stay within prompt token budget ...]".to_string());
            break;
        }
        total_chars += line.len() + 1;
        lines_out.push(line.to_string());
    }

    let summary = if is_code {
        format!("Attached source file ({total_lines} lines, trimmed to fit context budget)")
    } else {
        format!("Attached document ({total_lines} lines, deduplicated for prompt grounding)")
    };
    (lines_out.join("\n").trim().to_string(), summary)
}

/// Parses a local file or dropped raw text into a scrubbed, condensed `ContextAttachment`.
pub fn parse_context_attachment(
    file_path: Option<&str>,
    raw_text: Option<&str>,
    file_name: Option<&str>,
) -> Result<ContextAttachment, String> {
    let (resolved_name, raw_content) = if let Some(path_str) = file_path.map(str::trim).filter(|s| !s.is_empty()) {
        let path = Path::new(path_str);
        let meta = fs::metadata(path)
            .map_err(|e| format!("Could not read attachment '{}': {e}", path.display()))?;
        if meta.len() > MAX_ATTACHMENT_READ_BYTES {
            return Err("Attachment exceeds 2 MiB safety limit. Trim or export a smaller excerpt."
                .to_string());
        }
        let bytes = fs::read(path)
            .map_err(|e| format!("Failed reading '{}': {e}", path.display()))?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("attachment.txt")
            .to_string();
        (name, text)
    } else if let Some(text) = raw_text.filter(|s| !s.trim().is_empty()) {
        let name = file_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("pasted-context.txt")
            .to_string();
        (name, text.to_string())
    } else {
        return Err("Provide either a file path or dropped text content.".to_string());
    };

    let (scrubbed, scrub_report) = scrubber::scrub_text(&raw_content);
    let ext = extension_lower(&resolved_name);

    let (kind, condensed, summary) = if looks_like_subtitle(&ext, &scrubbed) {
        let (c, s) = condense_subtitle_transcript(&scrubbed);
        ("transcript".to_string(), c, s)
    } else if looks_like_error_log(&ext, &scrubbed) {
        let (c, s) = condense_error_log(&scrubbed);
        ("error_log".to_string(), c, s)
    } else if looks_like_code(&ext) {
        let (c, s) = condense_code_or_doc(&scrubbed, true);
        ("code".to_string(), c, s)
    } else {
        let (c, s) = condense_code_or_doc(&scrubbed, false);
        ("document".to_string(), c, s)
    };

    let word_count = condensed.split_whitespace().count();
    let token_estimate = ((condensed.chars().count() as f32) / 4.0).ceil() as usize;

    Ok(ContextAttachment {
        id: Uuid::new_v4().to_string(),
        name: resolved_name,
        kind,
        condensed_content: condensed,
        summary,
        original_chars: raw_content.chars().count(),
        word_count,
        token_estimate,
        redacted_secrets: scrub_report.total_redactions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_deduplicates_clipchamp_srt_transcript() {
        let srt = "1\n00:00:00,000 --> 00:00:04,000\nWelcome to our school play presentation.\n\n2\n00:00:04,000 --> 00:00:08,000\nWelcome to our school play presentation.\n\n3\n00:00:08,000 --> 00:00:14,500\nNext we demonstrate our stage lighting prototype.\n";
        let att = parse_context_attachment(None, Some(srt), Some("clipchamp.srt"))
            .expect("parse srt");
        assert_eq!(att.kind, "transcript");
        assert!(att.condensed_content.contains("[00:00:00]"));
        assert!(att.condensed_content.contains("stage lighting prototype"));
        assert_eq!(
            att.condensed_content
                .matches("Welcome to our school play presentation.")
                .count(),
            1
        );
    }

    #[test]
    fn extracts_and_deduplicates_crash_logs_and_scrubs_secrets() {
        let log = "INFO booting app\nERROR: failed connecting with sk-proj-abcdefghijklmnopqrstuvwxyz123456\nERROR: failed connecting with sk-proj-abcdefghijklmnopqrstuvwxyz123456\nthread 'main' panicked at src/audio.rs:42\n";
        let att =
            parse_context_attachment(None, Some(log), Some("crash.log")).expect("parse crash log");
        assert_eq!(att.kind, "error_log");
        assert!(att.redacted_secrets >= 2);
        assert!(!att.condensed_content.contains("sk-proj-"));
        assert!(att.condensed_content.contains("(repeated 2x)"));
        assert!(att.condensed_content.contains("src/audio.rs:42"));
    }
}
