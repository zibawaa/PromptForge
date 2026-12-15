import React, { useCallback, useEffect, useRef, useState } from "react";
import { ArrowUpRight, Check, Loader2, Mic, Square, X } from "lucide-react";

import { api } from "../api";
import type { AppSettings, PromptSuggestion } from "../types";

const DEFAULT_HOTKEY_LABEL =
  typeof navigator !== "undefined" && /Mac|iPhone|iPad/i.test(navigator.platform)
    ? "CMD+SHIFT+SPACE"
    : "CTRL+SHIFT+SPACE";

export const MiniHud: React.FC = () => {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [activeProfileId, setActiveProfileId] = useState<string | null>(null);
  const [isRecording, setIsRecording] = useState(false);
  const [isBusy, setIsBusy] = useState(false);
  const [statusLabel, setStatusLabel] = useState(`READY · ${DEFAULT_HOTKEY_LABEL}`);
  const [liveText, setLiveText] = useState("");
  const [finalText, setFinalText] = useState("");
  const [audioLevel, setAudioLevel] = useState(0);
  const [topSuggestion, setTopSuggestion] = useState<PromptSuggestion | null>(
    null
  );
  const [acceptedIds, setAcceptedIds] = useState<string[]>([]);
  const [extraKeywords, setExtraKeywords] = useState<string[]>([]);

  const isRecordingRef = useRef(false);
  isRecordingRef.current = isRecording;

  useEffect(() => {
    Promise.all([api.getSettings(), api.listEngineProfiles()])
      .then(([s, profiles]) => {
        setSettings(s);
        if (profiles.length > 0) {
          setActiveProfileId(profiles[0].id);
        }
      })
      .catch(() => {});
  }, []);

  const stopForgeAndPaste = useCallback(async () => {
    if (!isRecordingRef.current) return;
    setIsRecording(false);
    setIsBusy(true);
    setStatusLabel("REPAIRING & FORGING");
    try {
      const suggTerms = topSuggestion ? [topSuggestion.term] : [];
      const out = await api.stopRecordingAndTranscribe(
        activeProfileId,
        suggTerms
      );
      const spoken = out.transcript.trim();
      setFinalText(spoken);
      setLiveText("");

      if (!spoken) {
        setStatusLabel("NO SPEECH DETECTED");
        return;
      }

      setStatusLabel("FORGING MASTER PROMPT");
      const allExtra = [...extraKeywords];
      for (const acc of out.voice_commands?.accepted_terms ?? []) {
        if (!allExtra.some((k) => k.toLowerCase() === acc.toLowerCase())) {
          allExtra.push(acc);
        }
      }

      const synthesized = await api.synthesizePrompt({
        transcript: spoken,
        complexity_override: out.voice_commands?.complexity_override ?? null,
        target_mode: "coding_agent",
        engine_profile_id: activeProfileId,
        enable_web_research: false,
        selected_skill_ids: [],
        auto_select_skills: true,
        extra_keywords: allExtra,
        excluded_keywords: out.voice_commands?.excluded_keywords ?? [],
        refinement_instruction: null,
        previous_prompt: null,
      });

      setStatusLabel("PASTING TO EDITOR");
      await api.autoPastePrompt(synthesized.master_prompt);
      setStatusLabel(`READY · ${DEFAULT_HOTKEY_LABEL}`);
      setFinalText("");
      setTopSuggestion(null);
      setExtraKeywords([]);
      setAcceptedIds([]);
    } catch (err) {
      setStatusLabel(String(err).slice(0, 48));
    } finally {
      setIsBusy(false);
      setAudioLevel(0);
    }
  }, [activeProfileId, extraKeywords, topSuggestion]);

  const startHudCapture = useCallback(async () => {
    if (!settings?.terms_accepted) {
      setStatusLabel("TERMS REQUIRED IN STUDIO");
      void api.expandFromHud("", null);
      return;
    }
    if (isRecordingRef.current || isBusy) return;
    setLiveText("");
    setFinalText("");
    setTopSuggestion(null);
    setAcceptedIds([]);
    setExtraKeywords([]);
    setAudioLevel(0);
    setStatusLabel("LISTENING · SPEAK NOW");
    try {
      await api.startRecording(settings?.selected_mic ?? null, activeProfileId);
      setIsRecording(true);
    } catch (err) {
      setStatusLabel(String(err).slice(0, 48));
    }
  }, [isBusy, settings?.selected_mic, settings?.terms_accepted]);

  const handleToggle = useCallback(() => {
    if (isRecordingRef.current) {
      void stopForgeAndPaste();
    } else {
      void startHudCapture();
    }
  }, [startHudCapture, stopForgeAndPaste]);

  const toggleRef = useRef(handleToggle);
  toggleRef.current = handleToggle;
  const vadStopRef = useRef(stopForgeAndPaste);
  vadStopRef.current = stopForgeAndPaste;

  useEffect(() => {
    let uLevel: (() => void) | undefined;
    let uInterim: (() => void) | undefined;
    let uVad: (() => void) | undefined;
    let uSummon: (() => void) | undefined;

    (async () => {
      uLevel = await api.onAudioLevel((ev) => setAudioLevel(ev.level));
      uInterim = await api.onLiveTranscriptInterim((ev) => {
        setLiveText(ev.text);
      });
      uVad = await api.onVadAutoStop(() => {
        if (isRecordingRef.current) {
          void vadStopRef.current();
        }
      });
      uSummon = await api.onHudSummonToggle(() => {
        toggleRef.current();
      });
    })();

    return () => {
      uLevel?.();
      uInterim?.();
      uVad?.();
      uSummon?.();
    };
  }, []);

  useEffect(() => {
    const text = (liveText || finalText).trim();
    if (text.length < 5) {
      setTopSuggestion(null);
      return;
    }
    const timer = setTimeout(() => {
      api
        .getPromptSuggestions(text, activeProfileId, acceptedIds, [])
        .then((list) => setTopSuggestion(list[0] ?? null))
        .catch(() => {});
    }, 320);
    return () => clearTimeout(timer);
  }, [liveText, finalText, activeProfileId, acceptedIds]);

  const handleAcceptTopChip = () => {
    if (!topSuggestion) return;
    setAcceptedIds((p) => [...p, topSuggestion.id]);
    setExtraKeywords((p) =>
      p.includes(topSuggestion.inject_keyword)
        ? p
        : [...p, topSuggestion.inject_keyword]
    );
    setTopSuggestion(null);
  };

  const handleExpand = async () => {
    await api.expandFromHud(liveText || finalText, null);
  };

  const bars = 12;

  return (
    <div className="flex h-screen w-screen flex-col justify-between overflow-hidden border border-[var(--line-strong)] bg-[#0A0A0A] text-[#EBEBEB]">
      {/* Drag Strip Header */}
      <div
        data-tauri-drag-region
        className="flex h-7 shrink-0 items-center justify-between border-b border-[var(--line)] bg-[#161616] px-3 select-none"
      >
        <div
          data-tauri-drag-region
          className="flex items-center gap-2 font-mono text-[10px] tracking-[0.16em] text-[#EBEBEB] uppercase"
        >
          <span
            className={`h-1.5 w-1.5 ${
              isRecording ? "animate-pulse bg-[#EBEBEB]" : "bg-[var(--ink-3)]"
            }`}
          />
          <span>PROMPTFORGE // MINI-HUD</span>
        </div>

        <div className="flex items-center gap-2">
          <span className="font-mono text-[9px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
            {statusLabel}
          </span>
          <button
            type="button"
            onClick={() => void handleExpand()}
            title="Expand to full Studio window"
            className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
          >
            <ArrowUpRight className="h-2.5 w-2.5" />
            <span>STUDIO</span>
          </button>
          <button
            type="button"
            onClick={() => void api.hideMiniHud()}
            title="Hide Mini-HUD"
            className="p-0.5 text-[var(--ink-3)] hover:text-[#EBEBEB]"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Main Compact Live Bar */}
      {settings && !settings.terms_accepted ? (
        <div className="flex flex-1 items-center justify-between gap-3 px-4 py-2">
          <span className="font-mono text-[11px] tracking-[0.1em] text-[#EBEBEB] uppercase">
            TERMS ACCEPTANCE REQUIRED IN STUDIO BEFORE RECORDING
          </span>
          <button
            type="button"
            onClick={() => void handleExpand()}
            className="bg-[#EBEBEB] px-3.5 py-1.5 font-mono text-[10px] font-medium tracking-[0.12em] text-[#0A0A0A] uppercase hover:bg-white"
          >
            OPEN STUDIO
          </button>
        </div>
      ) : (
        <div className="flex flex-1 items-center gap-3 px-3 py-2">
          <button
            type="button"
            disabled={isBusy}
            onClick={handleToggle}
            className={`inline-flex h-10 shrink-0 items-center gap-2 px-3.5 font-mono text-[11px] font-medium tracking-[0.1em] uppercase transition-colors disabled:opacity-45 ${
              isRecording
                ? "border border-[#EBEBEB] bg-[#161616] text-[#EBEBEB]"
                : "bg-[#EBEBEB] text-[#0A0A0A] hover:bg-white"
            }`}
          >
            {isBusy ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : isRecording ? (
              <Square className="h-3 w-3 fill-current" />
            ) : (
              <Mic className="h-3.5 w-3.5" />
            )}
            <span>{isBusy ? "WAIT" : isRecording ? "STOP" : "SPEAK"}</span>
          </button>

          {/* Mini Oscilloscope */}
          <div className="flex h-10 shrink-0 items-center gap-[2px] border border-[var(--line)] bg-[#161616] px-2">
            {Array.from({ length: bars }).map((_, idx) => {
              const h = isRecording
                ? Math.max(
                    0.12,
                    Math.min(1, audioLevel * (0.65 + ((idx * 19) % 5) * 0.14))
                  )
                : 0.08;
              return (
                <span
                  key={idx}
                  className="w-[2px] bg-[#EBEBEB] transition-all duration-75"
                  style={{
                    height: `${Math.round(h * 26)}px`,
                    opacity: isRecording ? 0.9 : 0.2,
                  }}
                />
              );
            })}
          </div>

          {/* Live Grey Transcript + Top Chip */}
          <div className="flex min-w-0 flex-1 flex-col justify-center gap-1">
            <div className="truncate font-sans text-xs italic text-[var(--ink-2)]">
              {liveText ||
                finalText ||
                "Press SPEAK or pause 1.8s to auto-forge & paste..."}
            </div>
            {topSuggestion && (
              <button
                type="button"
                onClick={handleAcceptTopChip}
                className="inline-flex w-fit max-w-full items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-2 py-0.5 font-mono text-[10px] text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
              >
                <Check className="h-2.5 w-2.5 shrink-0" />
                <span className="truncate">
                  DID YOU MEAN {topSuggestion.term.toUpperCase()}?
                </span>
              </button>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
