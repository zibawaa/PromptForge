import React, { useState } from "react";
import { Plus, RotateCcw } from "lucide-react";

import engineIcon from "../assets/icons/engine.png";
import type { GameBrief } from "../types";

export const DEFAULT_GAME_BRIEF: GameBrief = {
  game_title_or_concept: "",
  genre: "3rd-Person Action / Soulslike",
  perspective_camera: "3rd-Person Over-Shoulder",
  engine_stack: "Unreal Engine 5 (C++)",
  core_loop: "",
  core_features: ["Melee Parrying", "Input Buffering", "Hitstop & Screen Shake"],
  feel_target: "Snappy & Frame-Exact",
  platform_perf: "PC · 60-120 FPS",
};

interface GameBriefBuilderProps {
  value: GameBrief;
  autoDetected: boolean;
  onChange: (next: GameBrief) => void;
  onReset: () => void;
  onCollapse: () => void;
}

const GENRES = [
  "3rd-Person Action / Soulslike",
  "2D Metroidvania / Platformer",
  "First-Person Shooter",
  "Top-Down Roguelike",
  "Fighting Game",
  "Open-World Action",
  "Survival / Co-op",
];

const ENGINES = [
  "Unreal Engine 5 (C++)",
  "Unity (C#)",
  "Godot 4 (GDScript/C#)",
  "Custom Rust / C++",
  "Roblox (Luau)",
  "Web / Three.js",
];

const PERSPECTIVES = [
  "3rd-Person Over-Shoulder",
  "2D Side-Scroller",
  "First-Person (FPS)",
  "Top-Down / Isometric",
  "2.5D Fighting Camera",
];

const CORE_FEATURE_PRESETS = [
  "Melee Parrying",
  "Hitstop & Screen Shake",
  "Input Buffering",
  "Dodge & I-Frames",
  "Posture / Stagger",
  "Combo Cancels",
  "Lock-On Camera",
  "Ranged / Projectiles",
  "Enemy AI / Bosses",
  "Multiplayer Netcode",
  "Skill Tree / Progression",
  "Inventory & Loot",
];

const FEEL_TARGETS = [
  "Snappy & Frame-Exact",
  "Weighty & Deliberate",
  "Fast & Kinetic",
  "Tactical & Grounded",
];

const PLATFORM_PERFS = [
  "PC · 60-120 FPS",
  "Console · Locked 60 FPS",
  "Multiplayer · 60 Hz Server Tick",
  "Mobile · 60 FPS",
];

export const GameBriefBuilder: React.FC<GameBriefBuilderProps> = ({
  value,
  autoDetected,
  onChange,
  onReset,
  onCollapse,
}) => {
  const [customFeature, setCustomFeature] = useState("");

  const updateField = <K extends keyof GameBrief>(
    key: K,
    nextVal: GameBrief[K]
  ) => {
    onChange({ ...value, [key]: nextVal });
  };

  const toggleFeature = (feat: string) => {
    const exists = value.core_features.some(
      (f) => f.toLowerCase() === feat.toLowerCase()
    );
    const next = exists
      ? value.core_features.filter((f) => f.toLowerCase() !== feat.toLowerCase())
      : [...value.core_features, feat];
    updateField("core_features", next);
  };

  const addCustomFeature = () => {
    const clean = customFeature.trim();
    if (!clean) return;
    if (
      !value.core_features.some((f) => f.toLowerCase() === clean.toLowerCase())
    ) {
      updateField("core_features", [...value.core_features, clean]);
    }
    setCustomFeature("");
  };

  return (
    <div className="border border-[var(--line-strong)] bg-[#161616]">
      {/* Header Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5 py-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <img
            src={engineIcon}
            alt="Game Brief"
            className="h-3.5 w-3.5 object-contain"
          />
          <span className="font-mono text-[10.5px] font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
            01C // GAME &amp; ENGINE CONTEXT BRIEF
          </span>
          {autoDetected && (
            <span className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              AUTO-DETECTED GAME INTENT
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
        {/* 01 // WHAT GAME IS THIS & WHAT DOES IT DO? */}
        <div className="space-y-2">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            01 // WHAT GAME IS THIS &amp; WHAT DOES IT DO?
          </div>
          <div className="grid gap-2.5 sm:grid-cols-2">
            <input
              type="text"
              value={value.game_title_or_concept}
              onChange={(e) =>
                updateField("game_title_or_concept", e.target.value)
              }
              placeholder="Game concept / pitch (e.g. Fast cyber-samurai boss rush)..."
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
            <input
              type="text"
              value={value.core_loop}
              onChange={(e) => updateField("core_loop", e.target.value)}
              placeholder="What the player does (e.g. Deflect chains, stagger bosses, grapple arenas)..."
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
          </div>
        </div>

        {/* 02 // GENRE, CAMERA & ENGINE STACK */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            02 // GENRE, CAMERA &amp; ENGINE STACK
          </div>
          <div className="flex flex-wrap gap-1.5">
            {GENRES.map((g) => {
              const active = value.genre.toLowerCase() === g.toLowerCase();
              return (
                <button
                  key={g}
                  type="button"
                  onClick={() => updateField("genre", g)}
                  className={`border px-2.5 py-1 font-mono text-[10px] tracking-[0.06em] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {g}
                </button>
              );
            })}
          </div>
          <div className="grid gap-2.5 sm:grid-cols-12">
            <div className="flex flex-wrap gap-1.5 sm:col-span-8">
              {ENGINES.map((eng) => {
                const active =
                  value.engine_stack.toLowerCase() === eng.toLowerCase();
                return (
                  <button
                    key={eng}
                    type="button"
                    onClick={() => updateField("engine_stack", eng)}
                    className={`border px-2.5 py-1 font-mono text-[10px] transition-colors ${
                      active
                        ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                        : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                    }`}
                  >
                    {eng}
                  </button>
                );
              })}
            </div>
            <div className="sm:col-span-4">
              <select
                value={value.perspective_camera}
                onChange={(e) =>
                  updateField("perspective_camera", e.target.value)
                }
                aria-label="Camera Perspective"
                className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
              >
                {PERSPECTIVES.map((p) => (
                  <option key={p} value={p} className="bg-[#0A0A0A]">
                    CAMERA: {p}
                  </option>
                ))}
              </select>
            </div>
          </div>
        </div>

        {/* 03 // CORE FEATURES */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            03 // CORE FEATURES &amp; MECHANICS
          </div>
          <div className="flex flex-wrap gap-1.5">
            {CORE_FEATURE_PRESETS.map((feat) => {
              const active = value.core_features.some(
                (f) => f.toLowerCase() === feat.toLowerCase()
              );
              return (
                <button
                  key={feat}
                  type="button"
                  onClick={() => toggleFeature(feat)}
                  className={`border px-2.5 py-1 font-mono text-[10px] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {active ? `+ ${feat}` : feat}
                </button>
              );
            })}
            {value.core_features
              .filter(
                (f) =>
                  !CORE_FEATURE_PRESETS.some(
                    (p) => p.toLowerCase() === f.toLowerCase()
                  )
              )
              .map((custom) => (
                <button
                  key={custom}
                  type="button"
                  onClick={() => toggleFeature(custom)}
                  className="border border-[#EBEBEB] bg-[#EBEBEB] px-2.5 py-1 font-mono text-[10px] font-medium text-[#0A0A0A]"
                >
                  + {custom} ×
                </button>
              ))}
          </div>
          <div className="flex gap-2">
            <input
              type="text"
              value={customFeature}
              onChange={(e) => setCustomFeature(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  addCustomFeature();
                }
              }}
              placeholder="Add custom core feature (e.g. Wall-Run, Grapple Hook, Squad Orders)..."
              className="flex-1 border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
            <button
              type="button"
              onClick={addCustomFeature}
              className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
            >
              <Plus className="h-3 w-3" />
              <span>ADD</span>
            </button>
          </div>
        </div>

        {/* 04 // GAME FEEL & PERFORMANCE TARGET */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            04 // GAME FEEL &amp; PERFORMANCE TARGET
          </div>
          <div className="grid gap-2.5 sm:grid-cols-12">
            <div className="flex flex-wrap gap-1.5 sm:col-span-8">
              {FEEL_TARGETS.map((ft) => {
                const active =
                  value.feel_target.toLowerCase() === ft.toLowerCase();
                return (
                  <button
                    key={ft}
                    type="button"
                    onClick={() => updateField("feel_target", ft)}
                    className={`border px-2.5 py-1 font-mono text-[10px] transition-colors ${
                      active
                        ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                        : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                    }`}
                  >
                    {ft}
                  </button>
                );
              })}
            </div>
            <div className="sm:col-span-4">
              <select
                value={value.platform_perf}
                onChange={(e) => updateField("platform_perf", e.target.value)}
                aria-label="Platform Performance Target"
                className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
              >
                {PLATFORM_PERFS.map((pp) => (
                  <option key={pp} value={pp} className="bg-[#0A0A0A]">
                    PERF: {pp}
                  </option>
                ))}
              </select>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
