use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use regex::Regex;
use scraper::{Html, Selector};
use tokio::task::JoinSet;

use crate::models::{ResearchBrief, ResearchFinding};

pub async fn run_web_research(queries: &[String]) -> Result<Vec<ResearchFinding>, String> {
    let unique_queries: Vec<String> = {
        let mut seen = HashSet::new();
        queries
            .iter()
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty() && seen.insert(q.to_lowercase()))
            .take(3)
            .collect()
    };

    if unique_queries.is_empty() {
        return Ok(Vec::new());
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(14))
        .build()
        .map_err(|e| format!("Failed creating search HTTP client: {e}"))?;

    let mut join_set = JoinSet::new();
    for query in unique_queries {
        let cli = client.clone();
        join_set.spawn(async move { search_duckduckgo(&cli, &query).await });
    }

    let mut findings = Vec::new();
    let mut seen_urls = HashSet::new();
    let mut last_err: Option<String> = None;

    while let Some(joined) = join_set.join_next().await {
        match joined {
            Ok(Ok(batch)) => {
                for item in batch {
                    let norm_url = item.url.trim().trim_end_matches('/').to_lowercase();
                    if !norm_url.is_empty() && seen_urls.insert(norm_url) {
                        findings.push(item);
                    }
                }
            }
            Ok(Err(e)) => {
                last_err = Some(e);
            }
            Err(e) => {
                last_err = Some(format!("Search task panic: {e}"));
            }
        }
    }

    findings.truncate(10);
    if findings.is_empty() {
        if let Some(err) = last_err {
            return Err(err);
        }
    }
    Ok(findings)
}

async fn search_duckduckgo(
    client: &reqwest::Client,
    query: &str,
) -> Result<Vec<ResearchFinding>, String> {
    let url = format!(
        "https://html.duckduckgo.com/html/?q={}",
        urlencoding::encode(query)
    );
    let resp = client
        .get(&url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36",
        )
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|e| format!("DuckDuckGo search request failed: {e}"))?;

    let status = resp.status();
    let html = resp
        .text()
        .await
        .map_err(|e| format!("DuckDuckGo read error: {e}"))?;
    if !status.is_success() {
        return Err(format!("DuckDuckGo returned status {status}"));
    }

    Ok(parse_ddg_html(&html, query))
}

pub fn parse_ddg_html(html: &str, query: &str) -> Vec<ResearchFinding> {
    let document = Html::parse_document(html);
    let Ok(result_sel) = Selector::parse(".result") else {
        return Vec::new();
    };
    let Ok(title_sel) = Selector::parse("a.result__a") else {
        return Vec::new();
    };
    let Ok(snippet_sel) = Selector::parse(".result__snippet") else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for block in document.select(&result_sel) {
        let Some(link_el) = block.select(&title_sel).next() else {
            continue;
        };
        let title = link_el.text().collect::<Vec<_>>().join(" ").trim().to_string();
        let raw_href = link_el.value().attr("href").unwrap_or("").trim();
        let url = unwrap_ddg_redirect(raw_href);

        let snippet = block
            .select(&snippet_sel)
            .next()
            .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
            .unwrap_or_default();

        if !title.is_empty() && !url.is_empty() && url.starts_with("http") {
            out.push(ResearchFinding {
                query: query.to_string(),
                title,
                url,
                snippet,
            });
        }
        if out.len() >= 4 {
            break;
        }
    }
    out
}

fn unwrap_ddg_redirect(href: &str) -> String {
    if let Some(pos) = href.find("uddg=") {
        let after = &href[pos + 5..];
        let encoded = after.split('&').next().unwrap_or(after);
        if let Ok(decoded) = urlencoding::decode(encoded) {
            return decoded.into_owned();
        }
    }
    if href.starts_with("//") {
        return format!("https:{href}");
    }
    href.to_string()
}

fn acronym_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Z][A-Z0-9]{1,6})\b").unwrap())
}

fn hyphen_term_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([a-zA-Z]{3,}-[a-zA-Z]{3,}(?:-[a-zA-Z]{2,})?)\b").unwrap())
}

fn camel_term_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Z][a-z0-9]+[A-Z][A-Za-z0-9]{2,32})\b").unwrap())
}

/// Pure-Rust deterministic keyword & technique miner over live web research snippets (zero LLM).
pub fn extract_research_brief(
    findings: &[ResearchFinding],
    domain_terms: &[&str],
) -> ResearchBrief {
    let stopwords: HashSet<&str> = [
        "the", "and", "for", "with", "that", "this", "from", "into", "your", "when", "what",
        "where", "which", "have", "been", "more", "than", "also", "such", "some", "most", "many",
        "best", "practices", "guide", "how", "tutorial", "overview", "learn", "about", "there",
        "their", "they", "will", "would", "could", "should", "make", "made", "using", "used",
        "only", "over", "each", "very", "just", "here", "does", "much", "into", "through",
    ]
    .into_iter()
    .collect();

    let ignored_acronyms: HashSet<&str> = ["HTML", "HTTP", "HTTPS", "URL", "FAQ", "PDF", "USA", "CEO", "THE", "AND", "FOR"]
        .into_iter()
        .collect();

    let domain_hint_set: HashSet<String> = domain_terms
        .iter()
        .flat_map(|t| t.split_whitespace())
        .map(|w| w.to_lowercase())
        .collect();

    let mut term_scores: HashMap<String, u32> = HashMap::new();
    let mut techniques: Vec<String> = Vec::new();
    let mut anti_patterns: Vec<String> = Vec::new();
    let mut seen_sentences: HashSet<String> = HashSet::new();

    let action_verbs = [
        "use ", "avoid ", "separate ", "batch ", "snap ", "clamp ", "predict ", "interpolate ",
        "decouple ", "profile ", "buffer ", "sync ", "preallocate ", "ensure ", "prevent ",
        "reduce ", "eliminate ", "minimize ", "apply ", "store ", "track ", "replay ",
    ];
    let warning_cues = [
        "avoid ", "never ", "pitfall", "causes ", "shimmer", "drift", "stall", "leak",
        "desync", "rubberband", "bottleneck", "overhead", "jitter",
    ];

    for finding in findings {
        let combined = format!("{}. {}", finding.title, finding.snippet);

        for cap in acronym_regex().captures_iter(&combined) {
            if let Some(m) = cap.get(1) {
                let acr = m.as_str();
                if !ignored_acronyms.contains(acr) {
                    *term_scores.entry(acr.to_string()).or_insert(0) += 6;
                }
            }
        }

        for cap in hyphen_term_regex().captures_iter(&combined) {
            if let Some(m) = cap.get(1) {
                let phrase = m.as_str().to_lowercase();
                if !phrase.starts_with("http") {
                    *term_scores.entry(phrase).or_insert(0) += 7;
                }
            }
        }

        for cap in camel_term_regex().captures_iter(&combined) {
            if let Some(m) = cap.get(1) {
                *term_scores.entry(m.as_str().to_string()).or_insert(0) += 6;
            }
        }

        // Extract meaningful bigrams from words
        let words: Vec<String> = combined
            .split(|c: char| !c.is_alphanumeric() && c != '-')
            .map(|w| w.trim().to_lowercase())
            .filter(|w| w.len() >= 3 && !stopwords.contains(w.as_str()))
            .collect();

        for win in words.windows(2) {
            let bigram = format!("{} {}", win[0], win[1]);
            let mut bonus = 3u32;
            if domain_hint_set.contains(&win[0]) || domain_hint_set.contains(&win[1]) {
                bonus += 4;
            }
            *term_scores.entry(bigram).or_insert(0) += bonus;
        }

        // Extract crisp actionable / warning sentences from snippet
        for sent in finding.snippet.split(['.', ';', '\n']) {
            let clean_sent = sent.trim();
            if clean_sent.len() < 28 || clean_sent.len() > 220 {
                continue;
            }
            let lower_sent = clean_sent.to_lowercase();
            let norm_key: String = lower_sent.chars().take(60).collect();
            if !seen_sentences.insert(norm_key) {
                continue;
            }

            if warning_cues.iter().any(|&w| lower_sent.contains(w)) && anti_patterns.len() < 4 {
                anti_patterns.push(clean_sent.to_string());
            } else if action_verbs.iter().any(|&v| lower_sent.contains(v)) && techniques.len() < 6 {
                techniques.push(clean_sent.to_string());
            }
        }
    }

    let mut ranked_terms: Vec<(String, u32)> = term_scores
        .into_iter()
        .filter(|(term, score)| *score >= 6 || term.contains('-'))
        .collect();
    ranked_terms.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let pro_keywords: Vec<String> = ranked_terms
        .into_iter()
        .take(14)
        .map(|(t, _)| t)
        .collect();

    ResearchBrief {
        techniques,
        pro_keywords,
        anti_patterns,
        sources: findings.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ddg_html_and_unwraps_uddg_redirects() {
        let fixture = r#"
        <html><body>
          <div class="result results_links">
            <h2 class="result__title">
              <a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fdev.epicgames.com%2Fdocumentation%2Funreal-engine%2Fgameplay-ability-system&amp;rut=abc">Gameplay Ability System in Unreal Engine</a>
            </h2>
            <a class="result__snippet">Use GameplayAbilities, AttributeSets, and GameplayTags for deterministic combat prediction.</a>
          </div>
          <div class="result results_links">
            <h2 class="result__title">
              <a class="result__a" href="https://iquilezles.org/articles/distfunctions/">Signed Distance Functions</a>
            </h2>
            <a class="result__snippet">Analytical SDF primitives and smooth-min blending for real-time shaders.</a>
          </div>
        </body></html>
        "#;

        let parsed = parse_ddg_html(fixture, "unreal combat architecture");
        assert_eq!(parsed.len(), 2);
        assert_eq!(
            parsed[0].url,
            "https://dev.epicgames.com/documentation/unreal-engine/gameplay-ability-system"
        );
        assert!(parsed[0].title.contains("Gameplay Ability System"));
        assert!(parsed[0].snippet.contains("GameplayTags"));
        assert_eq!(parsed[1].url, "https://iquilezles.org/articles/distfunctions/");
    }

    #[test]
    fn extracts_statistical_keywords_and_techniques_without_llm() {
        let findings = vec![
            ResearchFinding {
                query: "combat parry".to_string(),
                title: "Responsive Melee Combat & Input Buffering (GDC)".to_string(),
                url: "https://example.com/1".to_string(),
                snippet: "Use fixed-timestep input-buffering queues and hitstop curves; avoid coupling parry windows to variable frame rates.".to_string(),
            },
            ResearchFinding {
                query: "combat parry".to_string(),
                title: "GameplayTags and Swept Hitboxes".to_string(),
                url: "https://example.com/2".to_string(),
                snippet: "Buffer player input across recovery frames and prevent shimmer or missed strikes via swept AABB traces.".to_string(),
            },
        ];

        let brief = extract_research_brief(&findings, &["combat", "parry", "hitstop"]);
        assert!(brief
            .pro_keywords
            .iter()
            .any(|k| k == "GDC" || k == "AABB" || k.contains("fixed-timestep") || k.contains("input-buffering")));
        assert!(!brief.techniques.is_empty());
        assert!(!brief.anti_patterns.is_empty());
    }
}
