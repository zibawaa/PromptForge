export type WhisperEngine = "builtin" | "faster_whisper_cuda" | "python_cli";
export type WhisperModelId = "tiny.en" | "base.en" | "small.en" | "large-v3-turbo";
export type TargetMode =
  | "coding_agent"
  | "deep_spec"
  | "expert_general"
  | "creative_visual"
  | "web_design"
  | "presentation"
  | "video_production";

export type TargetAi =
  | "claude"
  | "chatgpt"
  | "gemini"
  | "deepseek"
  | "kimi"
  | "video_ai"
  | "other";

export interface AppSettings {
  whisper_engine: WhisperEngine | string;
  whisper_model: WhisperModelId | string;
  whisper_python_device: string;
  enable_web_research: boolean;
  strict_unslop: boolean;
  pstack_repo: string;
  pstack_branch: string;
  pstack_path: string;
  github_token: string | null;
  selected_mic: string | null;
  hotkey: string;
  mic_monitor_enabled: boolean;
  mic_monitor_volume: number;
  noise_suppression_enabled: boolean;
  hud_mode_enabled: boolean;
  auto_paste_enabled: boolean;
  vad_auto_stop_enabled: boolean;
  vad_silence_ms: number;
  sound_effects_enabled: boolean;
  whisper_prefer_gpu: boolean;
  auto_repair_speech: boolean;
  hub_url: string;
  hub_anon_key: string;
  hub_author_handle: string;
  hub_auto_sync: boolean;
  hub_contribute_learnings: boolean;
  terms_accepted: boolean;
  terms_accepted_version: string;
  terms_accepted_at: string | null;
  client_install_id: string;
  auto_scrub_secrets: boolean;
  minimize_to_tray_on_close: boolean;
  local_embeddings_enabled: boolean;
  local_slm_enabled: boolean;
  local_slm_model: string;
}

export interface BrainModelStatus {
  id: string;
  name: string;
  kind: "embeddings" | "slm" | string;
  downloaded: boolean;
  size_mb: number;
  model_dir: string;
  active: boolean;
}

export interface BrainDownloadProgress {
  model_id: string;
  file: string;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
}

export interface KeywordEntry {
  term: string;
  category: string;
  weight: number;
}

export interface FileSignatureSummary {
  rel_path: string;
  signatures: string[];
  defined_symbols: string[];
  referenced_files: string[];
  git_churn: number;
}

export interface CoChangeEdge {
  file_a: string;
  file_b: string;
  weight: number;
}

export interface EngineProfile {
  id: string;
  name: string;
  root_path: string;
  detected_engines: string[];
  primary_languages: string[];
  file_count: number;
  scanned_at: string;
  subsystems: string[];
  keywords: KeywordEntry[];
  symbols: string[];
  architecture_notes: string[];
  file_summaries?: FileSignatureSummary[];
  co_change_edges?: CoChangeEdge[];
}

export interface PstackSkill {
  id: string;
  name: string;
  description: string;
  source_path: string;
  content: string;
  tags: string[];
  is_builtin: boolean;
}

export interface IntentAnalysis {
  detected_domain: string;
  sub_domain: string;
  inferred_complexity: number;
  complexity_rationale: string;
  implicit_requirements: string[];
  assumptions: string[];
  suggested_queries: string[];
  recommended_skills: string[];
  target_ai_type: string;
}

export interface ResearchFinding {
  query: string;
  title: string;
  url: string;
  snippet: string;
}

export interface ResearchBrief {
  techniques: string[];
  pro_keywords: string[];
  anti_patterns: string[];
  sources: ResearchFinding[];
}

export interface WordingUpgrade {
  original: string;
  upgraded: string;
  reason: string;
}

export interface DictionaryMatch {
  spoken_token: string;
  canonical: string;
  prompt_phrase: string;
  definition: string;
  domain: string;
  score: number;
  match_kind: string;
}

export interface PromptSuggestion {
  id: string;
  term: string;
  question: string;
  why_suggested: string;
  category: string;
  inject_keyword: string;
  inject_clause: string;
  quick_options?: string[];
  allow_custom_answer?: boolean;
  answer_placeholder?: string;
  roadmap_pillar?: string;
}

export interface LiveTranscriptEvent {
  text: string;
  confirmed_text?: string;
  tentative_text?: string;
}

export interface GameBrief {
  game_title_or_concept: string;
  genre: string;
  perspective_camera: string;
  engine_stack: string;
  core_loop: string;
  core_features: string[];
  feel_target: string;
  platform_perf: string;
}

export interface WebBrief {
  site_type: string;
  aesthetic_style: string;
  color_system: string;
  typography: string;
  framework_stack: string;
  sections_features: string[];
  motion_polish: string;
  responsive_a11y: string;
}

export interface StoryboardShot {
  timestamp: string;
  visual_action: string;
  camera_transition: string;
}

export interface VideoBrief {
  dimension: string;
  visual_style: string;
  color_palette: string;
  lighting_mood: string;
  what_happens: string;
  camera_motion: string;
  aspect_ratio: string;
  duration: string;
  fps_pacing: string;
  audio_direction: string;
  has_storyboard: boolean;
  auto_generate_storyboard: boolean;
  storyboard_shots: StoryboardShot[];
}

export interface SynthesizeRequest {
  transcript: string;
  complexity_override: number | null;
  target_mode: TargetMode | string;
  engine_profile_id: string | null;
  enable_web_research: boolean;
  selected_skill_ids: string[];
  auto_select_skills: boolean;
  extra_keywords: string[];
  excluded_keywords: string[];
  refinement_instruction: string | null;
  previous_prompt: string | null;
  video_brief?: VideoBrief | null;
  target_ai?: TargetAi | string;
  game_brief?: GameBrief | null;
  web_brief?: WebBrief | null;
  presentation_brief?: PresentationBrief | null;
  bug_brief?: BugBrief | null;
  context_attachments?: ContextAttachment[];
  correction_feedback?: string | null;
  domain_override?: string | null;
  accepted_suggestion_ids?: string[];
  dismissed_suggestion_ids?: string[];
}

export interface PromptBlock {
  id: string;
  index: string;
  title: string;
  content: string;
  enabled: boolean;
}

export interface SpeechRepairItem {
  original: string;
  repaired: string;
  kind: string;
  reason: string;
}

export interface SpeechRepairResult {
  raw_text: string;
  repaired_text: string;
  repairs: SpeechRepairItem[];
}

export interface VoiceCommandResult {
  cleaned_text: string;
  actions: string[];
  excluded_keywords: string[];
  complexity_override: number | null;
  accepted_terms: string[];
}

export interface PrecisionSpan {
  start: number;
  end: number;
  text: string;
  kind: "weak" | "technical" | "symbol" | string;
  definition: string;
  alternatives: string[];
}

export interface PrecisionReport {
  specificity_score: number;
  slop_count: number;
  verifiable: boolean;
  spans: PrecisionSpan[];
}

export interface ShorthandEntry {
  id: string;
  trigger: string;
  expansion: string;
  domain: string;
}

export interface StudioRecipe {
  id: string;
  name: string;
  engine_profile_id: string | null;
  complexity_override: number | null;
  target_mode: TargetMode | string;
  skill_ids: string[];
  auto_select_skills: boolean;
  enable_web_research: boolean;
  is_builtin: boolean;
}

export interface HardwareAccelStatus {
  gpu_name: string | null;
  cuda_compiled: boolean;
  faster_whisper_available: boolean;
  active_backend: string;
}

export interface TermMemory {
  term: string;
  domain: string;
  accepted: number;
  dismissed: number;
  positive_outcomes: number;
  copies: number;
}

export interface LearnedPhrasePair {
  pattern_type:
    | "speech_repair"
    | "wording_upgrade"
    | "precision_pick"
    | "shorthand"
    | "technique"
    | string;
  trigger: string;
  replacement: string;
  domain: string;
  uses: number;
  source: "local" | "hub" | string;
}

export interface SkillMemory {
  skill_id: string;
  uses: number;
  positive: number;
  negative: number;
}

export interface BanditArm {
  key: string;
  domain: string;
  alpha: number;
  beta: number;
}

export interface MemoryStore {
  total_forges: number;
  total_positive_feedback: number;
  total_copies: number;
  last_synced_at: string | null;
  term_weights: TermMemory[];
  phrase_pairs: LearnedPhrasePair[];
  skill_scores: SkillMemory[];
  domain_counts: Record<string, number>;
  bandit_arms?: BanditArm[];
}

export interface HubPrompt {
  id: string;
  title: string;
  domain: string;
  sub_domain: string;
  complexity: number;
  target_mode: string;
  master_prompt: string;
  tags: string[];
  techniques: string[];
  skills_used: string[];
  specificity_score: number;
  upvotes: number;
  copies: number;
  author_handle: string;
  created_at: string;
}

export interface HubPublishRequest {
  title: string;
  domain: string;
  sub_domain: string;
  complexity: number;
  target_mode: string;
  master_prompt: string;
  tags: string[];
  techniques: string[];
  skills_used: string[];
  specificity_score: number;
  author_handle?: string | null;
}

export interface HubStatus {
  configured: boolean;
  reachable: boolean;
  prompt_count: number;
  learning_count: number;
  message: string;
}

export interface HubSyncSummary {
  pulled_learnings: number;
  pushed_learnings: number;
  total_local_rules: number;
  synced_at: string;
}

export interface HudHandoffEvent {
  transcript: string;
  result: SynthesizeResult | null;
}

export interface SkillEvaluation {
  skill_id: string;
  skill_name: string;
  plugin: string;
  applicable: boolean;
  score: number;
  reason: string;
}

export interface MissingSlot {
  id: string;
  label: string;
  question: string;
  quick_fill: string;
}

export interface QualityPillar {
  id: string;
  index: string;
  label: string;
  points: number;
  max_points: number;
  passed: boolean;
  detail: string;
  suggestion_id: string | null;
  quick_fill: string;
}

export interface CompletenessReport {
  score: number;
  score_out_of_10?: number;
  tier_label?: string;
  cap_reason?: string | null;
  unticked_features?: string[];
  present_slots: string[];
  missing_slots: MissingSlot[];
  pillars?: QualityPillar[];
  questions_visited?: number;
  questions_total?: number;
}

export interface RecommendedGitHubSkill {
  id: string;
  repo: string;
  skill_path: string;
  url: string;
  install_cmd: string;
  stars: number;
  reason: string;
  summary: string;
}

export interface SynthesizeResult {
  id: string;
  created_at: string;
  raw_transcript: string;
  cleaned_transcript: string;
  intent: IntentAnalysis;
  research: ResearchBrief | null;
  matched_skills: string[];
  skill_evaluations?: SkillEvaluation[];
  recommended_github_skills?: RecommendedGitHubSkill[];
  engine_keywords_used: string[];
  injected_keywords: string[];
  wording_upgrades: WordingUpgrade[];
  dictionary_matches: DictionaryMatch[];
  completeness?: CompletenessReport | null;
  lint_report?: LintReport | null;
  scrub_report?: ScrubReport | null;
  master_prompt: string;
  poteto_wrapped_prompt: string;
  upgrade_summary: string[];
  blocks?: PromptBlock[];
  speech_repairs?: SpeechRepairItem[];
}

export interface PipelineProgress {
  stage: string;
  label: string;
  detail: string;
  percent: number;
}

export interface AudioLevelEvent {
  level: number;
  elapsed_secs: number;
}

export interface TranscriptionOutput {
  transcript: string;
  raw_transcript?: string;
  duration_secs: number;
  repairs?: SpeechRepairItem[];
  voice_commands?: VoiceCommandResult;
}

export interface WhisperModelStatus {
  model: string;
  downloaded: boolean;
  size_mb: number;
  model_dir: string;
}

export interface WhisperDownloadProgress {
  model: string;
  file: string;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
}

export interface ScrubFinding {
  category: string;
  count: number;
  preview: string;
}

export interface ScrubReport {
  had_secrets: boolean;
  total_redactions: number;
  findings: ScrubFinding[];
}

export interface ContextAttachment {
  id: string;
  name: string;
  kind: "transcript" | "error_log" | "code" | "document" | string;
  condensed_content: string;
  summary: string;
  original_chars: number;
  word_count: number;
  token_estimate: number;
  redacted_secrets: number;
}

export interface LintIssue {
  id: string;
  severity: "warning" | "info" | string;
  title: string;
  detail: string;
  resolution_hint: string;
  conflict_terms: string[];
}

export interface LintReport {
  input_tokens: number;
  prompt_tokens: number;
  prompt_chars: number;
  target_ai: string;
  budget_tier: "COMPACT" | "BALANCED" | "DETAILED" | "HEAVY" | string;
  issues: LintIssue[];
}

export interface PresentationBrief {
  deck_format: string;
  slide_count: string;
  audience: string;
  visual_style: string;
  narrative_arc: string;
  required_assets: string[];
  anti_ai_guardrails: string;
}

export interface BugBrief {
  issue_type: string;
  expected_behavior: string;
  actual_behavior: string;
  repro_steps: string;
  error_or_stack_trace: string;
  fix_target: string;
}

export interface VoiceMacro {
  id: string;
  name: string;
  trigger_phrase: string;
  target_ai: string | null;
  target_mode: string | null;
  engine_profile_id: string | null;
  open_brief: "game" | "web" | "video" | "presentation" | "bug" | string | null;
  extra_keywords: string[];
  is_builtin: boolean;
}

export interface MatchedVoiceMacro {
  macro_id: string;
  name: string;
  trigger_phrase: string;
  target_ai: string | null;
  target_mode: string | null;
  engine_profile_id: string | null;
  open_brief: string | null;
  extra_keywords: string[];
}

export interface UpdateStatus {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  can_auto_install: boolean;
  release_notes: string;
  download_url: string;
  message: string;
}

export interface UpdateDownloadProgress {
  downloaded: number;
  total: number | null;
  percent: number;
}
