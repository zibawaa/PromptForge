import React from "react";
import { RotateCcw } from "lucide-react";

import engineIcon from "../assets/icons/engine.png";
import type { BugBrief } from "../types";

export const DEFAULT_BUG_BRIEF: BugBrief = {
  issue_type: "",
  expected_behavior: "",
  actual_behavior: "",
  repro_steps: "",
  error_or_stack_trace: "",
  fix_target: "",
};

interface BugBriefBuilderProps {
  value: BugBrief;
  autoDetected: boolean;
  onChange: (next: BugBrief) => void;
  onReset: () => void;
  onCollapse: () => void;
}

const ISSUE_TYPES = [
  "Crash / Panic",
  "Logic / State Bug",
  "Performance / Frame Drops",
  "UI / Layout Glitch",
  "Build / CI Failure",
  "Memory / Concurrency Race",
];

const FIX_TARGETS = [
  "Minimal Surgical Patch + Regression Test",
  "Locked 60 FPS (<16.67ms P99) Native",
  "Root-Cause Diagnosis Before Editing",
  "Zero Regressions & Clean Build/Test Proof",
];

export const BugBriefBuilder: React.FC<BugBriefBuilderProps> = ({
  value,
  autoDetected,
  onChange,
  onReset,
  onCollapse,
}) => {
  const updateField = <K extends keyof BugBrief>(key: K, nextVal: BugBrief[K]) => {
    onChange({ ...value, [key]: nextVal });
  };

  return (
    <div className="border border-[var(--line-strong)] bg-[#161616]">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5 py-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <img
            src={engineIcon}
            alt="Bug Triage Brief"
            className="h-3.5 w-3.5 object-contain"
          />
          <span className="font-mono text-[10.5px] font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
            01F // BUG &amp; PERFORMANCE TRIAGE BRIEF
          </span>
          {autoDetected && (
            <span className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              AUTO-DETECTED DEBUG TRIAGE
            </span>
          )}
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onReset}
            className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[9.5px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
          >
            <RotateCcw className="h-3 w-3" />
            <span>RESET</span>
          </button>
          <button
            type="button"
            onClick={onCollapse}
            className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[9.5px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
          >
            COLLAPSE
          </button>
        </div>
      </div>

      <div className="space-y-4 p-5 text-xs">
        <div className="space-y-1.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
            01 // FAILURE CLASS &amp; FIX TARGET
          </div>
          <div className="flex flex-wrap gap-1.5">
            {ISSUE_TYPES.map((kind) => {
              const active = value.issue_type === kind;
              return (
                <button
                  key={kind}
                  type="button"
                  onClick={() => updateField("issue_type", active ? "" : kind)}
                  className={`border px-2.5 py-1 font-mono text-[10.5px] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {kind}
                </button>
              );
            })}
          </div>
          <div className="flex flex-wrap gap-1.5 pt-1">
            {FIX_TARGETS.map((tgt) => {
              const active = value.fix_target === tgt;
              return (
                <button
                  key={tgt}
                  type="button"
                  onClick={() => updateField("fix_target", active ? "" : tgt)}
                  className={`border px-2.5 py-1 font-mono text-[10.5px] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {tgt}
                </button>
              );
            })}
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <label className="block space-y-1">
            <span className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              02 // EXPECTED BEHAVIOR
            </span>
            <input
              type="text"
              value={value.expected_behavior}
              onChange={(e) => updateField("expected_behavior", e.target.value)}
              placeholder="e.g. App records live audio at 60 FPS with zero stutter..."
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
          </label>
          <label className="block space-y-1">
            <span className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              03 // ACTUAL OBSERVED FAILURE
            </span>
            <input
              type="text"
              value={value.actual_behavior}
              onChange={(e) => updateField("actual_behavior", e.target.value)}
              placeholder="e.g. Panics on stop_recording when mic switches sample rate..."
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
          </label>
        </div>

        <label className="block space-y-1">
          <span className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
            04 // REPRODUCTION STEPS
          </span>
          <input
            type="text"
            value={value.repro_steps}
            onChange={(e) => updateField("repro_steps", e.target.value)}
            placeholder="1. Open Studio -> 2. Switch mic -> 3. Click SPEAK..."
            className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
          />
        </label>

        <label className="block space-y-1">
          <span className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
            05 // ERROR MESSAGE / STACK TRACE (AUTO-SCRUBBED &amp; CONDENSED)
          </span>
          <textarea
            rows={3}
            value={value.error_or_stack_trace}
            onChange={(e) => updateField("error_or_stack_trace", e.target.value)}
            placeholder="Paste compiler error, panic trace, or console output here..."
            className="w-full resize-y border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
          />
        </label>
      </div>
    </div>
  );
};
