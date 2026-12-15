import React, { useState } from "react";
import { Plus, RotateCcw } from "lucide-react";

import studioIcon from "../assets/icons/studio.png";
import type { PresentationBrief } from "../types";

export const DEFAULT_PRESENTATION_BRIEF: PresentationBrief = {
  deck_format: "",
  slide_count: "",
  audience: "",
  visual_style: "",
  narrative_arc: "",
  required_assets: [],
  anti_ai_guardrails: "",
};

interface PresentationBriefBuilderProps {
  value: PresentationBrief;
  autoDetected: boolean;
  onChange: (next: PresentationBrief) => void;
  onReset: () => void;
  onCollapse: () => void;
}

const DECK_FORMATS = [
  "PowerPoint (.pptx)",
  "Google Slides",
  "Apple Keynote",
  "PDF Pitch Deck",
  "HTML / Reveal Deck",
];

const SLIDE_COUNTS = ["5-7 Slides", "8-10 Slides", "12-15 Slides", "15+ Slides"];

const AUDIENCES = [
  "School / Class / Play Judges",
  "Executives / Stakeholders",
  "Technical Engineering Team",
  "Client Pitch",
  "General Live Audience",
];

const VISUAL_STYLES = [
  "Clean Human / Anti-AI Template",
  "Editorial Minimal Print",
  "Stage / Play Program Aesthetic",
  "Data-Driven Consulting Grid",
  "Bold Visual Storytelling",
];

const NARRATIVE_ARCS = [
  "Hook -> Context -> Prototype Demo -> Evidence -> Takeaway",
  "Problem -> Insight -> Live Walkthrough -> Impact -> Q&A",
  "Story Setup -> Behind-the-Scenes -> Demo -> Reflection",
];

const ASSET_PRESETS = [
  "Transcript Beats",
  "Prototype Walkthrough",
  "Natural Speaker Notes",
  "Recorded Video Cues",
  "Diagram / Architecture Slide",
  "Citations & Credits",
];

const ANTI_AI_PRESETS = [
  "No stock AI buzzwords, varied layouts per slide, max 3-4 scannable bullets, natural spoken cadence",
  "Strictly generic-yet-distinct human slide craft with zero clipart icons or neon gradient cards",
  "Keep slide text concise so presenter voice carries the story instead of wall-of-text slides",
];

export const PresentationBriefBuilder: React.FC<PresentationBriefBuilderProps> = ({
  value,
  autoDetected,
  onChange,
  onReset,
  onCollapse,
}) => {
  const [customAsset, setCustomAsset] = useState("");

  const updateField = <K extends keyof PresentationBrief>(
    key: K,
    nextVal: PresentationBrief[K]
  ) => {
    onChange({ ...value, [key]: nextVal });
  };

  const toggleAsset = (item: string) => {
    const exists = value.required_assets.some(
      (a) => a.toLowerCase() === item.toLowerCase()
    );
    const next = exists
      ? value.required_assets.filter(
          (a) => a.toLowerCase() !== item.toLowerCase()
        )
      : [...value.required_assets, item];
    updateField("required_assets", next);
  };

  const addCustomAsset = () => {
    const clean = customAsset.trim();
    if (!clean) return;
    if (
      !value.required_assets.some((a) => a.toLowerCase() === clean.toLowerCase())
    ) {
      updateField("required_assets", [...value.required_assets, clean]);
    }
    setCustomAsset("");
  };

  return (
    <div className="border border-[var(--line-strong)] bg-[#161616]">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5 py-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <img
            src={studioIcon}
            alt="Presentation Brief"
            className="h-3.5 w-3.5 object-contain"
          />
          <span className="font-mono text-[10.5px] font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
            01E // PRESENTATION &amp; DECK BRIEF
          </span>
          {autoDetected && (
            <span className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              AUTO-DETECTED PRESENTATION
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
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1.5">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              01 // DECK FORMAT
            </div>
            <div className="flex flex-wrap gap-1.5">
              {DECK_FORMATS.map((fmt) => {
                const active = value.deck_format === fmt;
                return (
                  <button
                    key={fmt}
                    type="button"
                    onClick={() => updateField("deck_format", active ? "" : fmt)}
                    className={`border px-2.5 py-1 font-mono text-[10.5px] transition-colors ${
                      active
                        ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                        : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                    }`}
                  >
                    {fmt}
                  </button>
                );
              })}
            </div>
          </div>

          <div className="space-y-1.5">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              02 // SLIDE COUNT &amp; PACING
            </div>
            <div className="flex flex-wrap gap-1.5">
              {SLIDE_COUNTS.map((cnt) => {
                const active = value.slide_count === cnt;
                return (
                  <button
                    key={cnt}
                    type="button"
                    onClick={() => updateField("slide_count", active ? "" : cnt)}
                    className={`border px-2.5 py-1 font-mono text-[10.5px] transition-colors ${
                      active
                        ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                        : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                    }`}
                  >
                    {cnt}
                  </button>
                );
              })}
            </div>
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1.5">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              03 // AUDIENCE
            </div>
            <select
              value={value.audience}
              onChange={(e) => updateField("audience", e.target.value)}
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="">Select audience...</option>
              {AUDIENCES.map((a) => (
                <option key={a} value={a}>
                  {a}
                </option>
              ))}
            </select>
          </div>

          <div className="space-y-1.5">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              04 // VISUAL STYLE &amp; ANTI-AI CRAFT
            </div>
            <select
              value={value.visual_style}
              onChange={(e) => updateField("visual_style", e.target.value)}
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="">Select visual style...</option>
              {VISUAL_STYLES.map((s) => (
                <option key={s} value={s}>
                  {s}
                </option>
              ))}
            </select>
          </div>
        </div>

        <div className="space-y-1.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
            05 // INCLUDED MATERIALS &amp; SPEAKER ELEMENTS
          </div>
          <div className="flex flex-wrap gap-1.5">
            {ASSET_PRESETS.map((item) => {
              const active = value.required_assets.some(
                (a) => a.toLowerCase() === item.toLowerCase()
              );
              return (
                <button
                  key={item}
                  type="button"
                  onClick={() => toggleAsset(item)}
                  className={`border px-2.5 py-1 font-mono text-[10.5px] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {active ? `+ ${item}` : item}
                </button>
              );
            })}
          </div>
          <div className="flex gap-2 pt-1">
            <input
              type="text"
              value={customAsset}
              onChange={(e) => setCustomAsset(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addCustomAsset();
                }
              }}
              placeholder="Add custom slide element (e.g. Live Poll, Clipchamp Clip #2)..."
              className="flex-1 border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
            <button
              type="button"
              onClick={addCustomAsset}
              className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
            >
              <Plus className="h-3 w-3" />
              <span>ADD</span>
            </button>
          </div>
        </div>

        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1.5">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              06 // NARRATIVE ARC
            </div>
            <select
              value={value.narrative_arc}
              onChange={(e) => updateField("narrative_arc", e.target.value)}
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="">Select story flow...</option>
              {NARRATIVE_ARCS.map((arc) => (
                <option key={arc} value={arc}>
                  {arc}
                </option>
              ))}
            </select>
          </div>

          <div className="space-y-1.5">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              07 // ANTI-AI AUTHENTICITY GUARDRAILS
            </div>
            <select
              value={value.anti_ai_guardrails}
              onChange={(e) => updateField("anti_ai_guardrails", e.target.value)}
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="">Select authenticity rule...</option>
              {ANTI_AI_PRESETS.map((rule) => (
                <option key={rule} value={rule}>
                  {rule}
                </option>
              ))}
            </select>
          </div>
        </div>
      </div>
    </div>
  );
};
