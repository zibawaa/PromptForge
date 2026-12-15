import React from "react";
import { Plus, RotateCcw, Trash2 } from "lucide-react";

import videoIcon from "../assets/icons/video.png";
import type { StoryboardShot, VideoBrief } from "../types";

export const DEFAULT_VIDEO_BRIEF: VideoBrief = {
  dimension: "3D CGI",
  visual_style: "Photorealistic Cinema",
  color_palette: "Teal & Orange",
  lighting_mood: "Volumetric Fog & Rim Light",
  what_happens: "",
  camera_motion: "Slow Dolly-In",
  aspect_ratio: "16:9",
  duration: "15s",
  fps_pacing: "24fps Cinema",
  audio_direction: "Cinematic Score + Foley",
  has_storyboard: false,
  auto_generate_storyboard: true,
  storyboard_shots: [
    {
      timestamp: "00:00-00:04",
      visual_action: "",
      camera_transition: "Wide Establishing Push-In",
    },
    {
      timestamp: "00:04-00:10",
      visual_action: "",
      camera_transition: "Dynamic Tracking -> Match Cut",
    },
    {
      timestamp: "00:10-00:15",
      visual_action: "",
      camera_transition: "Hero Close-Up -> Hold",
    },
  ],
};

interface VideoPromptBuilderProps {
  value: VideoBrief;
  autoDetected: boolean;
  onChange: (next: VideoBrief) => void;
  onReset: () => void;
  onCollapse: () => void;
}

const DIMENSIONS = [
  "3D CGI",
  "2D ANIMATION",
  "2.5D PARALLAX",
  "LIVE-ACTION",
  "MIXED MEDIA",
];

const VISUAL_STYLES = [
  "Photorealistic Cinema",
  "Anime / Cel-Shaded",
  "Unreal Engine 5",
  "Stylized 3D",
  "Motion Graphics",
  "Vintage 35mm Film",
  "Stop-Motion / Clay",
  "Graphic Novel / Ink",
];

const COLOR_PALETTES = [
  "Monochrome Noir",
  "Neon Cyberpunk",
  "Warm Golden Hour",
  "Teal & Orange",
  "Pastel Editorial",
  "High-Contrast Brutalist",
  "Desaturated Film",
];

const LIGHTING_MOODS = [
  "Chiaroscuro / High-Contrast",
  "Volumetric Fog & Rim Light",
  "Soft Natural Overcast",
  "Studio High-Key",
  "Moody Practical Neon",
];

const CAMERA_MOTIONS = [
  "Slow Dolly-In",
  "Dynamic Tracking",
  "Orbital Reveal",
  "Handheld Energy",
  "Drone Aerial",
  "Whip-Pan Cuts",
  "Locked Static",
];

const ASPECT_RATIOS = ["16:9", "9:16", "2.39:1", "1:1"];
const DURATIONS = ["5s", "10s", "15s", "30s", "60s"];
const FPS_OPTIONS = [
  "24fps Cinema",
  "30fps Crisp",
  "60fps Fluid",
  "12fps Stylized",
];
const AUDIO_OPTIONS = [
  "Cinematic Score + Foley",
  "Punchy SFX + Sub-Bass",
  "Voiceover + Bed",
  "Ambient Room Tone",
  "Silent / Visual-Only",
];

export const VideoPromptBuilder: React.FC<VideoPromptBuilderProps> = ({
  value,
  autoDetected,
  onChange,
  onReset,
  onCollapse,
}) => {
  const updateField = <K extends keyof VideoBrief>(
    key: K,
    nextVal: VideoBrief[K]
  ) => {
    onChange({ ...value, [key]: nextVal });
  };

  const updateShot = (
    idx: number,
    patch: Partial<StoryboardShot>
  ) => {
    const nextShots = value.storyboard_shots.map((shot, i) =>
      i === idx ? { ...shot, ...patch } : shot
    );
    updateField("storyboard_shots", nextShots);
  };

  const addShot = () => {
    const n = value.storyboard_shots.length + 1;
    updateField("storyboard_shots", [
      ...value.storyboard_shots,
      {
        timestamp: `Beat ${String(n).padStart(2, "0")}`,
        visual_action: "",
        camera_transition: value.camera_motion || "Match Cut",
      },
    ]);
  };

  const removeShot = (idx: number) => {
    if (value.storyboard_shots.length <= 1) return;
    updateField(
      "storyboard_shots",
      value.storyboard_shots.filter((_, i) => i !== idx)
    );
  };

  return (
    <div className="border border-[var(--line-strong)] bg-[#161616]">
      {/* Header Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5 py-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <img
            src={videoIcon}
            alt="Video Director"
            className="h-3.5 w-3.5 object-contain"
          />
          <span className="font-mono text-[10.5px] font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
            01B // VIDEO DIRECTOR BRIEF
          </span>
          {autoDetected && (
            <span className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
              AUTO-DETECTED VIDEO INTENT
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

      {/* Body Grid */}
      <div className="space-y-4 p-5">
        {/* 01 // DIMENSION (3D / 2D / PIPELINE) */}
        <div className="space-y-1.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            01 // DIMENSION (3D / 2D / PIPELINE)
          </div>
          <div className="flex flex-wrap gap-1.5">
            {DIMENSIONS.map((dim) => {
              const active =
                value.dimension.toUpperCase() === dim.toUpperCase();
              return (
                <button
                  key={dim}
                  type="button"
                  onClick={() => updateField("dimension", dim)}
                  className={`border px-3 py-1 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {dim}
                </button>
              );
            })}
          </div>
        </div>

        {/* 02 // VISUAL STYLE */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            02 // VISUAL STYLE
          </div>
          <div className="flex flex-wrap gap-1.5">
            {VISUAL_STYLES.map((st) => {
              const active =
                value.visual_style.toLowerCase() === st.toLowerCase();
              return (
                <button
                  key={st}
                  type="button"
                  onClick={() => updateField("visual_style", st)}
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
          <input
            type="text"
            value={value.visual_style}
            onChange={(e) => updateField("visual_style", e.target.value)}
            placeholder="Custom visual style (e.g. brutalist retro sci-fi, architectural clay render)..."
            className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
          />
        </div>

        {/* 03 // COLORS & LIGHTING */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            03 // COLORS &amp; LIGHTING
          </div>
          <div className="flex flex-wrap gap-1.5">
            {COLOR_PALETTES.map((pal) => {
              const active =
                value.color_palette.toLowerCase() === pal.toLowerCase();
              return (
                <button
                  key={pal}
                  type="button"
                  onClick={() => updateField("color_palette", pal)}
                  className={`border px-2.5 py-1 font-mono text-[10px] tracking-[0.06em] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {pal}
                </button>
              );
            })}
          </div>
          <div className="grid gap-2.5 sm:grid-cols-2">
            <input
              type="text"
              value={value.color_palette}
              onChange={(e) => updateField("color_palette", e.target.value)}
              placeholder="Custom color palette (e.g. obsidian black, stark chalk, deep crimson accents)..."
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
            <select
              value={value.lighting_mood}
              onChange={(e) => updateField("lighting_mood", e.target.value)}
              aria-label="Lighting Mood"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              {LIGHTING_MOODS.map((lm) => (
                <option key={lm} value={lm} className="bg-[#0A0A0A]">
                  LIGHTING: {lm}
                </option>
              ))}
            </select>
          </div>
        </div>

        {/* 04 // WHAT DO YOU WANT TO HAPPEN & CAMERA MOTION */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            04 // WHAT DO YOU WANT TO HAPPEN &amp; CAMERA MOTION
          </div>
          <textarea
            rows={2}
            value={value.what_happens}
            onChange={(e) => updateField("what_happens", e.target.value)}
            placeholder="Describe the key action, subject movement, mood shift, or payoff you want to happen on screen..."
            className="w-full resize-y border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 text-xs leading-relaxed text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
          />
          <div className="flex flex-wrap gap-1.5">
            {CAMERA_MOTIONS.map((cam) => {
              const active =
                value.camera_motion.toLowerCase() === cam.toLowerCase();
              return (
                <button
                  key={cam}
                  type="button"
                  onClick={() => updateField("camera_motion", cam)}
                  className={`border px-2.5 py-1 font-mono text-[10px] tracking-[0.06em] transition-colors ${
                    active
                      ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                      : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  }`}
                >
                  {cam}
                </button>
              );
            })}
          </div>
        </div>

        {/* 05 // DO YOU HAVE A STORYBOARD? */}
        <div className="space-y-2.5 border-t border-[var(--line)] pt-3.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
              05 // DO YOU HAVE A STORYBOARD?
            </div>
            <div className="flex flex-wrap gap-1.5">
              <button
                type="button"
                onClick={() =>
                  onChange({
                    ...value,
                    has_storyboard: false,
                    auto_generate_storyboard: true,
                  })
                }
                className={`border px-3 py-1 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                  !value.has_storyboard
                    ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                    : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                }`}
              >
                NO — AUTO-GENERATE SHOT LIST
              </button>
              <button
                type="button"
                onClick={() =>
                  onChange({
                    ...value,
                    has_storyboard: true,
                    auto_generate_storyboard: false,
                  })
                }
                className={`border px-3 py-1 font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                  value.has_storyboard
                    ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                    : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                }`}
              >
                YES — ENTER MY STORYBOARD SHOTS
              </button>
            </div>
          </div>

          {value.has_storyboard && (
            <div className="space-y-2 border border-[var(--line)] bg-[#0A0A0A] p-3">
              {value.storyboard_shots.map((shot, idx) => (
                <div
                  key={idx}
                  className="grid gap-2 border border-[var(--line)] bg-[#161616] p-2.5 sm:grid-cols-12"
                >
                  <div className="sm:col-span-2">
                    <div className="mb-1 font-mono text-[9px] text-[var(--ink-3)] uppercase">
                      TIME / BEAT {String(idx + 1).padStart(2, "0")}
                    </div>
                    <input
                      type="text"
                      value={shot.timestamp}
                      onChange={(e) =>
                        updateShot(idx, { timestamp: e.target.value })
                      }
                      placeholder="00:00-00:04"
                      className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
                    />
                  </div>
                  <div className="sm:col-span-5">
                    <div className="mb-1 font-mono text-[9px] text-[var(--ink-3)] uppercase">
                      VISUAL &amp; WHAT HAPPENS
                    </div>
                    <input
                      type="text"
                      value={shot.visual_action}
                      onChange={(e) =>
                        updateShot(idx, { visual_action: e.target.value })
                      }
                      placeholder="Subject action, composition, lighting highlight..."
                      className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
                    />
                  </div>
                  <div className="sm:col-span-4">
                    <div className="mb-1 font-mono text-[9px] text-[var(--ink-3)] uppercase">
                      CAMERA &amp; TRANSITION
                    </div>
                    <input
                      type="text"
                      value={shot.camera_transition}
                      onChange={(e) =>
                        updateShot(idx, { camera_transition: e.target.value })
                      }
                      placeholder="Dolly-in -> match cut..."
                      className="w-full border border-[var(--line)] bg-[#0A0A0A] px-2 py-1 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
                    />
                  </div>
                  <div className="flex items-end justify-end sm:col-span-1">
                    <button
                      type="button"
                      disabled={value.storyboard_shots.length <= 1}
                      onClick={() => removeShot(idx)}
                      title="Remove shot"
                      className="border border-[var(--line)] bg-[#0A0A0A] p-1.5 text-[var(--ink-3)] hover:border-[#EBEBEB] hover:text-[#EBEBEB] disabled:opacity-30"
                    >
                      <Trash2 className="h-3 w-3" />
                    </button>
                  </div>
                </div>
              ))}
              <button
                type="button"
                onClick={addShot}
                className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-3 py-1 font-mono text-[10px] tracking-[0.1em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
              >
                <Plus className="h-3 w-3" />
                <span>ADD SHOT</span>
              </button>
            </div>
          )}
        </div>

        {/* 06 // FORMAT, DURATION, FPS & AUDIO */}
        <div className="space-y-2 border-t border-[var(--line)] pt-3.5">
          <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            06 // FORMAT, DURATION, FPS &amp; AUDIO
          </div>
          <div className="grid gap-2.5 sm:grid-cols-4">
            <select
              value={value.aspect_ratio}
              onChange={(e) => updateField("aspect_ratio", e.target.value)}
              aria-label="Aspect Ratio"
              className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              {ASPECT_RATIOS.map((ar) => (
                <option key={ar} value={ar} className="bg-[#0A0A0A]">
                  ASPECT: {ar}
                </option>
              ))}
            </select>

            <select
              value={value.duration}
              onChange={(e) => updateField("duration", e.target.value)}
              aria-label="Duration"
              className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              {DURATIONS.map((dur) => (
                <option key={dur} value={dur} className="bg-[#0A0A0A]">
                  DURATION: {dur}
                </option>
              ))}
            </select>

            <select
              value={value.fps_pacing}
              onChange={(e) => updateField("fps_pacing", e.target.value)}
              aria-label="Pacing FPS"
              className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              {FPS_OPTIONS.map((fps) => (
                <option key={fps} value={fps} className="bg-[#0A0A0A]">
                  FPS: {fps}
                </option>
              ))}
            </select>

            <select
              value={value.audio_direction}
              onChange={(e) => updateField("audio_direction", e.target.value)}
              aria-label="Audio Direction"
              className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            >
              {AUDIO_OPTIONS.map((aud) => (
                <option key={aud} value={aud} className="bg-[#0A0A0A]">
                  AUDIO: {aud}
                </option>
              ))}
            </select>
          </div>
        </div>
      </div>
    </div>
  );
};
