import React, { useCallback, useEffect, useState } from "react";
import { Check, Download, Loader2, Plus, RefreshCw, Save, Trash2, Upload, X } from "lucide-react";

import { api, copyToClipboard } from "../api";
import type {
  AppSettings,
  BrainDownloadProgress,
  BrainModelStatus,
  EngineProfile,
  HardwareAccelStatus,
  HubStatus,
  HubSyncSummary,
  MemoryStore,
  UpdateDownloadProgress,
  UpdateStatus,
  VoiceMacro,
  WhisperDownloadProgress,
  WhisperModelStatus,
} from "../types";

interface SettingsModalProps {
  settings: AppSettings;
  profiles?: EngineProfile[];
  whisperStatus: WhisperModelStatus | null;
  isDownloadingWhisper: boolean;
  whisperProgress: WhisperDownloadProgress | null;
  onDownloadWhisper: (model: string) => Promise<void>;
  onSave: (updated: AppSettings) => Promise<void>;
  onClose?: () => void;
  isPage?: boolean;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  settings,
  profiles = [],
  whisperStatus,
  isDownloadingWhisper,
  whisperProgress,
  onDownloadWhisper,
  onSave,
  onClose,
  isPage = false,
}) => {
  const [form, setForm] = useState<AppSettings>({ ...settings });
  const [modelStatus, setModelStatus] = useState<WhisperModelStatus | null>(
    whisperStatus
  );
  const [saving, setSaving] = useState(false);
  const [hwStatus, setHwStatus] = useState<HardwareAccelStatus | null>(null);
  const [statusNote, setStatusNote] = useState<{
    ok: boolean;
    msg: string;
  } | null>(null);

  // Local Adaptive Memory & Private Sync state (no public prompt gallery)
  const [memory, setMemory] = useState<MemoryStore | null>(null);
  const [hubStatus, setHubStatus] = useState<HubStatus | null>(null);
  const [syncingMemory, setSyncingMemory] = useState(false);
  const [teachType, setTeachType] = useState("speech_repair");
  const [teachTrigger, setTeachTrigger] = useState("");
  const [teachReplacement, setTeachReplacement] = useState("");
  const [teachDomain, setTeachDomain] = useState("general");
  const [importOpen, setImportOpen] = useState(false);
  const [importJsonText, setImportJsonText] = useState("");
  const [memNote, setMemNote] = useState<string | null>(null);

  // Voice Macros state
  const [voiceMacros, setVoiceMacros] = useState<VoiceMacro[]>([]);
  const [macroName, setMacroName] = useState("");
  const [macroTrigger, setMacroTrigger] = useState("");
  const [macroAi, setMacroAi] = useState("");
  const [macroBrief, setMacroBrief] = useState("");
  const [macroProfileId, setMacroProfileId] = useState("");
  const [macroKw, setMacroKw] = useState("");

  // Signed Auto-Updater state
  const [updateStatus, setUpdateStatus] = useState<UpdateStatus | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateProgress, setUpdateProgress] =
    useState<UpdateDownloadProgress | null>(null);

  // Local Semantic Brain (Tier 1 MiniLM Embeddings + Tier 2 Qwen3 GGUF)
  const [brainStatuses, setBrainStatuses] = useState<BrainModelStatus[]>([]);
  const [downloadingBrainId, setDownloadingBrainId] = useState<string | null>(
    null
  );
  const [brainProgress, setBrainProgress] =
    useState<BrainDownloadProgress | null>(null);

  const loadMemoryAndStatus = useCallback(async () => {
    try {
      const m = await api.getMemorySnapshot();
      setMemory(m);
    } catch {
      // Ignore
    }
    try {
      const st = await api.testHubConnection();
      setHubStatus(st);
    } catch {
      // Ignore
    }
    try {
      const ms = await api.listVoiceMacros();
      setVoiceMacros(ms);
    } catch {
      // Ignore
    }
    try {
      const bs = await api.getLocalBrainStatus();
      setBrainStatuses(bs);
    } catch {
      // Ignore
    }
  }, []);

  useEffect(() => {
    api.getHardwareAccelStatus().then(setHwStatus).catch(() => {});
    void loadMemoryAndStatus();
    let unlisten: (() => void) | undefined;
    let unlistenBrain: (() => void) | undefined;
    api
      .onUpdateDownloadProgress((ev) => setUpdateProgress(ev))
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    api
      .onBrainDownloadProgress((ev) => setBrainProgress(ev))
      .then((fn) => {
        unlistenBrain = fn;
      })
      .catch(() => {});
    return () => {
      unlisten?.();
      unlistenBrain?.();
    };
  }, [loadMemoryAndStatus]);

  const handleDownloadBrain = async (modelId: string) => {
    setDownloadingBrainId(modelId);
    setBrainProgress(null);
    setStatusNote(null);
    try {
      await api.downloadLocalBrainModel(modelId);
      const updated = await api.getLocalBrainStatus();
      setBrainStatuses(updated);
      setStatusNote({ ok: true, msg: `Downloaded ${modelId} locally.` });
    } catch (err) {
      setStatusNote({ ok: false, msg: String(err) });
    } finally {
      setDownloadingBrainId(null);
      setBrainProgress(null);
    }
  };

  const handleDeleteBrain = async (modelId: string) => {
    try {
      const updated = await api.deleteLocalBrainModel(modelId);
      setBrainStatuses(updated);
    } catch (err) {
      setStatusNote({ ok: false, msg: String(err) });
    }
  };

  const handleSaveMacro = async () => {
    if (!macroTrigger.trim()) return;
    const extraKeywords = macroKw
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const updated = await api.saveVoiceMacro({
      id: `macro-${Date.now()}`,
      name: macroName.trim() || macroTrigger.trim(),
      trigger_phrase: macroTrigger.trim(),
      target_ai: macroAi || null,
      target_mode:
        macroBrief === "video"
          ? "video_production"
          : macroBrief === "web"
            ? "web_design"
            : macroBrief === "presentation"
              ? "presentation"
              : null,
      engine_profile_id: macroProfileId || null,
      open_brief: macroBrief || null,
      extra_keywords: extraKeywords,
      is_builtin: false,
    });
    setVoiceMacros(updated);
    setMacroName("");
    setMacroTrigger("");
    setMacroAi("");
    setMacroBrief("");
    setMacroProfileId("");
    setMacroKw("");
  };

  const handleDeleteMacro = async (id: string) => {
    const updated = await api.deleteVoiceMacro(id);
    setVoiceMacros(updated);
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    try {
      const st = await api.checkForUpdates();
      setUpdateStatus(st);
    } catch (err) {
      setStatusNote({ ok: false, msg: String(err) });
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleInstallUpdate = async () => {
    setInstallingUpdate(true);
    try {
      await api.installUpdate();
    } catch (err) {
      setStatusNote({ ok: false, msg: String(err) });
      setInstallingUpdate(false);
    }
  };

  const handleTeachRule = async () => {
    setMemNote(null);
    if (!teachTrigger.trim() || !teachReplacement.trim()) return;
    try {
      const updated = await api.teachMemoryRule(
        teachType,
        teachTrigger,
        teachReplacement,
        teachDomain
      );
      setMemory(updated);
      setTeachTrigger("");
      setTeachReplacement("");
      setMemNote("Learned rule saved locally.");
    } catch (err) {
      setMemNote(`! ${String(err)}`);
    }
  };

  const handleDeleteRule = async (trigger: string, replacement: string) => {
    try {
      const updated = await api.deleteMemoryRule(trigger, replacement);
      setMemory(updated);
    } catch (err) {
      setMemNote(`! ${String(err)}`);
    }
  };

  const handleExportMemory = async () => {
    const json = await api.exportMemoryJson();
    await copyToClipboard(json);
    setMemNote("Exported full learned Memory JSON to clipboard.");
  };

  const handleImportMemory = async () => {
    if (!importJsonText.trim()) return;
    try {
      const updated = await api.importMemoryJson(importJsonText);
      setMemory(updated);
      setImportJsonText("");
      setImportOpen(false);
      setMemNote("Merged imported Memory rules into local store.");
    } catch (err) {
      setMemNote(`! ${String(err)}`);
    }
  };

  const handleResetMemory = async () => {
    const fresh = await api.resetMemory();
    setMemory(fresh);
    setMemNote("Local memory reset to clean slate.");
  };

  const handleSyncLearnings = async () => {
    setSyncingMemory(true);
    setMemNote(null);
    try {
      const summary: HubSyncSummary = await api.syncHubLearnings();
      setMemNote(
        `Private sync complete · Pulled ${summary.pulled_learnings} anonymized rules · Contributed ${summary.pushed_learnings} rules (${summary.total_local_rules} active).`
      );
      await loadMemoryAndStatus();
    } catch (err) {
      setMemNote(`! ${String(err)}`);
    } finally {
      setSyncingMemory(false);
    }
  };

  useEffect(() => {
    api
      .getWhisperStatus(form.whisper_model)
      .then(setModelStatus)
      .catch(() => {});
  }, [form.whisper_model, whisperStatus]);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaving(true);
    try {
      await onSave(form);
      setStatusNote({ ok: true, msg: "Configuration saved locally." });
    } catch (err) {
      setStatusNote({ ok: false, msg: String(err) });
    } finally {
      setSaving(false);
    }
  };

  const content = (
    <form onSubmit={handleSave} className="space-y-6">
      <div className="flex items-center justify-between border-b border-[var(--line)] pb-4">
        <div>
          <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
            06 // IN-APP ENGINE &amp; WHISPER CONFIGURATION
          </h2>
          <p className="mt-1 text-xs text-[var(--ink-3)]">
            Local OpenAI Whisper &amp; wording engine · zero API keys.
          </p>
        </div>
        {onClose && !isPage && (
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 text-[var(--ink-3)] hover:text-[#EBEBEB]"
          >
            <X className="h-4 w-4" />
          </button>
        )}
      </div>

      {/* Section 1: Offline Whisper + Audio */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
            1. LOCAL OPENAI WHISPER &amp; MICROPHONE DSP
          </h3>
          {form.whisper_engine !== "python_cli" &&
            modelStatus &&
            (modelStatus.downloaded ? (
              <span className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-2.5 py-1 font-mono text-[10px] text-[#EBEBEB] uppercase">
                <Check className="h-3 w-3" />
                {modelStatus.model} READY ({modelStatus.size_mb} MB)
              </span>
            ) : (
              <button
                type="button"
                disabled={isDownloadingWhisper}
                onClick={() => void onDownloadWhisper(form.whisper_model)}
                className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium tracking-[0.08em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-50"
              >
                {isDownloadingWhisper ? (
                  <>
                    <Loader2 className="h-3 w-3 animate-spin" />
                    <span>
                      {whisperProgress?.file ?? form.whisper_model} ·{" "}
                      {whisperProgress?.percent ?? 0}%
                    </span>
                  </>
                ) : (
                  <>
                    <Download className="h-3 w-3" />
                    <span>
                      GET {form.whisper_model} ({modelStatus.size_mb} MB)
                    </span>
                  </>
                )}
              </button>
            ))}
        </div>

        <div className="grid gap-3 sm:grid-cols-3">
          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              Runtime
            </span>
            <select
              value={form.whisper_engine}
              onChange={(e) =>
                setForm({ ...form, whisper_engine: e.target.value })
              }
              className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="builtin">Built-in Rust Whisper (candle)</option>
              <option value="faster_whisper_cuda">
                RTX CUDA faster-whisper (float16 GPU)
              </option>
              <option value="python_cli">Local Python openai-whisper CLI</option>
            </select>
          </label>

          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              Model Size
            </span>
            <select
              value={form.whisper_model}
              onChange={(e) =>
                setForm({ ...form, whisper_model: e.target.value })
              }
              className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="tiny.en">tiny.en (~151 MB — Fastest)</option>
              <option value="base.en">base.en (~290 MB — Balanced)</option>
              <option value="small.en">small.en (~967 MB — High Accuracy)</option>
              <option value="large-v3-turbo">
                large-v3-turbo (~1.62 GB — Max Accuracy)
              </option>
            </select>
          </label>

          {form.whisper_engine === "python_cli" ? (
            <label className="block space-y-1 text-xs">
              <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
                CLI Device
              </span>
              <select
                value={form.whisper_python_device}
                onChange={(e) =>
                  setForm({ ...form, whisper_python_device: e.target.value })
                }
                className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
              >
                <option value="auto">Auto</option>
                <option value="cuda">CUDA GPU</option>
                <option value="cpu">CPU</option>
              </select>
            </label>
          ) : (
            <div className="flex items-end font-mono text-[10px] text-[var(--ink-3)]">
              {modelStatus ? `PATH: ${modelStatus.model_dir}` : ""}
            </div>
          )}
        </div>

        <div className="grid gap-3 pt-1 sm:grid-cols-3">
          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.noise_suppression_enabled}
              onChange={(e) =>
                setForm({
                  ...form,
                  noise_suppression_enabled: e.target.checked,
                })
              }
            />
            <span className="text-[var(--ink-2)]">
              DSP Noise Gate (80 Hz HPF)
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.mic_monitor_enabled}
              onChange={(e) =>
                setForm({ ...form, mic_monitor_enabled: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">Hear myself sidetone (OFF default)</span>
          </label>

          {form.mic_monitor_enabled && (
            <label className="flex items-center gap-3 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
              <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
                VOL
              </span>
              <input
                type="range"
                min={0}
                max={100}
                value={Math.round(form.mic_monitor_volume * 100)}
                onChange={(e) =>
                  setForm({
                    ...form,
                    mic_monitor_volume: Number(e.target.value) / 100,
                  })
                }
                className="flex-1"
              />
              <span className="w-8 text-right font-mono text-[11px] tabular-nums text-[#EBEBEB]">
                {Math.round(form.mic_monitor_volume * 100)}%
              </span>
            </label>
          )}
        </div>

        {/* GPU Acceleration, Hands-Free VAD, Mini-HUD & Micro-Sounds */}
        <div className="grid gap-3 pt-1 sm:grid-cols-2">
          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.auto_repair_speech}
              onChange={(e) =>
                setForm({ ...form, auto_repair_speech: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">
              Auto-repair stutters &amp; human speech guesses
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.sound_effects_enabled}
              onChange={(e) =>
                setForm({ ...form, sound_effects_enabled: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">
              Tactile hardware micro-sounds (&lt;20 ms synth)
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.hud_mode_enabled}
              onChange={(e) =>
                setForm({ ...form, hud_mode_enabled: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">
              Floating Mini-HUD on global hotkey
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.auto_paste_enabled}
              onChange={(e) =>
                setForm({ ...form, auto_paste_enabled: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">
              Auto-paste forged prompt into active editor
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.vad_auto_stop_enabled}
              onChange={(e) =>
                setForm({ ...form, vad_auto_stop_enabled: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">
              Hands-free VAD auto-stop on speech pause
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.auto_scrub_secrets}
              onChange={(e) =>
                setForm({ ...form, auto_scrub_secrets: e.target.checked })
              }
            />
            <span className="text-[var(--ink-2)]">
              Auto-scrub API keys, JWTs, passwords &amp; emails locally
            </span>
          </label>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <input
              type="checkbox"
              checked={form.minimize_to_tray_on_close}
              onChange={(e) =>
                setForm({
                  ...form,
                  minimize_to_tray_on_close: e.target.checked,
                })
              }
            />
            <span className="text-[var(--ink-2)]">
              Minimize to System Tray / Menu Bar when closing window
            </span>
          </label>

          <label className="flex items-center gap-3 border border-[var(--line)] bg-[#161616] px-3 py-2 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              VAD
            </span>
            <input
              type="range"
              min={1000}
              max={3500}
              step={100}
              value={form.vad_silence_ms}
              onChange={(e) =>
                setForm({
                  ...form,
                  vad_silence_ms: Number(e.target.value),
                })
              }
              className="flex-1"
            />
            <span className="w-12 text-right font-mono text-[11px] tabular-nums text-[#EBEBEB]">
              {(form.vad_silence_ms / 1000).toFixed(1)}s
            </span>
          </label>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-[10px] uppercase">
          <span className="text-[var(--ink-2)]">
            GPU: {hwStatus?.gpu_name ?? "CPU ONLY"} ·{" "}
            {hwStatus?.active_backend ?? "CHECKING..."}
          </span>
          <label className="flex cursor-pointer items-center gap-2 text-[var(--ink-3)]">
            <input
              type="checkbox"
              checked={form.whisper_prefer_gpu}
              onChange={(e) =>
                setForm({ ...form, whisper_prefer_gpu: e.target.checked })
              }
            />
            <span>PREFER GPU CUDA</span>
          </label>
        </div>
      </div>

      {/* Section 1B: Local Semantic Brain (Tier 1 MiniLM + Tier 2 Qwen3 GGUF) */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
              1B. LOCAL SEMANTIC BRAIN (ZERO API KEYS · OFFLINE)
            </h3>
            <p className="mt-1 text-[11px] text-[var(--ink-3)]">
              MiniLM embeddings (~87 MB) + Qwen3 Q8_0 GGUF via candle (smallest Qwen 4 open release is 35B MoE).
            </p>
          </div>
        </div>

        {(() => {
          const minilm = brainStatuses.find((b) => b.id === "minilm-l6-v2");
          const selectedSlmId = form.local_slm_model || "qwen3-0.6b";
          const slm = brainStatuses.find((b) => b.id === selectedSlmId);
          return (
            <div className="space-y-2.5">
              {/* Tier 1: MiniLM Embeddings */}
              <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2.5 text-xs">
                <label className="flex cursor-pointer items-center gap-2">
                  <input
                    type="checkbox"
                    checked={form.local_embeddings_enabled}
                    onChange={(e) =>
                      setForm({
                        ...form,
                        local_embeddings_enabled: e.target.checked,
                      })
                    }
                  />
                  <span className="text-[#EBEBEB]">
                    Tier 1: all-MiniLM-L6-v2 Embeddings (~87 MB · &lt;20ms)
                  </span>
                </label>
                <div className="flex items-center gap-1.5">
                  {minilm?.downloaded ? (
                    <>
                      <span className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] text-[#EBEBEB] uppercase">
                        <Check className="h-3 w-3" />
                        READY ({minilm.size_mb} MB)
                      </span>
                      <button
                        type="button"
                        onClick={() => void handleDeleteBrain("minilm-l6-v2")}
                        title="Remove MiniLM model"
                        className="border border-[var(--line)] bg-[#0A0A0A] p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                      >
                        <Trash2 className="h-3 w-3" />
                      </button>
                    </>
                  ) : (
                    <button
                      type="button"
                      disabled={downloadingBrainId !== null}
                      onClick={() => void handleDownloadBrain("minilm-l6-v2")}
                      className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-2.5 py-1 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
                    >
                      {downloadingBrainId === "minilm-l6-v2" ? (
                        <>
                          <Loader2 className="h-3 w-3 animate-spin" />
                          <span>{brainProgress?.percent ?? 0}%</span>
                        </>
                      ) : (
                        <>
                          <Download className="h-3 w-3" />
                          <span>GET 87 MB</span>
                        </>
                      )}
                    </button>
                  )}
                </div>
              </div>

              {/* Tier 2: Qwen3 Local GGUF Brain */}
              <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] px-3 py-2.5 text-xs">
                <div className="flex flex-wrap items-center gap-2.5">
                  <label className="flex cursor-pointer items-center gap-2">
                    <input
                      type="checkbox"
                      checked={form.local_slm_enabled}
                      onChange={(e) =>
                        setForm({ ...form, local_slm_enabled: e.target.checked })
                      }
                    />
                    <span className="text-[#EBEBEB]">Tier 2: Qwen3 Local Brain</span>
                  </label>
                  <select
                    value={selectedSlmId}
                    onChange={(e) =>
                      setForm({ ...form, local_slm_model: e.target.value })
                    }
                    className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 font-mono text-[11px] text-[#EBEBEB] outline-none"
                  >
                    <option value="qwen3-0.6b">Qwen3 0.6B Q8_0 (~621 MB · Fast)</option>
                    <option value="qwen3-1.7b">Qwen3 1.7B Q8_0 (~1.76 GB · Deep)</option>
                  </select>
                </div>
                <div className="flex items-center gap-1.5">
                  {slm?.downloaded ? (
                    <>
                      <span className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] text-[#EBEBEB] uppercase">
                        <Check className="h-3 w-3" />
                        READY ({slm.size_mb} MB)
                      </span>
                      <button
                        type="button"
                        onClick={() => void handleDeleteBrain(selectedSlmId)}
                        title="Remove Qwen3 model"
                        className="border border-[var(--line)] bg-[#0A0A0A] p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                      >
                        <Trash2 className="h-3 w-3" />
                      </button>
                    </>
                  ) : (
                    <button
                      type="button"
                      disabled={downloadingBrainId !== null}
                      onClick={() => void handleDownloadBrain(selectedSlmId)}
                      className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-2.5 py-1 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
                    >
                      {downloadingBrainId === selectedSlmId ? (
                        <>
                          <Loader2 className="h-3 w-3 animate-spin" />
                          <span>{brainProgress?.percent ?? 0}%</span>
                        </>
                      ) : (
                        <>
                          <Download className="h-3 w-3" />
                          <span>
                            GET {selectedSlmId === "qwen3-1.7b" ? "1.76 GB" : "621 MB"}
                          </span>
                        </>
                      )}
                    </button>
                  )}
                </div>
              </div>
            </div>
          );
        })()}
      </div>

      {/* Section 2: Wording & Research */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
          2. WORDING &amp; ZERO-KEY WEB RESEARCH
        </h3>
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="flex cursor-pointer items-center gap-2.5 border border-[var(--line)] bg-[#161616] px-3 py-2.5 text-xs">
            <input
              type="checkbox"
              checked={form.strict_unslop}
              onChange={(e) =>
                setForm({ ...form, strict_unslop: e.target.checked })
              }
            />
            <span className="text-[#EBEBEB]">Strict unslop filter</span>
          </label>

          <label className="flex cursor-pointer items-center gap-2.5 border border-[var(--line)] bg-[#161616] px-3 py-2.5 text-xs">
            <input
              type="checkbox"
              checked={form.enable_web_research}
              onChange={(e) =>
                setForm({ ...form, enable_web_research: e.target.checked })
              }
            />
            <span className="text-[#EBEBEB]">
              DuckDuckGo web research (zero-key)
            </span>
          </label>
        </div>
      </div>

      {/* Section 3: cursor/plugins + Hotkey */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
          3. GITHUB CURSOR/PLUGINS SKILLS &amp; GLOBAL HOTKEY
        </h3>
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              GitHub Repo
            </span>
            <input
              type="text"
              value={form.pstack_repo}
              onChange={(e) => setForm({ ...form, pstack_repo: e.target.value })}
              className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            />
          </label>
          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              Skills Path
            </span>
            <input
              type="text"
              value={form.pstack_path}
              onChange={(e) => setForm({ ...form, pstack_path: e.target.value })}
              placeholder="(blank = entire cursor/plugins repo)"
              className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            />
          </label>
          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              GitHub Token (Optional)
            </span>
            <input
              type="password"
              value={form.github_token ?? ""}
              onChange={(e) =>
                setForm({
                  ...form,
                  github_token: e.target.value.trim() || null,
                })
              }
              placeholder="Optional"
              className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            />
          </label>
          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              Global PTT Hotkey
            </span>
            <input
              type="text"
              value={form.hotkey}
              onChange={(e) => setForm({ ...form, hotkey: e.target.value })}
              className="w-full border border-[var(--line)] bg-[#161616] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            />
          </label>
        </div>
      </div>

      {/* Section 4: Local Adaptive Memory & Private Learning Sync */}
      <div className="space-y-4 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
              4. LOCAL ADAPTIVE MEMORY &amp; PRIVATE LEARNING SYNC
            </h3>
            <p className="mt-1 text-[11px] text-[var(--ink-3)]">
              Prompts stay private and are added to the learning DB only after you
              explicitly confirm they worked.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <span className="border border-[var(--line)] bg-[#161616] px-2.5 py-1 font-mono text-[10px] text-[var(--ink-2)] uppercase">
              {hubStatus?.reachable
                ? `SYNC READY · ${hubStatus.learning_count} RULES`
                : "LOCAL MEMORY ONLY"}
            </span>
            <button
              type="button"
              disabled={syncingMemory}
              onClick={() => void handleSyncLearnings()}
              className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium tracking-[0.08em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
            >
              <RefreshCw className={`h-3 w-3 ${syncingMemory ? "animate-spin" : ""}`} />
              <span>{syncingMemory ? "SYNCING..." : "SYNC ANONYMIZED LEARNINGS"}</span>
            </button>
          </div>
        </div>

        <div className="border border-[var(--line)] bg-[#161616] px-3.5 py-2.5 font-mono text-[10px] text-[var(--ink-2)] uppercase">
          PRIVATE TELEMETRY ACTIVE · T&amp;C v{settings.terms_accepted_version || "1.0"} ACCEPTED
          {settings.client_install_id
            ? ` · INSTALL ID ${settings.client_install_id.slice(0, 8)}`
            : ""}
        </div>

        {memNote && (
          <div className="border border-[var(--line-strong)] bg-[#161616] px-3.5 py-2 font-mono text-xs text-[#EBEBEB]">
            {memNote.startsWith("! ") ? memNote : `✓ ${memNote}`}
          </div>
        )}

        {memory && (
          <div className="space-y-3">
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
              {[
                ["TOTAL FORGES", memory.total_forges],
                ["POSITIVE OUTCOMES", memory.total_positive_feedback],
                ["COPIED PROMPTS", memory.total_copies],
                ["LEARNED RULES", memory.phrase_pairs.length],
              ].map(([lbl, val]) => (
                <div
                  key={String(lbl)}
                  className="border border-[var(--line)] bg-[#161616] p-3"
                >
                  <div className="font-mono text-[9.5px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
                    {lbl}
                  </div>
                  <div className="mt-1 font-mono text-lg font-medium tabular-nums text-[#EBEBEB]">
                    {val}
                  </div>
                </div>
              ))}
            </div>

            <div className="space-y-2.5 border border-[var(--line)] bg-[#161616] p-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <span className="font-mono text-[10px] tracking-[0.12em] text-[#EBEBEB] uppercase">
                  TEACH PROMPTFORGE DIRECTLY (LOCAL MEMORY)
                </span>
                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    onClick={() => void handleExportMemory()}
                    className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 font-mono text-[10px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  >
                    <Download className="h-3 w-3" />
                    <span>EXPORT JSON</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => setImportOpen((v) => !v)}
                    className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 font-mono text-[10px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  >
                    <Upload className="h-3 w-3" />
                    <span>IMPORT JSON</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => void handleResetMemory()}
                    className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 font-mono text-[10px] text-[var(--ink-3)] uppercase hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
                  >
                    RESET
                  </button>
                </div>
              </div>

              {importOpen && (
                <div className="space-y-2 border border-[var(--line-strong)] bg-[#0A0A0A] p-2.5">
                  <textarea
                    rows={3}
                    value={importJsonText}
                    onChange={(e) => setImportJsonText(e.target.value)}
                    placeholder="Paste exported memory JSON here to merge learned rules..."
                    className="w-full border border-[var(--line)] bg-[#161616] p-2 font-mono text-xs text-[#EBEBEB] outline-none"
                  />
                  <button
                    type="button"
                    onClick={() => void handleImportMemory()}
                    className="bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase"
                  >
                    MERGE INTO MEMORY
                  </button>
                </div>
              )}

              <div className="grid gap-2 sm:grid-cols-12">
                <select
                  value={teachType}
                  onChange={(e) => setTeachType(e.target.value)}
                  className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-1.5 font-mono text-xs text-[#EBEBEB] outline-none sm:col-span-3"
                >
                  <option value="speech_repair">Speech Repair</option>
                  <option value="wording_upgrade">Wording Upgrade</option>
                  <option value="precision_pick">Precision Preference</option>
                  <option value="technique">Domain Technique</option>
                </select>
                <input
                  type="text"
                  value={teachTrigger}
                  onChange={(e) => setTeachTrigger(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      void handleTeachRule();
                    }
                  }}
                  placeholder="When I say (e.g. 'lumengi')"
                  className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-3"
                />
                <input
                  type="text"
                  value={teachReplacement}
                  onChange={(e) => setTeachReplacement(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      void handleTeachRule();
                    }
                  }}
                  placeholder="Learn replacement / injected term..."
                  className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-4"
                />
                <button
                  type="button"
                  onClick={() => void handleTeachRule()}
                  className="inline-flex items-center justify-center gap-1 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white sm:col-span-2"
                >
                  <Plus className="h-3 w-3" />
                  <span>TEACH</span>
                </button>
              </div>
              <input
                type="text"
                value={teachDomain}
                onChange={(e) => setTeachDomain(e.target.value)}
                placeholder="Domain id (e.g. graphics_shaders, game_combat, engine_systems, general)"
                className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[var(--ink-2)] placeholder-[var(--ink-3)] outline-none"
              />
            </div>

            {memory.phrase_pairs.length > 0 && (
              <div className="max-h-52 divide-y divide-[var(--line)] overflow-y-auto border border-[var(--line)] bg-[#161616]">
                {memory.phrase_pairs.map((p, idx) => (
                  <div
                    key={`${p.pattern_type}-${p.trigger}-${idx}`}
                    className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 text-xs"
                  >
                    <div className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
                      <span className="border border-[var(--line)] px-1.5 py-0.5 text-[9px] uppercase text-[var(--ink-3)]">
                        {p.source} · {p.pattern_type}
                      </span>
                      <span className="text-[var(--ink-3)] line-through">
                        &ldquo;{p.trigger}&rdquo;
                      </span>
                      <span className="text-[#EBEBEB]">→ {p.replacement}</span>
                    </div>
                    <div className="flex items-center gap-2 font-mono text-[10px]">
                      <span className="tabular-nums text-[var(--ink-3)]">
                        {p.uses}x
                      </span>
                      <button
                        type="button"
                        onClick={() => void handleDeleteRule(p.trigger, p.replacement)}
                        className="p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            )}

            {memory.term_weights.length > 0 && (
              <div className="border border-[var(--line)] bg-[#161616] p-3">
                <div className="mb-2 font-mono text-[9.5px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
                  RANKED TERM MEMORY ({memory.term_weights.length})
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {memory.term_weights.slice(0, 24).map((t) => (
                    <span
                      key={t.term}
                      className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] tabular-nums text-[#EBEBEB]"
                    >
                      {t.term} · +{t.accepted + t.positive_outcomes + t.copies} / -{t.dismissed}
                    </span>
                  ))}
                </div>
              </div>
            )}
          </div>
        )}
      </div>

      {/* Section 5: Voice Macros & Project Triggers */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <div>
          <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
            5. VOICE MACROS &amp; PROJECT TRIGGERS ({voiceMacros.length})
          </h3>
          <p className="mt-1 text-[11px] text-[var(--ink-3)]">
            Trigger phrases auto-switch Engine Profile, Target AI, and Brief.
          </p>
        </div>

        <div className="grid gap-2 sm:grid-cols-12">
          <input
            type="text"
            value={macroTrigger}
            onChange={(e) => setMacroTrigger(e.target.value)}
            placeholder="Trigger phrase (e.g. 'for my roblox game')"
            className="border border-[var(--line)] bg-[#161616] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-4"
          />
          <input
            type="text"
            value={macroName}
            onChange={(e) => setMacroName(e.target.value)}
            placeholder="Label (e.g. Roblox Studio)"
            className="border border-[var(--line)] bg-[#161616] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-3"
          />
          <select
            value={macroAi}
            onChange={(e) => setMacroAi(e.target.value)}
            className="border border-[var(--line)] bg-[#161616] px-2 py-1.5 font-mono text-xs text-[#EBEBEB] outline-none sm:col-span-2"
          >
            <option value="">Any AI</option>
            <option value="claude">Claude</option>
            <option value="chatgpt">ChatGPT</option>
            <option value="gemini">Gemini</option>
            <option value="deepseek">DeepSeek</option>
            <option value="kimi">Kimi</option>
            <option value="video_ai">Video AI</option>
          </select>
          <select
            value={macroBrief}
            onChange={(e) => setMacroBrief(e.target.value)}
            className="border border-[var(--line)] bg-[#161616] px-2 py-1.5 font-mono text-xs text-[#EBEBEB] outline-none sm:col-span-3"
          >
            <option value="">No Auto-Brief</option>
            <option value="game">Open Game Brief</option>
            <option value="web">Open Web Brief</option>
            <option value="video">Open Video Director</option>
            <option value="presentation">Open Deck Brief</option>
            <option value="bug">Open Bug Triage</option>
          </select>
        </div>

        <div className="grid gap-2 sm:grid-cols-12">
          <select
            value={macroProfileId}
            onChange={(e) => setMacroProfileId(e.target.value)}
            className="border border-[var(--line)] bg-[#161616] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] outline-none sm:col-span-4"
          >
            <option value="">No Engine Profile Switch</option>
            {profiles.map((p) => (
              <option key={p.id} value={p.id}>
                Engine: {p.name}
              </option>
            ))}
          </select>
          <input
            type="text"
            value={macroKw}
            onChange={(e) => setMacroKw(e.target.value)}
            placeholder="Auto-inject keywords (comma separated, optional)"
            className="border border-[var(--line)] bg-[#161616] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-6"
          />
          <button
            type="button"
            onClick={() => void handleSaveMacro()}
            className="inline-flex items-center justify-center gap-1 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white sm:col-span-2"
          >
            <Plus className="h-3 w-3" />
            <span>ADD MACRO</span>
          </button>
        </div>

        {voiceMacros.length > 0 && (
          <div className="max-h-44 divide-y divide-[var(--line)] overflow-y-auto border border-[var(--line)] bg-[#161616]">
            {voiceMacros.map((m) => (
              <div
                key={m.id}
                className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 font-mono text-[10.5px]"
              >
                <div className="flex flex-wrap items-center gap-2">
                  <span className="border border-[var(--line)] px-1.5 py-0.5 text-[9px] text-[var(--ink-3)] uppercase">
                    {m.is_builtin ? "BUILTIN" : "CUSTOM"}
                  </span>
                  <span className="text-[#EBEBEB]">&ldquo;{m.trigger_phrase}&rdquo;</span>
                  <span className="text-[var(--ink-3)]">→ {m.name}</span>
                  {m.open_brief && (
                    <span className="border border-[var(--line)] bg-[#0A0A0A] px-1.5 py-0.5 text-[9px] text-[var(--ink-2)] uppercase">
                      {m.open_brief} BRIEF
                    </span>
                  )}
                </div>
                {!m.is_builtin && (
                  <button
                    type="button"
                    onClick={() => void handleDeleteMacro(m.id)}
                    className="p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Section 6: Signed Multi-OS Auto-Updater */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
              6. SOFTWARE UPDATES (SIGNED IN-APP AUTO-UPDATER)
            </h3>
            <p className="mt-1 text-[11px] text-[var(--ink-3)]">
              Signed GitHub Releases auto-updater (Windows, macOS, Linux).
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={checkingUpdate || installingUpdate}
              onClick={() => void handleCheckUpdates()}
              className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-3 py-1.5 font-mono text-[10px] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-45"
            >
              <RefreshCw className={`h-3 w-3 ${checkingUpdate ? "animate-spin" : ""}`} />
              <span>{checkingUpdate ? "CHECKING..." : "CHECK FOR UPDATES"}</span>
            </button>
            {updateStatus?.update_available && updateStatus.can_auto_install && (
              <button
                type="button"
                disabled={installingUpdate}
                onClick={() => void handleInstallUpdate()}
                className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
              >
                <Download className="h-3 w-3" />
                <span>
                  {installingUpdate
                    ? `INSTALLING ${updateProgress?.percent ?? 0}%`
                    : `INSTALL v${updateStatus.latest_version} & RESTART`}
                </span>
              </button>
            )}
          </div>
        </div>

        {updateStatus && (
          <div className="border border-[var(--line)] bg-[#161616] px-3.5 py-2.5 font-mono text-[10.5px] text-[#EBEBEB]">
            <div>
              CURRENT: v{updateStatus.current_version} · LATEST: v
              {updateStatus.latest_version} · {updateStatus.message}
            </div>
            {updateStatus.update_available && !updateStatus.can_auto_install && (
              <a
                href={updateStatus.download_url}
                target="_blank"
                rel="noreferrer"
                className="mt-1 inline-block text-[var(--ink-2)] underline hover:text-[#EBEBEB]"
              >
                OPEN GITHUB RELEASES DOWNLOAD PAGE -&gt;
              </a>
            )}
          </div>
        )}
      </div>

      {statusNote && (
        <div
          className={`border px-3.5 py-2.5 font-mono text-xs ${
            statusNote.ok
              ? "border-[#EBEBEB] bg-[#0A0A0A] text-[#EBEBEB]"
              : "border-[var(--line-strong)] bg-[#0A0A0A] text-[var(--ink-2)]"
          }`}
        >
          {statusNote.ok ? "✓ " : "! "}
          {statusNote.msg}
        </div>
      )}

      <div className="flex justify-end gap-2">
        {onClose && !isPage && (
          <button
            type="button"
            onClick={onClose}
            className="border border-[var(--line)] px-4 py-2 font-mono text-[11px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
          >
            CANCEL
          </button>
        )}
        <button
          type="submit"
          disabled={saving}
          className="inline-flex items-center gap-2 bg-[#EBEBEB] px-5 py-2 font-mono text-[11px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase transition-colors hover:bg-white disabled:opacity-45"
        >
          <Save className="h-3.5 w-3.5" />
          <span>{saving ? "SAVING..." : "SAVE SETTINGS"}</span>
        </button>
      </div>
    </form>
  );

  if (isPage) {
    return (
      <div className="border border-[var(--line)] bg-[#161616] p-6">
        {content}
      </div>
    );
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-[#0A0A0A]/85 p-4">
      <div className="max-h-[90vh] w-full max-w-3xl overflow-y-auto border border-[var(--line-strong)] bg-[#161616] p-6">
        {content}
      </div>
    </div>
  );
};
