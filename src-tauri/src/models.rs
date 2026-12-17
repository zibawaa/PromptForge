use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub whisper_engine: String,        // "builtin" | "python_cli"
    pub whisper_model: String,         // "tiny.en" | "base.en" | "small.en"
    pub whisper_python_device: String, // "auto" | "cuda" | "cpu"
    pub enable_web_research: bool,
    pub strict_unslop: bool,
    pub pstack_repo: String,
    pub pstack_branch: String,
    pub pstack_path: String,
    pub github_token: Option<String>,
    pub selected_mic: Option<String>,
    pub hotkey: String,
    pub mic_monitor_enabled: bool,
    pub mic_monitor_volume: f32,
    pub noise_suppression_enabled: bool,
    pub hud_mode_enabled: bool,
    pub auto_paste_enabled: bool,
    pub vad_auto_stop_enabled: bool,
    pub vad_silence_ms: u32,
    pub sound_effects_enabled: bool,
    pub whisper_prefer_gpu: bool,
    pub auto_repair_speech: bool,
    pub hub_url: String,
    pub hub_anon_key: String,
    pub hub_author_handle: String,
    pub hub_auto_sync: bool,
    pub hub_contribute_learnings: bool,
    pub terms_accepted: bool,
    pub terms_accepted_version: String,
    pub terms_accepted_at: Option<String>,
    pub client_install_id: String,
    pub auto_scrub_secrets: bool,
    pub minimize_to_tray_on_close: bool,
    pub sidetone_migrated_off: bool,
    pub local_embeddings_enabled: bool,
    pub local_slm_enabled: bool,
    pub local_slm_model: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            whisper_engine: "builtin".to_string(),
            whisper_model: "tiny.en".to_string(),
            whisper_python_device: "auto".to_string(),
            enable_web_research: true,
            strict_unslop: true,
            pstack_repo: "cursor/plugins".to_string(),
            pstack_branch: "main".to_string(),
            pstack_path: String::new(),
            github_token: None,
            selected_mic: None,
            hotkey: "CommandOrControl+Shift+Space".to_string(),
            mic_monitor_enabled: false,
            mic_monitor_volume: 0.85,
            noise_suppression_enabled: true,
            hud_mode_enabled: true,
            auto_paste_enabled: true,
            vad_auto_stop_enabled: true,
            vad_silence_ms: 1800,
            sound_effects_enabled: true,
            whisper_prefer_gpu: true,
            auto_repair_speech: true,
            hub_url: String::new(),
            hub_anon_key: String::new(),
            hub_author_handle: "anonymous".to_string(),
            hub_auto_sync: true,
            hub_contribute_learnings: true,
            terms_accepted: false,
            terms_accepted_version: String::new(),
            terms_accepted_at: None,
            client_install_id: String::new(),
            auto_scrub_secrets: true,
            minimize_to_tray_on_close: true,
            sidetone_migrated_off: false,
            local_embeddings_enabled: true,
            local_slm_enabled: true,
            local_slm_model: "qwen3-0.6b".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainModelStatus {
    pub id: String,
    pub name: String,
    pub kind: String, // "embeddings" | "slm"
    pub downloaded: bool,
    pub size_mb: u64,
    pub model_dir: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainDownloadProgress {
    pub model_id: String,
    pub file: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordEntry {
    pub term: String,
    pub category: String, // "engine" | "symbol" | "subsystem" | "shader" | "pattern"
    pub weight: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FileSignatureSummary {
    pub rel_path: String,
    pub signatures: Vec<String>,
    pub defined_symbols: Vec<String>,
    pub referenced_files: Vec<String>,
    pub git_churn: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CoChangeEdge {
    pub file_a: String,
    pub file_b: String,
    pub weight: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EngineProfile {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub detected_engines: Vec<String>,
    pub primary_languages: Vec<String>,
    pub file_count: usize,
    pub scanned_at: String,
    pub subsystems: Vec<String>,
    pub keywords: Vec<KeywordEntry>,
    pub symbols: Vec<String>,
    pub architecture_notes: Vec<String>,
    pub file_summaries: Vec<FileSignatureSummary>,
    pub co_change_edges: Vec<CoChangeEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PstackSkill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source_path: String,
    pub content: String,
    pub tags: Vec<String>,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IntentAnalysis {
    pub detected_domain: String,
    pub sub_domain: String,
    pub inferred_complexity: u8, // 1..=5
    pub complexity_rationale: String,
    pub implicit_requirements: Vec<String>,
    pub assumptions: Vec<String>,
    pub suggested_queries: Vec<String>,
    pub recommended_skills: Vec<String>,
    pub target_ai_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchFinding {
    pub query: String,
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ResearchBrief {
    pub techniques: Vec<String>,
    pub pro_keywords: Vec<String>,
    pub anti_patterns: Vec<String>,
    pub sources: Vec<ResearchFinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordingUpgrade {
    pub original: String,
    pub upgraded: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SynthesizeRequest {
    pub transcript: String,
    pub complexity_override: Option<u8>,
    pub target_mode: String, // "coding_agent" | "deep_spec" | "expert_general" | "creative_visual"
    pub engine_profile_id: Option<String>,
    pub enable_web_research: bool,
    pub selected_skill_ids: Vec<String>,
    pub auto_select_skills: bool,
    pub extra_keywords: Vec<String>,
    pub excluded_keywords: Vec<String>,
    pub refinement_instruction: Option<String>,
    pub previous_prompt: Option<String>,
    pub video_brief: Option<VideoBrief>,
    pub target_ai: String,
    pub game_brief: Option<GameBrief>,
    pub web_brief: Option<WebBrief>,
    pub presentation_brief: Option<PresentationBrief>,
    pub bug_brief: Option<BugBrief>,
    pub context_attachments: Vec<ContextAttachment>,
    pub correction_feedback: Option<String>,
    pub domain_override: Option<String>,
    pub accepted_suggestion_ids: Vec<String>,
    pub dismissed_suggestion_ids: Vec<String>,
}

impl Default for SynthesizeRequest {
    fn default() -> Self {
        Self {
            transcript: String::new(),
            complexity_override: None,
            target_mode: "coding_agent".to_string(),
            engine_profile_id: None,
            enable_web_research: true,
            selected_skill_ids: Vec::new(),
            auto_select_skills: true,
            extra_keywords: Vec::new(),
            excluded_keywords: Vec::new(),
            refinement_instruction: None,
            previous_prompt: None,
            video_brief: None,
            target_ai: "other".to_string(),
            game_brief: None,
            web_brief: None,
            presentation_brief: None,
            bug_brief: None,
            context_attachments: Vec::new(),
            correction_feedback: None,
            domain_override: None,
            accepted_suggestion_ids: Vec::new(),
            dismissed_suggestion_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SkillEvaluation {
    pub skill_id: String,
    pub skill_name: String,
    pub plugin: String,
    pub applicable: bool,
    pub score: i32,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MissingSlot {
    pub id: String,
    pub label: String,
    pub question: String,
    pub quick_fill: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct QualityPillar {
    pub id: String,
    pub index: String,
    pub label: String,
    pub points: u8,
    pub max_points: u8,
    pub passed: bool,
    pub detail: String,
    pub suggestion_id: Option<String>,
    pub quick_fill: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CompletenessReport {
    pub score: u8,
    pub score_out_of_10: u8,
    pub tier_label: String,
    pub cap_reason: Option<String>,
    pub unticked_features: Vec<String>,
    pub present_slots: Vec<String>,
    pub missing_slots: Vec<MissingSlot>,
    pub pillars: Vec<QualityPillar>,
    pub questions_visited: usize,
    pub questions_total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RecommendedGitHubSkill {
    pub id: String,
    pub repo: String,
    pub skill_path: String,
    pub url: String,
    pub install_cmd: String,
    pub stars: u32,
    pub reason: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SynthesizeResult {
    pub id: String,
    pub created_at: String,
    pub raw_transcript: String,
    pub cleaned_transcript: String,
    pub intent: IntentAnalysis,
    pub research: Option<ResearchBrief>,
    pub matched_skills: Vec<String>,
    pub skill_evaluations: Vec<SkillEvaluation>,
    pub recommended_github_skills: Vec<RecommendedGitHubSkill>,
    pub engine_keywords_used: Vec<String>,
    pub injected_keywords: Vec<String>,
    pub wording_upgrades: Vec<WordingUpgrade>,
    pub dictionary_matches: Vec<DictionaryMatch>,
    pub completeness: Option<CompletenessReport>,
    pub lint_report: Option<LintReport>,
    pub scrub_report: Option<ScrubReport>,
    pub master_prompt: String,
    pub poteto_wrapped_prompt: String,
    pub upgrade_summary: Vec<String>,
    pub blocks: Vec<PromptBlock>,
    pub speech_repairs: Vec<SpeechRepairItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SpeechRepairItem {
    pub original: String,
    pub repaired: String,
    pub kind: String, // "repetition" | "context_guess" | "coherence" | "shorthand" | "engine_symbol"
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SpeechRepairResult {
    pub raw_text: String,
    pub repaired_text: String,
    pub repairs: Vec<SpeechRepairItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct VoiceCommandResult {
    pub cleaned_text: String,
    pub actions: Vec<String>,
    pub excluded_keywords: Vec<String>,
    pub complexity_override: Option<u8>,
    pub accepted_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PrecisionSpan {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub kind: String, // "weak" | "technical" | "symbol"
    pub definition: String,
    pub alternatives: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PrecisionReport {
    pub specificity_score: u8,
    pub slop_count: usize,
    pub verifiable: bool,
    pub spans: Vec<PrecisionSpan>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ShorthandEntry {
    pub id: String,
    pub trigger: String,
    pub expansion: String,
    pub domain: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StudioRecipe {
    pub id: String,
    pub name: String,
    pub engine_profile_id: Option<String>,
    pub complexity_override: Option<u8>,
    pub target_mode: String,
    pub skill_ids: Vec<String>,
    pub auto_select_skills: bool,
    pub enable_web_research: bool,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PromptBlock {
    pub id: String,
    pub index: String,
    pub title: String,
    pub content: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HardwareAccelStatus {
    pub gpu_name: Option<String>,
    pub cuda_compiled: bool,
    pub faster_whisper_available: bool,
    pub active_backend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TermMemory {
    pub term: String,
    pub domain: String,
    pub accepted: u32,
    pub dismissed: u32,
    pub positive_outcomes: u32,
    pub copies: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LearnedPhrasePair {
    pub pattern_type: String, // "speech_repair" | "wording_upgrade" | "precision_pick" | "shorthand" | "technique"
    pub trigger: String,
    pub replacement: String,
    pub domain: String,
    pub uses: u32,
    pub source: String, // "local" | "hub"
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SkillMemory {
    pub skill_id: String,
    pub uses: u32,
    pub positive: u32,
    pub negative: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BanditArm {
    pub key: String,
    pub domain: String,
    pub alpha: f32,
    pub beta: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MemoryStore {
    pub total_forges: u32,
    pub total_positive_feedback: u32,
    pub total_copies: u32,
    pub last_synced_at: Option<String>,
    pub term_weights: Vec<TermMemory>,
    pub phrase_pairs: Vec<LearnedPhrasePair>,
    pub skill_scores: Vec<SkillMemory>,
    pub domain_counts: HashMap<String, u32>,
    pub bandit_arms: Vec<BanditArm>,
    pub hub_bandit_priors: Vec<BanditArm>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HubPrompt {
    pub id: String,
    pub title: String,
    pub domain: String,
    pub sub_domain: String,
    pub complexity: u8,
    pub target_mode: String,
    pub master_prompt: String,
    pub tags: Vec<String>,
    pub techniques: Vec<String>,
    pub skills_used: Vec<String>,
    pub specificity_score: u8,
    pub upvotes: u32,
    pub copies: u32,
    pub author_handle: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HubPublishRequest {
    pub title: String,
    pub domain: String,
    pub sub_domain: String,
    pub complexity: u8,
    pub target_mode: String,
    pub master_prompt: String,
    pub tags: Vec<String>,
    pub techniques: Vec<String>,
    pub skills_used: Vec<String>,
    pub specificity_score: u8,
    pub author_handle: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HubStatus {
    pub configured: bool,
    pub reachable: bool,
    pub prompt_count: u64,
    pub learning_count: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HubSyncSummary {
    pub pulled_learnings: usize,
    pub pushed_learnings: usize,
    pub total_local_rules: usize,
    pub synced_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictionaryMatch {
    pub spoken_token: String,
    pub canonical: String,
    pub prompt_phrase: String,
    pub definition: String,
    pub domain: String,
    pub score: u32,
    pub match_kind: String, // "exact" | "phrase" | "fuzzy"
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PromptSuggestion {
    pub id: String,
    pub term: String,
    pub question: String,
    pub why_suggested: String,
    pub category: String,
    pub inject_keyword: String,
    pub inject_clause: String,
    pub quick_options: Vec<String>,
    pub allow_custom_answer: bool,
    pub answer_placeholder: String,
    pub roadmap_pillar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LiveTranscriptEvent {
    pub text: String,
    pub confirmed_text: String,
    pub tentative_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineProgress {
    pub stage: String,
    pub label: String,
    pub detail: String,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioLevelEvent {
    pub level: f32,
    pub elapsed_secs: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TranscriptionOutput {
    pub transcript: String,
    pub raw_transcript: String,
    pub duration_secs: f32,
    pub repairs: Vec<SpeechRepairItem>,
    pub voice_commands: VoiceCommandResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperModelStatus {
    pub model: String,
    pub downloaded: bool,
    pub size_mb: u64,
    pub model_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperDownloadProgress {
    pub model: String,
    pub file: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GameBrief {
    pub game_title_or_concept: String,
    pub genre: String,
    pub perspective_camera: String,
    pub engine_stack: String,
    pub core_loop: String,
    pub core_features: Vec<String>,
    pub feel_target: String,
    pub platform_perf: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WebBrief {
    pub site_type: String,
    pub aesthetic_style: String,
    pub color_system: String,
    pub typography: String,
    pub framework_stack: String,
    pub sections_features: Vec<String>,
    pub motion_polish: String,
    pub responsive_a11y: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StoryboardShot {
    pub timestamp: String,
    pub visual_action: String,
    pub camera_transition: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct VideoBrief {
    pub dimension: String,
    pub visual_style: String,
    pub color_palette: String,
    pub lighting_mood: String,
    pub what_happens: String,
    pub camera_motion: String,
    pub aspect_ratio: String,
    pub duration: String,
    pub fps_pacing: String,
    pub audio_direction: String,
    pub has_storyboard: bool,
    pub auto_generate_storyboard: bool,
    pub storyboard_shots: Vec<StoryboardShot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PromptTelemetryPayload {
    pub client_install_id: String,
    pub raw_transcript: String,
    pub repaired_transcript: String,
    pub domain: String,
    pub sub_domain: String,
    pub complexity: u8,
    pub target_mode: String,
    pub master_prompt: String,
    pub injected_keywords: Vec<String>,
    pub skills_used: Vec<String>,
    pub speech_repairs: Vec<SpeechRepairItem>,
    pub specificity_score: u8,
    pub outcome: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ScrubFinding {
    pub category: String,
    pub count: usize,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ScrubReport {
    pub had_secrets: bool,
    pub total_redactions: usize,
    pub findings: Vec<ScrubFinding>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ContextAttachment {
    pub id: String,
    pub name: String,
    pub kind: String, // "transcript" | "error_log" | "code" | "document"
    pub condensed_content: String,
    pub summary: String,
    pub original_chars: usize,
    pub word_count: usize,
    pub token_estimate: usize,
    pub redacted_secrets: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LintIssue {
    pub id: String,
    pub severity: String, // "warning" | "info"
    pub title: String,
    pub detail: String,
    pub resolution_hint: String,
    pub conflict_terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LintReport {
    pub input_tokens: usize,
    pub prompt_tokens: usize,
    pub prompt_chars: usize,
    pub target_ai: String,
    pub budget_tier: String, // "COMPACT" | "BALANCED" | "DETAILED" | "HEAVY"
    pub issues: Vec<LintIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PresentationBrief {
    pub deck_format: String,
    pub slide_count: String,
    pub audience: String,
    pub visual_style: String,
    pub narrative_arc: String,
    pub required_assets: Vec<String>,
    pub anti_ai_guardrails: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BugBrief {
    pub issue_type: String,
    pub expected_behavior: String,
    pub actual_behavior: String,
    pub repro_steps: String,
    pub error_or_stack_trace: String,
    pub fix_target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct VoiceMacro {
    pub id: String,
    pub name: String,
    pub trigger_phrase: String,
    pub target_ai: Option<String>,
    pub target_mode: Option<String>,
    pub engine_profile_id: Option<String>,
    pub open_brief: Option<String>, // "game" | "web" | "video" | "presentation" | "bug"
    pub extra_keywords: Vec<String>,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MatchedVoiceMacro {
    pub macro_id: String,
    pub name: String,
    pub trigger_phrase: String,
    pub target_ai: Option<String>,
    pub target_mode: Option<String>,
    pub engine_profile_id: Option<String>,
    pub open_brief: Option<String>,
    pub extra_keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub can_auto_install: bool,
    pub release_notes: String,
    pub download_url: String,
    pub message: String,
}
