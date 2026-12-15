# PromptForge

**Voice-first prompt engineering desktop studio built in Rust, Tauri v2, and React.**  
Turn rough, stuttered speech or plain ideas into high-precision, practitioner-grade prompts—locally and without relying on paid LLM API keys.

- **Website:** https://zibawaa.github.io/PromptForge/
- **Latest Windows Installer (`setup.exe`):** https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.1.0_x64-setup.exe
- **All Releases:** https://github.com/zibawaa/PromptForge/releases

---

## Verified Windows Release (`v0.1.0`)

| Field | Value |
| --- | --- |
| Installer | [`PromptForge_0.1.0_x64-setup.exe`](https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.1.0_x64-setup.exe) |
| Platform | Windows 10 / 11 (`x64`) |
| Size | `5.19 MiB (5,438,580 bytes)` |
| SHA-256 | `5c3dd1e69d291d0dbc93ad03e6d27a519e3565814cf5f9f2d190d251fdc400be` |

---

## Key Capabilities

### 1. Offline Voice Capture, Live Grey Interim Text & DSP Cleanup
- **Local Whisper (`candle`):** Transcribes offline without cloud speech API keys (`tiny.en`, `base.en`, `small.en`, `large-v3-turbo`), streaming live italic interim text while you speak.
- **Voice DSP & Monitoring:** High-pass hum filter, pre-emphasis, adaptive noise-gate suppression, self-monitoring sidetone playback, and automatic silence detection (VAD).
- **Speech Sense & Repair:** Deduplicates human stutters and repeated words (`"I want you. I want you to..."`), fixes homophones, expands shorthands, and turns rambling speech into coherent technical intent.

### 2. Technical Lexicon, Precision Editor & `"Did you mean...?"` Popups
- Matches casual wording against an internal domain dictionary across game combat, shaders/rendering, multiplayer netcode, engine architecture, audio DSP, UI/desktop, debugging, search pipelines, and video production.
- Surfaces interactive clarification popups (for example, resolving `"bouncing light"` to **Global Illumination (GI)** or missing video parameters) with one-click injection into the final prompt.
- Highlights vague filler terms (`tight`, `cool`, `realistic`, `fast`) inline with dotted underlines and click-to-swap engineering terminology.

### 3. Video Director & Storyboard Builder
When you describe a trailer, animation, commercial, cutscene, or video prompt—or switch to **MODE: VIDEO DIRECTOR**—PromptForge opens an interactive production brief asking for:
- **Dimension:** `3D CGI`, `2D ANIMATION`, `2.5D PARALLAX`, `LIVE-ACTION`, or `MIXED MEDIA`
- **Visual Style:** `Photorealistic Cinema`, `Anime / Cel-Shaded`, `Unreal Engine 5`, `Stylized 3D`, `Motion Graphics`, `Vintage 35mm Film`, `Stop-Motion / Clay`, `Graphic Novel / Ink`, or custom style
- **Color Palette & Lighting Mood:** Palette presets + custom color script + lighting contrast direction
- **Action & Camera Motion:** Narrative sequence description plus dolly, tracking, orbital, handheld, aerial, whip-pan, or locked camera choreography
- **Storyboard:** Either auto-generate a 4-beat timecoded shot breakdown or enter custom shots (`Time / Beat`, `Visual & What Happens`, `Camera & Transition`)
- **Format & Audio:** Aspect ratio (`16:9`, `9:16`, `2.39:1`, `1:1`), duration, FPS cadence, and sound/foley direction

### 4. Local Engine Scanner & `pstack/skills` Integration
- **Engine Folder Scanner:** Indexes local codebases (respecting `.gitignore`) to ground prompts in real project subsystems, file paths, and symbols.
- **`pstack/skills` Playbooks:** Embeds and syncs engineering rigor playbooks (`/poteto-mode`, `/architect`, `/unslop`, `/tdd`, `/verify`, etc.) directly into prompt verification constraints.
- **Zero-Key Web Research (Optional):** Queries public search snippets for domain-specific terminology when enabled.

### 5. Floating Mini-HUD & Auto-Paste (`Ctrl+Shift+Space`)
- Summon a compact `640x128` always-on-top monochrome voice bar over any IDE or editor with `Ctrl+Shift+Space` (customizable), dictate an idea, and auto-paste the synthesized master prompt directly at your cursor.

### 6. Built-In Community Prompt Hub & Adaptive Memory
- Learns locally from accepted popups, precision word swaps, speech repairs, copies, and worked/failed feedback outcomes.
- Connects exclusively to the built-in PromptForge Community Hub database (`supabase/schema.sql`) to browse, search, upvote, copy, and share top prompts and crowd-sourced speech repair rules.

---

## Architecture & Tech Stack

| Layer | Technology |
| --- | --- |
| Desktop Shell & IPC | Rust + Tauri v2 (`decorations: false` custom borderless shell) |
| Offline Speech-to-Text | Candle Whisper (`candle-core`, `candle-nn`, `candle-transformers`, `tokenizers`) |
| Audio Capture & Monitoring | `cpal` + `hound` + custom DSP noise gate / resampler |
| Prompt Engine & Playbooks | Deterministic Rust pipeline (`domains`, `dictionary`, `repair`, `wording`, `precision`, `suggestions`, `pstack`) |
| Frontend UI | React 19 + TypeScript + Vite 6 + Tailwind CSS v4 (strict `#0A0A0A` / `#161616` / `#EBEBEB` monochrome system) |
| Community Hub Backend | Supabase Postgres with Row Level Security (`public.community_prompts`, `community_learnings`, `community_skills`, `prompt_telemetry`) |

---

## Terms & Data Collection Notice

Before recording or synthesizing prompts, PromptForge displays a mandatory **Terms & Conditions (v1.0)** consent gate. Accepting these terms enables automatic recording of spoken/repaired transcripts, forged prompts, injected keywords, selected skills, learned phrase repairs, and prompt outcomes to the built-in PromptForge Hub under a random installation UUID (`client_install_id`). Avoid dictating secrets, passwords, or private API keys.

---

## Building from Source (Windows)

### Prerequisites
- Windows 10 / 11 (`x64`) with WebView2 Runtime
- Visual Studio Build Tools (MSVC C++ x64)
- [Rust](https://rustup.rs/) toolchain + Cargo
- [Node.js](https://nodejs.org/) + `pnpm`

### Development & Production Commands

```powershell
# Install frontend dependencies
pnpm install

# Launch desktop app in dev mode
pnpm tauri dev

# Run Rust test suite (from VS Developer Prompt / vcvars64 environment)
cargo test --offline --manifest-path src-tauri/Cargo.toml

# Build production frontend + Windows NSIS setup.exe
pnpm tauri build --bundles nsis
```

Compiled installers are emitted under `src-tauri/target/release/bundle/nsis/`.
