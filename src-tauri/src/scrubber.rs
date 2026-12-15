use std::sync::OnceLock;

use regex::Regex;

use crate::models::{HubPublishRequest, PromptTelemetryPayload, ScrubFinding, ScrubReport};

struct SecretRule {
    category: &'static str,
    replacement: &'static str,
    regex: Regex,
}

fn secret_rules() -> &'static [SecretRule] {
    static RULES: OnceLock<Vec<SecretRule>> = OnceLock::new();
    RULES.get_or_init(|| {
        vec![
            SecretRule {
                category: "PRIVATE_KEY",
                replacement: "[REDACTED_PRIVATE_KEY]",
                regex: Regex::new(
                    r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
                )
                .unwrap(),
            },
            SecretRule {
                category: "OPENAI_OR_ANTHROPIC_KEY",
                replacement: "[REDACTED_API_KEY]",
                regex: Regex::new(r"\bsk-(?:proj-|ant-|live-|test-)?[A-Za-z0-9_-]{20,}\b").unwrap(),
            },
            SecretRule {
                category: "GITHUB_TOKEN",
                replacement: "[REDACTED_GITHUB_TOKEN]",
                regex: Regex::new(r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{24,}\b|\bgithub_pat_[A-Za-z0-9_]{24,}\b")
                    .unwrap(),
            },
            SecretRule {
                category: "AWS_ACCESS_KEY",
                replacement: "[REDACTED_AWS_KEY]",
                regex: Regex::new(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b").unwrap(),
            },
            SecretRule {
                category: "GOOGLE_API_KEY",
                replacement: "[REDACTED_GOOGLE_KEY]",
                regex: Regex::new(r"\bAIza[0-9A-Za-z\-_]{30,}\b").unwrap(),
            },
            SecretRule {
                category: "SUPABASE_SECRET_KEY",
                replacement: "[REDACTED_SUPABASE_SECRET]",
                regex: Regex::new(r"\bsb_secret_[A-Za-z0-9_\-]{16,}\b").unwrap(),
            },
            SecretRule {
                category: "SLACK_TOKEN",
                replacement: "[REDACTED_SLACK_TOKEN]",
                regex: Regex::new(r"\bxox[baprs]-[0-9A-Za-z\-]{18,}\b").unwrap(),
            },
            SecretRule {
                category: "JWT_TOKEN",
                replacement: "[REDACTED_JWT]",
                regex: Regex::new(
                    r"\beyJ[A-Za-z0-9_\-]{8,}\.eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\b",
                )
                .unwrap(),
            },
            SecretRule {
                category: "BEARER_TOKEN",
                replacement: "Bearer [REDACTED_TOKEN]",
                regex: Regex::new(r"(?i)\bBearer\s+[A-Za-z0-9_\-\.=]{20,}\b").unwrap(),
            },
            SecretRule {
                category: "DB_CONNECTION_URL",
                replacement: "[REDACTED_DATABASE_URL]",
                regex: Regex::new(
                    r"(?i)\b(?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|redis|amqp)://[^\s:@/]+:[^\s@/]+@[^\s]+",
                )
                .unwrap(),
            },
            SecretRule {
                category: "CREDENTIAL_ASSIGNMENT",
                replacement: "$1[REDACTED_SECRET]",
                regex: Regex::new(
                    r#"(?i)\b((?:password|passwd|pwd|api_?key|secret_?key|client_?secret|access_?token|auth_?token|private_?key)\s*[:=]\s*["']?)([^\s"',;]{6,})(["']?)"#,
                )
                .unwrap(),
            },
            SecretRule {
                category: "EMAIL_ADDRESS",
                replacement: "[REDACTED_EMAIL]",
                regex: Regex::new(
                    r"\b[A-Za-z0-9._%+\-]{1,64}@[A-Za-z0-9.\-]{1,253}\.[A-Za-z]{2,12}\b",
                )
                .unwrap(),
            },
            SecretRule {
                category: "PRIVATE_IP",
                replacement: "[REDACTED_PRIVATE_IP]",
                regex: Regex::new(
                    r"\b(?:10\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)|192\.168\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)|172\.(?:1[6-9]|2\d|3[01])\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d))\b",
                )
                .unwrap(),
            },
        ]
    })
}

fn mask_preview(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    if chars.len() <= 8 {
        return "***".to_string();
    }
    let head: String = chars.iter().take(4).collect();
    let tail: String = chars[chars.len().saturating_sub(3)..].iter().collect();
    format!("{head}...{tail}")
}

/// Scans text for API keys, JWTs, credentials, emails, and private IPs and returns
/// the scrubbed string along with a structured report of every redaction applied.
pub fn scrub_text(input: &str) -> (String, ScrubReport) {
    if input.is_empty() {
        return (String::new(), ScrubReport::default());
    }

    let mut current = input.to_string();
    let mut findings: Vec<ScrubFinding> = Vec::new();

    for rule in secret_rules() {
        let mut count_for_rule = 0usize;
        let mut sample_preview = String::new();

        for mat in rule.regex.find_iter(&current) {
            let matched = mat.as_str();
            // Skip already-redacted placeholders
            if matched.contains("[REDACTED_") {
                continue;
            }
            if sample_preview.is_empty() {
                sample_preview = mask_preview(matched);
            }
            count_for_rule += 1;
        }

        if count_for_rule > 0 {
            if rule.category == "CREDENTIAL_ASSIGNMENT" {
                current = rule
                    .regex
                    .replace_all(&current, |caps: &regex::Captures<'_>| {
                        let prefix = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                        let val = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                        let suffix = caps.get(3).map(|m| m.as_str()).unwrap_or("");
                        if val.contains("[REDACTED_") {
                            caps.get(0).map(|m| m.as_str()).unwrap_or("").to_string()
                        } else {
                            format!("{prefix}[REDACTED_SECRET]{suffix}")
                        }
                    })
                    .into_owned();
            } else {
                current = rule
                    .regex
                    .replace_all(&current, rule.replacement)
                    .into_owned();
            }

            findings.push(ScrubFinding {
                category: rule.category.to_string(),
                count: count_for_rule,
                preview: sample_preview,
            });
        }
    }

    let total_redactions: usize = findings.iter().map(|f| f.count).sum();
    let report = ScrubReport {
        had_secrets: total_redactions > 0,
        total_redactions,
        findings,
    };
    (current, report)
}

/// Always scrubs outgoing private telemetry before network transmission or local queue persistence.
pub fn scrub_telemetry(payload: &mut PromptTelemetryPayload) -> usize {
    let mut total = 0usize;
    let (raw, r1) = scrub_text(&payload.raw_transcript);
    payload.raw_transcript = raw;
    total += r1.total_redactions;

    let (rep, r2) = scrub_text(&payload.repaired_transcript);
    payload.repaired_transcript = rep;
    total += r2.total_redactions;

    let (mp, r3) = scrub_text(&payload.master_prompt);
    payload.master_prompt = mp;
    total += r3.total_redactions;

    for kw in &mut payload.injected_keywords {
        let (clean, r) = scrub_text(kw);
        *kw = clean;
        total += r.total_redactions;
    }
    for sr in &mut payload.speech_repairs {
        let (o, r_o) = scrub_text(&sr.original);
        let (p, r_p) = scrub_text(&sr.repaired);
        sr.original = o;
        sr.repaired = p;
        total += r_o.total_redactions + r_p.total_redactions;
    }
    total
}

/// Always scrubs private learning prompt payloads before network transmission or queueing.
pub fn scrub_publish_request(req: &mut HubPublishRequest) -> usize {
    let mut total = 0usize;
    let (t, r1) = scrub_text(&req.title);
    req.title = t;
    total += r1.total_redactions;

    let (m, r2) = scrub_text(&req.master_prompt);
    req.master_prompt = m;
    total += r2.total_redactions;

    for tag in &mut req.tags {
        let (clean, r) = scrub_text(tag);
        *tag = clean;
        total += r.total_redactions;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_api_keys_jwts_credentials_emails_and_private_ips() {
        let input = "Connect with sk-proj-abcdefghijklmnopqrstuvwxyz123456, GitHub ghp_1234567890abcdefghijklmnop, email dev@example.com, password=SuperSecret123, host 192.168.1.42, jwt eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abcDEF1234567890";
        let (clean, report) = scrub_text(input);

        assert!(report.had_secrets);
        assert!(report.total_redactions >= 6);
        assert!(!clean.contains("sk-proj-"));
        assert!(!clean.contains("ghp_123456"));
        assert!(!clean.contains("dev@example.com"));
        assert!(!clean.contains("SuperSecret123"));
        assert!(!clean.contains("192.168.1.42"));
        assert!(!clean.contains("eyJhbGci"));
        assert!(clean.contains("[REDACTED_API_KEY]"));
        assert!(clean.contains("[REDACTED_GITHUB_TOKEN]"));
        assert!(clean.contains("[REDACTED_EMAIL]"));
        assert!(clean.contains("password=[REDACTED_SECRET]"));
        assert!(clean.contains("[REDACTED_PRIVATE_IP]"));
        assert!(clean.contains("[REDACTED_JWT]"));
    }

    #[test]
    fn avoids_false_positives_on_normal_engineering_prompts() {
        let input = "Optimize our Rust Xbox PC port to native 60 fps (16.67 ms frame time) at 1920x1080 with v0.2.0 and Cascaded Shadow Maps.";
        let (clean, report) = scrub_text(input);
        assert!(!report.had_secrets);
        assert_eq!(report.total_redactions, 0);
        assert_eq!(clean, input);
    }
}
