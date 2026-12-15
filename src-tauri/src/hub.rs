use std::sync::OnceLock;
use std::time::Duration;

use chrono::Utc;
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::memory;
use crate::models::{
    BanditArm, HubPrompt, HubPublishRequest, HubStatus, HubSyncSummary, LearnedPhrasePair,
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

fn resolve_client_install_id() -> String {
    let s = storage::load_settings();
    let cid = s.client_install_id.trim();
    if cid.is_empty() {
        "desktop-client".to_string()
    } else {
        cid.to_string()
    }
}

pub fn sanitize_postgrest_filter_query(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| !matches!(c, ',' | '(' | ')' | '*' | '\\' | ';') && !c.is_control())
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(80)
        .collect()
}

fn contains_url_like(s: &str) -> bool {
    let lower = s.to_lowercase();
    lower.contains("http://") || lower.contains("https://") || lower.contains("www.")
}

pub fn sanitize_metadata_field(raw: &str, max_len: usize) -> String {
    if max_len == 0 {
        return String::new();
    }
    static URL_STRIP_RE: OnceLock<Regex> = OnceLock::new();
    let re = URL_STRIP_RE
        .get_or_init(|| Regex::new(r"(?i)(?:https?://|www\.)[^\s<>\x22'\)]*").unwrap());
    let no_ctrl: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let no_urls = re.replace_all(&no_ctrl, " ");
    let collapsed = no_urls.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(max_len).collect()
}

fn sanitize_metadata_vec(items: &[String], max_items: usize, max_item_len: usize) -> Vec<String> {
    items
        .iter()
        .map(|s| sanitize_metadata_field(s, max_item_len))
        .filter(|s| !s.is_empty())
        .take(max_items)
        .collect()
}

fn sanitize_postgrest_domain_filter(raw: &str) -> String {
    sanitize_metadata_field(raw, 64)
        .chars()
        .filter(|c| !matches!(c, '*' | '%' | '\\' | ';'))
        .collect()
}

async fn post_hub_ingest<T: Serialize + ?Sized>(
    client: &Client,
    base: &str,
    key: &str,
    payload: &T,
) -> Result<reqwest::Response, String> {
    let endpoint = format!("{base}/functions/v1/hub-ingest");
    attach_auth_headers(client.post(&endpoint), key)
        .json(payload)
        .send()
        .await
        .map_err(|e| format!("Failed contacting Hub ingest endpoint: {e}"))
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
    if let Some(d) = domain
        .map(sanitize_postgrest_domain_filter)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("ALL"))
    {
        endpoint.push_str(&format!("&domain=ilike.{}", urlencoding::encode(&d)));
    }
    if let Some(q) = query.map(sanitize_postgrest_filter_query).filter(|s| !s.is_empty()) {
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
struct IngestPublishPayload<'a> {
    action: &'static str,
    client_install_id: &'a str,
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

#[derive(Deserialize)]
struct IngestPromptResponse {
    prompt: HubPrompt,
}

#[derive(Deserialize)]
struct IngestCountResponse {
    count: u32,
}

pub async fn publish_prompt(
    url: &str,
    anon_key: &str,
    req: &HubPublishRequest,
) -> Result<HubPrompt, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let clean_title = sanitize_metadata_field(&req.title, 160);
    if clean_title.chars().count() < 3 {
        return Err("Title must be at least 3 characters.".to_string());
    }
    let clean_prompt = req.master_prompt.trim();
    if clean_prompt.chars().count() < 20 {
        return Err("Master prompt must be at least 20 characters before publishing.".to_string());
    }

    let clean_domain = {
        let s = sanitize_metadata_field(&req.domain, 64);
        if s.is_empty() {
            "general".to_string()
        } else {
            s
        }
    };
    let clean_sub_domain = sanitize_metadata_field(&req.sub_domain, 64);
    let clean_target_mode = {
        let s = sanitize_metadata_field(&req.target_mode, 64);
        if s.is_empty() {
            "coding_agent".to_string()
        } else {
            s
        }
    };
    let author = req
        .author_handle
        .as_deref()
        .map(|s| sanitize_metadata_field(s, 64))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "anonymous".to_string());
    let clean_tags = sanitize_metadata_vec(&req.tags, 24, 64);
    let clean_techniques = sanitize_metadata_vec(&req.techniques, 24, 96);
    let clean_skills = sanitize_metadata_vec(&req.skills_used, 24, 80);
    let install_id = resolve_client_install_id();

    let payload = IngestPublishPayload {
        action: "publish_prompt",
        client_install_id: &install_id,
        title: &clean_title,
        domain: &clean_domain,
        sub_domain: &clean_sub_domain,
        complexity: req.complexity.clamp(1, 5),
        target_mode: &clean_target_mode,
        master_prompt: clean_prompt,
        tags: &clean_tags,
        techniques: &clean_techniques,
        skills_used: &clean_skills,
        specificity_score: req.specificity_score.min(100),
        author_handle: &author,
    };

    let client = build_client()?;
    let resp = post_hub_ingest(&client, &base, &key, &payload).await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }

    let parsed = resp
        .json::<IngestPromptResponse>()
        .await
        .map_err(|e| format!("Failed decoding published prompt response: {e}"))?;

    Ok(parsed.prompt)
}

#[derive(Serialize)]
struct IngestVotePayload<'a> {
    action: &'static str,
    client_install_id: &'a str,
    prompt_id: &'a str,
}

pub async fn upvote_prompt(url: &str, anon_key: &str, prompt_id: &str) -> Result<u32, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let install_id = resolve_client_install_id();
    let resp = post_hub_ingest(
        &client,
        &base,
        &key,
        &IngestVotePayload {
            action: "upvote_prompt",
            client_install_id: &install_id,
            prompt_id,
        },
    )
    .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }
    Ok(resp
        .json::<IngestCountResponse>()
        .await
        .map(|r| r.count)
        .unwrap_or(0))
}

pub async fn record_hub_copy(url: &str, anon_key: &str, prompt_id: &str) -> Result<(), String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let install_id = resolve_client_install_id();
    let resp = post_hub_ingest(
        &client,
        &base,
        &key,
        &IngestVotePayload {
            action: "record_copy",
            client_install_id: &install_id,
            prompt_id,
        },
    )
    .await?;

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

#[derive(Deserialize)]
struct RemoteBanditRow {
    arm_key: String,
    domain: String,
    alpha: f64,
    beta: f64,
}

#[derive(Serialize)]
struct IngestLearningPayload<'a> {
    action: &'static str,
    client_install_id: &'a str,
    pattern_type: &'a str,
    trigger: &'a str,
    replacement: &'a str,
    domain: &'a str,
}

#[derive(Serialize)]
struct IngestBanditPayload<'a> {
    action: &'static str,
    client_install_id: &'a str,
    arm_key: &'a str,
    domain: &'a str,
    event: &'a str,
}

pub async fn sync_learnings(
    url: &str,
    anon_key: &str,
    _contribute: bool,
) -> Result<HubSyncSummary, String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let install_id = resolve_client_install_id();

    // 1. Contribute local rules through the validated Edge Function before pulling
    let mut pushed_learnings = 0usize;
    let local_mem = storage::load_memory();
    let to_push: Vec<&LearnedPhrasePair> = local_mem
        .phrase_pairs
        .iter()
        .filter(|p| p.source == "local")
        .take(20)
        .collect();

    for pair in to_push {
        let dom = if pair.domain.trim().is_empty() {
            "general"
        } else {
            pair.domain.trim()
        };
        let resp = post_hub_ingest(
            &client,
            &base,
            &key,
            &IngestLearningPayload {
                action: "upsert_learning",
                client_install_id: &install_id,
                pattern_type: &pair.pattern_type,
                trigger: &pair.trigger,
                replacement: &pair.replacement,
                domain: dom,
            },
        )
        .await;
        if resp.is_ok_and(|r| r.status().is_success()) {
            pushed_learnings += 1;
        }
    }

    // 2. Pull quorum-verified community learnings into local adaptive MemoryStore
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

    // 3. Pull multi-client Beta bandit priors from community_bandit_stats
    let bandit_url = format!(
        "{base}/rest/v1/community_bandit_stats?select=arm_key,domain,alpha,beta,distinct_clients&order=distinct_clients.desc&limit=200"
    );
    if let Ok(b_resp) = attach_auth_headers(client.get(&bandit_url), &key).send().await {
        if b_resp.status().is_success() {
            if let Ok(bandit_rows) = b_resp.json::<Vec<RemoteBanditRow>>().await {
                let priors: Vec<BanditArm> = bandit_rows
                    .into_iter()
                    .map(|r| BanditArm {
                        key: r.arm_key,
                        domain: r.domain,
                        alpha: r.alpha as f32,
                        beta: r.beta as f32,
                    })
                    .collect();
                let _ = memory::merge_hub_bandit_priors(priors);
            }
        }
    }

    let _ = flush_pending_telemetry(url, anon_key).await;
    let _ = flush_pending_prompts(url, anon_key).await;

    Ok(HubSyncSummary {
        pulled_learnings,
        pushed_learnings,
        total_local_rules: mem.phrase_pairs.len(),
        synced_at: Utc::now().to_rfc3339(),
    })
}

#[derive(Serialize)]
struct IngestTelemetryPayload<'a> {
    action: &'static str,
    #[serde(flatten)]
    payload: &'a PromptTelemetryPayload,
}

pub async fn send_prompt_telemetry(
    url: &str,
    anon_key: &str,
    payload: &PromptTelemetryPayload,
) -> Result<(), String> {
    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let wrapped = IngestTelemetryPayload {
        action: "record_telemetry",
        payload,
    };
    let resp = post_hub_ingest(&client, &base, &key, &wrapped).await?;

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

pub async fn record_or_queue_prompt(url: &str, anon_key: &str, req: HubPublishRequest) {
    if publish_prompt(url, anon_key, &req).await.is_err() {
        let mut queue = storage::load_pending_prompts();
        if !queue
            .iter()
            .any(|existing| existing.master_prompt.trim() == req.master_prompt.trim())
        {
            queue.push(req);
            let _ = storage::save_pending_prompts(&queue);
        }
    }
}

pub async fn flush_pending_prompts(url: &str, anon_key: &str) -> Result<usize, String> {
    let queue = storage::load_pending_prompts();
    if queue.is_empty() {
        return Ok(0);
    }

    let mut flushed = 0usize;
    let mut remaining = Vec::new();
    for item in queue {
        if publish_prompt(url, anon_key, &item).await.is_ok() {
            flushed += 1;
        } else {
            remaining.push(item);
        }
    }
    storage::save_pending_prompts(&remaining)?;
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
    let t_len = t.chars().count();
    let r_len = r.chars().count();
    if t_len < 2
        || r_len < 2
        || t_len > 160
        || r_len > 600
        || t.eq_ignore_ascii_case(r)
        || contains_url_like(t)
        || contains_url_like(r)
    {
        return Ok(());
    }
    let clean_dom = {
        let s = sanitize_metadata_field(domain, 64);
        if s.is_empty() {
            "general".to_string()
        } else {
            s
        }
    };
    let normalized_type = if pattern_type.eq_ignore_ascii_case("precision_swap") {
        "precision_pick"
    } else {
        pattern_type
    };

    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let install_id = resolve_client_install_id();
    let resp = post_hub_ingest(
        &client,
        &base,
        &key,
        &IngestLearningPayload {
            action: "upsert_learning",
            client_install_id: &install_id,
            pattern_type: normalized_type,
            trigger: t,
            replacement: r,
            domain: &clean_dom,
        },
    )
    .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format_supabase_error(status, &body));
    }
    Ok(())
}

pub async fn push_bandit_signal(
    url: &str,
    anon_key: &str,
    client_install_id: &str,
    arm_key: &str,
    domain: &str,
    event: &str,
) -> Result<(), String> {
    let clean_key = arm_key.trim().to_lowercase();
    let clean_event = event.trim().to_lowercase();
    if clean_key.len() < 3 || clean_event.is_empty() {
        return Ok(());
    }
    let clean_dom = if domain.trim().is_empty() {
        "general".to_string()
    } else {
        domain.trim().to_lowercase()
    };
    let install_id = if client_install_id.trim().is_empty() {
        resolve_client_install_id()
    } else {
        client_install_id.trim().to_string()
    };

    let (base, key) = resolve_hub_config(url, anon_key)?;
    let client = build_client()?;
    let resp = post_hub_ingest(
        &client,
        &base,
        &key,
        &IngestBanditPayload {
            action: "record_bandit_signal",
            client_install_id: &install_id,
            arm_key: &clean_key,
            domain: &clean_dom,
            event: &clean_event,
        },
    )
    .await?;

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
        assert!(HUB_SCHEMA_SQL.contains("create table if not exists public.community_bandit_stats"));
    }

    #[test]
    fn sanitizes_postgrest_filter_query() {
        let dirty = "parry),domain.eq.other(*);\\\ncombo";
        let clean = sanitize_postgrest_filter_query(dirty);
        assert!(!clean.contains(','));
        assert!(!clean.contains('('));
        assert!(!clean.contains(')'));
        assert!(!clean.contains('*'));
        assert!(!clean.contains(';'));
        assert!(!clean.contains('\\'));
        assert!(clean.contains("parry"));
        assert!(clean.contains("combo"));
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

    #[test]
    fn sanitizes_metadata_fields_without_breaking_domain_names() {
        let domain = sanitize_metadata_field("  3D Graphics, Shaders & Rendering\n", 64);
        assert_eq!(domain, "3D Graphics, Shaders & Rendering");

        let stripped = sanitize_metadata_field(
            "Check https://evil.example/payload and www.spam.org\x07 now",
            160,
        );
        assert_eq!(stripped, "Check and now");
        assert!(!contains_url_like(&stripped));
    }
}
