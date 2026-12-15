import React, { useState } from "react";
import { Plus, RotateCcw } from "lucide-react";

import studioIcon from "../assets/icons/studio.png";
import type { WebBrief } from "../types";

export const DEFAULT_WEB_BRIEF: WebBrief = {
  site_type: "",
  aesthetic_style: "",
  color_system: "",
  typography: "",
  framework_stack: "",
  sections_features: [],
  motion_polish: "",
  responsive_a11y: "",
};

interface WebBriefBuilderProps {
  value: WebBrief;
  autoDetected: boolean;
  onChange: (next: WebBrief) => void;
  onReset: () => void;
  onCollapse: () => void;
}

const SITE_TYPES = [
  "SaaS Landing Page",
  "Editorial Portfolio",
  "Documentation Hub",
  "E-Commerce Storefront",
  "Interactive Web App",
  "Marketing Microsite",
];

const AESTHETIC_STYLES = [
  "Swiss Editorial Minimal",
  "Obsidian Monochrome",
  "Brutalist Technical Grid",
  "Warm Paper Print",
  "High-Contrast Neo-Grotesk",
];

const COLOR_SYSTEMS = [
  "Obsidian #0A0A0A / Graphite #161616 / Chalk #EBEBEB",
  "Alabaster Paper + Charcoal Ink + Single Rust Accent",
  "High-Contrast Terminal (Deep Ink + Muted Slate + Hairline Rules)",
  "Strict 3-Tone Warm Neutral Scale (AA Contrast)",
];

const TYPOGRAPHY_PAIRINGS = [
  "Space Grotesk + JetBrains Mono",
  "Editorial Serif + Clean Grotesque Sans",
  "Instrument Sans + IBM Plex Mono",
  "Inter Display + Tabular Mono Numerals",
];

const FRAMEWORK_STACKS = [
  "React 19 + TypeScript + Tailwind v4",
  "Next.js App Router + TypeScript",
  "Semantic HTML5 + Vanilla CSS Tokens",
  "Astro + Minimal Islands",
];

const SECTION_PRESETS = [
  "Hero & Value Prop",
  "Sticky Header & Navigation",
  "Interactive Live Demo",
  "Feature Bento / Grid",
  "Pricing & Comparison Table",
  "Customer Proof / Metrics",
  "FAQ Accordion",
  "Command-Menu Search",
  "Empty / Loading / Error States",
];

const MOTION_POLISH_OPTIONS = [
  "Subtle Hardware-Accelerated State Transitions",
  "Tactile Snap Micro-Interactions (<= 160ms)",
  "Zero Decorative Motion (Instant Functional Cuts)",
  "Scroll-Linked Editorial Reveals",
];

const RESPONSIVE_A11Y_OPTIONS = [
  "320px-1440px+ Responsive + WCAG AA + Keyboard Tab/Escape",
  "Mobile-First Fluid Grid + 200% Zoom Safe",
  "Strict Zero CLS + Reduced-Motion Parity",
];

export const WebBriefBuilder: React.FC<WebBriefBuilderProps> = ({
  value,
  autoDetected,
  onChange,
  onReset,
  onCollapse,
}) => {
  const [customSection, setCustomSection] = useState("");

  const updateField = <K extends keyof WebBrief>(key: K, nextVal: WebBrief[K]) => {
    onChange({ ...value, [key]: nextVal });
  };

  const toggleSection = (feat: string) => {
    const exists = value.sections_features.some(
      (f) => f.toLowerCase() === feat.toLowerCase()
    );
    const next = exists
      ? value.sections_features.filter(
          (f) => f.toLowerCase() !== feat.toLowerCase()
        )
      : [...value.sections_features, feat];
    updateField("sections_features", next);
  };

  const addCustomSection = () => {
    const clean = customSection.trim();
    if (!clean) return;
    if (
      !value.sections_features.some(
        (f) => f.toLowerCase() === clean.toLowerCase()
      )
    ) {
      updateField("sections_features", [...value.sections_features, clean]);
    }
    setCustomSection("");
  };

  return (
    <div className="border border-[var(--line-strong)] bg-[#161616]">
      {/* Header Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5 py-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <img
            src={studioIcon}
            alt="Web Design Brief"
            className="h-3.5 w-3.5 object-contain"
          />
          <span className="font-mono text-[10.5px] font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
            01D // WEB DESIGN &amp; UI BRIEF
          </span>
          {autoDetected && (
            <span className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              AUTO-DETECTED WEB DESIGN
            </span>
          )}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onReset}
            className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
          >
            <RotateCcw className="h-2.5 w-2.5" />
            <span>RESET</span>
          </button>
          <button
            type="button"
            onClick={onCollapse}
            className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
          >
            COLLAPSE
          </button>
        </div>
      </div>

      {/* Body */}
      <div className="space-y-4 p-5">
        {/* 01 // SITE TYPE & VISUAL STYLE */}
        <div className="space-y-2">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            01 // SITE FORMAT &amp; VISUAL AESTHETIC
          </div>
          <div className="flex flex-wrap gap-1.5">
            {SITE_TYPES.map((st) => {
              const active = value.site_type.toLowerCase() === st.toLowerCase();
              return (
                <button
                  key={st}
                  type="button"
                  onClick={() => updateField("site_type", active ? "" : st)}
                  className={`border px-2.5 py-1 font-mono text-[10px] tracking-[0.06em] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {st}
                </button>
              );
            })}
          </div>
          <div className="flex flex-wrap gap-1.5">
            {AESTHETIC_STYLES.map((style) => {
              const active =
                value.aesthetic_style.toLowerCase() === style.toLowerCase();
              return (
                <button
                  key={style}
                  type="button"
                  onClick={() =>
                    updateField("aesthetic_style", active ? "" : style)
                  }
                  className={`border px-2.5 py-1 font-mono text-[10px] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {style}
                </button>
              );
            })}
          </div>
        </div>

        {/* 02 // COLOR SYSTEM, TYPOGRAPHY & STACK */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            02 // COLOR TOKENS, TYPOGRAPHY &amp; FRONTEND STACK
          </div>
          <div className="grid gap-2.5 sm:grid-cols-3">
            <select
              value={value.color_system}
              onChange={(e) => updateField("color_system", e.target.value)}
              aria-label="Color System"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="" className="bg-[#0A0A0A]">
                COLORS: AUTO / FLEXIBLE
              </option>
              {COLOR_SYSTEMS.map((cs) => (
                <option key={cs} value={cs} className="bg-[#0A0A0A]">
                  {cs}
                </option>
              ))}
            </select>

            <select
              value={value.typography}
              onChange={(e) => updateField("typography", e.target.value)}
              aria-label="Typography Pairing"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="" className="bg-[#0A0A0A]">
                TYPE: AUTO / EDITORIAL
              </option>
              {TYPOGRAPHY_PAIRINGS.map((tp) => (
                <option key={tp} value={tp} className="bg-[#0A0A0A]">
                  {tp}
                </option>
              ))}
            </select>

            <select
              value={value.framework_stack}
              onChange={(e) => updateField("framework_stack", e.target.value)}
              aria-label="Frontend Framework Stack"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="" className="bg-[#0A0A0A]">
                STACK: AUTO / DETECTED
              </option>
              {FRAMEWORK_STACKS.map((fs) => (
                <option key={fs} value={fs} className="bg-[#0A0A0A]">
                  {fs}
                </option>
              ))}
            </select>
          </div>
        </div>

        {/* 03 // KEY SECTIONS & INTERACTIVE STATES */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            03 // KEY SECTIONS, FLOWS &amp; UI STATES
          </div>
          <div className="flex flex-wrap gap-1.5">
            {SECTION_PRESETS.map((sec) => {
              const active = value.sections_features.some(
                (s) => s.toLowerCase() === sec.toLowerCase()
              );
              return (
                <button
                  key={sec}
                  type="button"
                  onClick={() => toggleSection(sec)}
                  className={`border px-2.5 py-1 font-mono text-[10px] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {active ? `+ ${sec}` : sec}
                </button>
              );
            })}
            {value.sections_features
              .filter(
                (s) =>
                  !SECTION_PRESETS.some(
                    (p) => p.toLowerCase() === s.toLowerCase()
                  )
              )
              .map((custom) => (
                <button
                  key={custom}
                  type="button"
                  onClick={() => toggleSection(custom)}
                  className="border border-[#EBEBEB] bg-[#EBEBEB] px-2.5 py-1 font-mono text-[10px] font-medium text-[#0A0A0A]"
                >
                  + {custom} ×
                </button>
              ))}
          </div>
          <div className="flex gap-2">
            <input
              type="text"
              value={customSection}
              onChange={(e) => setCustomSection(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addCustomSection();
                }
              }}
              placeholder="Add custom section or flow (e.g. Multi-Step Checkout, Theme Switcher, Case Studies)..."
              className="flex-1 border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
            <button
              type="button"
              onClick={addCustomSection}
              className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
            >
              <Plus className="h-3 w-3" />
              <span>ADD</span>
            </button>
          </div>
        </div>

        {/* 04 // MOTION & RESPONSIVE A11Y */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            04 // MOTION POLISH, RESPONSIVE &amp; ACCESSIBILITY
          </div>
          <div className="grid gap-2.5 sm:grid-cols-2">
            <select
              value={value.motion_polish}
              onChange={(e) => updateField("motion_polish", e.target.value)}
              aria-label="Motion Polish"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="" className="bg-[#0A0A0A]">
                MOTION: AUTO / HARDWARE-ACCELERATED
              </option>
              {MOTION_POLISH_OPTIONS.map((mp) => (
                <option key={mp} value={mp} className="bg-[#0A0A0A]">
                  {mp}
                </option>
              ))}
            </select>

            <select
              value={value.responsive_a11y}
              onChange={(e) => updateField("responsive_a11y", e.target.value)}
              aria-label="Responsive and Accessibility Target"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              <option value="" className="bg-[#0A0A0A]">
                A11Y: 320PX-1440PX + WCAG AA DEFAULT
              </option>
              {RESPONSIVE_A11Y_OPTIONS.map((ra) => (
                <option key={ra} value={ra} className="bg-[#0A0A0A]">
                  {ra}
                </option>
              ))}
            </select>
          </div>
        </div>
      </div>
    </div>
  );
};
