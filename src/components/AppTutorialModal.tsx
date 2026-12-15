import React, { useEffect, useState } from "react";
import { ArrowLeft, ArrowRight, Check, X } from "lucide-react";

import brandIcon from "../assets/icons/brand.png";
import engineIcon from "../assets/icons/engine.png";
import hudIcon from "../assets/icons/hud.png";
import settingsIcon from "../assets/icons/settings.png";
import studioIcon from "../assets/icons/studio.png";
import type { NavSection } from "./Titlebar";

interface AppTutorialModalProps {
  open: boolean;
  onClose: () => void;
  onJumpToNav?: (nav: NavSection) => void;
}

interface TourStep {
  index: string;
  title: string;
  body: string;
  points: string[];
  icon: string;
  jumpNav?: NavSection;
  jumpLabel?: string;
}

const TOUR_STEPS: TourStep[] = [
  {
    index: "01",
    title: "SPEAK OR TYPE · AUTO-REPAIR",
    body: "Record into offline OpenAI Whisper with RNNoise cleanup, or type a rough idea. Stutters and repeats clean up automatically.",
    points: [
      "Sidetone (Hear Myself) starts OFF — toggle it only if you want mic monitor.",
      "Click dotted vague words in Precision to swap them for sharp technical terms.",
    ],
    icon: studioIcon,
    jumpNav: "studio",
    jumpLabel: "OPEN STUDIO",
  },
  {
    index: "02",
    title: "SCAN ENGINE & DROP CONTEXT FILES",
    body: "Ground prompts in your real project. Scan any folder in ENGINE or drag-and-drop .log, .srt, or code files straight into Studio.",
    points: [
      "API keys, JWTs, passwords & emails are scrubbed locally before output.",
      "Without a scanned codebase/engine, technical prompts cap at 9/10 (90%).",
    ],
    icon: engineIcon,
    jumpNav: "scanner",
    jumpLabel: "OPEN ENGINE SCANNER",
  },
  {
    index: "03",
    title: "DIAL SETTINGS, AI DIALECT & BRIEFS",
    body: "Pick your Target AI (Claude XML, ChatGPT, Gemini, DeepSeek, Kimi, Video AI), Depth (01–05), Mode, and open a Domain Brief.",
    points: [
      "Reminders above FORGE PROMPT show every unticked item lowering quality.",
      "You can still forge anytime — unticked features simply produce a lower score.",
    ],
    icon: settingsIcon,
  },
  {
    index: "04",
    title: "REQUIRED PRE-FORGE POPUP QUESTIONS",
    body: "Pressing FORGE PROMPT dims the screen and asks any missing clarifying questions one by one before building your prompt.",
    points: [
      "Pick a quick option or type your exact answer to lock in every detail.",
      "Need speed? Click SKIP & FORGE NOW to continue at a lower quality score.",
    ],
    icon: brandIcon,
  },
  {
    index: "05",
    title: "STRICT QUALITY SCALE (0–10 / 0–100%)",
    body: "Every PromptForge feature moves the bar up: Objective, Engine/Codebase, Brief, Depth/AI, Verification, and Popup Questions.",
    points: [
      "Tick every feature to hit 10/10 (100% PERFECT PROMPT).",
      "Click any incomplete [○] pillar chip to fill what is missing.",
    ],
    icon: studioIcon,
  },
  {
    index: "06",
    title: "CONFIRM GOOD PROMPTS & MINI-HUD",
    body: "Forged prompts stay private and are NEVER sent to the learning database until you explicitly confirm the result worked.",
    points: [
      "Click YES, IT WORKED after testing with your AI to save it to the learning DB.",
      "Use Ctrl+Shift+Space anywhere to summon the Floating Mini-HUD.",
    ],
    icon: hudIcon,
  },
];

export const AppTutorialModal: React.FC<AppTutorialModalProps> = ({
  open,
  onClose,
  onJumpToNav,
}) => {
  const [stepIdx, setStepIdx] = useState(0);

  useEffect(() => {
    if (!open) return;
    setStepIdx(0);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
      if (e.key === "ArrowRight") {
        setStepIdx((i) => Math.min(TOUR_STEPS.length - 1, i + 1));
      }
      if (e.key === "ArrowLeft") {
        setStepIdx((i) => Math.max(0, i - 1));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) return null;

  const step = TOUR_STEPS[stepIdx];
  const isLast = stepIdx === TOUR_STEPS.length - 1;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[#0A0A0A]/85 p-4 backdrop-blur-[2px]"
      role="dialog"
      aria-modal="true"
      aria-label="PromptForge Quick Tour"
    >
      <div className="w-full max-w-lg border border-[#EBEBEB] bg-[#161616]">
        {/* Header */}
        <div className="flex items-center justify-between border-b border-[var(--line)] px-5 py-3">
          <div className="flex items-center gap-2.5 font-mono text-[10px] tracking-[0.14em] uppercase">
            <span className="bg-[#EBEBEB] px-1.5 py-0.5 font-medium text-[#0A0A0A]">
              QUICK TOUR
            </span>
            <span className="tabular-nums text-[var(--ink-2)]">
              {step.index} / 0{TOUR_STEPS.length}
            </span>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close tutorial"
            className="border border-[var(--line)] bg-[#0A0A0A] p-1 text-[var(--ink-2)] hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>

        {/* Step Progress Strip */}
        <div className="grid grid-cols-6 gap-1 border-b border-[var(--line)] bg-[#0A0A0A] px-5 py-2">
          {TOUR_STEPS.map((s, idx) => (
            <button
              key={s.index}
              type="button"
              onClick={() => setStepIdx(idx)}
              aria-label={`Step ${s.index}`}
              className={`h-1.5 transition-colors ${
                idx <= stepIdx ? "bg-[#EBEBEB]" : "bg-[#EBEBEB]/15 hover:bg-[#EBEBEB]/35"
              }`}
            />
          ))}
        </div>

        {/* Body */}
        <div className="space-y-4 p-5">
          <div className="flex items-center gap-3">
            <span className="flex h-9 w-9 shrink-0 items-center justify-center border border-[var(--line-strong)] bg-[#0A0A0A]">
              <img src={step.icon} alt="" className="h-5 w-5 object-contain" />
            </span>
            <h2 className="font-mono text-xs font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
              {step.index} // {step.title}
            </h2>
          </div>

          <p className="text-[13px] leading-relaxed text-[#EBEBEB]">
            {step.body}
          </p>

          <ul className="space-y-2 border border-[var(--line)] bg-[#0A0A0A] p-3.5 text-xs text-[var(--ink-2)]">
            {step.points.map((pt) => (
              <li key={pt} className="flex items-start gap-2">
                <span className="mt-0.5 font-mono text-[10px] text-[#EBEBEB]">+</span>
                <span>{pt}</span>
              </li>
            ))}
          </ul>

          {step.jumpNav && onJumpToNav && (
            <div>
              <button
                type="button"
                onClick={() => {
                  onJumpToNav(step.jumpNav!);
                  onClose();
                }}
                className="border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
              >
                {step.jumpLabel} -&gt;
              </button>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between border-t border-[var(--line)] bg-[#0A0A0A]/60 px-5 py-3">
          <button
            type="button"
            onClick={onClose}
            className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase hover:text-[#EBEBEB]"
          >
            SKIP TOUR
          </button>
          <div className="flex items-center gap-2">
            {stepIdx > 0 && (
              <button
                type="button"
                onClick={() => setStepIdx((i) => Math.max(0, i - 1))}
                className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#161616] px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
              >
                <ArrowLeft className="h-3 w-3" />
                <span>BACK</span>
              </button>
            )}
            {isLast ? (
              <button
                type="button"
                onClick={onClose}
                className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-4 py-1.5 font-mono text-[10.5px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
              >
                <Check className="h-3.5 w-3.5" />
                <span>START FORGING</span>
              </button>
            ) : (
              <button
                type="button"
                onClick={() => setStepIdx((i) => Math.min(TOUR_STEPS.length - 1, i + 1))}
                className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-4 py-1.5 font-mono text-[10.5px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
              >
                <span>NEXT</span>
                <ArrowRight className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
