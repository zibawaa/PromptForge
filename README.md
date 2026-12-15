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
| Checksums | [`SHA256SUMS.txt`](https://github.com/zibawaa/PromptForge/releases/latest/download/SHA256SUMS.txt) |
| Platform | Windows 10 / 11 (`x64`) |
| Size | `6.57 MiB (6,893,462 bytes)` |
| SHA-256 | `f6152e225d6a030fb8b1eb40bf1aaf3934c62dec896737ae16143f0d2e7720d2` |

---

## Key Capabilities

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

### 8. Floating Mini-HUD & Auto-Paste (`Ctrl+Shift+Space`)
- Summon a compact `640x128` always-on-top monochrome voice bar over any IDE or editor with `Ctrl+Shift+Space` (customizable), dictate an idea, and auto-paste the synthesized master prompt directly at your cursor.

### 9. Built-In Community Prompt Hub, Edit-Diff Mining & Domain Thompson-Sampling Bandits
- Learns passively from inline prompt/transcript edits (longest-common-subsequence Edit-Diff extraction), accepted popups, precision swaps, copies, and `WORKED`/`FAILED` feedback via domain-scoped Thompson sampling (`Beta(alpha, beta)` draws combining local arms with Community Hub priors).
- Connects exclusively through the hardened `hub-ingest` Supabase Edge Function + read-only Postgres RLS (`supabase/schema.sql`) to browse, search, upvote, copy, and share quorum-verified learnings, bandit statistics, and curated prompts safely without direct database writes or telemetry exposure.

---

## Architecture & Tech Stack

| Layer | Technology |
| --- | --- |
| Desktop Shell & IPC | Rust + Tauri v2 (`decorations: false` custom borderless shell) |
| Offline Speech-to-Text | Candle Whisper + `flate2` hallucination gate + `initial_prompt` + `LocalAgreement-2` |
| Audio Capture & Monitoring | `cpal` + `hound` + `nnnoiseless` (Xiph RNNoise neural denoiser/VAD) |
| Prompt Engine & Playbooks | Deterministic Rust pipeline (`domains`, `dictionary`, `phonetic`, `repair`, `wording`, `precision`, `tree-sitter` PageRank Repo Map, `suggestions`, `pstack`) |
| Frontend UI | React 19 + TypeScript + Vite 6 + Tailwind CSS v4 (strict `#0A0A0A` / `#161616` / `#EBEBEB` monochrome system + Tauri CSP) |
| Community Hub Backend | Supabase Edge Function (`hub-ingest`) firewall + rate limiting + read-only `anon` RLS (`community_prompts`, `community_learnings`, `community_skills`, `community_bandit_stats`; locked `prompt_telemetry`) |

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

---

## Windows Code Signing & Installer Verification

Windows SmartScreen and browser download filters mark executables as trusted when they are signed by a **Certificate Authority (CA)-trusted Authenticode certificate** (or Microsoft Azure Trusted Signing / SignPath Foundation for Open Source) and build organizational reputation. Untrusted self-signed certificates do not remove SmartScreen warnings for external users.

PromptForge ships ready-to-use signing and verification tooling:
- **`scripts/sign-installer.ps1`:** Signs `prompt-forge.exe` and `PromptForge_*_x64-setup.exe` using SHA-256 + RFC 3161 timestamping (`http://timestamp.digicert.com`) from a `.pfx` file (`WINDOWS_CERT_PFX_PATH`) or Certificate Store thumbprint (`WINDOWS_SIGN_THUMBPRINT`), runs `signtool verify /pa /v`, and generates `SHA256SUMS.txt`.
- **`.github/workflows/release.yml`:** Automatically signs tagged releases (`v*`) if **Azure Trusted Signing** secrets (`AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, plus vars `AZURE_ENDPOINT`, `AZURE_SIGNING_ACCOUNT`, `AZURE_CERT_PROFILE`) or **`WINDOWS_CERT_BASE64`** + `WINDOWS_CERT_PASSWORD` secrets are configured in GitHub Repository Settings, attaches `SHA256SUMS.txt`, and publishes GitHub build-provenance attestations (`actions/attest-build-provenance`).
