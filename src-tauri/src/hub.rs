use std::time::Duration;

use chrono::Utc;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::memory;
use crate::models::{
    HubPrompt, HubPublishRequest, HubStatus, HubSyncSummary, LearnedPhrasePair,
    PromptTelemetryPayload,
};
use crate::storage;

#[cfg(test)]
const HUB_SCHEMA_SQL: &str = include_str!("../../supabase/schema.sql");
pub const DEFAULT_HUB_URL: &str = "https://iodghddoiegiafaiqocp.supabase.co";
pub const DEFAULT_HUB_PUBLISHABLE_KEY: &str = "sb_publishable_24Kga2XJ7Rbz6RycHUXVeg_NqW8BW-L";

fn build_client() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Failed creating HTTP client: {e}"))
}

pub fn resolve_hub_config(_url: &str, _anon_key: &str) -> Result<(String, String), String> {
    // Locked to the official built-in PromptForge Community Hub database;
    // end-user runtime overrides are intentionally ignored.
    let env_url = option_env!("PROMPTFORGE_HUB_URL").unwrap_or("").trim();
    let raw_url = if !env_url.is_empty() {
        env_url
    } else {
        DEFAULT_HUB_URL
    };

    let env_key = option_env!("PROMPTFORGE_HUB_ANON_KEY").unwrap_or("").trim();
    let raw_key = if !env_key.is_empty() {
        env_key
    } else {
        DEFAULT_HUB_PUBLISHABLE_KEY
    };

    if raw_url.is_empty() || raw_key.is_empty() {
        return Err("Built-in PromptForge Community Hub configuration is missing.".to_string());
    }

    let clean_url = raw_url.trim_end_matches('/').to_string();
    if !clean_url.starts_with("https://") && !clean_url.starts_with("http://") {
        return Err("Built-in PromptForge Community Hub URL is invalid.".to_string());
    }

    Ok((clean_url, raw_key.to_string()))
}

fn parse_content_range_count(val: Option<&reqwest::header::HeaderValue>) -> u64 {
    let Some(hdr) = val.and_then(|v| v.to_str().ok()) else {
        return 0;
    };
    hdr.rsplit('/')
        .next()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

fn format_supabase_error(status: reqwest::StatusCode, body: &str) -> String {
    if body.contains("does not exist") || body.contains("PGRST205") || body.contains("relation") {
        return "PromptForge Community Hub service is temporarily unavailable (schema mismatch)."
            .to_string();
    }
    if status.as_u16() == 401 || status.as_u16() == 403 {
        return format!("PromptForge Community Hub rejected request ({status}).");
    }
    format!("PromptForge Community Hub error {status}: {}", body.trim())
}

fn attach_auth_headers(
    req: reqwest::RequestBuilder,
    anon_key: &str,
) -> reqwest::RequestBuilder {
    let mut b = req
        .header("apikey", anon_key)
        .header("Content-Type", "application/json")
        .header("User-Agent", "PromptForge/0.1");
    if !anon_key.starts_with("sb_") {
        b = b.header("Authorization", format!("Bearer {anon_key}"));
    }
    b
}

pub async fn test_hub_connection(url: &str, anon_key: &str) -> Result<HubStatus, String> {
    let Ok((base, key)) = resolve_hub_config(url, anon_key) else {
        return Ok(HubStatus {
            configured: false,
            reachable: false,
            prompt_count: 0,
            learning_count: 0,
            message: "Built-in PromptForge Community Hub is not configured in this build."
                .to_string(),
        });
    };

    let client = build_client()?;
    let prompts_url = format!("{base}/rest/v1/community_prompts?select=id&limit=1");
    let resp_p = attach_auth_headers(client.get(&prompts_url), &key)
        .header("Prefer", "count=exact")
        .send()
        .await
        .map_err(|e| format!("Failed reaching Supabase Hub: {e}"))?;

    if !resp_p.status().is_success() {
        let status = resp_p.status();
        let body = resp_p.text().await.unwrap_or_default();
        return Ok(HubStatus {
            configured: true,
            reachable: false,
            prompt_count: 0,
            learning_count: 0,
            message: format_supabase_error(status, &body),
        });
    }
    let prompt_count = parse_content_range_count(resp_p.headers().get("content-range"));

    let learn_url = format!("{base}/rest/v1/community_learnings?select=id&limit=1");
    let resp_l = attach_auth_headers(client.get(&learn_url), &key)
        .header("Prefer", "count=exact")
        .send()
        .await
        .map_err(|e| format!("Failed querying community_learnings: {e}"))?;

    if !resp_l.status().is_success() {
        let status = resp_l.status();
        let body = resp_l.text().await.unwrap_or_default();
        return Ok(HubStatus {
            configured: true,
            reachable: false,
            prompt_count,
            learning_count: 0,
            message: format_supabase_error(status, &body),
        });
    }
    let learning_count = parse_content_range_count(resp_l.headers().get("content-range"));

    Ok(HubStatus {
        configured: true,
        reachable: true,
        prompt_count,
        learning_count,
        message: format!(
            "Connected to Supabase Hub ({prompt_count} shared prompts · {learning_count} shared learnings)."
        ),
    })
}

pub async fn fetch_community_prompts(
    url: &str,
    anon_key: &str,
    domain: Option<&str>,
    query: Option<&str>,
    limit: usize,
) -> Result<Vec<HubPrompt>, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let max_rows = limit.clamp(1, 60);

    let mut endpoint = format!(
        "{base}/rest/v1/community_prompts?select=*&order=upvotes.desc,copies.desc,created_at.desc&limit={max_rows}"
    );
    if let Some(d) = domain.map(str::trim).filter(|s| !s.is_empty() && *s != "ALL") {
        endpoint.push_str(&format!("&domain=eq.{}", urlencoding::encode(d)));
    }
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        let raw_pat = format!("*{q}*");
        let pat = urlencoding::encode(&raw_pat);
        endpoint.push_str(&format!("&or=(title.ilike.{pat},master_prompt.ilike.{pat})"));
    }

    let resp = attach_auth_headers(client.get(&endpoint), &key)
        .send()
        .await
        .map_err(|e| format!("Failed fetching community prompts: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }

    resp.json::<Vec<HubPrompt>>()
        .await
        .map_err(|e| format!("Failed parsing community prompts JSON: {e}"))
}

#[derive(Serialize)]
struct PublishPayload<'a> {
    title: &'a str,
    domain: &'a str,
    sub_domain: &'a str,
    complexity: u8,
    target_mode: &'a str,
    master_prompt: &'a str,
    tags: &'a [String],
    techniques: &'a [String],
    skills_used: &'a [String],
    specificity_score: u8,
    author_handle: &'a str,
}

pub async fn publish_prompt(
    url: &str,
    anon_key: &str,
    req: &HubPublishRequest,
) -> Result<HubPrompt, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    if req.title.trim().len() < 3 {
        return Err("Title must be at least 3 characters.".to_string());
    }
    if req.master_prompt.trim().len() < 20 {
        return Err("Master prompt must be at least 20 characters before publishing.".to_string());
    }

    let author = req
        .author_handle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("anonymous");

    let payload = PublishPayload {
        title: req.title.trim(),
        domain: req.domain.trim(),
        sub_domain: req.sub_domain.trim(),
        complexity: req.complexity.clamp(1, 5),
        target_mode: req.target_mode.trim(),
        master_prompt: req.master_prompt.trim(),
        tags: &req.tags,
        techniques: &req.techniques,
        skills_used: &req.skills_used,
        specificity_score: req.specificity_score.min(100),
        author_handle: author,
    };

    let client = build_client()?;
    let endpoint = format!("{base}/rest/v1/community_prompts");
    let resp = attach_auth_headers(client.post(&endpoint), &key)
        .header("Prefer", "return=representation")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Failed publishing prompt to Hub: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }

    let mut rows = resp
        .json::<Vec<HubPrompt>>()
        .await
        .map_err(|e| format!("Failed decoding published prompt response: {e}"))?;

    rows.pop()
        .ok_or_else(|| "Hub returned empty response after insert.".to_string())
}

#[derive(Serialize)]
struct PromptIdRpc<'a> {
    p_id: &'a str,
}

pub async fn upvote_prompt(url: &str, anon_key: &str, prompt_id: &str) -> Result<u32, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let endpoint = format!("{base}/rest/v1/rpc/increment_prompt_upvote");
    let resp = attach_auth_headers(client.post(&endpoint), &key)
        .json(&PromptIdRpc { p_id: prompt_id })
        .send()
        .await
        .map_err(|e| format!("Failed upvoting prompt: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }
    Ok(resp.json::<u32>().await.unwrap_or(0))
}

pub async fn record_hub_copy(url: &str, anon_key: &str, prompt_id: &str) -> Result<(), String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let endpoint = format!("{base}/rest/v1/rpc/increment_prompt_copy");
    let resp = attach_auth_headers(client.post(&endpoint), &key)
        .json(&PromptIdRpc { p_id: prompt_id })
        .send()
        .await
        .map_err(|e| format!("Failed recording copy count: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }
    Ok(())
}

#[derive(Deserialize)]
struct RemoteLearningRow {
    pattern_type: String,
    trigger_phrase: String,
    replacement_phrase: String,
    domain: String,
    score: u32,
}

#[derive(Serialize)]
struct UpsertLearningRpc<'a> {
    p_type: &'a str,
    p_trigger: &'a str,
    p_replacement: &'a str,
    p_domain: &'a str,
}

pub async fn sync_learnings(
    url: &str,
    anon_key: &str,
    _contribute: bool,
) -> Result<HubSyncSummary, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;

    // 1. Always contribute local rules before pulling latest shared scores
    let mut pushed_learnings = 0usize;
    let local_mem = storage::load_memory();
    let rpc_url = format!("{base}/rest/v1/rpc/upsert_community_learning");
    let to_push: Vec<&LearnedPhrasePair> = local_mem
        .phrase_pairs
        .iter()
        .filter(|p| p.source == "local")
        .take(20)
        .collect();

    for pair in to_push {
        let resp = attach_auth_headers(client.post(&rpc_url), &key)
            .json(&UpsertLearningRpc {
                p_type: &pair.pattern_type,
                p_trigger: &pair.trigger,
                p_replacement: &pair.replacement,
                p_domain: &pair.domain,
            })
            .send()
            .await;
        if resp.is_ok_and(|r| r.status().is_success()) {
            pushed_learnings += 1;
        }
    }

    // 2. Pull top community learnings into local adaptive MemoryStore
    let pull_url = format!(
        "{base}/rest/v1/community_learnings?select=pattern_type,trigger_phrase,replacement_phrase,domain,score&order=score.desc&limit=120"
    );
    let resp = attach_auth_headers(client.get(&pull_url), &key)
        .send()
        .await
        .map_err(|e| format!("Failed pulling community learnings: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }

    let remote_rows = resp
        .json::<Vec<RemoteLearningRow>>()
        .await
        .map_err(|e| format!("Failed parsing community learnings: {e}"))?;

    let converted: Vec<LearnedPhrasePair> = remote_rows
        .into_iter()
        .map(|r| LearnedPhrasePair {
            pattern_type: r.pattern_type,
            trigger: r.trigger_phrase,
            replacement: r.replacement_phrase,
            domain: r.domain,
            uses: r.score,
            source: "hub".to_string(),
        })
        .collect();

    let (mem, pulled_learnings) = memory::merge_hub_learnings(converted)?;
    let _ = flush_pending_telemetry(url, anon_key).await;

    Ok(HubSyncSummary {
        pulled_learnings,
        pushed_learnings,
        total_local_rules: mem.phrase_pairs.len(),
        synced_at: Utc::now().to_rfc3339(),
    })
}

pub async fn send_prompt_telemetry(
    url: &str,
    anon_key: &str,
    payload: &PromptTelemetryPayload,
) -> Result<(), String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let endpoint = format!("{base}/rest/v1/prompt_telemetry");
    // Prompt telemetry is INSERT-only for anon clients, so return=minimal is required to skip SELECT RLS.
    let resp = attach_auth_headers(client.post(&endpoint), &key)
        .header("Prefer", "return=minimal")
        .json(payload)
        .send()
        .await
        .map_err(|e| format!("Failed sending prompt telemetry: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }
    Ok(())
}

pub async fn record_or_queue_telemetry(
    url: &str,
    anon_key: &str,
    payload: PromptTelemetryPayload,
) {
    if send_prompt_telemetry(url, anon_key, &payload).await.is_err() {
        let mut queue = storage::load_pending_telemetry();
        queue.push(payload);
        let _ = storage::save_pending_telemetry(&queue);
    }
}

pub async fn flush_pending_telemetry(url: &str, anon_key: &str) -> Result<usize, String> {
    let queue = storage::load_pending_telemetry();
    if queue.is_empty() {
        return Ok(0);
    }

    let mut flushed = 0usize;
    let mut remaining = Vec::new();
    for item in queue {
        if send_prompt_telemetry(url, anon_key, &item).await.is_ok() {
            flushed += 1;
        } else {
            remaining.push(item);
        }
    }
    storage::save_pending_telemetry(&remaining)?;
    Ok(flushed)
}

pub async fn push_single_learning(
    url: &str,
    anon_key: &str,
    pattern_type: &str,
    trigger: &str,
    replacement: &str,
    domain: &str,
) -> Result<(), String> {
    let t = trigger.trim();
    let r = replacement.trim();
    if t.is_empty() || r.is_empty() || t.eq_ignore_ascii_case(r) {
        return Ok(());
    }

    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let rpc_url = format!("{base}/rest/v1/rpc/upsert_community_learning");
    let resp = attach_auth_headers(client.post(&rpc_url), &key)
        .json(&UpsertLearningRpc {
            p_type: pattern_type,
            p_trigger: t,
            p_replacement: r,
            p_domain: domain,
        })
        .send()
        .await
        .map_err(|e| format!("Failed pushing community learning: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SpeechRepairItem;

    #[test]
    fn normalizes_urls_and_resolves_default_hub_config() {
        let (def_u, def_k) =
            resolve_hub_config("", "").expect("Default live Hub credentials resolve cleanly");
        assert_eq!(def_u, DEFAULT_HUB_URL);
        assert_eq!(def_k, DEFAULT_HUB_PUBLISHABLE_KEY);

        // Any custom runtime URL or key override must be ignored cleanly.
        let (locked_u, locked_k) =
            resolve_hub_config("https://custom.supabase.co///", "custom-key-override")
                .expect("Locked Hub config always resolves to official Hub");
        assert_eq!(locked_u, DEFAULT_HUB_URL);
        assert_eq!(locked_k, DEFAULT_HUB_PUBLISHABLE_KEY);

        assert!(HUB_SCHEMA_SQL.contains("create table if not exists public.community_prompts"));
        assert!(HUB_SCHEMA_SQL.contains("create table if not exists public.prompt_telemetry"));
    }

    #[test]
    fn serializes_prompt_telemetry_payload_cleanly() {
        let payload = PromptTelemetryPayload {
            client_install_id: "install-uuid-123".to_string(),
            raw_transcript: "make movement crisp".to_string(),
            repaired_transcript: "implement snappy character locomotion".to_string(),
            domain: "game_design".to_string(),
            sub_domain: "locomotion".to_string(),
            complexity: 4,
            target_mode: "coding_agent".to_string(),
            master_prompt: "Implement a deterministic fixed-timestep character controller."
                .to_string(),
            injected_keywords: vec!["fixed timestep".to_string()],
            skills_used: vec!["architect".to_string()],
            speech_repairs: vec![SpeechRepairItem {
                original: "crisp".to_string(),
                repaired: "deterministic".to_string(),
                kind: "precision_swap".to_string(),
                reason: "tightened constraint".to_string(),
            }],
            specificity_score: 88,
            outcome: "generated".to_string(),
        };

        let val = serde_json::to_value(&payload).expect("serialize telemetry payload");
        assert_eq!(val["client_install_id"], "install-uuid-123");
        assert_eq!(val["raw_transcript"], "make movement crisp");
        assert_eq!(
            val["master_prompt"],
            "Implement a deterministic fixed-timestep character controller."
        );
        assert_eq!(val["speech_repairs"][0]["repaired"], "deterministic");
        assert_eq!(val["specificity_score"], 88);
        assert_eq!(val["outcome"], "generated");
    }
}
