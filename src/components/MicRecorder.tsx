import React from "react";
import {
  Mic,
  Square,
  RefreshCw,
  Loader2,
  Download,
  Headphones,
  Volume2,
  VolumeX,
  Play,
  AudioWaveform,
} from "lucide-react";

import type { WhisperDownloadProgress, WhisperModelStatus } from "../types";

interface MicRecorderProps {
  isRecording: boolean;
  isTranscribing: boolean;
  isPreviewingMic: boolean;
  hasLastRecording: boolean;
  isPlayingRecording: boolean;
  monitorEnabled: boolean;
  monitorVolume: number;
  noiseSuppressionEnabled: boolean;
  audioLevel: number;
  elapsedSecs: number;
  microphones: string[];
  selectedMic: string | null;
  hotkey: string;
  whisperEngine: string;
  whisperStatus: WhisperModelStatus | null;
  isDownloadingWhisper: boolean;
  whisperProgress: WhisperDownloadProgress | null;
  onDownloadWhisper: () => void;
  onSelectMic: (mic: string | null) => void;
  onRefreshMics: () => void;
  onToggleRecord: () => void;
  onTogglePreview: () => void;
  onChangeMonitor: (enabled: boolean, volume: number) => void;
  onToggleNoiseSuppression: (enabled: boolean) => void;
  onTogglePlayLastRecording: () => void;
  onPickSample: (sample: string) => void;
}

const SAMPLE_PROMPTS = [
  {
    label: "COMBAT",
    text: "Um I want to build a really good melee combat system with parrying, hit stop, and input buffering so it feels tight like Sekiro and doesn't lag.",
  },
  {
    label: "SHADERS",
    text: "Optimize our shadow cascades and async compute pass so frame pacing stays locked at 60 fps without shimmer.",
  },
  {
    label: "NETCODE",
    text: "Make a lag-compensated projectile system that prevents rubberbanding during ping spikes.",
  },
  {
    label: "LIGHTING",
    text: "I want realistic bouncing light and crisp lighting in my game.",
  },
];

function formatTimer(secs: number): string {
  const total = Math.max(0, Math.floor(secs));
  const m = Math.floor(total / 60);
  const s = total % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export const MicRecorder: React.FC<MicRecorderProps> = ({
  isRecording,
  isTranscribing,
  isPreviewingMic,
  hasLastRecording,
  isPlayingRecording,
  monitorEnabled,
  monitorVolume,
  noiseSuppressionEnabled,
  audioLevel,
  elapsedSecs,
  microphones,
  selectedMic,
  hotkey,
  whisperEngine,
  whisperStatus,
  isDownloadingWhisper,
  whisperProgress,
  onDownloadWhisper,
  onSelectMic,
  onRefreshMics,
  onToggleRecord,
  onTogglePreview,
  onChangeMonitor,
  onToggleNoiseSuppression,
  onTogglePlayLastRecording,
  onPickSample,
}) => {
  const bars = 32;
  const needsModelDownload =
    whisperEngine !== "python_cli" &&
    whisperStatus !== null &&
    !whisperStatus.downloaded;
  const meterActive = isRecording || isPreviewingMic;

  return (
    <section className="border border-[var(--line)] bg-[#161616]">
      {/* Primary Instrument Row */}
      <div className="flex flex-wrap items-center justify-between gap-4 px-5 py-4">
        <div className="flex flex-wrap items-center gap-4">
          <button
            type="button"
            disabled={isTranscribing || isDownloadingWhisper}
            onClick={onToggleRecord}
            className={`inline-flex h-10 items-center gap-2.5 px-5 font-mono text-xs font-medium tracking-[0.12em] uppercase transition-colors disabled:opacity-45 ${
              isRecording
                ? "border border-[#EBEBEB] bg-[#0A0A0A] text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                : isTranscribing
                  ? "cursor-wait border border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)]"
                  : "bg-[#EBEBEB] text-[#0A0A0A] hover:bg-white"
            }`}
          >
            {isTranscribing ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                <span>TRANSCRIBING</span>
              </>
            ) : isRecording ? (
              <>
                <span className="h-2 w-2 animate-pulse bg-[#EBEBEB]" />
                <span>STOP</span>
                <span className="tabular-nums text-[var(--ink-2)]">
                  {formatTimer(elapsedSecs)}
                </span>
              </>
            ) : (
              <>
                <Mic className="h-3.5 w-3.5" />
                <span>SPEAK</span>
              </>
            )}
          </button>

          {/* Precision 32-Bar Oscilloscope */}
          <div
            aria-label="Live microphone meter"
            className="flex h-10 items-center gap-[3px] border border-[var(--line)] bg-[#0A0A0A] px-3"
          >
            {Array.from({ length: bars }).map((_, idx) => {
              const centerBias =
                1 - Math.abs(idx - (bars - 1) / 2) / ((bars - 1) / 2);
              const wave = meterActive
                ? Math.max(
                    0.08,
                    Math.min(
                      1,
                      audioLevel *
                        (0.55 + 0.65 * centerBias) *
                        (0.68 + ((idx * 37) % 5) * 0.12)
                    )
                  )
                : 0.08;
              return (
                <span
                  key={idx}
                  className="w-[2px] transition-all duration-75"
                  style={{
                    height: `${Math.round(wave * 24) + 3}px`,
                    backgroundColor: meterActive
                      ? "#EBEBEB"
                      : "rgba(235, 235, 235, 0.14)",
                  }}
                />
              );
            })}
          </div>
        </div>

        {/* Device, Whisper Status & Hotkey */}
        <div className="flex flex-wrap items-center gap-2.5">
          {whisperEngine === "python_cli" ? (
            <span className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              WHISPER CLI · {whisperStatus?.model ?? "READY"}
            </span>
          ) : needsModelDownload ? (
            <button
              type="button"
              disabled={isDownloadingWhisper}
              onClick={onDownloadWhisper}
              className="inline-flex items-center gap-2 border border-[#EBEBEB] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[#EBEBEB] uppercase transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-55"
            >
              {isDownloadingWhisper ? (
                <>
                  <Loader2 className="h-3 w-3 animate-spin" />
                  <span className="tabular-nums">
                    {whisperProgress?.file ?? whisperStatus?.model} ·{" "}
                    {whisperProgress?.percent ?? 0}%
                  </span>
                </>
              ) : (
                <>
                  <Download className="h-3 w-3" />
                  <span>
                    GET WHISPER {whisperStatus?.model} ({whisperStatus?.size_mb}M)
                  </span>
                </>
              )}
            </button>
          ) : whisperStatus?.downloaded ? (
            <span className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              WHISPER {whisperStatus.model} · READY
            </span>
          ) : null}

          <div className="flex items-center border border-[var(--line)] bg-[#0A0A0A]">
            <select
              value={selectedMic ?? ""}
              onChange={(e) => onSelectMic(e.target.value || null)}
              disabled={isRecording || isPreviewingMic}
              aria-label="Select microphone"
              className="max-w-[180px] bg-transparent px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none"
            >
              <option value="" className="bg-[#0A0A0A]">
                Default Input
              </option>
              {microphones.map((m) => (
                <option key={m} value={m} className="bg-[#0A0A0A]">
                  {m}
                </option>
              ))}
            </select>
            <button
              type="button"
              onClick={onRefreshMics}
              title="Refresh microphones"
              className="border-l border-[var(--line)] p-1.5 text-[var(--ink-3)] transition-colors hover:text-[#EBEBEB]"
            >
              <RefreshCw className="h-3 w-3" />
            </button>
          </div>

          <span className="hidden border border-[var(--line)] px-2 py-1.5 font-mono text-[10px] tracking-[0.08em] text-[var(--ink-3)] uppercase sm:inline-block">
            {hotkey.replace("CommandOrControl", "CTRL")}
          </span>
        </div>
      </div>

      {/* Hardware Switches Strip: Hear Myself + Noise Suppression + Replay + Samples */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--line)] bg-[#0A0A0A]/45 px-5 py-2.5">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            disabled={isRecording || isTranscribing}
            onClick={onTogglePreview}
            className={`inline-flex items-center gap-1.5 border px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors disabled:opacity-35 ${
              isPreviewingMic
                ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                : "border-[var(--line)] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
            }`}
          >
            <Headphones className="h-3 w-3" />
            <span>{isPreviewingMic ? "LISTENING · STOP" : "HEAR MYSELF"}</span>
          </button>

          <button
            type="button"
            onClick={() => onToggleNoiseSuppression(!noiseSuppressionEnabled)}
            title="Real-time 80 Hz high-pass, adaptive noise gate & vocal clarity DSP"
            className={`inline-flex items-center gap-1.5 border px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
              noiseSuppressionEnabled
                ? "border-[var(--line-strong)] bg-[#161616] text-[#EBEBEB]"
                : "border-[var(--line)] text-[var(--ink-3)] hover:text-[var(--ink-2)]"
            }`}
          >
            <AudioWaveform className="h-3 w-3" />
            <span>NOISE GATE · {noiseSuppressionEnabled ? "ON" : "OFF"}</span>
          </button>

          <button
            type="button"
            onClick={() => onChangeMonitor(!monitorEnabled, monitorVolume)}
            title="Hear your voice while recording"
            className={`inline-flex items-center gap-1.5 border px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
              monitorEnabled
                ? "border-[var(--line-strong)] bg-[#161616] text-[#EBEBEB]"
                : "border-[var(--line)] text-[var(--ink-3)] hover:text-[var(--ink-2)]"
            }`}
          >
            {monitorEnabled ? (
              <Volume2 className="h-3 w-3" />
            ) : (
              <VolumeX className="h-3 w-3" />
            )}
            <span>SIDETONE · {monitorEnabled ? "ON" : "OFF"}</span>
          </button>

          {(monitorEnabled || isPreviewingMic) && (
            <div className="flex items-center gap-2 border border-[var(--line)] px-2.5 py-1">
              <span className="font-mono text-[10px] tracking-[0.08em] text-[var(--ink-3)] uppercase">
                VOL
              </span>
              <input
                type="range"
                min={0}
                max={100}
                value={Math.round(monitorVolume * 100)}
                onChange={(e) =>
                  onChangeMonitor(monitorEnabled, Number(e.target.value) / 100)
                }
                aria-label="Monitor volume"
                className="w-16"
              />
              <span className="w-7 text-right font-mono text-[10px] tabular-nums text-[var(--ink-2)]">
                {Math.round(monitorVolume * 100)}%
              </span>
            </div>
          )}

          <button
            type="button"
            disabled={!hasLastRecording}
            onClick={onTogglePlayLastRecording}
            className={`inline-flex items-center gap-1.5 border px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors disabled:cursor-not-allowed disabled:opacity-30 ${
              isPlayingRecording
                ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                : "border-[var(--line)] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
            }`}
          >
            {isPlayingRecording ? (
              <>
                <Square className="h-2.5 w-2.5 fill-current" />
                <span>STOP PLAYBACK</span>
              </>
            ) : (
              <>
                <Play className="h-2.5 w-2.5 fill-current" />
                <span>REPLAY</span>
              </>
            )}
          </button>
        </div>

        <div className="flex items-center gap-2 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)]">
          <span>SAMPLES:</span>
          {SAMPLE_PROMPTS.map((sample) => (
            <button
              key={sample.label}
              type="button"
              onClick={() => onPickSample(sample.text)}
              className="transition-colors hover:text-[#EBEBEB]"
            >
              {sample.label}
            </button>
          ))}
        </div>
      </div>
    </section>
  );
};
