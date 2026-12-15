# PromptForge

**Voice-first prompt engineering desktop studio built in Rust, Tauri v2, and React.**  
Turn rough, stuttered speech or plain ideas into high-precision, practitioner-grade prompts—locally and without relying on paid LLM API keys.

- **Website & 52s Walkthrough Film:** https://zibawaa.github.io/PromptForge/
- **All Multi-OS Releases (Windows, macOS, Linux):** https://github.com/zibawaa/PromptForge/releases/latest

---

## Multi-OS Release Downloads (`v0.3.0`)

| OS | Package | Notes |
| --- | --- | --- |
| Windows 10 / 11 (`x64`) | [`PromptForge_0.3.0_x64-setup.exe`](https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.3.0_x64-setup.exe) | NSIS installer + signed in-app auto-updates |
| macOS Apple Silicon (`M1–M4`) | [`PromptForge_0.3.0_aarch64.dmg`](https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.3.0_aarch64.dmg) | Native **Metal GPU + Accelerate** Whisper + signed auto-updates |
| macOS Intel (`x64`) | [`PromptForge_0.3.0_x64.dmg`](https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.3.0_x64.dmg) | Accelerate CPU Whisper + signed auto-updates |
| Linux (`x64` Portable) | [`PromptForge_0.3.0_amd64.AppImage`](https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.3.0_amd64.AppImage) | `chmod +x` + signed in-app auto-updates |
| Linux (Debian / Ubuntu) | [`PromptForge_0.3.0_amd64.deb`](https://github.com/zibawaa/PromptForge/releases/latest/download/PromptForge_0.3.0_amd64.deb) | `sudo apt install ./PromptForge_0.3.0_amd64.deb` |
| Linux (Fedora / RHEL) | [`PromptForge-0.3.0-1.x86_64.rpm`](https://github.com/zibawaa/PromptForge/releases/latest) | `.rpm` package on Releases |
| Signed Updater Manifest | [`latest.json`](https://github.com/zibawaa/PromptForge/releases/latest/download/latest.json) | Cryptographically verified Minisign auto-updater feed |
| Verification | [`SHA256SUMS.txt`](https://github.com/zibawaa/PromptForge/releases/latest/download/SHA256SUMS.txt) | SHA-256 checksums for all platforms |

> **macOS / Linux Quick Tip:** Unsigned community builds on macOS may require `xattr -cr /Applications/PromptForge.app` (or right-click → Open) on first launch. On Linux, Mini-HUD auto-paste uses `wtype` (Wayland) or `xdotool` (X11) with full clipboard fallback.

---

## Key Capabilities

### 0. Guided Quick Tour, Required Pre-Forge Popups & Strict 10/10 Quality Scale (`v0.3.0`)
- **In-App Quick Tour:** 6-step monochrome onboarding tour launches automatically on first run and can be reopened anytime from the top bar (`TOUR`).
- **Required Dimmed-Backdrop Clarifying Modal:** Clicking **FORGE PROMPT** dims the screen and walks through every unanswered question first—with an optional **FORGE NOW (LOWER QUALITY)** escape hatch if you want speed over completeness.
- **Strict Feature-Completion Scoring (`0–10` / `0–100%`):** Pre-forge reminders highlight every unticked feature; technical/code prompts without a scanned codebase/engine profile stay capped at **9/10 (90%)** until grounded.
- **Sidetone OFF by Default:** Microphone self-monitoring (`Hear myself sidetone`) starts OFF out of the box and migrates legacy installs off automatically.
- **Confirmed-Only Learning DB:** Prompts never upload automatically on forge—only prompts you explicitly confirm worked (**YES, IT WORKED -> CONFIRM & ADD TO DB**) are saved to the learning database.

### 1. Offline Voice Capture, RNNoise Neural DSP & Phonetic Repair
- **Local Whisper (`candle`) with Vocabulary Biasing & `LocalAgreement-2`:** Injects active repo symbols and domain terminology into Whisper `initial_prompt` (`<|startofprev|>`), streams flicker-free confirmed vs tentative grey words via Macháček et al.'s `LocalAgreement-2`, and suppresses silence hallucinations using gzip `compression_ratio` (> 2.4) + logprob gating (`flate2`).
- **Pure-Rust RNNoise (`nnnoiseless`) Neural Noise Suppression & VAD:** Resamples live microphone frames to 48 kHz / 10 ms RNNoise RNN windows alongside 80 Hz HPF hum removal, self-monitoring sidetone, and neural voice-activity auto-stop.
- **Double Metaphone + SymSpell Phonetic & Speech Repair:** Deduplicates human stutters, repairs phonetic multi-word jargon (`"cast gated shadow maps"` → **Cascaded Shadow Maps**, `"post grass q l"` → **PostgreSQL**), expands shorthands, and turns rambling speech into coherent engineering intent.

### 2. Target AI Prompt Formatting (`Claude`, `ChatGPT`, `Gemini`, `DeepSeek`, `Kimi`, `Video AI`)
PromptForge adapts the synthesized output to match how each target model responds best:
- **Claude (Anthropic):** Semantic XML tags (`<role>`, `<game_context>`, `<objective>`, `<codebase_context>`, `<technical_requirements>`, `<constraints>`, `<verification>`).
- **ChatGPT (OpenAI):** Affirmative Markdown (`# Identity`, `# Game Context`, `# Instructions`, `<context>` delimiters, affirmative constraint framing, zero forced chain-of-thought overrides).
- **Google Gemini:** PTCF layout (`## Persona`, `## Task`, `## Critical Constraints` placed *before* `## Grounding Context`, plus explicit output schema).
- **DeepSeek:** Concise zero-shot direct framing with zero few-shot examples or step-by-step CoT overrides.
- **Kimi (Moonshot):** Front-loaded 4-block structure (`Objective`, `Verified Context`, `Constraints`, `Output Schema`) plus the assumptions/edge-case check.
- **Video AI:** Ready-to-paste natural-language shot prose starting directly with `"Create a ..."` plus positive continuity cues.

### 3. Game & Engine Context Brief + Popup Questions
- Detects **explicit game-making** requests (e.g., *"in my game"*, *"game design"*, *"combat system that feels snappy"*, excluding non-game-making porting/recompilation/optimization requests) and asks what game you are building, what the player does, engine/language stack, and core features/feel pillars via popups and the **01C // GAME & ENGINE CONTEXT BRIEF** panel.

### 4. Web Design & UI Brief (`MODE: WEB DESIGN`) + Anti-AI-Slop Engineering
- Detects web design intent (`website`, `landing page`, `webpage`, `design system`, `pricing page`, `hero section`) or opens via **WEB BRIEF** / **MODE: WEB DESIGN** (`01D // WEB DESIGN & UI BRIEF`).
- Locks site format, visual aesthetic (avoiding generic gradient card clutter), semantic color tokens, typography hierarchy, frontend stack, sections/states, motion polish, and responsive 320px-1440px+ / WCAG 2.1 AA / keyboard Tab+Escape invariants.

### 5. Video Director & Storyboard Builder (Natural-Language Prompts)
When you describe a trailer, animation, commercial, cutscene, or video prompt—or switch to **MODE: VIDEO DIRECTOR**—PromptForge opens an interactive production brief asking for:
- **Dimension:** `3D CGI`, `2D ANIMATION`, `2.5D PARALLAX`, `LIVE-ACTION`, or `MIXED MEDIA`
- **Visual Style:** `Photorealistic Cinema`, `Anime / Cel-Shaded`, `Unreal Engine 5`, `Stylized 3D`, `Motion Graphics`, `Vintage 35mm Film`, `Stop-Motion / Clay`, `Graphic Novel / Ink`, or custom style
- **Color Palette & Lighting Mood:** Palette presets + custom color script + lighting contrast direction
- **Action & Camera Motion:** Narrative sequence description plus dolly, tracking, orbital, handheld, aerial, whip-pan, or locked camera choreography
- **Storyboard:** Either auto-generate a 4-beat continuous shot progression or enter custom shots (`Time / Beat`, `Visual & What Happens`, `Camera & Transition`)
- **Format & Audio:** Aspect ratio (`16:9`, `9:16`, `2.39:1`, `1:1`), duration, FPS cadence, and sound/foley direction
- **Ready-to-Paste Prompt Output:** Outputs natural prose starting directly with `"Create a ..."` instead of dry coding-agent specs.

### 6. Technical Lexicon, Precision Editor & `"Did you mean...?"` Popups
- Matches casual wording against an internal domain dictionary across game combat, shaders/rendering, multiplayer netcode, engine architecture, audio DSP, UI/desktop, debugging, search pipelines, and video production.
- Surfaces interactive clarification popups (for example, resolving `"bouncing light"` to **Global Illumination (GI)** or missing video parameters) with one-click injection into the final prompt.
- Highlights vague filler terms (`tight`, `cool`, `realistic`, `fast`) inline with dotted underlines and click-to-swap engineering terminology.

### 7. Tree-Sitter AST Repo Map (PageRank), Git Co-Change Graph & Star-Ranked GitHub Agent Skills
- **Real Tree-Sitter AST Repo Map & Personalized PageRank:** Parses `.rs`, `.c/.cpp/.h/.hpp/.hh/.inl`, `.ts/.tsx`, `.js/.jsx/.mjs`, `.py`, and `.cs` via native `tree-sitter` grammars (plus shader/GDScript/Luau fallbacks) to ignore comments, extract real signatures, build a cross-file call/reference + `git log` temporal co-change graph, and inject a PageRank-ranked repo map into your target AI.
- **Star-Ranked GitHub Agent Skills Matching (`>= 1,500 ★` Catalog):** Automatically attaches matching high-star GitHub `SKILL.md` skills (`mattpocock/skills` `347.3k ★`, `obra/superpowers` `337.9k ★`, `anthropics/skills` `208.2k ★`, `Leonxlnx/taste-skill` `129.4k ★`, `pbakaus/impeccable` `126.6k ★`, `addyosmani/agent-skills` `124.8k ★`, `vercel-labs/agent-skills` `35.9k ★`, `gamedev-skills/awesome-gamedev-agent-skills` `15.3k ★`, `remotion-dev/skills` `9.4k ★`, `trailofbits/skills` `8.8k ★`, `CloudAI-X/threejs-skills` `5.3k ★`, `supabase/agent-skills` `3.2k ★`, `morganlinton/BeautifulRust` `2.3k ★`) directly into the synthesized prompt (`<applicable_github_skills>` / `# Applicable GitHub Skills`) strictly when applicable (for example, `shader-programming` + `game-visuals` for Global Illumination in games, or `frontend-design` + `taste-skill` for Web Design).
- **44 Built-In Skills Across [`cursor/plugins`](https://github.com/cursor/plugins/tree/main):** Automatically evaluates every single skill on every prompt (`pstack`, `cursor-team-kit`, `dyl-stack`, `thermos`, `ralph-loop`, and `advisor`) to apply only the truly relevant playbooks (`architect`, `statechart`, `tdd`, `verify-this`, `benchmark-checklist`, `thermo-nuclear-review`, `principle-the-algorithm`, etc.) without manual toggling — plus a full per-prompt `AUTO-EVALUATED SKILLS` inspection trace.
- **Prompt Science Engine:** Uses U-shaped attention bookending (goal at top, constraints + adversarial edge-case counterexamples + binary Done Gate at bottom), prompt completeness rubric (`MISSING SLOTS` 1-click chips), affirmative constraint rewriting, and lens-grounded timestamped cinematography for video prompts.
- **Zero-Key Web Research (Optional):** Queries public search snippets for domain-specific terminology when enabled.

### 8. System Tray / Menu Bar, Floating Mini-HUD, Voice Macros & Signed Auto-Updater
- **System Tray / Menu Bar Mode:** Closing Studio hides PromptForge cleanly into the tray/menu bar so `Ctrl+Shift+Space` (`Cmd+Shift+Space` on macOS) summons the always-on-top Mini-HUD instantly with cross-OS auto-paste.
- **Voice Macros & Project Triggers:** Define spoken triggers in Settings (e.g., `"for my roblox game"`) that automatically switch Engine Profile, Target AI, Brief, and domain keywords.
- **Signed In-App Auto-Updater:** Checks cryptographically verified `latest.json` releases directly inside the app and installs updates in one click.

### 9. Local Secret Scrubber, Drag-and-Drop Attachments, Contradiction Linter & Follow-Up Correction Mode
- **Local Secret & PII Scrubber:** Automatically redacts accidental API keys (`sk-...`, `ghp_...`, `AKIA...`), JWTs, passwords, emails, and private IPs before prompt output, history, or private telemetry.
- **Drag-and-Drop Context Attachments (`.srt`, `.vtt`, `.log`, `.txt`, `.md`, Code):** Drop Clipchamp/YouTube transcripts, crash logs, or code files into Studio for automatic local condensation and token-bounded grounding.
- **Contradiction & Token-Budget Linter + 5 Brief Builders:** Estimates tokens per Target AI, flags conflicting requirements with 1-click resolution, and provides dedicated interactive briefs for Game Dev, Web Design, Video Director, **Presentations/Decks**, and **Bug/Perf Triage**.
- **Follow-Up / Fix AI Output Mode:** Paste a bad AI response or error trace to forge a surgical delta correction prompt that locks prior invariants instead of letting the AI rewrite working code.
- **Private Adaptive Memory (Zero Public Prompt Gallery):** Client read access to `community_prompts` is revoked at the Postgres RLS & GRANT level; local adaptive memory stays private in Settings.

---

## Architecture & Tech Stack

| Layer | Technology |
| --- | --- |
| Desktop Shell & IPC | Rust + Tauri v2 (`decorations: false` custom borderless shell) |
| Offline Speech-to-Text | Candle Whisper + `flate2` hallucination gate + `initial_prompt` + `LocalAgreement-2` |
| Audio Capture & Monitoring | `cpal` + `hound` + `nnnoiseless` (Xiph RNNoise neural denoiser/VAD) |
| Prompt Engine & Playbooks | Deterministic Rust pipeline (`domains`, `dictionary`, `phonetic`, `repair`, `wording`, `precision`, `tree-sitter` PageRank Repo Map, `suggestions`, `pstack`) |
| Frontend UI | React 19 + TypeScript + Vite 6 + Tailwind CSS v4 (strict `#0A0A0A` / `#161616` / `#EBEBEB` monochrome system + Tauri CSP) |
| Private Learning Backend | Supabase Edge Function (`hub-ingest`) firewall + rate limiting + locked RLS (zero client read on `community_prompts` or `prompt_telemetry`; anonymized `community_learnings`, `community_skills`, `community_bandit_stats`) |

---

## Terms & Privacy Notice

Before recording or synthesizing prompts, PromptForge displays a mandatory **Terms & Conditions (v1.0)** consent gate. User prompts are private and never surfaced publicly to other users. Prompts are only saved to the learning database after you explicitly confirm that a prompt worked well (**CONFIRM & ADD TO DB**). Avoid dictating secrets, passwords, or private API keys.

---

## Building from Source (Windows, macOS & Linux)

### Prerequisites
- **Windows:** Windows 10/11 (`x64`), WebView2 Runtime, Visual Studio Build Tools (MSVC C++ x64)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`), Rust `aarch64-apple-darwin` / `x86_64-apple-darwin`
- **Linux (Ubuntu/Debian):** `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libasound2-dev pkg-config libssl-dev rpm`
- All platforms: [Rust](https://rustup.rs/) + [Node.js](https://nodejs.org/) + `pnpm`

### Development & Production Commands

```bash
# Install frontend dependencies
pnpm install

# Launch desktop app in dev mode
pnpm tauri dev

# Run Rust test suite
cargo test --manifest-path src-tauri/Cargo.toml --lib

# Build OS native installers (NSIS on Windows, DMG on macOS, AppImage/deb/rpm on Linux)
pnpm tauri build
```

Compiled installers are emitted under `src-tauri/target/release/bundle/`.

---

## Windows Code Signing & Installer Verification

Windows SmartScreen and browser download filters mark executables as trusted when they are signed by a **Certificate Authority (CA)-trusted Authenticode certificate** (or Microsoft Azure Trusted Signing / SignPath Foundation for Open Source) and build organizational reputation. Untrusted self-signed certificates do not remove SmartScreen warnings for external users.

PromptForge ships ready-to-use signing and verification tooling:
- **`scripts/sign-installer.ps1`:** Signs `prompt-forge.exe` and `PromptForge_*_x64-setup.exe` using SHA-256 + RFC 3161 timestamping (`http://timestamp.digicert.com`) from a `.pfx` file (`WINDOWS_CERT_PFX_PATH`) or Certificate Store thumbprint (`WINDOWS_SIGN_THUMBPRINT`), runs `signtool verify /pa /v`, and generates `SHA256SUMS.txt`.
- **`.github/workflows/release.yml`:** Automatically signs tagged releases (`v*`) if **Azure Trusted Signing** secrets (`AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, plus vars `AZURE_ENDPOINT`, `AZURE_SIGNING_ACCOUNT`, `AZURE_CERT_PROFILE`) or **`WINDOWS_CERT_BASE64`** + `WINDOWS_CERT_PASSWORD` secrets are configured in GitHub Repository Settings, attaches `SHA256SUMS.txt`, and publishes GitHub build-provenance attestations (`actions/attest-build-provenance`).
