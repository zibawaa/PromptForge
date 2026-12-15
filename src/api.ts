import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

import type {
  AppSettings,
  AudioLevelEvent,
  DictionaryMatch,
  EngineProfile,
  HardwareAccelStatus,
  HubPrompt,
  HubPublishRequest,
  HubStatus,
  HubSyncSummary,
  HudHandoffEvent,
  LiveTranscriptEvent,
  MemoryStore,
  PipelineProgress,
  PrecisionReport,
  PromptSuggestion,
  PstackSkill,
  ShorthandEntry,
  SpeechRepairResult,
  StudioRecipe,
  SynthesizeRequest,
  SynthesizeResult,
  TranscriptionOutput,
  VoiceCommandResult,
  WhisperDownloadProgress,
  WhisperModelStatus,
} from "./types";

export const api = {
  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) =>
    invoke<AppSettings>("save_settings", { settings }),
  acceptTerms: () => invoke<AppSettings>("accept_terms"),
  exitApp: () => invoke<void>("exit_app"),

  getWhisperStatus: (model?: string) =>
    invoke<WhisperModelStatus>("get_whisper_status", { model: model ?? null }),
  downloadWhisperModel: (model: string) =>
    invoke<WhisperModelStatus>("download_whisper_model", { model }),

  listMicrophones: () => invoke<string[]>("list_microphones"),
  setMicMonitor: (enabled: boolean, volume: number) =>
    invoke<void>("set_mic_monitor", { enabled, volume }),
  setNoiseSuppression: (enabled: boolean) =>
    invoke<void>("set_noise_suppression", { enabled }),
  startMicPreview: (deviceName: string | null) =>
    invoke<void>("start_mic_preview", { deviceName }),
  stopMicPreview: () => invoke<void>("stop_mic_preview"),
  getLastRecordingWav: () => invoke<number[]>("get_last_recording_wav"),
  startRecording: (
    deviceName: string | null,
    engineProfileId?: string | null
  ) =>
    invoke<void>("start_recording", {
      deviceName,
      engineProfileId: engineProfileId ?? null,
    }),
  stopRecordingAndTranscribe: (
    engineProfileId?: string | null,
    activeSuggestionTerms?: string[]
  ) =>
    invoke<TranscriptionOutput>("stop_recording_and_transcribe", {
      engineProfileId: engineProfileId ?? null,
      activeSuggestionTerms: activeSuggestionTerms ?? [],
    }),

  repairTranscript: (transcript: string, engineProfileId: string | null) =>
    invoke<SpeechRepairResult>("repair_transcript", {
      transcript,
      engineProfileId,
    }),
  parseVoiceCommands: (transcript: string, activeSuggestionTerms: string[]) =>
    invoke<VoiceCommandResult>("parse_voice_commands_cmd", {
      transcript,
      activeSuggestionTerms,
    }),
  analyzeWordingPrecision: (
    transcript: string,
    engineProfileId: string | null
  ) =>
    invoke<PrecisionReport>("analyze_wording_precision", {
      transcript,
      engineProfileId,
    }),

  listShorthands: () => invoke<ShorthandEntry[]>("list_shorthands"),
  saveShorthand: (entry: ShorthandEntry) =>
    invoke<ShorthandEntry[]>("save_shorthand", { entry }),
  deleteShorthand: (id: string) =>
    invoke<ShorthandEntry[]>("delete_shorthand", { id }),

  listRecipes: () => invoke<StudioRecipe[]>("list_recipes"),
  saveRecipe: (recipe: StudioRecipe) =>
    invoke<StudioRecipe[]>("save_recipe", { recipe }),
  deleteRecipe: (id: string) =>
    invoke<StudioRecipe[]>("delete_recipe", { id }),

  playMicroSound: (cue: "arm" | "stop" | "suggest" | "forge" | "copy") =>
    invoke<void>("play_micro_sound", { cue }).catch(() => {}),
  getHardwareAccelStatus: () =>
    invoke<HardwareAccelStatus>("get_hardware_accel_status"),

  toggleMiniHud: () => invoke<boolean>("toggle_mini_hud"),
  hideMiniHud: () => invoke<void>("hide_mini_hud"),
  expandFromHud: (transcript: string, result: SynthesizeResult | null) =>
    invoke<void>("expand_from_hud", { transcript, result }),
  autoPastePrompt: (text: string) =>
    invoke<void>("auto_paste_prompt", { text }),

  getMemorySnapshot: () => invoke<MemoryStore>("get_memory_snapshot"),
  teachMemoryRule: (
    patternType: string,
    trigger: string,
    replacement: string,
    domain: string
  ) =>
    invoke<MemoryStore>("teach_memory_rule", {
      patternType,
      trigger,
      replacement,
      domain,
    }),
  deleteMemoryRule: (trigger: string, replacement: string) =>
    invoke<MemoryStore>("delete_memory_rule", { trigger, replacement }),
  resetMemory: () => invoke<MemoryStore>("reset_memory"),
  exportMemoryJson: () => invoke<string>("export_memory_json"),
  importMemoryJson: (json: string) =>
    invoke<MemoryStore>("import_memory_json", { json }),

  recordSuggestionFeedback: (term: string, domain: string, accepted: boolean) =>
    invoke<MemoryStore>("record_suggestion_feedback", {
      term,
      domain,
      accepted,
    }).catch(() => null),
  recordPrecisionPick: (
    weakWord: string,
    chosenReplacement: string,
    domain: string
  ) =>
    invoke<MemoryStore>("record_precision_pick", {
      weakWord,
      chosenReplacement,
      domain,
    }).catch(() => null),
  recordPromptFeedback: (
    workedWell: boolean,
    domain: string,
    skillsUsed: string[],
    keywordsUsed: string[]
  ) =>
    invoke<MemoryStore>("record_prompt_feedback", {
      workedWell,
      domain,
      skillsUsed,
      keywordsUsed,
    }),
  recordPromptCopied: (
    domain: string,
    skillsUsed: string[],
    keywordsUsed: string[]
  ) =>
    invoke<MemoryStore>("record_prompt_copied", {
      domain,
      skillsUsed,
      keywordsUsed,
    }).catch(() => null),
  learnFromUserEdit: (before: string, after: string, domain: string) =>
    invoke<[MemoryStore, number]>("learn_from_user_edit", {
      before,
      after,
      domain,
    }).catch(() => null),

  testHubConnection: () => invoke<HubStatus>("test_hub_connection"),
  fetchHubPrompts: (domain?: string | null, query?: string | null, limit?: number) =>
    invoke<HubPrompt[]>("fetch_hub_prompts", {
      domain: domain ?? null,
      query: query ?? null,
      limit: limit ?? 30,
    }),
  publishToHub: (req: HubPublishRequest) =>
    invoke<HubPrompt>("publish_to_hub", { req }),
  upvoteHubPrompt: (promptId: string) =>
    invoke<number>("upvote_hub_prompt", { promptId }),
  recordHubCopy: (promptId: string) =>
    invoke<void>("record_hub_copy", { promptId }).catch(() => {}),
  syncHubLearnings: () => invoke<HubSyncSummary>("sync_hub_learnings"),

  lookupDictionaryMatches: (
    transcript: string,
    engineProfileId: string | null
  ) =>
    invoke<DictionaryMatch[]>("lookup_dictionary_matches", {
      transcript,
      engineProfileId,
    }),
  getPromptSuggestions: (
    transcript: string,
    engineProfileId: string | null,
    acceptedIds: string[],
    dismissedIds: string[]
  ) =>
    invoke<PromptSuggestion[]>("get_prompt_suggestions", {
      transcript,
      engineProfileId,
      acceptedIds,
      dismissedIds,
    }),
  searchDictionary: (query: string, limit?: number) =>
    invoke<DictionaryMatch[]>("search_dictionary", {
      query,
      limit: limit ?? 100,
    }),

  scanEngineFolder: (folderPath: string) =>
    invoke<EngineProfile>("scan_engine_folder", { folderPath }),
  listEngineProfiles: () => invoke<EngineProfile[]>("list_engine_profiles"),
  deleteEngineProfile: (id: string) =>
    invoke<EngineProfile[]>("delete_engine_profile", { id }),

  listPstackSkills: () => invoke<PstackSkill[]>("list_pstack_skills"),
  syncPstackSkills: () => invoke<PstackSkill[]>("sync_pstack_skills"),

  synthesizePrompt: (req: SynthesizeRequest) =>
    invoke<SynthesizeResult>("synthesize_prompt", { req }),
  listHistory: () => invoke<SynthesizeResult[]>("list_history"),
  deleteHistoryItem: (id: string) =>
    invoke<SynthesizeResult[]>("delete_history_item", { id }),

  onAudioLevel: (cb: (ev: AudioLevelEvent) => void): Promise<UnlistenFn> =>
    listen<AudioLevelEvent>("audio-level", (event) => cb(event.payload)),

  onPipelineProgress: (
    cb: (ev: PipelineProgress) => void
  ): Promise<UnlistenFn> =>
    listen<PipelineProgress>("pipeline-progress", (event) => cb(event.payload)),

  onWhisperDownloadProgress: (
    cb: (ev: WhisperDownloadProgress) => void
  ): Promise<UnlistenFn> =>
    listen<WhisperDownloadProgress>("whisper-download-progress", (event) =>
      cb(event.payload)
    ),

  onHotkeyToggleRecord: (cb: () => void): Promise<UnlistenFn> =>
    listen<void>("hotkey-toggle-record", () => cb()),

  onLiveTranscriptInterim: (
    cb: (ev: LiveTranscriptEvent) => void
  ): Promise<UnlistenFn> =>
    listen<LiveTranscriptEvent>("live-transcript-interim", (event) =>
      cb(event.payload)
    ),

  onVadAutoStop: (cb: () => void): Promise<UnlistenFn> =>
    listen<void>("vad-auto-stop", () => cb()),

  onHudSummonToggle: (cb: () => void): Promise<UnlistenFn> =>
    listen<void>("hud-summon-toggle", () => cb()),

  onHudHandoff: (cb: (ev: HudHandoffEvent) => void): Promise<UnlistenFn> =>
    listen<HudHandoffEvent>("hud-handoff", (event) => cb(event.payload)),
};

export async function pickFolder(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select Game Engine or Project Folder to Scan",
  });
  if (typeof selected === "string" && selected.trim().length > 0) {
    return selected;
  }
  return null;
}

export async function copyToClipboard(text: string): Promise<void> {
  try {
    await writeText(text);
  } catch {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
    } else {
      throw new Error("Clipboard unavailable");
    }
  }
}
