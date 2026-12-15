import React, { useEffect, useState } from "react";
import { Check, Download, Loader2, Save, X } from "lucide-react";

import { api } from "../api";
import type {
  AppSettings,
  HardwareAccelStatus,
  WhisperDownloadProgress,
  WhisperModelStatus,
} from "../types";

interface SettingsModalProps {
  settings: AppSettings;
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

  useEffect(() => {
    api.getHardwareAccelStatus().then(setHwStatus).catch(() => {});
  }, []);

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
            100% local wording &amp; OpenAI Whisper voice recognition — zero API
            keys required.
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
            <span className="text-[var(--ink-2)]">Hear myself sidetone</span>
          </label>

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

      {/* Section 2: Wording & Research */}
      <div className="space-y-3 border border-[var(--line)] bg-[#0A0A0A] p-4">
        <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
          2. WORDING &amp; ZERO-KEY WEB RESEARCH
        </h3>
        <div className="grid gap-3 sm:grid-cols-2">
          <label className="flex cursor-pointer items-start gap-2.5 border border-[var(--line)] bg-[#161616] p-3 text-xs">
            <input
              type="checkbox"
              checked={form.strict_unslop}
              onChange={(e) =>
                setForm({ ...form, strict_unslop: e.target.checked })
              }
              className="mt-0.5"
            />
            <div>
              <div className="font-medium text-[#EBEBEB]">
                Strict `unslop` Filter
              </div>
              <p className="mt-0.5 text-[11px] text-[var(--ink-3)]">
                Replaces vague buzzwords with measurable engineering phrasing.
              </p>
            </div>
          </label>

          <label className="flex cursor-pointer items-start gap-2.5 border border-[var(--line)] bg-[#161616] p-3 text-xs">
            <input
              type="checkbox"
              checked={form.enable_web_research}
              onChange={(e) =>
                setForm({ ...form, enable_web_research: e.target.checked })
              }
              className="mt-0.5"
            />
            <div>
              <div className="font-medium text-[#EBEBEB]">
                DuckDuckGo Research (Zero-Key)
              </div>
              <p className="mt-0.5 text-[11px] text-[var(--ink-3)]">
                Mines practitioner terms and techniques directly from live web
                results.
              </p>
            </div>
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
