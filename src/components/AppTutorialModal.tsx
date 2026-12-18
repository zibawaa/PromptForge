import React, { useEffect, useState } from "react";
import {
  ArrowRight,
  Check,
  Copy,
  Loader2,
  Mic,
  Sparkles,
  Square,
  X,
} from "lucide-react";

import { api, copyToClipboard } from "../api";
import type {
  SpeechRepairItem,
  SynthesizeRequest,
  SynthesizeResult,
  TargetAi,
} from "../types";

interface AppTutorialModalProps {
  open: boolean;
  onClose: () => void;
  isRecording: boolean;
  isTranscribing: boolean;
  liveInterimText: string;
  transcript: string;
  targetAi: TargetAi;
  onToggleRecord: () => void;
  onApplyToStudio: (messyText: string, synthesized: SynthesizeResult) => void;
}

const DEMO_MESSY_IDEAS = [
  {
    label: "AI WHITEBOARD APP",
    text: "um yeah I wanna make an app kinda like miro board for ai agents, wait no, where they upload images and show arrows, like for example I am creating a game, and I can comment on the model with tools",
  },
  {
    label: "COMBAT SYSTEM",
    text: "uh I want to build a really good melee combat system with parrying, hit stop, and input buffering so it feels super snappy and doesnt lag",
  },
  {
    label: "PRESENTATION",
    text: "I have a school presentation with recorded videos and clipchamp transcripts, make a clean powerpoint that doesnt look like ai",
  },
];

export const AppTutorialModal: React.FC<AppTutorialModalProps> = ({
  open,
  onClose,
  isRecording,
  isTranscribing,
  liveInterimText,
  transcript,
  targetAi,
  onToggleRecord,
  onApplyToStudio,
}) => {
  const [step, setStep] = useState<1 | 2>(1);
  const [messyInput, setMessyInput] = useState("");
  const [repairedText, setRepairedText] = useState("");
  const [repairs, setRepairs] = useState<SpeechRepairItem[]>([]);
  const [demoResult, setDemoResult] = useState<SynthesizeResult | null>(null);
  const [isForging, setIsForging] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  // Sync voice transcript from main recorder into the demo input while open
  useEffect(() => {
    if (!open) return;
    if (transcript.trim() && step === 1) {
      setMessyInput(transcript);
    }
  }, [open, transcript, step]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) return null;

  const runDemoCleanAndForge = async (inputOverride?: string) => {
    const raw = (inputOverride ?? messyInput).trim();
    if (!raw || isForging) return;
    setMessyInput(raw);
    setErrorMsg(null);
    setIsForging(true);
    setCopied(false);

    try {
      const rep = await api.repairTranscript(raw, null);
      const cleaned = rep.repaired_text?.trim() || raw;
      setRepairedText(cleaned);
      setRepairs(rep.repairs ?? []);

      const req: SynthesizeRequest = {
        transcript: cleaned,
        complexity_override: 3,
        target_mode: "coding_agent",
        engine_profile_id: null,
        enable_web_research: false,
        selected_skill_ids: [],
        auto_select_skills: true,
        extra_keywords: [],
        excluded_keywords: [],
        refinement_instruction: null,
        previous_prompt: null,
        video_brief: null,
        target_ai: targetAi,
        game_brief: null,
        web_brief: null,
        presentation_brief: null,
        bug_brief: null,
        context_attachments: [],
        correction_feedback: null,
        domain_override: null,
        accepted_suggestion_ids: [],
        dismissed_suggestion_ids: [],
      };
      const synthesized = await api.synthesizePrompt(req);
      setDemoResult(synthesized);
      setStep(2);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setIsForging(false);
    }
  };

  const handleCopyPrompt = async () => {
    if (!demoResult) return;
    await copyToClipboard(demoResult.master_prompt);
    void api.playMicroSound("copy");
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const upgrades = demoResult?.wording_upgrades ?? [];
  const activeStepNum = step === 1 ? 1 : copied ? 3 : 2;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[#0A0A0A]/85 p-4 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-label="PromptForge Quick Demo"
    >
      <div className="flex max-h-[90vh] w-full max-w-2xl flex-col border border-[#EBEBEB] bg-[#161616]">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-[var(--line)] px-5 py-3">
          <div className="flex items-center gap-2.5 font-mono text-[10px] tracking-[0.14em] uppercase">
            <span className="bg-[#EBEBEB] px-1.5 py-0.5 font-medium text-[#0A0A0A]">
              QUICK DEMO
            </span>
            <span className="text-[#EBEBEB]">
              01 SAY -&gt; 02 CLEANED UP -&gt; 03 COPY
            </span>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close demo"
            className="border border-[var(--line)] bg-[#0A0A0A] p-1 text-[var(--ink-2)] hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>

        {/* 3-Step Indicator Strip */}
        <div className="grid grid-cols-3 border-b border-[var(--line)] bg-[#0A0A0A] font-mono text-[10px] tracking-[0.1em] uppercase">
          {[
            [1, "01 SAY A MESSY IDEA"],
            [2, "02 SEE WHAT CLEANED UP"],
            [3, "03 COPY THE PROMPT"],
          ].map(([n, label]) => {
            const num = n as number;
            const active = activeStepNum >= num;
            return (
              <div
                key={num}
                className={`border-r border-[var(--line)] px-3 py-2 last:border-r-0 ${
                  active ? "text-[#EBEBEB]" : "text-[var(--ink-3)]"
                }`}
              >
                <span className="mr-1.5">{active ? "[✓]" : "[○]"}</span>
                <span>{label}</span>
              </div>
            );
          })}
        </div>

        {/* Body */}
        <div className="flex-1 space-y-4 overflow-y-auto p-5">
          {errorMsg && (
            <div className="border border-[#EBEBEB] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB]">
              ! {errorMsg}
            </div>
          )}

          {step === 1 ? (
            <div className="space-y-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-xs text-[var(--ink-2)]">
                  Speak a rough, rambling idea with your mic — or click an example below.
                </p>
                <button
                  type="button"
                  disabled={isTranscribing || isForging}
                  onClick={onToggleRecord}
                  className={`inline-flex items-center gap-2 border px-3.5 py-1.5 font-mono text-[10.5px] font-medium tracking-[0.1em] uppercase transition-colors disabled:opacity-45 ${
                    isRecording
                      ? "border-[#EBEBEB] bg-[#0A0A0A] text-[#EBEBEB]"
                      : "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A] hover:bg-white"
                  }`}
                >
                  {isTranscribing ? (
                    <>
                      <Loader2 className="h-3.5 w-3.5 animate-spin" />
                      <span>TRANSCRIBING</span>
                    </>
                  ) : isRecording ? (
                    <>
                      <Square className="h-3 w-3 fill-current" />
                      <span>STOP MIC</span>
                    </>
                  ) : (
                    <>
                      <Mic className="h-3.5 w-3.5" />
                      <span>SPEAK</span>
                    </>
                  )}
                </button>
              </div>

              {isRecording || isTranscribing ? (
                <div className="min-h-[104px] border border-[var(--line-strong)] bg-[#0A0A0A] p-4 text-sm leading-relaxed text-[#EBEBEB]">
                  {liveInterimText ? (
                    <span className="italic text-[var(--ink-2)]">
                      {liveInterimText}
                    </span>
                  ) : (
                    <span className="italic text-[var(--ink-3)]">
                      {isRecording
                        ? "Listening... speak your messy idea now."
                        : "Cleaning speech with offline Whisper..."}
                    </span>
                  )}
                </div>
              ) : (
                <textarea
                  rows={4}
                  value={messyInput}
                  onChange={(e) => setMessyInput(e.target.value)}
                  placeholder="Say or type a messy idea (e.g. 'um I wanna make an app like miro board for ai agents...')"
                  className="w-full resize-none border border-[var(--line-strong)] bg-[#0A0A0A] p-4 text-sm leading-relaxed text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[#EBEBEB]"
                />
              )}

              {/* 1-Click Messy Examples */}
              <div className="space-y-1.5">
                <div className="font-mono text-[9.5px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
                  OR TRY ONE CLICK:
                </div>
                <div className="flex flex-wrap gap-2">
                  {DEMO_MESSY_IDEAS.map((sample) => (
                    <button
                      key={sample.label}
                      type="button"
                      disabled={isForging || isRecording}
                      onClick={() => void runDemoCleanAndForge(sample.text)}
                      className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] tracking-[0.08em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-40"
                    >
                      <Sparkles className="h-3 w-3" />
                      <span>TRY {sample.label}</span>
                    </button>
                  ))}
                </div>
              </div>
            </div>
          ) : (
            demoResult && (
              <div className="space-y-4">
                {/* Before -> After Cleaned Up Summary */}
                <div className="grid gap-3 sm:grid-cols-2">
                  <div className="border border-[var(--line)] bg-[#0A0A0A] p-3.5">
                    <div className="mb-1.5 font-mono text-[9.5px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
                      MESSY IDEA
                    </div>
                    <p className="text-xs leading-relaxed text-[var(--ink-3)]">
                      &ldquo;{messyInput}&rdquo;
                    </p>
                  </div>

                  <div className="border border-[var(--line-strong)] bg-[#0A0A0A] p-3.5">
                    <div className="mb-1.5 flex flex-wrap items-center justify-between gap-1 font-mono text-[9.5px] tracking-[0.12em] text-[#EBEBEB] uppercase">
                      <span>WHAT PROMPTFORGE CLEANED UP</span>
                      <span className="border border-[var(--line)] bg-[#161616] px-1.5 py-0.5 text-[9px]">
                        {demoResult.intent.detected_domain}
                      </span>
                    </div>
                    <p className="text-xs leading-relaxed text-[#EBEBEB]">
                      {repairedText}
                    </p>
                    {(repairs.length > 0 || upgrades.length > 0) && (
                      <div className="mt-2.5 space-y-1 border-t border-[var(--line)] pt-2 font-mono text-[10px]">
                        {repairs.slice(0, 2).map((r, i) => (
                          <div key={`r-${i}`} className="text-[var(--ink-2)]">
                            <span className="text-[var(--ink-3)] line-through">
                              {r.original}
                            </span>{" "}
                            -&gt; <span className="text-[#EBEBEB]">{r.repaired}</span>
                          </div>
                        ))}
                        {upgrades.slice(0, 3).map((u, i) => (
                          <div key={`u-${i}`} className="text-[var(--ink-2)]">
                            <span className="text-[var(--ink-3)] line-through">
                              {u.original}
                            </span>{" "}
                            -&gt; <span className="text-[#EBEBEB]">{u.upgraded}</span>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>
                </div>

                {/* Ready-to-Copy Prompt */}
                <div className="border border-[var(--line-strong)] bg-[#0A0A0A]">
                  <div className="flex items-center justify-between border-b border-[var(--line)] px-4 py-2 font-mono text-[10px] tracking-[0.12em] uppercase">
                    <span className="text-[#EBEBEB]">
                      03 // READY-TO-PASTE PROMPT ({targetAi.toUpperCase()})
                    </span>
                    <button
                      type="button"
                      onClick={() => void handleCopyPrompt()}
                      className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white"
                    >
                      {copied ? (
                        <>
                          <Check className="h-3 w-3" />
                          <span>COPIED</span>
                        </>
                      ) : (
                        <>
                          <Copy className="h-3 w-3" />
                          <span>COPY PROMPT</span>
                        </>
                      )}
                    </button>
                  </div>
                  <pre className="max-h-56 overflow-y-auto whitespace-pre-wrap p-4 font-mono text-[11.5px] leading-relaxed text-[#EBEBEB]">
                    {demoResult.master_prompt}
                  </pre>
                </div>
              </div>
            )
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between border-t border-[var(--line)] bg-[#0A0A0A]/60 px-5 py-3">
          {step === 1 ? (
            <>
              <button
                type="button"
                onClick={onClose}
                className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase hover:text-[#EBEBEB]"
              >
                SKIP TO STUDIO
              </button>
              <button
                type="button"
                disabled={!messyInput.trim() || isForging || isRecording}
                onClick={() => void runDemoCleanAndForge()}
                className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-4 py-1.5 font-mono text-[10.5px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-35"
              >
                {isForging ? (
                  <>
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    <span>CLEANING...</span>
                  </>
                ) : (
                  <>
                    <span>CLEAN &amp; FORGE</span>
                    <ArrowRight className="h-3.5 w-3.5" />
                  </>
                )}
              </button>
            </>
          ) : (
            <>
              <button
                type="button"
                onClick={() => {
                  setStep(1);
                  setCopied(false);
                }}
                className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:text-[#EBEBEB]"
              >
                &lt;- TRY ANOTHER IDEA
              </button>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => void handleCopyPrompt()}
                  className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-4 py-1.5 font-mono text-[10.5px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
                >
                  {copied ? (
                    <>
                      <Check className="h-3.5 w-3.5" />
                      <span>COPIED</span>
                    </>
                  ) : (
                    <>
                      <Copy className="h-3.5 w-3.5" />
                      <span>COPY PROMPT</span>
                    </>
                  )}
                </button>
                <button
                  type="button"
                  onClick={() => {
                    if (demoResult) {
                      onApplyToStudio(repairedText || messyInput, demoResult);
                    }
                    onClose();
                  }}
                  className="border border-[var(--line-strong)] bg-[#0A0A0A] px-3.5 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                >
                  OPEN IN STUDIO -&gt;
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
};
