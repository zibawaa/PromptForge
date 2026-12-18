import { useCallback, useEffect, useRef, useState } from "react";
import {
  Trash2,
  ArrowRight,
  Loader2,
  Paperclip,
  X,
  ShieldAlert,
  Download,
} from "lucide-react";

import { api, pickContextFile } from "./api";
import { AppTutorialModal } from "./components/AppTutorialModal";
import {
  BugBriefBuilder,
  DEFAULT_BUG_BRIEF,
} from "./components/BugBriefBuilder";
import { DictionaryView } from "./components/DictionaryView";
import { EngineScannerView } from "./components/EngineScannerView";
import { MicRecorder } from "./components/MicRecorder";
import { PrecisionEditor } from "./components/PrecisionEditor";
import {
  PresentationBriefBuilder,
  DEFAULT_PRESENTATION_BRIEF,
} from "./components/PresentationBriefBuilder";
import { PromptOutput } from "./components/PromptOutput";
import { PstackSkillsView } from "./components/PstackSkillsView";
import { RecipeBar } from "./components/RecipeBar";
import { SettingsModal } from "./components/SettingsModal";
import { SuggestionPopups } from "./components/SuggestionPopups";
import { TermsGate } from "./components/TermsGate";
import { Titlebar, type NavSection } from "./components/Titlebar";
import {
  VideoPromptBuilder,
  DEFAULT_VIDEO_BRIEF,
} from "./components/VideoPromptBuilder";
import {
  GameBriefBuilder,
  DEFAULT_GAME_BRIEF,
} from "./components/GameBriefBuilder";
import {
  WebBriefBuilder,
  DEFAULT_WEB_BRIEF,
} from "./components/WebBriefBuilder";
import type {
  AppSettings,
  BrainModelStatus,
  BugBrief,
  ContextAttachment,
  EngineProfile,
  GameBrief,
  LintReport,
  WebBrief,
  PipelineProgress,
  PrecisionReport,
  PrecisionSpan,
  PresentationBrief,
  PromptSuggestion,
  PstackSkill,
  QualityPillar,
  ScrubReport,
  SpeechRepairItem,
  StudioRecipe,
  SynthesizeRequest,
  SynthesizeResult,
  TargetAi,
  TargetMode,
  UpdateStatus,
  VideoBrief,
  WhisperDownloadProgress,
  WhisperModelStatus,
} from "./types";

const DEFAULT_SETTINGS: AppSettings = {
  whisper_engine: "builtin",
  whisper_model: "tiny.en",
  whisper_python_device: "auto",
  enable_web_research: true,
  strict_unslop: true,
  pstack_repo: "cursor/plugins",
  pstack_branch: "main",
  pstack_path: "",
  github_token: null,
  selected_mic: null,
  hotkey: "CommandOrControl+Shift+Space",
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
  hub_url: "",
  hub_anon_key: "",
  hub_author_handle: "anonymous",
  hub_auto_sync: true,
  hub_contribute_learnings: true,
  terms_accepted: false,
  terms_accepted_version: "",
  terms_accepted_at: null,
  client_install_id: "",
  auto_scrub_secrets: true,
  minimize_to_tray_on_close: true,
  local_embeddings_enabled: true,
  local_slm_enabled: true,
  local_slm_model: "qwen3-0.6b",
};

function stripExampleClauses(text: string): string {
  const markerRe =
    /\b(for example|for instance|e\.g\.|such as when|like if i(?:'m| am)|say i(?:'m| am)|imagine i(?:'m| am)|suppose i(?:'m| am))\b/i;
  const kept: string[] = [];
  for (const sentence of text.split(/(?<=[.!?])\s+/)) {
    const m = sentence.match(markerRe);
    if (m && typeof m.index === "number") {
      const prefix = sentence.slice(0, m.index).trim();
      if (prefix) kept.push(prefix);
    } else if (sentence.trim()) {
      kept.push(sentence.trim());
    }
  }
  const joined = kept.join(" ").trim();
  return joined || text;
}

function hasExplicitPresentationIntent(text: string): boolean {
  const primary = stripExampleClauses(text);
  return /\b(presentation|powerpoint|pptx|slide deck|slides|keynote|google slides|pitch deck|speaker notes)\b/i.test(
    primary
  );
}

function hasExplicitBugIntent(text: string): boolean {
  const primary = stripExampleClauses(text);
  return /\b(crash|crashes|crashing|panic|panicked|stack trace|traceback|exception|nullpointer|segfault|bug|broken|freezing|memory leak|fails to compile)\b/i.test(
    primary
  );
}

function hasExplicitGameMakingIntent(text: string): boolean {
  const primary = stripExampleClauses(text);
  const explicitGameMaking =
    /\b(game design|my game|our game|the game we(?:'re| are) (?:making|building)|make a game|making a game|build a game|building a game|create a game|creating a game|develop(?:ing)? a game|game dev|gamedev)\b/i.test(
      primary
    );
  if (explicitGameMaking) {
    return true;
  }

  const excludedNonMaking =
    /\b(pc port|xbox|playstation|ps5|ps4|switch|nintendo|emulator|emulation|recompil\w*|decompil\w*|modding|fps unlock|upscal\w*|optimize the rust code|rust port|miro|whiteboard|mind board|application)\b/i.test(
      primary
    );
  if (excludedNonMaking) {
    return false;
  }

  return (
    /\b(game mechanic|gameplay mechanic|combat system|melee combat|boss fight|skill tree|character controller|level design|game loop|gameplay loop|hitstop|parry(?:ing)? system|soulslike|metroidvania|roguelike|platformer)\b/i.test(
      primary
    ) || /\bcombat\b.*\bsnappy\b|\bsnappy\b.*\bcombat\b/i.test(primary)
  );
}

function hasExplicitWebDesignIntent(text: string): boolean {
  const primary = stripExampleClauses(text);
  return /\b(website|web design|landing page|webpage|homepage|portfolio site|saas page|hero section|pricing page|storefront|web ui|design system|navbar|footer)\b/i.test(
    primary
  );
}

function hasExplicitVideoCreationIntent(text: string): boolean {
  const primary = stripExampleClauses(text);
  if (
    /\b(trailer|short film|music video|cutscene|motion graphics|animatic|storyboard|3d animation|2d animation|cinematic clip|promo video|launch video|teaser video|commercial video|youtube intro|video prompt|video director|sora|veo|runway|kling)\b/i.test(
      primary
    )
  ) {
    return true;
  }

  if (
    /\b(powerpoint|presentations?|pptx|slide deck|slides?|google slides|keynote|pitch deck|essay|term paper|report|docx|word doc|clipchamp|transcripts?|recorded videos?|record videos|have videos|embed video|video call)\b/i.test(
      primary
    )
  ) {
    return false;
  }

  return (
    /\b(make a video|create a video|generate a video|produce a video|render a video|build a video|film a|animate a|cinematic video|cool video|awesome video|youtube video|tiktok)\b/i.test(
      primary
    ) ||
    (/\b(make|making|create|creating|generate|generating|produce|producing|render|rendering|direct|directing|shoot|shooting|animate|animating)\b/i.test(
      primary
    ) &&
      /\b(videos?|animation|commercial|reels?)\b/i.test(primary))
  );
}

export function App() {
  const [nav, setNav] = useState<NavSection>("studio");
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [settingsLoaded, setSettingsLoaded] = useState(false);
  const [showSettingsModal, setShowSettingsModal] = useState(false);
  const [tutorialOpen, setTutorialOpen] = useState(false);
  const [preForgeModalOpen, setPreForgeModalOpen] = useState(false);
  const [brainStatuses, setBrainStatuses] = useState<BrainModelStatus[]>([]);

  const [whisperStatus, setWhisperStatus] = useState<WhisperModelStatus | null>(
    null
  );
  const [isDownloadingWhisper, setIsDownloadingWhisper] = useState(false);
  const [whisperProgress, setWhisperProgress] =
    useState<WhisperDownloadProgress | null>(null);

  const [microphones, setMicrophones] = useState<string[]>([]);
  const [isRecording, setIsRecording] = useState(false);
  const [isTranscribing, setIsTranscribing] = useState(false);
  const [isPreviewingMic, setIsPreviewingMic] = useState(false);
  const [hasLastRecording, setHasLastRecording] = useState(false);
  const [isPlayingRecording, setIsPlayingRecording] = useState(false);
  const [audioLevel, setAudioLevel] = useState(0);
  const [elapsedSecs, setElapsedSecs] = useState(0);

  const playbackAudioRef = useRef<HTMLAudioElement | null>(null);
  const playbackUrlRef = useRef<string | null>(null);

  const [transcript, setTranscript] = useState("");
  const [liveInterimText, setLiveInterimText] = useState("");
  const [liveConfirmedText, setLiveConfirmedText] = useState("");
  const [liveTentativeText, setLiveTentativeText] = useState("");
  const [lastTranscribedDraft, setLastTranscribedDraft] = useState<string | null>(
    null
  );
  const [suggestions, setSuggestions] = useState<PromptSuggestion[]>([]);
  const [acceptedSuggestionIds, setAcceptedSuggestionIds] = useState<string[]>(
    []
  );
  const [dismissedSuggestionIds, setDismissedSuggestionIds] = useState<
    string[]
  >([]);

  const [complexityOverride, setComplexityOverride] = useState<number | null>(
    null
  );
  const [targetMode, setTargetMode] = useState<TargetMode>("coding_agent");
  const [targetAi, setTargetAi] = useState<TargetAi>("claude");
  const [videoBrief, setVideoBrief] = useState<VideoBrief>(DEFAULT_VIDEO_BRIEF);
  const [videoBriefOpen, setVideoBriefOpen] = useState(false);
  const [videoBriefManualOpen, setVideoBriefManualOpen] = useState(false);
  const [videoBriefDismissed, setVideoBriefDismissed] = useState(false);
  const [gameBrief, setGameBrief] = useState<GameBrief>(DEFAULT_GAME_BRIEF);
  const [gameBriefOpen, setGameBriefOpen] = useState(false);
  const [gameBriefManualOpen, setGameBriefManualOpen] = useState(false);
  const [gameBriefDismissed, setGameBriefDismissed] = useState(false);
  const [webBrief, setWebBrief] = useState<WebBrief>(DEFAULT_WEB_BRIEF);
  const [webBriefOpen, setWebBriefOpen] = useState(false);
  const [webBriefManualOpen, setWebBriefManualOpen] = useState(false);
  const [webBriefDismissed, setWebBriefDismissed] = useState(false);
  const [presentationBrief, setPresentationBrief] = useState<PresentationBrief>(
    DEFAULT_PRESENTATION_BRIEF
  );
  const [presBriefOpen, setPresBriefOpen] = useState(false);
  const [presBriefManualOpen, setPresBriefManualOpen] = useState(false);
  const [presBriefDismissed, setPresBriefDismissed] = useState(false);
  const [bugBrief, setBugBrief] = useState<BugBrief>(DEFAULT_BUG_BRIEF);
  const [bugBriefOpen, setBugBriefOpen] = useState(false);
  const [bugBriefManualOpen, setBugBriefManualOpen] = useState(false);
  const [bugBriefDismissed, setBugBriefDismissed] = useState(false);
  const [attachments, setAttachments] = useState<ContextAttachment[]>([]);
  const [isDraggingFile, setIsDraggingFile] = useState(false);
  const [liveScrubReport, setLiveScrubReport] = useState<ScrubReport | null>(
    null
  );
  const [liveLintReport, setLiveLintReport] = useState<LintReport | null>(null);
  const [appliedMacroNote, setAppliedMacroNote] = useState<string | null>(null);
  const [updateNotice, setUpdateNotice] = useState<UpdateStatus | null>(null);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateDownloadPct, setUpdateDownloadPct] = useState(0);
  const lastAppliedMacroRef = useRef<string>("");
  const [activeProfileId, setActiveProfileId] = useState<string | null>(null);
  const [enableWebResearch, setEnableWebResearch] = useState(true);
  const [extraKeywords, setExtraKeywords] = useState<string[]>([]);
  const [excludedKeywords, setExcludedKeywords] = useState<string[]>([]);
  const [domainOverride, setDomainOverride] = useState<string | null>(null);
  const [focusedRoadmapSuggestion, setFocusedRoadmapSuggestion] =
    useState<PromptSuggestion | null>(null);

  const [profiles, setProfiles] = useState<EngineProfile[]>([]);
  const [isScanning, setIsScanning] = useState(false);

  const [skills, setSkills] = useState<PstackSkill[]>([]);
  const [isSyncingSkills, setIsSyncingSkills] = useState(false);

  const [isSynthesizing, setIsSynthesizing] = useState(false);
  const [progress, setProgress] = useState<PipelineProgress | null>(null);
  const [result, setResult] = useState<SynthesizeResult | null>(null);
  const [history, setHistory] = useState<SynthesizeResult[]>([]);
  const [recipes, setRecipes] = useState<StudioRecipe[]>([]);
  const [activeRecipeId, setActiveRecipeId] = useState<string | null>(null);
  const [precisionReport, setPrecisionReport] =
    useState<PrecisionReport | null>(null);
  const [rawTranscriptNote, setRawTranscriptNote] = useState<string | null>(
    null
  );
  const [showRawTranscript, setShowRawTranscript] = useState(false);
  const [speechRepairs, setSpeechRepairs] = useState<SpeechRepairItem[]>([]);
  const [voiceCmdActions, setVoiceCmdActions] = useState<string[]>([]);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const prevSuggCountRef = useRef(0);
  const isRecordingRef = useRef(isRecording);
  isRecordingRef.current = isRecording;
  const activeProfileIdRef = useRef(activeProfileId);
  activeProfileIdRef.current = activeProfileId;
  const suggestionsRef = useRef(suggestions);
  suggestionsRef.current = suggestions;
  const extraKeywordsRef = useRef(extraKeywords);
  extraKeywordsRef.current = extraKeywords;
  const excludedKeywordsRef = useRef(excludedKeywords);
  excludedKeywordsRef.current = excludedKeywords;
  const transcriptRef = useRef(transcript);
  transcriptRef.current = transcript;

  const refreshMics = useCallback(async () => {
    try {
      const list = await api.listMicrophones();
      setMicrophones(list);
    } catch {
      // Ignore if audio enumeration unavailable
    }
  }, []);

  const refreshWhisperStatus = useCallback(async (model?: string) => {
    try {
      const status = await api.getWhisperStatus(model);
      setWhisperStatus(status);
    } catch {
      // Ignore
    }
  }, []);

  useEffect(() => {
    (async () => {
      try {
        const [
          loadedSettings,
          loadedProfiles,
          loadedSkills,
          loadedHistory,
          loadedRecipes,
        ] = await Promise.all([
          api.getSettings(),
          api.listEngineProfiles(),
          api.listPstackSkills(),
          api.listHistory(),
          api.listRecipes(),
        ]);
        setSettings(loadedSettings);
        setEnableWebResearch(loadedSettings.enable_web_research);
        setProfiles(loadedProfiles);
        if (loadedProfiles.length > 0) {
          setActiveProfileId(loadedProfiles[0].id);
        }
        setSkills(loadedSkills);
        setHistory(loadedHistory);
        setRecipes(loadedRecipes);
        if (loadedHistory.length > 0) {
          setResult(loadedHistory[0]);
        }
        void refreshWhisperStatus(loadedSettings.whisper_model);
        api.getLocalBrainStatus().then(setBrainStatuses).catch(() => {});
      } catch (err) {
        setErrorMsg(String(err));
      } finally {
        setSettingsLoaded(true);
      }
      refreshMics();
    })();
  }, [refreshMics, refreshWhisperStatus]);

  const stopPlayback = useCallback(() => {
    if (playbackAudioRef.current) {
      playbackAudioRef.current.pause();
      playbackAudioRef.current = null;
    }
    if (playbackUrlRef.current) {
      URL.revokeObjectURL(playbackUrlRef.current);
      playbackUrlRef.current = null;
    }
    setIsPlayingRecording(false);
  }, []);

  useEffect(() => {
    return () => stopPlayback();
  }, [stopPlayback]);

  // Show first-run guided tour once after Terms acceptance
  useEffect(() => {
    if (!settingsLoaded || !settings.terms_accepted) return;
    try {
      if (localStorage.getItem("promptforge_tutorial_v1_done") !== "1") {
        setTutorialOpen(true);
      }
    } catch {
      // Ignore storage failures
    }
  }, [settingsLoaded, settings.terms_accepted]);

  const handleCloseTutorial = useCallback(() => {
    setTutorialOpen(false);
    try {
      localStorage.setItem("promptforge_tutorial_v1_done", "1");
    } catch {
      // Ignore storage failures
    }
  }, []);

  const handleTogglePreview = useCallback(async () => {
    setErrorMsg(null);
    if (!isPreviewingMic) {
      try {
        setAudioLevel(0);
        await api.startMicPreview(settings.selected_mic);
        setIsPreviewingMic(true);
      } catch (err) {
        setErrorMsg(`Mic monitor error: ${String(err)}`);
      }
    } else {
      try {
        await api.stopMicPreview();
      } finally {
        setIsPreviewingMic(false);
        setAudioLevel(0);
      }
    }
  }, [isPreviewingMic, settings.selected_mic]);

  const handleChangeMonitor = useCallback(
    async (enabled: boolean, volume: number) => {
      setSettings((prev) => ({
        ...prev,
        mic_monitor_enabled: enabled,
        mic_monitor_volume: volume,
      }));
      try {
        await api.setMicMonitor(enabled, volume);
      } catch (err) {
        setErrorMsg(`Monitor setting error: ${String(err)}`);
      }
    },
    []
  );

  const handleTogglePlayLastRecording = useCallback(async () => {
    if (isPlayingRecording) {
      stopPlayback();
      return;
    }
    setErrorMsg(null);
    try {
      const bytes = await api.getLastRecordingWav();
      stopPlayback();
      const blob = new Blob([new Uint8Array(bytes)], { type: "audio/wav" });
      const url = URL.createObjectURL(blob);
      const audio = new Audio(url);
      playbackAudioRef.current = audio;
      playbackUrlRef.current = url;
      audio.onended = () => stopPlayback();
      audio.onerror = () => {
        stopPlayback();
        setErrorMsg("Failed playing back recorded audio.");
      };
      setIsPlayingRecording(true);
      await audio.play();
    } catch (err) {
      stopPlayback();
      setErrorMsg(`Playback error: ${String(err)}`);
    }
  }, [isPlayingRecording, stopPlayback]);

  const handleToggleNoiseSuppression = useCallback(async (enabled: boolean) => {
    setSettings((prev) => ({
      ...prev,
      noise_suppression_enabled: enabled,
    }));
    try {
      await api.setNoiseSuppression(enabled);
    } catch (err) {
      setErrorMsg(`Noise suppression error: ${String(err)}`);
    }
  }, []);

  const runSynthesize = useCallback(
    async (opts?: {
      transcriptOverride?: string;
      nextExtra?: string[];
      nextExcluded?: string[];
      complexityOverrideNext?: number | null;
      refinementInstruction?: string;
      correctionFeedback?: string;
      nextAcceptedIds?: string[];
      nextDismissedIds?: string[];
      domainOverrideNext?: string | null;
    }) => {
      const cleaned = (opts?.transcriptOverride ?? transcript).trim();
      if (!cleaned) {
        setErrorMsg("Speak into the microphone or enter an idea first.");
        return;
      }

      if (
        lastTranscribedDraft &&
        !opts?.transcriptOverride &&
        cleaned !== lastTranscribedDraft.trim()
      ) {
        void api.learnFromUserEdit(
          lastTranscribedDraft,
          cleaned,
          result?.intent.detected_domain ?? targetMode
        );
        setLastTranscribedDraft(cleaned);
      }

      setErrorMsg(null);
      setIsSynthesizing(true);
      setProgress({
        stage: "starting",
        label: opts?.correctionFeedback
          ? "FORGING SURGICAL AI CORRECTION"
          : "RUNNING LOCAL WORDING ENGINE",
        detail: opts?.correctionFeedback
          ? "Locking prior invariants and isolating observed defect..."
          : "Cleaning speech, scrubbing secrets, matching domain rules...",
        percent: 15,
      });

      const includeVideoBrief =
        videoBriefOpen || targetMode === "video_production";
      const includeWebBrief =
        !includeVideoBrief && (webBriefOpen || targetMode === "web_design");
      const includePresBrief =
        !includeVideoBrief &&
        !includeWebBrief &&
        (presBriefOpen || targetMode === "presentation");
      const includeBugBrief =
        !includeVideoBrief && !includeWebBrief && !includePresBrief && bugBriefOpen;
      const effectiveDomainOverride =
        opts?.domainOverrideNext !== undefined
          ? opts.domainOverrideNext
          : domainOverride;
      const req: SynthesizeRequest = {
        transcript: cleaned,
        complexity_override:
          opts?.complexityOverrideNext !== undefined
            ? opts.complexityOverrideNext
            : complexityOverride,
        target_mode: targetMode,
        engine_profile_id: activeProfileId,
        enable_web_research: enableWebResearch,
        selected_skill_ids: [],
        auto_select_skills: true,
        extra_keywords: opts?.nextExtra ?? extraKeywords,
        excluded_keywords: opts?.nextExcluded ?? excludedKeywords,
        refinement_instruction: opts?.refinementInstruction ?? null,
        previous_prompt:
          (opts?.refinementInstruction || opts?.correctionFeedback) && result
            ? result.master_prompt
            : null,
        video_brief: includeVideoBrief ? videoBrief : null,
        target_ai: targetAi,
        game_brief:
          !includeVideoBrief &&
          !includeWebBrief &&
          !includePresBrief &&
          !includeBugBrief &&
          gameBriefOpen
            ? gameBrief
            : null,
        web_brief: includeWebBrief ? webBrief : null,
        presentation_brief: includePresBrief ? presentationBrief : null,
        bug_brief: includeBugBrief ? bugBrief : null,
        context_attachments: attachments,
        correction_feedback: opts?.correctionFeedback ?? null,
        domain_override: effectiveDomainOverride,
        accepted_suggestion_ids:
          opts?.nextAcceptedIds ?? acceptedSuggestionIds,
        dismissed_suggestion_ids:
          opts?.nextDismissedIds ?? dismissedSuggestionIds,
      };

      try {
        const synthesized = await api.synthesizePrompt(req);
        setResult(synthesized);
        const updatedHistory = await api.listHistory();
        setHistory(updatedHistory);
      } catch (err) {
        setErrorMsg(String(err));
      } finally {
        setIsSynthesizing(false);
      }
    },
    [
      transcript,
      complexityOverride,
      targetMode,
      activeProfileId,
      enableWebResearch,
      extraKeywords,
      excludedKeywords,
      result,
      videoBrief,
      videoBriefOpen,
      targetAi,
      gameBrief,
      gameBriefOpen,
      webBrief,
      webBriefOpen,
      presentationBrief,
      presBriefOpen,
      bugBrief,
      bugBriefOpen,
      attachments,
      domainOverride,
      acceptedSuggestionIds,
      dismissedSuggestionIds,
      lastTranscribedDraft,
    ]
  );

  const runSynthesizeRef = useRef(runSynthesize);
  runSynthesizeRef.current = runSynthesize;

  const finalizeStopAndTranscribe = useCallback(
    async (autoForge: boolean) => {
      if (!isRecordingRef.current) return;
      setIsRecording(false);
      setIsTranscribing(true);
      try {
        const suggTerms = suggestionsRef.current.map((s) => s.term);
        const out = await api.stopRecordingAndTranscribe(
          activeProfileIdRef.current,
          suggTerms
        );
        setLiveInterimText("");
        setLiveConfirmedText("");
        setLiveTentativeText("");
        const prev = transcriptRef.current.trim();
        const combined = prev
          ? `${prev} ${out.transcript}`.trim()
          : out.transcript.trim();
        setTranscript(combined);
        setLastTranscribedDraft(combined);

        if (out.raw_transcript && out.raw_transcript !== out.transcript) {
          setRawTranscriptNote(out.raw_transcript);
          setSpeechRepairs(out.repairs ?? []);
        } else {
          setRawTranscriptNote(null);
          setSpeechRepairs(out.repairs ?? []);
        }
        setShowRawTranscript(false);

        const cmds = out.voice_commands;
        let nextExtra = extraKeywordsRef.current;
        let nextExcluded = excludedKeywordsRef.current;
        let nextComplexity: number | null | undefined = undefined;

        if (cmds) {
          setVoiceCmdActions(cmds.actions ?? []);
          if (cmds.excluded_keywords?.length) {
            nextExcluded = [...nextExcluded];
            for (const ex of cmds.excluded_keywords) {
              if (
                !nextExcluded.some((k) => k.toLowerCase() === ex.toLowerCase())
              ) {
                nextExcluded.push(ex);
              }
            }
            setExcludedKeywords(nextExcluded);
          }
          if (cmds.accepted_terms?.length) {
            nextExtra = [...nextExtra];
            const accIds: string[] = [];
            for (const term of cmds.accepted_terms) {
              if (!nextExtra.some((k) => k.toLowerCase() === term.toLowerCase())) {
                nextExtra.push(term);
              }
              const matched = suggestionsRef.current.find(
                (s) => s.term.toLowerCase() === term.toLowerCase()
              );
              if (matched) accIds.push(matched.id);
            }
            setExtraKeywords(nextExtra);
            if (accIds.length > 0) {
              setAcceptedSuggestionIds((p) =>
                Array.from(new Set([...p, ...accIds]))
              );
            }
          }
          if (
            cmds.complexity_override !== null &&
            cmds.complexity_override !== undefined
          ) {
            nextComplexity = cmds.complexity_override;
            setComplexityOverride(nextComplexity);
          }
        } else {
          setVoiceCmdActions([]);
        }

        if (autoForge && combined) {
          void runSynthesizeRef.current({
            transcriptOverride: combined,
            nextExtra,
            nextExcluded,
            complexityOverrideNext: nextComplexity,
          });
        }
      } catch (err) {
        setLiveInterimText("");
        setLiveConfirmedText("");
        setLiveTentativeText("");
        setErrorMsg(`Offline Whisper error: ${String(err)}`);
      } finally {
        setIsTranscribing(false);
        setAudioLevel(0);
        api
          .getLastRecordingWav()
          .then(() => setHasLastRecording(true))
          .catch(() => {});
      }
    },
    []
  );

  const handleToggleRecord = useCallback(async () => {
    setErrorMsg(null);
    if (!isRecordingRef.current) {
      try {
        stopPlayback();
        setIsPreviewingMic(false);
        setLiveInterimText("");
        setLiveConfirmedText("");
        setLiveTentativeText("");
        setVoiceCmdActions([]);
        setElapsedSecs(0);
        setAudioLevel(0);
        await api.startRecording(settings.selected_mic, activeProfileIdRef.current);
        setIsRecording(true);
      } catch (err) {
        setErrorMsg(`Microphone error: ${String(err)}`);
      }
    } else {
      await finalizeStopAndTranscribe(false);
    }
  }, [finalizeStopAndTranscribe, settings.selected_mic, stopPlayback]);

  const toggleRecordRef = useRef(handleToggleRecord);
  toggleRecordRef.current = handleToggleRecord;
  const vadAutoStopRef = useRef(finalizeStopAndTranscribe);
  vadAutoStopRef.current = finalizeStopAndTranscribe;

  useEffect(() => {
    let unlistenLevel: (() => void) | undefined;
    let unlistenProgress: (() => void) | undefined;
    let unlistenWhisperDl: (() => void) | undefined;
    let unlistenHotkey: (() => void) | undefined;
    let unlistenLiveInterim: (() => void) | undefined;
    let unlistenVad: (() => void) | undefined;
    let unlistenHandoff: (() => void) | undefined;
    let unlistenUpdatePct: (() => void) | undefined;
    let unlistenTrayUpdate: (() => void) | undefined;

    (async () => {
      unlistenLevel = await api.onAudioLevel((ev) => {
        setAudioLevel(ev.level);
        setElapsedSecs(ev.elapsed_secs);
      });
      unlistenProgress = await api.onPipelineProgress((ev) => {
        setProgress(ev);
      });
      unlistenWhisperDl = await api.onWhisperDownloadProgress((ev) => {
        setWhisperProgress(ev);
      });
      unlistenHotkey = await api.onHotkeyToggleRecord(() => {
        toggleRecordRef.current();
      });
      unlistenLiveInterim = await api.onLiveTranscriptInterim((ev) => {
        setLiveInterimText(ev.text);
        setLiveConfirmedText(ev.confirmed_text ?? "");
        setLiveTentativeText(ev.tentative_text ?? ev.text);
      });
      unlistenVad = await api.onVadAutoStop(() => {
        if (isRecordingRef.current) {
          void vadAutoStopRef.current(true);
        }
      });
      unlistenHandoff = await api.onHudHandoff((ev) => {
        if (ev.transcript) setTranscript(ev.transcript);
        if (ev.result) setResult(ev.result);
        setNav("studio");
      });
      unlistenUpdatePct = await api.onUpdateDownloadProgress((ev) => {
        setUpdateDownloadPct(ev.percent);
      });
      unlistenTrayUpdate = await api.onTrayCheckUpdates(() => {
        setNav("settings");
        api
          .checkForUpdates()
          .then((st) => {
            if (st.update_available) setUpdateNotice(st);
          })
          .catch(() => {});
      });
    })();

    const updateTimer = setTimeout(() => {
      api
        .checkForUpdates()
        .then((st) => {
          if (st.update_available) {
            setUpdateNotice(st);
          }
        })
        .catch(() => {});
    }, 2800);

    return () => {
      clearTimeout(updateTimer);
      unlistenLevel?.();
      unlistenProgress?.();
      unlistenWhisperDl?.();
      unlistenHotkey?.();
      unlistenLiveInterim?.();
      unlistenVad?.();
      unlistenHandoff?.();
      unlistenUpdatePct?.();
      unlistenTrayUpdate?.();
    };
  }, []);

  useEffect(() => {
    const combined = `${transcript} ${liveInterimText}`.trim();
    if (combined.length < 4) {
      setSuggestions([]);
      prevSuggCountRef.current = 0;
      setPrecisionReport(null);
      setLiveScrubReport(null);
      setLiveLintReport(null);
      setAppliedMacroNote(null);
      lastAppliedMacroRef.current = "";
      return;
    }
    const timer = setTimeout(() => {
      api
        .getPromptSuggestions(
          combined,
          activeProfileId,
          acceptedSuggestionIds,
          dismissedSuggestionIds
        )
        .then((list) => {
          if (list.length > 0 && prevSuggCountRef.current === 0) {
            void api.playMicroSound("suggest");
          }
          prevSuggCountRef.current = list.length;
          setSuggestions(list);
        })
        .catch(() => {});

      api
        .analyzeWordingPrecision(combined, activeProfileId)
        .then(setPrecisionReport)
        .catch(() => {});

      api
        .scanSecrets(combined)
        .then((rep) => setLiveScrubReport(rep.had_secrets ? rep : null))
        .catch(() => {});

      api
        .lintPrompt(combined, "", targetAi, domainOverride ?? "")
        .then(setLiveLintReport)
        .catch(() => {});

      api
        .matchVoiceMacros(combined)
        .then((hits) => {
          const hit = hits[0];
          if (!hit) return;
          const sig = `${hit.macro_id}:${hit.trigger_phrase}`;
          if (lastAppliedMacroRef.current === sig) return;
          lastAppliedMacroRef.current = sig;
          setAppliedMacroNote(`${hit.name} ("${hit.trigger_phrase}")`);
          if (hit.target_ai) setTargetAi(hit.target_ai as TargetAi);
          if (hit.target_mode) setTargetMode(hit.target_mode as TargetMode);
          if (hit.engine_profile_id) setActiveProfileId(hit.engine_profile_id);
          if (hit.open_brief === "game") {
            setGameBriefDismissed(false);
            setGameBriefOpen(true);
          } else if (hit.open_brief === "web") {
            setWebBriefDismissed(false);
            setWebBriefOpen(true);
          } else if (hit.open_brief === "video") {
            setVideoBriefDismissed(false);
            setVideoBriefOpen(true);
          } else if (hit.open_brief === "presentation") {
            setPresBriefDismissed(false);
            setPresBriefOpen(true);
          } else if (hit.open_brief === "bug") {
            setBugBriefDismissed(false);
            setBugBriefOpen(true);
          }
          if (hit.extra_keywords.length > 0) {
            setExtraKeywords((prev) => {
              const merged = [...prev];
              for (const kw of hit.extra_keywords) {
                if (!merged.some((k) => k.toLowerCase() === kw.toLowerCase())) {
                  merged.push(kw);
                }
              }
              return merged;
            });
          }
        })
        .catch(() => {});
    }, 320);
    return () => clearTimeout(timer);
  }, [
    transcript,
    liveInterimText,
    activeProfileId,
    acceptedSuggestionIds,
    dismissedSuggestionIds,
    targetAi,
    domainOverride,
  ]);

  useEffect(() => {
    const combined = `${transcript} ${liveInterimText}`.trim();
    const hasVideoIntent = hasExplicitVideoCreationIntent(combined);
    const hasGameIntent = hasExplicitGameMakingIntent(combined);
    const hasWebIntent = hasExplicitWebDesignIntent(combined);
    const hasPresIntent = hasExplicitPresentationIntent(combined);
    const hasBugIntent = hasExplicitBugIntent(combined);
    if (!combined) {
      setVideoBriefDismissed(false);
      setVideoBriefManualOpen(false);
      setVideoBriefOpen(false);
      setGameBriefDismissed(false);
      setGameBriefManualOpen(false);
      setGameBriefOpen(false);
      setWebBriefDismissed(false);
      setWebBriefManualOpen(false);
      setWebBriefOpen(false);
      setPresBriefDismissed(false);
      setPresBriefManualOpen(false);
      setPresBriefOpen(false);
      setBugBriefDismissed(false);
      setBugBriefManualOpen(false);
      setBugBriefOpen(false);
    }
    if (targetMode === "video_production") {
      setVideoBriefOpen(true);
      return;
    }
    if (targetMode === "web_design") {
      setWebBriefOpen(true);
      return;
    }
    if (targetMode === "presentation") {
      if (!videoBriefManualOpen && videoBriefOpen) setVideoBriefOpen(false);
      if (!gameBriefManualOpen && gameBriefOpen) setGameBriefOpen(false);
      if (!webBriefManualOpen && webBriefOpen) setWebBriefOpen(false);
      setPresBriefOpen(true);
      return;
    }
    if (hasVideoIntent && !videoBriefDismissed) {
      setVideoBriefOpen(true);
      return;
    } else if (!hasVideoIntent && !videoBriefManualOpen && videoBriefOpen) {
      setVideoBriefOpen(false);
    }
    if (!hasVideoIntent && hasPresIntent && !presBriefDismissed) {
      setPresBriefOpen(true);
    } else if (!hasPresIntent && !presBriefManualOpen && presBriefOpen) {
      setPresBriefOpen(false);
    }
    if (
      !hasVideoIntent &&
      !hasPresIntent &&
      hasBugIntent &&
      !bugBriefDismissed
    ) {
      setBugBriefOpen(true);
    } else if (!hasBugIntent && !bugBriefManualOpen && bugBriefOpen) {
      setBugBriefOpen(false);
    }
    if (!hasVideoIntent && !hasPresIntent && hasGameIntent && !gameBriefDismissed) {
      setGameBriefOpen(true);
    } else if (!hasGameIntent && !gameBriefManualOpen && gameBriefOpen) {
      setGameBriefOpen(false);
    }
    if (!hasVideoIntent && !hasGameIntent && hasWebIntent && !webBriefDismissed) {
      setWebBriefOpen(true);
    } else if (!hasWebIntent && !webBriefManualOpen && webBriefOpen) {
      setWebBriefOpen(false);
    }
  }, [
    transcript,
    liveInterimText,
    targetMode,
    videoBriefDismissed,
    videoBriefManualOpen,
    videoBriefOpen,
    gameBriefDismissed,
    gameBriefManualOpen,
    gameBriefOpen,
    webBriefDismissed,
    webBriefManualOpen,
    webBriefOpen,
    presBriefDismissed,
    presBriefManualOpen,
    presBriefOpen,
    bugBriefDismissed,
    bugBriefManualOpen,
    bugBriefOpen,
  ]);

  const handleAttachContextFile = async () => {
    try {
      const path = await pickContextFile();
      if (!path) return;
      const parsed = await api.parseContextAttachment({ filePath: path });
      setAttachments((prev) => [...prev.slice(-3), parsed]);
    } catch (err) {
      setErrorMsg(`Attachment error: ${String(err)}`);
    }
  };

  const handleDropContextFiles = async (e: React.DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDraggingFile(false);
    const files = Array.from(e.dataTransfer.files ?? []);
    if (files.length === 0) return;
    for (const file of files.slice(0, 4)) {
      try {
        const text = await file.text();
        if (!text.trim()) continue;
        const parsed = await api.parseContextAttachment({
          rawText: text,
          fileName: file.name,
        });
        setAttachments((prev) => [...prev.slice(-3), parsed]);
      } catch (err) {
        setErrorMsg(`Failed parsing ${file.name}: ${String(err)}`);
      }
    }
  };

  const handleInstallBannerUpdate = async () => {
    setInstallingUpdate(true);
    try {
      await api.installUpdate();
    } catch (err) {
      setErrorMsg(`Auto-update error: ${String(err)}`);
      setInstallingUpdate(false);
    }
  };

  const handleDownloadWhisper = useCallback(
    async (modelOverride?: string) => {
      const targetModel = modelOverride ?? settings.whisper_model;
      setErrorMsg(null);
      setIsDownloadingWhisper(true);
      setWhisperProgress(null);
      try {
        const status = await api.downloadWhisperModel(targetModel);
        setWhisperStatus(status);
      } catch (err) {
        setErrorMsg(`Whisper download failed: ${String(err)}`);
      } finally {
        setIsDownloadingWhisper(false);
      }
    },
    [settings.whisper_model]
  );

  const handleSaveSettings = async (updated: AppSettings) => {
    const saved = await api.saveSettings(updated);
    setSettings(saved);
    setEnableWebResearch(saved.enable_web_research);
    await refreshWhisperStatus(saved.whisper_model);
    api.getLocalBrainStatus().then(setBrainStatuses).catch(() => {});
  };

  const handleSelectMic = async (mic: string | null) => {
    const updated = { ...settings, selected_mic: mic };
    setSettings(updated);
    try {
      await api.saveSettings(updated);
    } catch {
      // Non-fatal
    }
  };

  const handleScanFolder = async (folderPath: string) => {
    setErrorMsg(null);
    setIsScanning(true);
    try {
      const profile = await api.scanEngineFolder(folderPath);
      const updated = await api.listEngineProfiles();
      setProfiles(updated);
      setActiveProfileId(profile.id);
    } catch (err) {
      setErrorMsg(`Engine scan error: ${String(err)}`);
    } finally {
      setIsScanning(false);
    }
  };

  const handleDeleteProfile = async (id: string) => {
    const updated = await api.deleteEngineProfile(id);
    setProfiles(updated);
    if (activeProfileId === id) {
      setActiveProfileId(updated[0]?.id ?? null);
    }
  };

  const handleSyncSkills = async () => {
    setErrorMsg(null);
    setIsSyncingSkills(true);
    try {
      const synced = await api.syncPstackSkills();
      setSkills(synced);
    } catch (err) {
      setErrorMsg(`GitHub pstack sync error: ${String(err)}`);
    } finally {
      setIsSyncingSkills(false);
    }
  };

  const handleAddExtraKeyword = (kw: string) => {
    const nextExtra = extraKeywords.some(
      (k) => k.toLowerCase() === kw.toLowerCase()
    )
      ? extraKeywords
      : [...extraKeywords, kw];
    const nextExcluded = excludedKeywords.filter(
      (k) => k.toLowerCase() !== kw.toLowerCase()
    );
    setExtraKeywords(nextExtra);
    setExcludedKeywords(nextExcluded);
    if (result) {
      void runSynthesize({ nextExtra, nextExcluded });
    }
  };

  const handleExcludeKeyword = (kw: string) => {
    const nextExcluded = excludedKeywords.some(
      (k) => k.toLowerCase() === kw.toLowerCase()
    )
      ? excludedKeywords
      : [...excludedKeywords, kw];
    const nextExtra = extraKeywords.filter(
      (k) => k.toLowerCase() !== kw.toLowerCase()
    );
    setExcludedKeywords(nextExcluded);
    setExtraKeywords(nextExtra);
    if (result) {
      void runSynthesize({ nextExtra, nextExcluded });
    }
  };

  const handleRestoreExcludedKeyword = (kw: string) => {
    const nextExcluded = excludedKeywords.filter(
      (k) => k.toLowerCase() !== kw.toLowerCase()
    );
    setExcludedKeywords(nextExcluded);
    if (result) {
      void runSynthesize({ nextExcluded });
    }
  };

  const handleAcceptSuggestion = (
    suggestion: PromptSuggestion,
    customAnswer?: string
  ) => {
    if (suggestion.category === "video") {
      setVideoBriefDismissed(false);
      setVideoBriefOpen(true);
    }
    if (suggestion.category === "game_context") {
      setGameBriefDismissed(false);
      setGameBriefOpen(true);
    }
    const nextAcceptedIds = acceptedSuggestionIds.includes(suggestion.id)
      ? acceptedSuggestionIds
      : [...acceptedSuggestionIds, suggestion.id];
    setAcceptedSuggestionIds(nextAcceptedIds);
    void api.recordSuggestionFeedback(
      suggestion.term,
      result?.intent.detected_domain ?? "general",
      true
    );

    const customTrim = customAnswer?.trim() ?? "";
    const kwToAdd = customTrim || suggestion.inject_keyword;
    const nextExtra = extraKeywords.some(
      (k) => k.toLowerCase() === kwToAdd.toLowerCase()
    )
      ? extraKeywords
      : [...extraKeywords, kwToAdd];
    const nextExcluded = excludedKeywords.filter(
      (k) => k.toLowerCase() !== suggestion.inject_keyword.toLowerCase()
    );
    setExtraKeywords(nextExtra);
    setExcludedKeywords(nextExcluded);

    const currentTranscript = transcript.trim();
    const lowerTranscript = currentTranscript.toLowerCase();
    const clause = customTrim
      ? `${suggestion.term}: ${customTrim}`
      : suggestion.inject_clause.trim();
    const shortTerm = suggestion.term.split("(")[0].trim().toLowerCase();
    const lowerClause = clause.toLowerCase();
    let nextTranscript = transcript;
    if (currentTranscript && clause) {
      if (customTrim) {
        if (!lowerTranscript.includes(customTrim.toLowerCase())) {
          nextTranscript = `${currentTranscript} (${clause})`;
          setTranscript(nextTranscript);
        }
      } else if (
        (!shortTerm || !lowerTranscript.includes(shortTerm)) &&
        !lowerTranscript.includes(lowerClause)
      ) {
        nextTranscript = `${currentTranscript} with ${clause}`;
        setTranscript(nextTranscript);
      }
    }

    const remainingCount = suggestions.filter(
      (s) => s.id !== suggestion.id
    ).length;
    setSuggestions((prev) => prev.filter((s) => s.id !== suggestion.id));
    if (focusedRoadmapSuggestion?.id === suggestion.id) {
      setFocusedRoadmapSuggestion(null);
    }

    if (preForgeModalOpen) {
      if (remainingCount === 0) {
        setPreForgeModalOpen(false);
        void runSynthesize({
          transcriptOverride: nextTranscript.trim() ? nextTranscript : undefined,
          nextExtra,
          nextExcluded,
          nextAcceptedIds,
        });
      }
    } else if (result) {
      void runSynthesize({
        transcriptOverride: nextTranscript.trim() ? nextTranscript : undefined,
        nextExtra,
        nextExcluded,
        nextAcceptedIds,
      });
    }
  };

  const handleDismissSuggestion = (suggestion: PromptSuggestion) => {
    const nextDismissedIds = dismissedSuggestionIds.includes(suggestion.id)
      ? dismissedSuggestionIds
      : [...dismissedSuggestionIds, suggestion.id];
    setDismissedSuggestionIds(nextDismissedIds);
    const remainingCount = suggestions.filter(
      (s) => s.id !== suggestion.id
    ).length;
    setSuggestions((prev) => prev.filter((s) => s.id !== suggestion.id));
    if (focusedRoadmapSuggestion?.id === suggestion.id) {
      setFocusedRoadmapSuggestion(null);
    }
    void api.recordSuggestionFeedback(
      suggestion.term,
      result?.intent.detected_domain ?? "general",
      false
    );
    if (preForgeModalOpen) {
      if (remainingCount === 0) {
        setPreForgeModalOpen(false);
        void runSynthesize({ nextDismissedIds });
      }
    } else if (result) {
      void runSynthesize({ nextDismissedIds });
    }
  };

  const handleRequestForge = async () => {
    const cleaned = transcript.trim();
    if (!cleaned) {
      void runSynthesize();
      return;
    }
    const slmActive = brainStatuses.some((b) => b.kind === "slm" && b.active);
    if (
      slmActive &&
      acceptedSuggestionIds.length === 0 &&
      dismissedSuggestionIds.length === 0
    ) {
      try {
        await api.analyzePromptBrain(cleaned);
        const fresh = await api.getPromptSuggestions(
          cleaned,
          activeProfileId,
          acceptedSuggestionIds,
          dismissedSuggestionIds
        );
        if (fresh.length > 0) {
          setSuggestions(fresh);
          setPreForgeModalOpen(true);
          return;
        }
      } catch {
        // Non-fatal — fall through
      }
    }
    if (suggestions.length > 0) {
      setPreForgeModalOpen(true);
      return;
    }
    if (
      acceptedSuggestionIds.length === 0 &&
      dismissedSuggestionIds.length === 0
    ) {
      try {
        const fresh = await api.getPromptSuggestions(
          cleaned,
          activeProfileId,
          acceptedSuggestionIds,
          dismissedSuggestionIds
        );
        if (fresh.length > 0) {
          setSuggestions(fresh);
          setPreForgeModalOpen(true);
          return;
        }
      } catch {
        // Non-fatal — fall through to forge
      }
    }
    void runSynthesize();
  };

  const handleSwitchDomain = (nextDomainId: string) => {
    setDomainOverride(nextDomainId);
    void api.recordSuggestionFeedback(
      `domain:${nextDomainId}`,
      nextDomainId,
      true
    );
    void runSynthesize({ domainOverrideNext: nextDomainId });
  };

  const handleOpenRoadmapQuestion = (pillar: QualityPillar) => {
    const matched =
      (pillar.suggestion_id
        ? suggestions.find((s) => s.id === pillar.suggestion_id)
        : undefined) ??
      suggestions.find((s) => s.roadmap_pillar === pillar.id) ??
      (pillar.id === "clarifications" ? suggestions[0] : undefined);

    if (matched) {
      setFocusedRoadmapSuggestion(matched);
      return;
    }

    setFocusedRoadmapSuggestion({
      id: pillar.suggestion_id ?? pillar.id,
      term: pillar.label,
      question: pillar.detail,
      why_suggested:
        "Answering this completes a core pillar on the 100% Prompt Quality Roadmap.",
      category: "roadmap",
      inject_keyword: pillar.label,
      inject_clause: pillar.quick_fill,
      quick_options: pillar.quick_fill ? [pillar.quick_fill] : [],
      allow_custom_answer: true,
      answer_placeholder: `Type details for ${pillar.label}...`,
      roadmap_pillar: pillar.id,
    });
  };

  const handleDeleteHistory = async (id: string) => {
    const updated = await api.deleteHistoryItem(id);
    setHistory(updated);
  };

  const handleManualRepair = async () => {
    if (!transcript.trim()) return;
    const rep = await api.repairTranscript(transcript, activeProfileId);
    if (rep.repaired_text && rep.repaired_text !== transcript) {
      setRawTranscriptNote(transcript);
      setSpeechRepairs(rep.repairs);
      setShowRawTranscript(false);
      setTranscript(rep.repaired_text);
    } else {
      setSpeechRepairs(rep.repairs);
    }
  };

  const handleReplacePrecisionSpan = (
    span: PrecisionSpan,
    replacement: string
  ) => {
    void api.recordPrecisionPick(
      span.text,
      replacement,
      result?.intent.detected_domain ?? "general"
    );
    const next =
      transcript.slice(0, span.start) + replacement + transcript.slice(span.end);
    setTranscript(next);
  };

  const handleApplyRecipe = (recipe: StudioRecipe) => {
    setActiveRecipeId(recipe.id);
    if (recipe.engine_profile_id) {
      setActiveProfileId(recipe.engine_profile_id);
    }
    setComplexityOverride(recipe.complexity_override);
    setTargetMode(recipe.target_mode as TargetMode);
    setEnableWebResearch(recipe.enable_web_research);
  };

  const handlePinCurrentRecipe = async (name: string) => {
    const updated = await api.saveRecipe({
      id: `recipe-${Date.now()}`,
      name,
      engine_profile_id: activeProfileId,
      complexity_override: complexityOverride,
      target_mode: targetMode,
      skill_ids: [],
      auto_select_skills: true,
      enable_web_research: enableWebResearch,
      is_builtin: false,
    });
    setRecipes(updated);
  };

  const handleDeleteRecipe = async (id: string) => {
    const updated = await api.deleteRecipe(id);
    setRecipes(updated);
    if (activeRecipeId === id) setActiveRecipeId(null);
  };

  const activeProfile =
    profiles.find((p) => p.id === activeProfileId) ?? null;

  if (!settingsLoaded) {
    return (
      <div className="flex h-screen w-screen items-center justify-center border border-[var(--line)] bg-[#0A0A0A] font-mono text-[10px] tracking-[0.16em] text-[var(--ink-3)] uppercase">
        INITIALIZING PROMPTFORGE...
      </div>
    );
  }

  if (!settings.terms_accepted) {
    return (
      <TermsGate
        onAccepted={(updated) => setSettings(updated)}
        onDecline={() => void api.exitApp()}
      />
    );
  }

  return (
    <div className="flex h-screen flex-col overflow-hidden border border-[var(--line)] bg-[#0A0A0A] text-[#EBEBEB]">
      {/* Borderless Custom Window Header & Navigation */}
      <Titlebar
        activeNav={nav}
        onSelectNav={setNav}
        skillsCount={skills.length}
        profilesCount={profiles.length}
        onToggleMiniHud={() => void api.toggleMiniHud()}
        onOpenTutorial={() => setTutorialOpen(true)}
      />

      {/* Main Scrollable Canvas */}
      <main className="flex-1 overflow-y-auto px-6 py-6 sm:px-8">
        <div className="mx-auto max-w-5xl space-y-5">
          {updateNotice?.update_available && (
            <div className="flex flex-wrap items-center justify-between gap-3 border border-[#EBEBEB] bg-[#161616] px-4 py-2.5 font-mono text-[11px] text-[#EBEBEB]">
              <div className="flex items-center gap-2">
                <Download className="h-3.5 w-3.5 shrink-0" />
                <span>
                  UPDATE AVAILABLE: v{updateNotice.latest_version} (CURRENT v
                  {updateNotice.current_version}) — {updateNotice.message}
                </span>
              </div>
              <div className="flex items-center gap-2">
                {updateNotice.can_auto_install ? (
                  <button
                    type="button"
                    disabled={installingUpdate}
                    onClick={() => void handleInstallBannerUpdate()}
                    className="bg-[#EBEBEB] px-3 py-1 text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
                  >
                    {installingUpdate
                      ? `INSTALLING ${updateDownloadPct}%`
                      : "INSTALL & RESTART"}
                  </button>
                ) : (
                  <a
                    href={updateNotice.download_url}
                    target="_blank"
                    rel="noreferrer"
                    className="bg-[#EBEBEB] px-3 py-1 text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white"
                  >
                    DOWNLOAD RELEASE
                  </a>
                )}
                <button
                  type="button"
                  onClick={() => setUpdateNotice(null)}
                  className="text-[10px] text-[var(--ink-3)] uppercase hover:text-[#EBEBEB]"
                >
                  DISMISS
                </button>
              </div>
            </div>
          )}

          {errorMsg && (
            <div className="flex items-start justify-between gap-3 border border-[#EBEBEB] bg-[#161616] px-4 py-3 font-mono text-xs text-[#EBEBEB]">
              <span>! {errorMsg}</span>
              <button
                type="button"
                onClick={() => setErrorMsg(null)}
                className="text-[var(--ink-2)] uppercase hover:text-[#EBEBEB]"
              >
                DISMISS
              </button>
            </div>
          )}

          {nav === "studio" && (
            <div className="space-y-5">
              <RecipeBar
                recipes={recipes}
                activeRecipeId={activeRecipeId}
                onApplyRecipe={handleApplyRecipe}
                onPinCurrentRecipe={(n) => void handlePinCurrentRecipe(n)}
                onDeleteRecipe={(id) => void handleDeleteRecipe(id)}
              />

              <MicRecorder
                isRecording={isRecording}
                isTranscribing={isTranscribing}
                isPreviewingMic={isPreviewingMic}
                hasLastRecording={hasLastRecording}
                isPlayingRecording={isPlayingRecording}
                monitorEnabled={settings.mic_monitor_enabled}
                monitorVolume={settings.mic_monitor_volume}
                noiseSuppressionEnabled={settings.noise_suppression_enabled}
                audioLevel={audioLevel}
                elapsedSecs={elapsedSecs}
                microphones={microphones}
                selectedMic={settings.selected_mic}
                hotkey={settings.hotkey}
                whisperEngine={settings.whisper_engine}
                whisperStatus={whisperStatus}
                isDownloadingWhisper={isDownloadingWhisper}
                whisperProgress={whisperProgress}
                onDownloadWhisper={() => void handleDownloadWhisper()}
                onSelectMic={handleSelectMic}
                onRefreshMics={refreshMics}
                onToggleRecord={handleToggleRecord}
                onTogglePreview={() => void handleTogglePreview()}
                onChangeMonitor={(en, vol) => void handleChangeMonitor(en, vol)}
                onToggleNoiseSuppression={(en) =>
                  void handleToggleNoiseSuppression(en)
                }
                onTogglePlayLastRecording={() =>
                  void handleTogglePlayLastRecording()
                }
                onPickSample={(sample) => setTranscript(sample)}
              />

              {/* Spoken / Draft Wording Instrument Sheet (supports Drag & Drop files) */}
              <div
                onDragOver={(e) => {
                  e.preventDefault();
                  setIsDraggingFile(true);
                }}
                onDragLeave={() => setIsDraggingFile(false)}
                onDrop={(e) => void handleDropContextFiles(e)}
                className={`border bg-[#161616] transition-colors ${
                  isDraggingFile
                    ? "border-[#EBEBEB]"
                    : "border-[var(--line)]"
                }`}
              >
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5 py-2.5">
                  <div className="flex flex-wrap items-center gap-3 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
                    <span>01 // SPOKEN INPUT</span>
                    {isRecording && (
                      <span className="inline-flex items-center gap-1.5 text-[#EBEBEB]">
                        <span className="h-1.5 w-1.5 animate-pulse bg-[#EBEBEB]" />
                        LIVE TRANSCRIBING
                      </span>
                    )}
                    {!isRecording && isTranscribing && (
                      <span className="inline-flex items-center gap-1.5 text-[var(--ink-2)]">
                        <span className="h-1.5 w-1.5 animate-pulse bg-[#EBEBEB]" />
                        FINALIZING
                      </span>
                    )}
                    {!isRecording && speechRepairs.length > 0 && (
                      <button
                        type="button"
                        onClick={() => setShowRawTranscript((v) => !v)}
                        className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 text-[9.5px] text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                      >
                        REPAIRED · {speechRepairs.length}{" "}
                        {rawTranscriptNote
                          ? showRawTranscript
                            ? "[HIDE RAW]"
                            : "[SHOW RAW]"
                          : "FIXES"}
                      </button>
                    )}
                  </div>
                  <div className="flex items-center gap-3">
                    <button
                      type="button"
                      onClick={() => void handleAttachContextFile()}
                      title="Attach .srt, .vtt, .txt, .md, .log, or code file (or drag & drop anywhere here)"
                      className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                    >
                      <Paperclip className="h-3 w-3" />
                      <span>
                        ATTACH FILE{attachments.length > 0 ? ` (${attachments.length})` : ""}
                      </span>
                    </button>
                    {transcript.trim() && !isRecording && !isTranscribing && (
                      <button
                        type="button"
                        onClick={() => void handleManualRepair()}
                        title="Deduplicate repeats & infer coherent technical wording"
                        className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:text-[#EBEBEB]"
                      >
                        REPAIR SENSE
                      </button>
                    )}
                    {transcript && !isRecording && !isTranscribing && (
                      <button
                        type="button"
                        onClick={() => {
                          setTranscript("");
                          setLiveConfirmedText("");
                          setLiveTentativeText("");
                          setLastTranscribedDraft(null);
                          setRawTranscriptNote(null);
                          setSpeechRepairs([]);
                          setVoiceCmdActions([]);
                          setAcceptedSuggestionIds([]);
                          setDismissedSuggestionIds([]);
                          setDomainOverride(null);
                          setFocusedRoadmapSuggestion(null);
                          setVideoBriefDismissed(false);
                          setVideoBriefOpen(false);
                          setVideoBriefManualOpen(false);
                          setGameBriefDismissed(false);
                          setGameBriefOpen(false);
                          setGameBriefManualOpen(false);
                          setWebBriefDismissed(false);
                          setWebBriefOpen(false);
                          setWebBriefManualOpen(false);
                          setPresBriefDismissed(false);
                          setPresBriefOpen(false);
                          setPresBriefManualOpen(false);
                          setBugBriefDismissed(false);
                          setBugBriefOpen(false);
                          setBugBriefManualOpen(false);
                          setAttachments([]);
                          setAppliedMacroNote(null);
                          lastAppliedMacroRef.current = "";
                          if (targetMode !== "video_production") {
                            setVideoBriefOpen(false);
                          }
                        }}
                        className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase hover:text-[#EBEBEB]"
                      >
                        CLEAR
                      </button>
                    )}
                  </div>
                </div>

                {showRawTranscript && rawTranscriptNote && (
                  <div className="border-b border-[var(--line)] bg-[#0A0A0A]/80 px-5 py-2.5 font-mono text-[11px] text-[var(--ink-3)]">
                    <span className="mr-2 uppercase text-[var(--ink-2)]">
                      RAW SPEECH:
                    </span>
                    {rawTranscriptNote}
                  </div>
                )}

                {voiceCmdActions.length > 0 && (
                  <div className="flex flex-wrap items-center gap-1.5 border-b border-[var(--line)] bg-[#0A0A0A]/70 px-5 py-2 font-mono text-[10px]">
                    <span className="text-[var(--ink-3)] uppercase">
                      VOICE CMD:
                    </span>
                    {voiceCmdActions.map((act, i) => (
                      <span
                        key={i}
                        className="border border-[var(--line-strong)] bg-[#161616] px-2 py-0.5 text-[#EBEBEB]"
                      >
                        {act}
                      </span>
                    ))}
                  </div>
                )}

                {liveScrubReport?.had_secrets && (
                  <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#EBEBEB] bg-[#0A0A0A] px-5 py-2 font-mono text-[10px] text-[#EBEBEB] uppercase">
                    <span className="inline-flex items-center gap-1.5 font-medium">
                      <ShieldAlert className="h-3.5 w-3.5 shrink-0" />
                      SECRET SCRUBBER ARMED: {liveScrubReport.total_redactions} SENSITIVE ITEM
                      {liveScrubReport.total_redactions === 1 ? "" : "S"} DETECTED (
                      {liveScrubReport.findings.map((f) => f.category).join(", ")}) — WILL BE
                      REDACTED AUTOMATICALLY
                    </span>
                  </div>
                )}

                {appliedMacroNote && (
                  <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] bg-[#0A0A0A]/80 px-5 py-1.5 font-mono text-[10px] text-[var(--ink-2)] uppercase">
                    <span>VOICE MACRO TRIGGERED: {appliedMacroNote}</span>
                    <button
                      type="button"
                      onClick={() => setAppliedMacroNote(null)}
                      className="text-[var(--ink-3)] hover:text-[#EBEBEB]"
                    >
                      DISMISS
                    </button>
                  </div>
                )}

                {attachments.length > 0 && (
                  <div className="flex flex-wrap items-center gap-1.5 border-b border-[var(--line)] bg-[#0A0A0A]/65 px-5 py-2 font-mono text-[10px]">
                    <span className="text-[var(--ink-3)] uppercase">ATTACHED:</span>
                    {attachments.map((att) => (
                      <span
                        key={att.id}
                        title={att.summary}
                        className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-2 py-0.5 text-[#EBEBEB]"
                      >
                        <span className="uppercase text-[var(--ink-3)]">{att.kind}</span>
                        <span>{att.name}</span>
                        <span className="tabular-nums text-[var(--ink-3)]">
                          ~{att.token_estimate}t
                        </span>
                        {att.redacted_secrets > 0 && (
                          <span className="border border-[#EBEBEB] px-1 text-[9px]">
                            {att.redacted_secrets} SCRUBBED
                          </span>
                        )}
                        <button
                          type="button"
                          onClick={() =>
                            setAttachments((prev) => prev.filter((a) => a.id !== att.id))
                          }
                          className="text-[var(--ink-3)] hover:text-[#EBEBEB]"
                        >
                          <X className="h-2.5 w-2.5" />
                        </button>
                      </span>
                    ))}
                  </div>
                )}

                {liveLintReport && liveLintReport.issues.length > 0 && (
                  <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] bg-[#0A0A0A]/40 px-5 py-1.5 font-mono text-[10px] text-[#EBEBEB] uppercase">
                    <span>! LINT: {liveLintReport.issues[0].title}</span>
                    <span className="tabular-nums text-[var(--ink-3)]">
                      ~{liveLintReport.input_tokens}T ({targetAi.toUpperCase()})
                    </span>
                  </div>
                )}

                {isRecording || isTranscribing ? (
                  <div className="min-h-[120px] w-full bg-[#0A0A0A]/60 p-5 text-[14px] leading-relaxed">
                    {transcript && (
                      <span className="text-[#EBEBEB]">{transcript} </span>
                    )}
                    {liveInterimText ? (
                      <>
                        {liveConfirmedText && (
                          <span className="text-[#EBEBEB]">
                            {liveConfirmedText}{" "}
                          </span>
                        )}
                        {liveTentativeText && (
                          <span className="italic text-[var(--ink-3)]">
                            {liveTentativeText}
                          </span>
                        )}
                      </>
                    ) : (
                      <span className="italic text-[var(--ink-3)]">
                        {isRecording
                          ? "Listening — speak now..."
                          : "Finalizing & repairing speech..."}
                      </span>
                    )}
                    <span className="ml-1 inline-block h-3.5 w-[2px] animate-pulse bg-[var(--ink-2)] align-middle" />
                  </div>
                ) : (
                  <textarea
                    rows={4}
                    value={transcript}
                    onChange={(e) => setTranscript(e.target.value)}
                    placeholder="Speak with Whisper or type your idea..."
                    className="w-full resize-y bg-[#0A0A0A]/45 p-5 text-[14px] leading-relaxed text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none"
                  />
                )}

                {!isRecording && !isTranscribing && (
                  <PrecisionEditor
                    transcript={transcript}
                    report={precisionReport}
                    onReplaceSpan={handleReplacePrecisionSpan}
                  />
                )}

                {/* Pre-Forge Quality Reminders Strip */}
                {transcript.trim().length > 0 && (() => {
                  const combined = `${transcript} ${liveInterimText}`.trim();
                  const isNonCode =
                    targetMode === "video_production" ||
                    targetMode === "presentation" ||
                    hasExplicitVideoCreationIntent(combined) ||
                    hasExplicitPresentationIntent(combined);
                  const hasBrief =
                    videoBriefOpen ||
                    gameBriefOpen ||
                    webBriefOpen ||
                    presBriefOpen ||
                    bugBriefOpen ||
                    targetMode === "video_production" ||
                    targetMode === "web_design" ||
                    targetMode === "presentation";

                  const reminders: { label: string; onClick: () => void }[] = [];
                  if (!isNonCode && !activeProfileId) {
                    reminders.push({
                      label: "+ SCAN ENGINE (CAPS AT 9/10)",
                      onClick: () => setNav("scanner"),
                    });
                  }
                  if (isNonCode && !hasBrief && attachments.length === 0) {
                    reminders.push({
                      label: "+ BRIEF OR FILE (CAPS AT 9/10)",
                      onClick: () => {
                        if (hasExplicitVideoCreationIntent(combined)) {
                          setVideoBriefManualOpen(true);
                          setVideoBriefOpen(true);
                        } else {
                          setPresBriefManualOpen(true);
                          setPresBriefOpen(true);
                        }
                      },
                    });
                  } else if (!hasBrief) {
                    reminders.push({
                      label: "+ DOMAIN BRIEF",
                      onClick: () => {
                        if (hasExplicitWebDesignIntent(combined)) {
                          setWebBriefManualOpen(true);
                          setWebBriefOpen(true);
                        } else if (hasExplicitBugIntent(combined)) {
                          setBugBriefManualOpen(true);
                          setBugBriefOpen(true);
                        } else {
                          setGameBriefManualOpen(true);
                          setGameBriefOpen(true);
                        }
                      },
                    });
                  }
                  if (complexityOverride === null) {
                    reminders.push({
                      label: "+ SET DEPTH",
                      onClick: () => setComplexityOverride(4),
                    });
                  }
                  if (suggestions.length > 0) {
                    reminders.push({
                      label: `+ ${suggestions.length} POPUP${suggestions.length === 1 ? "" : "S"}`,
                      onClick: () => setPreForgeModalOpen(true),
                    });
                  }
                  if (!enableWebResearch) {
                    reminders.push({
                      label: "+ WEB RESEARCH",
                      onClick: () => setEnableWebResearch(true),
                    });
                  }
                  if (reminders.length === 0) return null;

                  return (
                    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--line)] bg-[#0A0A0A]/55 px-5 py-2 font-mono text-[9.5px] uppercase">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span className="text-[var(--ink-3)]">
                          FOR 10/10 QUALITY:
                        </span>
                        {reminders.map((r) => (
                          <button
                            key={r.label}
                            type="button"
                            onClick={r.onClick}
                            className="border border-dashed border-[var(--line-strong)] bg-[#161616] px-2 py-0.5 text-[#EBEBEB] transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                          >
                            {r.label}
                          </button>
                        ))}
                      </div>
                      <span className="text-[var(--ink-3)]">
                        SKIPPABLE · LOWER SCORE
                      </span>
                    </div>
                  );
                })()}

                {/* Minimal Controls Bar */}
                <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--line)] px-5 py-3">
                  <div className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
                    <select
                      value={complexityOverride ?? "auto"}
                      onChange={(e) =>
                        setComplexityOverride(
                          e.target.value === "auto"
                            ? null
                            : Number(e.target.value)
                        )
                      }
                      aria-label="Prompt depth"
                      className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
                    >
                      <option value="auto" className="bg-[#0A0A0A]">
                        DEPTH: AUTO
                      </option>
                      <option value="1" className="bg-[#0A0A0A]">
                        DEPTH: 01 CRISP
                      </option>
                      <option value="2" className="bg-[#0A0A0A]">
                        DEPTH: 02 PRO
                      </option>
                      <option value="3" className="bg-[#0A0A0A]">
                        DEPTH: 03 SENIOR
                      </option>
                      <option value="4" className="bg-[#0A0A0A]">
                        DEPTH: 04 ARCHITECT
                      </option>
                      <option value="5" className="bg-[#0A0A0A]">
                        DEPTH: 05 MASTER SPEC
                      </option>
                    </select>

                    <select
                      value={targetAi}
                      onChange={(e) => setTargetAi(e.target.value as TargetAi)}
                      aria-label="Target AI Model"
                      className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2.5 py-1.5 text-[11px] font-medium text-[#EBEBEB] outline-none focus:border-[#EBEBEB]"
                    >
                      <option value="claude" className="bg-[#0A0A0A]">
                        AI: CLAUDE (XML)
                      </option>
                      <option value="chatgpt" className="bg-[#0A0A0A]">
                        AI: CHATGPT (MARKDOWN)
                      </option>
                      <option value="gemini" className="bg-[#0A0A0A]">
                        AI: GEMINI (PTCF)
                      </option>
                      <option value="deepseek" className="bg-[#0A0A0A]">
                        AI: DEEPSEEK (ZERO-SHOT)
                      </option>
                      <option value="kimi" className="bg-[#0A0A0A]">
                        AI: KIMI (4-BLOCK)
                      </option>
                      <option value="video_ai" className="bg-[#0A0A0A]">
                        AI: VIDEO AI (SHOT PROSE)
                      </option>
                      <option value="other" className="bg-[#0A0A0A]">
                        AI: OTHER / UNIVERSAL
                      </option>
                    </select>

                    <select
                      value={targetMode}
                      onChange={(e) => {
                        const nextMode = e.target.value as TargetMode;
                        setTargetMode(nextMode);
                        if (nextMode === "video_production") {
                          setTargetAi("video_ai");
                        } else if (targetAi === "video_ai") {
                          setTargetAi("claude");
                        }
                      }}
                      aria-label="Target Mode"
                      className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
                    >
                      <option value="coding_agent" className="bg-[#0A0A0A]">
                        MODE: CODING AGENT
                      </option>
                      <option value="deep_spec" className="bg-[#0A0A0A]">
                        MODE: ARCHITECTURE SPEC
                      </option>
                      <option value="expert_general" className="bg-[#0A0A0A]">
                        MODE: DOMAIN EXPERT
                      </option>
                      <option value="creative_visual" className="bg-[#0A0A0A]">
                        MODE: GAME FEEL
                      </option>
                      <option value="web_design" className="bg-[#0A0A0A]">
                        MODE: WEB DESIGN
                      </option>
                      <option value="presentation" className="bg-[#0A0A0A]">
                        MODE: PRESENTATION / DECK
                      </option>
                      <option value="video_production" className="bg-[#0A0A0A]">
                        MODE: VIDEO DIRECTOR
                      </option>
                    </select>

                    <select
                      value={activeProfileId ?? ""}
                      onChange={(e) =>
                        setActiveProfileId(e.target.value || null)
                      }
                      aria-label="Engine Profile"
                      className="max-w-[175px] border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
                    >
                      <option value="" className="bg-[#0A0A0A]">
                        ENGINE: NONE
                      </option>
                      {profiles.map((p) => (
                        <option key={p.id} value={p.id} className="bg-[#0A0A0A]">
                          ENGINE: {p.name.toUpperCase()}
                        </option>
                      ))}
                    </select>

                    <label className="flex cursor-pointer items-center gap-1.5 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 text-[10px] tracking-[0.08em] text-[var(--ink-2)] uppercase">
                      <input
                        type="checkbox"
                        checked={enableWebResearch}
                        onChange={(e) => setEnableWebResearch(e.target.checked)}
                      />
                      <span>WEB RESEARCH</span>
                    </label>

                    <button
                      type="button"
                      onClick={() => {
                        if (videoBriefOpen) {
                          setVideoBriefOpen(false);
                          setVideoBriefManualOpen(false);
                          setVideoBriefDismissed(true);
                        } else {
                          setVideoBriefDismissed(false);
                          setVideoBriefManualOpen(true);
                          setVideoBriefOpen(true);
                        }
                      }}
                      className={`border px-2.5 py-1.5 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                        videoBriefOpen || targetMode === "video_production"
                          ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                          : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                      }`}
                    >
                      VIDEO BRIEF
                    </button>

                    <button
                      type="button"
                      onClick={() => {
                        if (gameBriefOpen) {
                          setGameBriefOpen(false);
                          setGameBriefManualOpen(false);
                          setGameBriefDismissed(true);
                        } else {
                          setGameBriefDismissed(false);
                          setGameBriefManualOpen(true);
                          setGameBriefOpen(true);
                        }
                      }}
                      className={`border px-2.5 py-1.5 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                        gameBriefOpen
                          ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                          : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                      }`}
                    >
                      GAME BRIEF
                    </button>

                    <button
                      type="button"
                      onClick={() => {
                        if (webBriefOpen) {
                          setWebBriefOpen(false);
                          setWebBriefManualOpen(false);
                          setWebBriefDismissed(true);
                        } else {
                          setWebBriefDismissed(false);
                          setWebBriefManualOpen(true);
                          setWebBriefOpen(true);
                        }
                      }}
                      className={`border px-2.5 py-1.5 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                        webBriefOpen || targetMode === "web_design"
                          ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                          : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                      }`}
                    >
                      WEB BRIEF
                    </button>

                    <button
                      type="button"
                      onClick={() => {
                        if (presBriefOpen) {
                          setPresBriefOpen(false);
                          setPresBriefManualOpen(false);
                          setPresBriefDismissed(true);
                        } else {
                          setPresBriefDismissed(false);
                          setPresBriefManualOpen(true);
                          setPresBriefOpen(true);
                        }
                      }}
                      className={`border px-2.5 py-1.5 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                        presBriefOpen || targetMode === "presentation"
                          ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                          : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                      }`}
                    >
                      DECK BRIEF
                    </button>

                    <button
                      type="button"
                      onClick={() => {
                        if (bugBriefOpen) {
                          setBugBriefOpen(false);
                          setBugBriefManualOpen(false);
                          setBugBriefDismissed(true);
                        } else {
                          setBugBriefDismissed(false);
                          setBugBriefManualOpen(true);
                          setBugBriefOpen(true);
                        }
                      }}
                      className={`border px-2.5 py-1.5 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                        bugBriefOpen
                          ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                          : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                      }`}
                    >
                      BUG BRIEF
                    </button>
                  </div>

                  <button
                    type="button"
                    disabled={isSynthesizing || !transcript.trim()}
                    onClick={handleRequestForge}
                    className="inline-flex items-center gap-2 bg-[#EBEBEB] px-5 py-2 font-mono text-[11px] font-medium tracking-[0.12em] text-[#0A0A0A] uppercase transition-colors hover:bg-white disabled:opacity-35"
                  >
                    {isSynthesizing ? (
                      <>
                        <Loader2 className="h-3.5 w-3.5 animate-spin" />
                        <span>FORGING</span>
                      </>
                    ) : (
                      <>
                        <span>FORGE PROMPT</span>
                        <ArrowRight className="h-3.5 w-3.5" />
                      </>
                    )}
                  </button>
                </div>
              </div>

              {(videoBriefOpen || targetMode === "video_production") && (
                <VideoPromptBuilder
                  value={videoBrief}
                  autoDetected={targetMode !== "video_production"}
                  onChange={setVideoBrief}
                  onReset={() => setVideoBrief(DEFAULT_VIDEO_BRIEF)}
                  onCollapse={() => {
                    setVideoBriefOpen(false);
                    setVideoBriefManualOpen(false);
                    setVideoBriefDismissed(true);
                    if (targetMode === "video_production") {
                      setTargetMode("coding_agent");
                    }
                  }}
                />
              )}

              {!(videoBriefOpen || targetMode === "video_production") &&
                gameBriefOpen && (
                  <GameBriefBuilder
                    value={gameBrief}
                    autoDetected={!gameBriefManualOpen}
                    onChange={setGameBrief}
                    onReset={() => setGameBrief(DEFAULT_GAME_BRIEF)}
                    onCollapse={() => {
                      setGameBriefOpen(false);
                      setGameBriefManualOpen(false);
                      setGameBriefDismissed(true);
                    }}
                  />
                )}

              {!(videoBriefOpen || targetMode === "video_production") &&
                (webBriefOpen || targetMode === "web_design") && (
                  <WebBriefBuilder
                    value={webBrief}
                    autoDetected={
                      targetMode !== "web_design" && !webBriefManualOpen
                    }
                    onChange={setWebBrief}
                    onReset={() => setWebBrief(DEFAULT_WEB_BRIEF)}
                    onCollapse={() => {
                      setWebBriefOpen(false);
                      setWebBriefManualOpen(false);
                      setWebBriefDismissed(true);
                      if (targetMode === "web_design") {
                        setTargetMode("coding_agent");
                      }
                    }}
                  />
                )}

              {!(videoBriefOpen || targetMode === "video_production") &&
                !(webBriefOpen || targetMode === "web_design") &&
                (presBriefOpen || targetMode === "presentation") && (
                  <PresentationBriefBuilder
                    value={presentationBrief}
                    autoDetected={
                      targetMode !== "presentation" && !presBriefManualOpen
                    }
                    onChange={setPresentationBrief}
                    onReset={() => setPresentationBrief(DEFAULT_PRESENTATION_BRIEF)}
                    onCollapse={() => {
                      setPresBriefOpen(false);
                      setPresBriefManualOpen(false);
                      setPresBriefDismissed(true);
                      if (targetMode === "presentation") {
                        setTargetMode("coding_agent");
                      }
                    }}
                  />
                )}

              {!(videoBriefOpen || targetMode === "video_production") &&
                !(webBriefOpen || targetMode === "web_design") &&
                !(presBriefOpen || targetMode === "presentation") &&
                bugBriefOpen && (
                  <BugBriefBuilder
                    value={bugBrief}
                    autoDetected={!bugBriefManualOpen}
                    onChange={setBugBrief}
                    onReset={() => setBugBrief(DEFAULT_BUG_BRIEF)}
                    onCollapse={() => {
                      setBugBriefOpen(false);
                      setBugBriefManualOpen(false);
                      setBugBriefDismissed(true);
                    }}
                  />
                )}

              {/* Interactive Suggestion Popups (Required Modal Before Forge) */}
              <SuggestionPopups
                suggestions={suggestions}
                onAccept={handleAcceptSuggestion}
                onDismiss={handleDismissSuggestion}
                focusedSuggestion={focusedRoadmapSuggestion}
                onCloseFocused={() => setFocusedRoadmapSuggestion(null)}
                forceModalOpen={preForgeModalOpen}
                onCloseForceModal={() => setPreForgeModalOpen(false)}
                onSkipAllAndForge={() => {
                  setPreForgeModalOpen(false);
                  void runSynthesize();
                }}
                visitedCount={
                  acceptedSuggestionIds.length + dismissedSuggestionIds.length
                }
              />

              {/* Razor-Thin Pipeline Progress */}
              {isSynthesizing && progress && (
                <div className="border border-[var(--line)] bg-[#161616] px-4 py-3">
                  <div className="flex items-center justify-between font-mono text-[10px] tracking-[0.12em] uppercase">
                    <span className="text-[#EBEBEB]">{progress.label}</span>
                    <span className="tabular-nums text-[var(--ink-2)]">
                      {progress.percent}%
                    </span>
                  </div>
                  <div className="mt-2 h-[2px] w-full bg-[#0A0A0A]">
                    <div
                      className="h-full bg-[#EBEBEB] transition-all duration-200"
                      style={{ width: `${progress.percent}%` }}
                    />
                  </div>
                  <p className="mt-1.5 text-[11px] text-[var(--ink-3)]">
                    {progress.detail}
                  </p>
                </div>
              )}

              {result && (
                <PromptOutput
                  result={result}
                  isSynthesizing={isSynthesizing}
                  extraKeywords={extraKeywords}
                  excludedKeywords={excludedKeywords}
                  onAddExtraKeyword={handleAddExtraKeyword}
                  onExcludeKeyword={handleExcludeKeyword}
                  onRestoreExcludedKeyword={handleRestoreExcludedKeyword}
                  onRefine={(instruction) =>
                    void runSynthesize({ refinementInstruction: instruction })
                  }
                  onForgeCorrection={(feedback) =>
                    void runSynthesize({ correctionFeedback: feedback })
                  }
                  onSwitchDomain={handleSwitchDomain}
                  onOpenRoadmapQuestion={handleOpenRoadmapQuestion}
                  onOpenEngineTab={() => setNav("scanner")}
                  openSuggestionsCount={suggestions.length}
                  onFeedback={(worked) => {
                    void api.recordPromptFeedback(
                      worked,
                      result.intent.detected_domain,
                      result.matched_skills,
                      result.injected_keywords
                    );
                  }}
                />
              )}
            </div>
          )}

          {nav === "dictionary" && (
            <DictionaryView
              currentTranscript={`${transcript} ${liveInterimText}`.trim()}
              activeProfileId={activeProfileId}
              activeProfile={activeProfile}
              extraKeywords={extraKeywords}
              onAddKeywordToPrompt={(kw) => {
                handleAddExtraKeyword(kw);
                setNav("studio");
              }}
            />
          )}

          {nav === "scanner" && (
            <EngineScannerView
              profiles={profiles}
              activeProfileId={activeProfileId}
              isScanning={isScanning}
              onScanFolder={handleScanFolder}
              onSelectProfile={setActiveProfileId}
              onDeleteProfile={handleDeleteProfile}
            />
          )}

          {nav === "skills" && (
            <PstackSkillsView
              skills={skills}
              isSyncing={isSyncingSkills}
              pstackRepo={settings.pstack_repo}
              pstackPath={settings.pstack_path}
              onSyncSkills={handleSyncSkills}
            />
          )}

          {nav === "history" && (
            <div className="space-y-4">
              <div className="border border-[var(--line)] bg-[#161616] p-5">
                <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
                  05 // HISTORY ({history.length})
                </h2>
              </div>

              {history.length === 0 ? (
                <div className="border border-dashed border-[var(--line)] bg-[#161616]/50 p-10 text-center font-mono text-xs text-[var(--ink-3)]">
                  NO FORGED PROMPTS YET.
                </div>
              ) : (
                <div className="divide-y divide-[var(--line)] border border-[var(--line)] bg-[#161616]">
                  {history.map((item) => (
                    <div
                      key={item.id}
                      className="flex flex-wrap items-center justify-between gap-4 p-4"
                    >
                      <div className="min-w-0 flex-1 space-y-1">
                        <div className="flex flex-wrap items-center gap-2 font-mono text-[10px] uppercase">
                          <span className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 text-[#EBEBEB]">
                            {item.intent.detected_domain}
                          </span>
                          <span className="tabular-nums text-[var(--ink-2)]">
                            DEPTH 0{item.intent.inferred_complexity}/05
                          </span>
                          <span className="text-[var(--ink-3)]">
                            {new Date(item.created_at).toLocaleString()}
                          </span>
                        </div>
                        <p className="line-clamp-2 text-xs text-[var(--ink-2)]">
                          {item.raw_transcript}
                        </p>
                      </div>

                      <div className="flex items-center gap-2">
                        <button
                          type="button"
                          onClick={() => {
                            setTranscript(item.raw_transcript);
                            setResult(item);
                            setNav("studio");
                          }}
                          className="bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
                        >
                          OPEN
                        </button>
                        <button
                          type="button"
                          onClick={() => void handleDeleteHistory(item.id)}
                          className="border border-[var(--line)] p-1.5 text-[var(--ink-3)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {nav === "settings" && (
            <SettingsModal
              settings={settings}
              profiles={profiles}
              whisperStatus={whisperStatus}
              isDownloadingWhisper={isDownloadingWhisper}
              whisperProgress={whisperProgress}
              onDownloadWhisper={handleDownloadWhisper}
              onSave={handleSaveSettings}
              isPage
            />
          )}
        </div>
      </main>

      {/* Monochrome Telemetry Footer */}
      <footer className="flex h-[28px] shrink-0 items-center justify-between border-t border-[var(--line)] bg-[#0A0A0A] px-4 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase">
        <div className="flex items-center gap-4">
          <span>FORGE: LOCAL WORDING (ZERO-KEY)</span>
          <button
            type="button"
            onClick={() => setShowSettingsModal(true)}
            className="transition-colors hover:text-[#EBEBEB]"
          >
            STT:{" "}
            {settings.whisper_engine === "python_cli"
              ? `CLI ${settings.whisper_model}`
              : whisperStatus?.downloaded
                ? `WHISPER ${whisperStatus.model}`
                : `GET ${settings.whisper_model}`}
          </button>
          <span>DSP: {settings.noise_suppression_enabled ? "ON" : "OFF"}</span>
          <button
            type="button"
            onClick={() => setShowSettingsModal(true)}
            className="transition-colors hover:text-[#EBEBEB]"
          >
            BRAIN:{" "}
            {(() => {
              const emb = brainStatuses.some(
                (b) => b.kind === "embeddings" && b.active
              );
              const slm = brainStatuses.find(
                (b) => b.kind === "slm" && b.active
              );
              if (emb && slm) return `MINILM + ${slm.id.toUpperCase()}`;
              if (slm) return slm.id.toUpperCase();
              if (emb) return "MINILM";
              return "GET LOCAL AI";
            })()}
          </button>
        </div>
        <div className="flex items-center gap-4">
          <span>ENGINE: {activeProfile ? activeProfile.name : "NONE"}</span>
          <span>WEB: {enableWebResearch ? "DDG ZERO-KEY" : "OFFLINE"}</span>
        </div>
      </footer>

      {showSettingsModal && (
        <SettingsModal
          settings={settings}
          profiles={profiles}
          whisperStatus={whisperStatus}
          isDownloadingWhisper={isDownloadingWhisper}
          whisperProgress={whisperProgress}
          onDownloadWhisper={handleDownloadWhisper}
          onSave={async (updated) => {
            await handleSaveSettings(updated);
            setShowSettingsModal(false);
          }}
          onClose={() => setShowSettingsModal(false)}
        />
      )}

      <AppTutorialModal
        open={tutorialOpen}
        onClose={handleCloseTutorial}
        isRecording={isRecording}
        isTranscribing={isTranscribing}
        liveInterimText={liveInterimText}
        transcript={transcript}
        targetAi={targetAi}
        onToggleRecord={() => void handleToggleRecord()}
        onApplyToStudio={(cleanedText, synthesized) => {
          setTranscript(cleanedText);
          setResult(synthesized);
          setNav("studio");
        }}
      />
    </div>
  );
}

export default App;
