# SPEC — PromptForge v0.2.0 Walkthrough ("From 35% to 100%")

## 1. Format & Technical Contract
- **Resolution & Frame Rate:** `1920 × 1080` @ `30 fps` (`1560` frames)
- **Total Duration:** `52.0 s` (`0.0 s` → `52.0 s`)
- **Structure:** Multi-scene HyperFrames composition (`index.html` orchestrating 7 modular HTML scenes in `compositions/scene-01-whisper.html` … `compositions/scene-07-hud-lockup.html`) plus 1 synchronized mixed audio track (`assets/audio/soundtrack-mix.wav`, normalized to `-16 LUFS` integrated / `-1.5 dBTP` true peak).
- **Audio Approach:** Synthesized monochrome minimalist pulse bed + crisp mechanical UI foley (cursor clicks, hover ticks, Whisper snap, file drop, secret-scrub alert, popup confirm, 100% lock chord), generated locally via deterministic Node + FFmpeg script and aligned to exact scene action timestamps. Measured with `npx hyperframes audio` and `ffprobe` (not heard directly — will be noted in `REVIEW.md`).

## 2. Visual System (Strict PromptForge v0.2.0 Monochrome)
- **3 Core Colors (strictly matching `PromptForge/src/index.css`):**
  - `--obsidian: #0A0A0A` (primary ground)
  - `--graphite: #161616` (elevated surface cards, inputs, panels)
  - `--chalk: #EBEBEB` (primary ink, active buttons, solid progress bars, high-contrast chalk-on-obsidian pills)
  - Structural neutral steps derived strictly from the same monochrome axis: `--line: #262626` (1 px hairline), `--line-strong: #4A4A4A` (interactive border), `--ink-2: #B3B3B3` (secondary copy), `--ink-3: #7A7A7A` (tertiary labels).
- **Typography (HyperFrames bundled / standard fonts):**
  - Display / UI Copy: `'Inter', system-ui, sans-serif` (`700` headlines, `500–600` labels, `-0.03em` tracking on headlines)
  - Telemetry / Controls / Code: `'IBM Plex Mono', 'JetBrains Mono', monospace` (`tabular-nums`, uppercase kickers with `+0.10em` tracking)
- **Type Scale Floors (legible at 1920×1080 AND 360px phone review sheet):**
  - Scene Section Headline / Hero Callout: `48px–78px`
  - Hero Score / Counter Readouts (`35%` → `100%`, `41/100` → `99/100`): `40px–68px`
  - Primary Interactive UI Text (transcript, buttons, dropdowns, popup questions): `24px–32px`
  - Secondary UI Telemetry / Pillar Cards / Settings Toggles: `19px–23px` (never sub-18px anywhere meant to be read)
- **Icons:** Real PromptForge v0.2.0 icons copied verbatim from `src/assets/icons/` (`brand.png`, `studio.png`, `engine.png`, `skills.png`, `settings.png`, `hud.png`, `dictionary.png`, `video.png`).
- **OneTake Cursor & Contact Craft:**
  - Every UI state change is *caused* by a sharp monochrome architectural pointer SVG (`#EBEBEB` fill, `#0A0A0A` 2.5px stroke) moving along eased curved paths (`power3.inOut` travel, `0.07s` press scale `0.86`, expanding 1 px chalk click ring, immediate `0.03s` button depression / state snap).
  - Persistent Top Telemetry Strip across Scenes 01–05 anchors visual continuity: left shows `brand.png` + active step (`01 SPEAK` → `02 ATTACH` → `03 TWEAK` → `04 SCORE 100%` → `05 OUTPUT`), right shows live `QUALITY SCALE` pill (`35%` → `52%` → `68%` → `84%` → `100%`) so the viewer tracks the score climbing across every single scene boundary.

## 3. BANNED List (Zero Tolerance)
- **BANNED:** Pure black empty Frame 0 or fade-in from black. Frame 0 opens directly on live UI with waveform and text already visible.
- **BANNED:** Floating tiny app window surrounded by empty dark margin. UI fills `90%–96%` of the frame via intentional architectural layout & tight macro framing.
- **BANNED:** Gradients, neon glow, drop-shadow halos, colored accents (no blue/purple/green/red — strict monochrome `#0A0A0A` / `#161616` / `#EBEBEB` only!), floating background particles, glassmorphism blur.
- **BANNED:** Generic PPT bullet-list slides or "3 feature cards in a row" marketing templates.
- **BANNED:** Unreadably fast text flashes (every readable line stays on screen ≥ `1.8s` + `0.3s/word`) or dead stretches > `3.0s` without motion (except explicit `data-hold` payoff).
- **BANNED:** Animating `display`, `visibility`, or `autoAlpha` on `.clip` elements; using `gsap.from()` instead of `gsap.fromTo()`; putting CSS `transform:` on GSAP-animated elements; leading `/` in `assets/` paths.

## 4. Scene-by-Scene Shot Sheet (`52.0s` Total)

| # | Composition File | Start | Dur | Beat & Key Action | Score Delta | Sound Cues (Global `t`) |
|---|---|---|---|---|---|---|
| 01 | `scene-01-whisper.html` | `0.0s` | `7.5s` | Live Whisper waveform (`RNNOISE DSP`), tentative grey tokens lock to chalk, `AUTO-REPAIR SPEECH` collapses `"uh make make"` → `REPAIRED 2 STUTTERS`, Precision Inspector highlights dotted `"snappy"` (`SPEC 41/100 · SLOP 3`), cursor clicks `"snappy"` → picks `60–120 FPS frame-exact hitstop & input buffer` → `SPEC 74/100 · SLOP 0`. | `35% → 52%` | `0.2s` whisper chime; `1.9s` repair snap; `3.8s` click; `4.7s` upgrade confirm + counter ticks |
| 02 | `scene-02-attach-scrub.html` | `7.5s` | `7.0s` | Cursor drags `ue5_parry_crash.log` onto Spoken Input dropzone (`DROP .SRT / .LOG / CODE`), attaches chip (`~310t · 2 SCRUBBED`), `[!] SECRET SCRUBBER ARMED` banner masks `[REDACTED:API_KEY]` & `[REDACTED:EMAIL]` locally, live linter flags `VAGUE FRAME TARGET` → cursor clicks `RESOLVE` → `LINT: 0 CONTRADICTIONS`. | `52% → 68%` | `8.2s` drag pickup; `9.1s` file drop thud; `9.7s` scrub double-bip; `12.6s` resolve click |
| 03 | `scene-03-controls-briefs.html` | `14.5s` | `8.5s` | Hero view of Studio Control Bar: cursor sets `DEPTH: 05 MASTER SPEC`, cycles Target AI (`CLAUDE XML` / `CHATGPT` / `GEMINI PTCF` / `DEEPSEEK` / `KIMI` / `VIDEO AI`) → locks `AI: CLAUDE (XML)`, attaches `ENGINE: BOSS_RUSH_UE5 (AST 412 SYMBOLS)`, toggles `WEB RESEARCH ✓`, opens `GAME BRIEF` (next to `VIDEO`, `WEB`, `DECK`, `BUG`), locks `01C // GAME & ENGINE CONTEXT BRIEF` chips (`UE5 C++`, `Melee Parrying`, `Hitstop`, `Input Buffering`), clicks `FORGE PROMPT →`. | `68% → 84%` | `15.2s`, `16.4s`, `17.2s`, `18.1s`, `19.2s` crisp clicks; `20.3s–21.4s` rapid toggle snaps; `22.2s` heavy forge press |
| 04 | `scene-04-quality-scale.html` | `23.0s` | `9.0s` | **CENTERPIECE:** Full-frame `PROMPT QUALITY SCALE` (`0% ROUGH` → `100% PERFECT`) + all 6 real Roadmap Pillars (`01 Objective 18/18`, `02 Audience 18/18`, `03 Scope 16/16`, `04 Constraints 16/16`, `05 Checks & Edge Cases`, `06 Clarifications Visited`). Popup #1 (`VERIFICATION GATE`) → cursor clicks `✓ YES, ADD` (`68% → 84%`, Road 5/6). Popup #2 (`PARRY & HITSTOP INVARIANT`) → cursor clicks `✓ YES, ADD` (`84% → 100%`, Road 6/6). **100% PERFECT PROMPT** badge inverts solid chalk + holds (`data-hold`). | `68% → 100%` | `24.6s` popup rise; `26.0s` confirm snap; `26.8s` popup rise; `28.2s` confirm snap; `28.5s` **100% harmonic lock chord** |
| 05 | `scene-05-forged-output.html` | `32.0s` | `7.5s` | Forged Output Sheet (`CLAUDE XML`, `DEPTH 05/05`, `TOKEN BUDGET ~620 TOKENS`, `LINT: 0 CONTRADICTIONS`, format tabs `MASTER / POTETO / XML / COMPACT / GDD`), clean `<role>` / `<game_context>` / `<verification>` XML preview, Star-Ranked GitHub Skills (`18.4k ★`, `11.2k ★`), then cursor clicks `FIX AI OUTPUT` to expand `FOLLOW-UP CORRECTION MODE` (`LOCKS PRIOR INVARIANTS · SURGICAL DELTA`). | `100% LOCKED` | `32.1s` subtle sweep; `35.4s` click `FIX AI OUTPUT`; `36.3s` drawer settle |
| 06 | `scene-06-settings.html` | `39.5s` | `7.0s` | `06 // IN-APP ENGINE & WHISPER CONFIGURATION` (`100% LOCAL · ZERO API KEYS`). Three crisp architectural panels: (1) Whisper Metal/CUDA/CPU, `large-v3-turbo`, RNNoise DSP, Sidetone `85%`, Hands-Free VAD `1.8s`, Auto-Scrub Secrets, Minimize to Tray; (2) Local Adaptive Memory (`PRIVATE LEARNING SYNC`, Teach Rule) & Voice Macros (`"for my UE5 game"`); (3) Signed Auto-Updater (`v0.2.0 · Win / macOS / Linux`). Cursor toggles GPU & clicks `SAVE SETTINGS`. | `CONFIG SAVED` | `40.6s`, `42.2s`, `43.8s` relay clicks; `45.1s` save confirm chime |
| 07 | `scene-07-hud-lockup.html` | `46.5s` | `5.5s` | Keycap press `CTRL + SHIFT + SPACE` summons borderless **Floating Mini-HUD** (`hud.png`, live waveform, `AUTO-PASTE READY · 100% PERFECT`), then condenses seamlessly into the final **PROMPTFORGE v0.2.0** architectural lockup (`brand.png`, `VOICE TO 100% SPEC · ZERO API KEYS`, `WINDOWS · MACOS · LINUX`, `zibawaa.github.io/PromptForge`) with deliberate `2.0s` clean hold (`data-hold`). | `FINAL LOCKUP` | `46.8s` keycap clack + HUD chime; `48.6s` whoosh-condense; `49.4s` final warm resolve chord |
