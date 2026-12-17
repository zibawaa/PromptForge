use std::collections::HashSet;

use crate::dictionary::{self, DictEntry};
use crate::domains;
use crate::memory;
use crate::models::{EngineProfile, MemoryStore, PromptSuggestion};
use crate::storage;

/// Generates interactive "Do you mean...?" and "What about...?" suggestion popups from spoken/draft text.
pub fn generate_suggestions(
    transcript: &str,
    profile: Option<&EngineProfile>,
    accepted_ids: &[String],
    dismissed_ids: &[String],
) -> Vec<PromptSuggestion> {
    let mem = storage::load_memory();
    generate_suggestions_with_memory(transcript, profile, accepted_ids, dismissed_ids, &mem)
}

pub fn generate_suggestions_with_memory(
    transcript: &str,
    profile: Option<&EngineProfile>,
    accepted_ids: &[String],
    dismissed_ids: &[String],
    mem: &MemoryStore,
) -> Vec<PromptSuggestion> {
    let clean = transcript.trim();
    if clean.len() < 4 {
        return Vec::new();
    }

    let lower = clean.to_lowercase();
    let primary_lower = domains::strip_example_clauses(clean).to_lowercase();
    let accepted_set: HashSet<String> = accepted_ids
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let dismissed_set: HashSet<String> = dismissed_ids
        .iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let matched_domains = domains::classify_domains(clean, profile);
    let domain_ids: Vec<&str> = matched_domains.iter().map(|(d, _)| d.id).collect();
    let dict_matches = dictionary::match_spoken_words(clean, &domain_ids, profile, 8);

    let context_noun = if domain_ids.contains(&"video_production") {
        "video"
    } else if domain_ids.first().copied() == Some("ui_app") {
        "application"
    } else if primary_lower.contains("game")
        || profile
            .map(|p| !p.detected_engines.is_empty())
            .unwrap_or(false)
    {
        "game"
    } else if primary_lower.contains("shader") || primary_lower.contains("render") {
        "renderer"
    } else {
        "project"
    };

    let mut out: Vec<PromptSuggestion> = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();

    // 0. Custom Local Qwen3 Brain Clarifying Questions (if downloaded & analyzed for this prompt)
    if let Some(brain) = crate::local_brain::get_cached_brain_analysis(clean) {
        for (idx, bq) in brain.clarifying_questions.into_iter().enumerate() {
            let qid = format!("ai_brain_q_{}", idx + 1);
            if accepted_set.contains(&qid)
                || dismissed_set.contains(&qid)
                || !seen_ids.insert(qid.clone())
            {
                continue;
            }
            let opts = if bq.options.is_empty() {
                vec!["Yes, include this".to_string(), "Keep minimal".to_string()]
            } else {
                bq.options
            };
            let first_opt = opts.first().cloned().unwrap_or_default();
            out.push(PromptSuggestion {
                id: qid,
                term: format!("AI Brain ({})", brain.backend_used),
                question: bq.question,
                why_suggested: "Generated locally by your downloaded Qwen3 model from your exact prompt.".to_string(),
                category: "ai_brain".to_string(),
                inject_keyword: first_opt.clone(),
                inject_clause: first_opt,
                quick_options: opts,
                allow_custom_answer: true,
                answer_placeholder: "Type your exact preference...".to_string(),
                roadmap_pillar: bq.pillar,
            });
        }
    }

    let is_blocked = |entry: &DictEntry| -> bool {
        let id_l = entry.id.to_lowercase();
        let can_l = entry.canonical.to_lowercase();
        accepted_set.contains(&id_l)
            || accepted_set.contains(&can_l)
            || dismissed_set.contains(&id_l)
            || dismissed_set.contains(&can_l)
            || memory::is_term_suppressed(mem, entry.canonical)
    };

    // 1. Direct "Do you mean you want <Canonical>?" popups for fuzzy/casual/ambiguous/engine_symbol matches
    for m in &dict_matches {
        if m.match_kind == "engine_symbol" {
            let sym_id = format!("sym_{}", m.canonical.to_lowercase());
            let sym_lower = m.canonical.to_lowercase();
            if accepted_set.contains(&sym_id)
                || accepted_set.contains(&sym_lower)
                || dismissed_set.contains(&sym_id)
                || dismissed_set.contains(&sym_lower)
                || !seen_ids.insert(sym_id.clone())
            {
                continue;
            }
            if transcript.contains(&m.canonical) {
                continue;
            }
            let engine_label = profile
                .map(|p| p.name.as_str())
                .unwrap_or(context_noun);
            out.push(PromptSuggestion {
                id: sym_id,
                term: m.canonical.clone(),
                question: format!(
                    "Do you mean `{}` in your scanned {} codebase?",
                    m.canonical, engine_label
                ),
                why_suggested: format!("Matched \"{}\" — {}", m.spoken_token, m.definition),
                category: "clarify".to_string(),
                inject_keyword: m.canonical.clone(),
                inject_clause: m.prompt_phrase.clone(),
                quick_options: vec![
                    format!("Target `{}` explicitly", m.canonical),
                    "Inspect callers first".to_string(),
                ],
                allow_custom_answer: true,
                answer_placeholder: format!("Describe how `{}` should change...", m.canonical),
                roadmap_pillar: "objective".to_string(),
            });
            continue;
        }

        let Some(entry) = dictionary::find_entry_by_canonical(&m.canonical) else {
            continue;
        };
        if is_blocked(entry) || !seen_ids.insert(entry.id.to_string()) {
            continue;
        }

        // Skip prompting if the user already explicitly typed/said the full canonical term
        let canonical_base = entry
            .canonical
            .split('(')
            .next()
            .unwrap_or(entry.canonical)
            .trim()
            .to_lowercase();
        let already_explicit = m.match_kind == "exact" && lower.contains(&canonical_base);
        if already_explicit && m.spoken_token.len() >= 8 {
            continue;
        }

        let question = if m.match_kind == "fuzzy" {
            format!(
                "Did you mean \"{}\" -> Do you want {} in your {}?",
                entry.canonical, entry.canonical, context_noun
            )
        } else {
            format!(
                "Do you mean you want {} in your {}?",
                entry.canonical, context_noun
            )
        };

        out.push(PromptSuggestion {
            id: entry.id.to_string(),
            term: entry.canonical.to_string(),
            question,
            why_suggested: format!(
                "Matched \"{}\" — {}",
                m.spoken_token, entry.definition
            ),
            category: "clarify".to_string(),
            inject_keyword: entry.canonical.to_string(),
            inject_clause: entry.prompt_phrase.to_string(),
            quick_options: vec![
                entry.canonical.to_string(),
                "Include with strict constraints".to_string(),
            ],
            allow_custom_answer: true,
            answer_placeholder: format!("Customize {} details...", entry.canonical),
            roadmap_pillar: "objective".to_string(),
        });
    }

    // 2. Companion "What about this?" suggestions from matched AND already-accepted concepts
    let mut anchor_entries: Vec<&DictEntry> = dict_matches
        .iter()
        .filter_map(|m| dictionary::find_entry_by_canonical(&m.canonical))
        .collect();

    for acc in accepted_ids {
        if let Some(e) = dictionary::find_entry_by_id(acc)
            .or_else(|| dictionary::find_entry_by_canonical(acc))
        {
            if !anchor_entries.iter().any(|existing| existing.id == e.id) {
                anchor_entries.push(e);
            }
        }
    }

    for parent in anchor_entries {
        for &comp_id in parent.companions {
            let Some(comp) = dictionary::find_entry_by_id(comp_id) else {
                continue;
            };
            if is_blocked(comp) || !seen_ids.insert(comp.id.to_string()) {
                continue;
            }
            let comp_base = comp
                .canonical
                .split('(')
                .next()
                .unwrap_or(comp.canonical)
                .trim()
                .to_lowercase();
            if lower.contains(&comp_base) {
                continue;
            }

            out.push(PromptSuggestion {
                id: comp.id.to_string(),
                term: comp.canonical.to_string(),
                question: format!(
                    "What about {} — is this what you need alongside {}?",
                    comp.canonical, parent.canonical
                ),
                why_suggested: comp.definition.to_string(),
                category: "companion".to_string(),
                inject_keyword: comp.canonical.to_string(),
                inject_clause: comp.prompt_phrase.to_string(),
                quick_options: vec![
                    format!("Include {}", comp.canonical),
                    "Keep scoped without this".to_string(),
                ],
                allow_custom_answer: true,
                answer_placeholder: format!("Specify how to apply {}...", comp.canonical),
                roadmap_pillar: "style_constraints".to_string(),
            });
        }
    }

    // 3. Video Director Questions: only trigger on explicit video creation intent
    let is_video_intent = domains::has_explicit_video_creation_intent(clean);
    if is_video_intent {
        let has_any = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));
        let video_questions: &[(&str, &str, &str, &str, &str, &[&str], &[&str], &str, &str)] = &[
            (
                "video_dim_3d_2d",
                "3D CGI vs 2D Animation",
                "Should this video be 3D CGI, 2D animation, or live-action?",
                "Clarifies the core rendering pipeline, textures, depth, and motion style before forging",
                "3D CGI with stylized cinema shading and realistic volumetric depth",
                &["3d", "2d", "live-action", "live action", "stop-motion", "cgi", "anime"],
                &["3D CGI Cinema", "2D Keyframe Animation", "Unreal Engine 5 Real-Time", "Live-Action Cinema"],
                "e.g. 2D cel animation with painted backgrounds",
                "objective",
            ),
            (
                "video_color_script",
                "Color Palette & Lighting Mood",
                "What color palette and lighting mood do you want for this video?",
                "Locks the dominant palette, accent tones, and shadow/highlight lighting contrast",
                "high-contrast noir palette with electric teal-and-amber rim lighting and moody shadow falloff",
                &["color", "colour", "palette", "noir", "neon", "pastel", "monochrome", "golden hour"],
                &["Teal & Orange Rim Light", "Neon Cyberpunk Noir", "Warm Golden Hour Sunlight", "Muted Film Monochrome"],
                "e.g. Warm golden sunlight with deep indoor shadows",
                "style_constraints",
            ),
            (
                "video_storyboard",
                "Storyboard / Shot List",
                "Do you have a storyboard, or should PromptForge generate a shot-by-shot breakdown?",
                "Structures timecoded shots, framing scales, and transitions rather than a single vague scene",
                "a 4-beat timecoded shot-by-shot storyboard with establishing hook, escalation, climax, and end frame",
                &["storyboard", "shot list", "scene 1", "beat-by-beat"],
                &["Auto-generate 4-beat storyboard", "3-shot rapid hook cut", "Single continuous one-take shot"],
                "e.g. Open wide on alley -> push into close-up",
                "verification",
            ),
            (
                "video_camera_action",
                "Action & Camera Motion",
                "What should happen on screen and how should the camera move (dolly, tracking, aerial, static)?",
                "Ensures dynamic visual storytelling and explicit camera trajectory across every beat",
                "purposeful tracking camera trajectory following a clear action arc and motivated match-cut transition",
                &["dolly", "tracking shot", "drone", "handheld", "pan", "orbit", "camera move"],
                &["Slow Dolly-In", "Low-Angle Tracking Shot", "Smooth Orbital Reveal", "Handheld Documentary Push"],
                "e.g. Camera orbits around character as neon sign flickers",
                "audience_context",
            ),
            (
                "video_format_specs",
                "Aspect Ratio, Duration & Pacing",
                "What aspect ratio, duration, and pacing do you want (e.g., 16:9 widescreen, 9:16 vertical, 15s @ 24fps)?",
                "Sets delivery frame geometry, runtime budget, and temporal cadence upfront",
                "16:9 widescreen cinema framing, 15-second tight runtime cut at 24fps",
                &["16:9", "9:16", "2.39:1", "24fps", "60fps", "seconds", "duration"],
                &["16:9 · 15s · 24fps Cinema", "9:16 Vertical · 15s · 30fps", "2.39:1 Anamorphic · 20s · 24fps"],
                "e.g. 9:16 vertical 12 seconds at 60fps",
                "scope_budget",
            ),
        ];

        for &(qid, term, question, why, clause, skip_terms, opts, placeholder, pillar) in video_questions {
            if accepted_set.contains(qid)
                || accepted_set.contains(&term.to_lowercase())
                || dismissed_set.contains(qid)
                || dismissed_set.contains(&term.to_lowercase())
                || has_any(skip_terms)
                || !seen_ids.insert(qid.to_string())
            {
                continue;
            }
            out.push(PromptSuggestion {
                id: qid.to_string(),
                term: term.to_string(),
                question: question.to_string(),
                why_suggested: why.to_string(),
                category: "video".to_string(),
                inject_keyword: term.to_string(),
                inject_clause: clause.to_string(),
                quick_options: opts.iter().map(|s| (*s).to_string()).collect(),
                allow_custom_answer: true,
                answer_placeholder: placeholder.to_string(),
                roadmap_pillar: pillar.to_string(),
            });
        }
    }

    // 3B. Web Design Questions: visual system, typography hierarchy, anti-slop restraint, responsive/a11y
    let is_web_intent = !is_video_intent
        && (domain_ids.contains(&"web_design")
            || [
                "website",
                "web design",
                "landing page",
                "webpage",
                "homepage",
                "portfolio site",
                "saas page",
                "hero section",
                "pricing page",
                "storefront",
                "web ui",
                "design system",
            ]
            .iter()
            .any(|kw| lower.contains(kw)));
    if is_web_intent {
        let has_any = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));
        let web_questions: &[(&str, &str, &str, &str, &str, &[&str], &[&str], &str, &str)] = &[
            (
                "web_visual_tokens",
                "Color Tokens & Visual System",
                "What aesthetic style and color token system should anchor this website?",
                "Replaces generic AI gradients with intentional brand surfaces, contrast ratios, and CSS custom properties",
                "Swiss editorial design system with semantic background, surface, hairline border, and ink tokens avoiding generic AI-slop gradients",
                &["palette", "token", "monochrome", "minimal", "brutalist", "editorial", "theme"],
                &["Swiss Editorial Monochrome", "Warm Paper Minimalist", "High-Contrast Dark Bento", "Technical Brutalist Grid"],
                "e.g. Warm off-white #FAF9F6 with forest green accents",
                "style_constraints",
            ),
            (
                "web_typography",
                "Typography Hierarchy",
                "Do you want an editorial display + monospace font pairing with a strict fluid type scale?",
                "Gives the page distinctive editorial character and measurable heading/body hierarchy",
                "paired editorial display and technical monospace typography governed by a clamped responsive type scale",
                &["typography", "font", "type scale", "serif", "sans", "mono"],
                &["Editorial Serif + Mono", "Geometric Display + Sans", "Space Grotesk + JetBrains Mono"],
                "e.g. Clean geometric sans headings with mono labels",
                "audience_context",
            ),
            (
                "web_responsive_a11y",
                "Responsive Breakpoints & WCAG AA",
                "Should PromptForge enforce 320px-1440px+ responsive grids, keyboard nav, and WCAG 2.1 AA contrast?",
                "Prevents horizontal overflow on narrow phones and ensures accessible keyboard Tab/Escape focus rings",
                "fluid responsive layout verified across 320px mobile to 1440px+ desktop, WCAG 2.1 AA contrast, and full keyboard focus visibility",
                &["responsive", "320px", "wcag", "a11y", "accessibility", "keyboard", "zoom"],
                &["320px-1440px+ + WCAG AA + Keyboard Nav", "Desktop-first + Mobile responsive", "WCAG AAA strict contrast"],
                "e.g. Mobile-first breakpoints with keyboard Tab support",
                "scope_budget",
            ),
            (
                "web_interactive_states",
                "Interactive, Empty & Motion States",
                "Should interactive sections define loading, empty, error, and reduced-motion states?",
                "Stops UI specs from ignoring broken network states, long copy overflow, or prefers-reduced-motion",
                "explicit loading, empty, error, long-text overflow states and GPU-composited transitions respecting prefers-reduced-motion",
                &["loading", "empty state", "error state", "reduced-motion", "skeleton", "hover"],
                &["Full Loading/Empty/Error + Reduced Motion", "GPU-composited hover transitions", "Static zero-motion interactive UI"],
                "e.g. Skeleton loaders + inline form validation states",
                "verification",
            ),
        ];

        for &(qid, term, question, why, clause, skip_terms, opts, placeholder, pillar) in web_questions {
            if accepted_set.contains(qid)
                || accepted_set.contains(&term.to_lowercase())
                || dismissed_set.contains(qid)
                || dismissed_set.contains(&term.to_lowercase())
                || has_any(skip_terms)
                || !seen_ids.insert(qid.to_string())
            {
                continue;
            }
            out.push(PromptSuggestion {
                id: qid.to_string(),
                term: term.to_string(),
                question: question.to_string(),
                why_suggested: why.to_string(),
                category: "web_design".to_string(),
                inject_keyword: term.to_string(),
                inject_clause: clause.to_string(),
                quick_options: opts.iter().map(|s| (*s).to_string()).collect(),
                allow_custom_answer: true,
                answer_placeholder: placeholder.to_string(),
                roadmap_pillar: pillar.to_string(),
            });
        }
    }

    // 3C. Presentation & Slide Deck Questions
    let is_presentation_intent = !is_video_intent && domain_ids.contains(&"presentations_docs");
    if is_presentation_intent {
        let has_any = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));
        let pres_questions: &[(&str, &str, &str, &str, &str, &[&str], &[&str], &str, &str)] = &[
            (
                "pres_slide_count",
                "Slide Count & Pacing Budget",
                "How many slides and how many minutes do you have for this presentation?",
                "Prevents rushing or cramming too much transcript text onto individual slides",
                "8-10 scannable slides paced cleanly for a 5-7 minute live delivery",
                &["slides", "slide count", "minutes", "minute"],
                &["3-5 min · 5-6 slides", "5-7 min · 8-10 slides", "10-12 min · 12-14 slides", "15+ min · 16+ slides"],
                "e.g. 6 minutes, 9 slides for school play",
                "scope_budget",
            ),
            (
                "pres_speaker_notes",
                "Natural Speaker Notes",
                "Do you want natural, human-sounding speaker notes and pacing cues for each slide?",
                "Keeps slides minimal and visual while giving you relaxed, authentic talking points to perform",
                "conversational speaker notes per slide matched to live presentation cadence without scripted AI filler",
                &["speaker notes", "talking points", "cue cards"],
                &["Natural conversational speaker notes", "Short bullet cue cards only", "Full word-for-word script", "No speaker notes needed"],
                "e.g. Conversational tone I can read naturally on stage",
                "audience_context",
            ),
            (
                "pres_anti_ai_style",
                "Human-Crafted Slide Aesthetic",
                "Should we enforce a restrained, human-crafted slide aesthetic (zero AI templates or buzzwords)?",
                "Avoids telltale purple AI gradients and robotic phrasing so your deck feels genuinely custom-built",
                "custom understated slide master typography, grounded palette contrast, and authentic human phrasing free of AI clichés",
                &["typography", "palette", "font hierarchy"],
                &["Clean minimal human typography (no AI tropes)", "Warm editorial stage/theater palette", "Bold high-contrast modern slides", "Classic academic layout"],
                "e.g. Clean, understated school slides — not templated AI glow",
                "style_constraints",
            ),
            (
                "pres_media_cues",
                "Recorded Clip & Prototype Cues",
                "Should we structure explicit transition slides for your recorded video clips and prototype demo?",
                "Stages setup/takeaway beats around recorded videos and prototype walkthroughs smoothly",
                "dedicated lead-in setup and post-playback takeaway cues anchoring recorded videos and the prototype demo",
                &["playback cue", "transition slide", "demo cue"],
                &["Dedicated lead-in + takeaway cue slides", "Inline timestamps on content slides", "Live prototype walkthrough at end only"],
                "e.g. Play Clipchamp video on Slide 4, show prototype on Slide 7",
                "verification",
            ),
        ];

        for &(qid, term, question, why, clause, skip_terms, opts, placeholder, pillar) in pres_questions {
            if accepted_set.contains(qid)
                || accepted_set.contains(&term.to_lowercase())
                || dismissed_set.contains(qid)
                || dismissed_set.contains(&term.to_lowercase())
                || has_any(skip_terms)
                || !seen_ids.insert(qid.to_string())
            {
                continue;
            }
            out.push(PromptSuggestion {
                id: qid.to_string(),
                term: term.to_string(),
                question: question.to_string(),
                why_suggested: why.to_string(),
                category: "presentation".to_string(),
                inject_keyword: term.to_string(),
                inject_clause: clause.to_string(),
                quick_options: opts.iter().map(|s| (*s).to_string()).collect(),
                allow_custom_answer: true,
                answer_placeholder: placeholder.to_string(),
                roadmap_pillar: pillar.to_string(),
            });
        }
    }

    // 3D. General Cross-Domain Questions (when routed to general_adaptive fallback)
    let is_general_intent = !is_video_intent
        && !is_presentation_intent
        && domain_ids.first().copied() == Some("general_adaptive");
    if is_general_intent {
        let has_any = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));
        let general_questions: &[(&str, &str, &str, &str, &str, &[&str], &[&str], &str, &str)] = &[
            (
                "gen_audience_tone",
                "Audience & Voice",
                "Who is this for, and what tone or expertise level should the response match?",
                "Calibrates vocabulary, reading level, and framing to your exact audience",
                "clear, practical framing tailored specifically to the target audience",
                &["audience", "tone", "beginner", "executive", "teacher", "student"],
                &["Clear & practical (general audience)", "Executive / decision-maker brief", "Technical expert depth", "Friendly & student-accessible"],
                "e.g. High school judges, practical and easy to follow",
                "audience_context",
            ),
            (
                "gen_format_length",
                "Output Format & Length",
                "What exact structure and length do you want back?",
                "Locks scannable formatting and time/length bounds before generation",
                "concise step-by-step plan organized with clear actionable sections and explicit bounds",
                &["table", "checklist", "bullet", "step-by-step", "page", "words", "schedule"],
                &["Concise step-by-step plan", "Structured table + checklist", "Detailed long-form guide", "Short 1-page summary"],
                "e.g. Week-by-week schedule table + daily checklist",
                "scope_budget",
            ),
            (
                "gen_constraints",
                "Boundaries & Must-Avoids",
                "Are there any strict limits, tools to avoid, or pitfalls to stay away from?",
                "Prevents generic filler and enforces real-world constraints upfront",
                "strictly grounded constraints avoiding generic AI filler, unverified claims, or scope creep",
                &["avoid", "without", "never", "exclude", "budget", "limit"],
                &["Avoid generic AI filler & buzzwords", "Keep beginner-friendly (no jargon)", "Strict budget / time constraint"],
                "e.g. No special equipment needed, under 45 mins/day",
                "style_constraints",
            ),
            (
                "gen_success_check",
                "Success Criteria",
                "How will you check that the output is 100% ready to use?",
                "Adds a concrete self-check rubric or real-world example at the end",
                "final self-verification checklist proving every constraint and edge case is covered",
                &["verify", "rubric", "example", "checklist", "criteria"],
                &["Include a final self-check rubric", "Include concrete real-world examples", "Verify every requirement with measurable checks"],
                "e.g. Include rest-day fallback adjustments if a day is missed",
                "verification",
            ),
        ];

        for &(qid, term, question, why, clause, skip_terms, opts, placeholder, pillar) in general_questions {
            if accepted_set.contains(qid)
                || accepted_set.contains(&term.to_lowercase())
                || dismissed_set.contains(qid)
                || dismissed_set.contains(&term.to_lowercase())
                || has_any(skip_terms)
                || !seen_ids.insert(qid.to_string())
            {
                continue;
            }
            out.push(PromptSuggestion {
                id: qid.to_string(),
                term: term.to_string(),
                question: question.to_string(),
                why_suggested: why.to_string(),
                category: "general".to_string(),
                inject_keyword: term.to_string(),
                inject_clause: clause.to_string(),
                quick_options: opts.iter().map(|s| (*s).to_string()).collect(),
                allow_custom_answer: true,
                answer_placeholder: placeholder.to_string(),
                roadmap_pillar: pillar.to_string(),
            });
        }
    }

    // 3E. Interactive Application, Canvas & Agent Tooling Questions (`ui_app`)
    let is_ui_app_intent = !is_video_intent
        && !is_presentation_intent
        && domain_ids.first().copied() == Some("ui_app");
    if is_ui_app_intent {
        let has_any = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));
        let app_questions: &[(&str, &str, &str, &str, &str, &[&str], &[&str], &str, &str)] = &[
            (
                "app_platform_stack",
                "App Platform & Stack",
                "What platform and tech stack should this application run on (Web app, Desktop Tauri/Electron, React + Canvas library)?",
                "Locks the runtime, canvas renderer (e.g. React Flow / tldraw / Konva), and language before code generation",
                "TypeScript + React interactive canvas app (React Flow / HTML5 Canvas) packaged for Web or Tauri desktop",
                &["tauri", "electron", "next.js", "nextjs", "react", "svelte", "vue", "flutter", "swiftui"],
                &["Web App (React + TypeScript + Canvas)", "Desktop App (Tauri + Rust + React)", "Electron Desktop App", "VS Code / IDE Panel Extension"],
                "e.g. Local-first Tauri desktop app with React Flow canvas",
                "audience_context",
            ),
            (
                "app_agent_protocol",
                "AI Agent Skill / Integration Protocol",
                "How should AI agents connect and post items, images, or arrows onto the board?",
                "Defines a concrete tool/API contract (MCP server, local REST/WebSocket, or skill CLI) instead of vague agent communication",
                "local MCP server + WebSocket bridge with typed tools (add_node, upload_image, connect_arrow, read_comments) for bidirectional agent-prompter feedback",
                &["mcp", "websocket", "rest api", "json-rpc", "cli tool", "ipc"],
                &["MCP Server + Local WebSocket Bridge", "Local HTTP REST API + Skill CLI", "JSON File Watcher / Shared Workspace", "No external agent bridge needed"],
                "e.g. MCP tool calls so Claude/Cursor can post images & read my comments",
                "scope_budget",
            ),
            (
                "app_data_persistence",
                "Board Storage & Sync",
                "How should boards, uploaded images, and prompter comments be persisted?",
                "Prevents losing visual boards on reload and clarifies single-user local vs cloud multi-user storage",
                "local-first JSON/SQLite board snapshots with asset storage, undo/redo history, and real-time UI updates",
                &["sqlite", "postgres", "supabase", "localstorage", "indexeddb", "undo/redo"],
                &["Local-first SQLite / JSON + Undo/Redo", "In-memory session + Export/Import JSON", "Cloud sync (Supabase / Postgres)", "Git-friendly workspace folder"],
                "e.g. Save boards + images in a local project folder",
                "style_constraints",
            ),
            (
                "app_ux_verification",
                "Interactive Canvas & Verification",
                "Which interactive tools and verification checks are essential (pan/zoom, drag/drop images, comment pins, keyboard shortcuts)?",
                "Ensures smooth 60fps canvas interaction, clear empty/error states, and automated tests",
                "smooth 60fps pan/zoom, draggable media nodes, directional arrows, pinned comment threads, and automated state/typecheck tests",
                &["pan/zoom", "undo", "keyboard shortcut", "unit test", "playwright"],
                &["Pan/Zoom + Drag Images + Comment Pins + Tests", "Keyboard shortcuts + Undo/Redo + Export", "Minimal MVP: post nodes, arrows & comments"],
                "e.g. Freehand highlight + comment pin on uploaded 3D model renders",
                "verification",
            ),
        ];

        for &(qid, term, question, why, clause, skip_terms, opts, placeholder, pillar) in app_questions {
            if accepted_set.contains(qid)
                || accepted_set.contains(&term.to_lowercase())
                || dismissed_set.contains(qid)
                || dismissed_set.contains(&term.to_lowercase())
                || has_any(skip_terms)
                || !seen_ids.insert(qid.to_string())
            {
                continue;
            }
            out.push(PromptSuggestion {
                id: qid.to_string(),
                term: term.to_string(),
                question: question.to_string(),
                why_suggested: why.to_string(),
                category: "ui_app".to_string(),
                inject_keyword: term.to_string(),
                inject_clause: clause.to_string(),
                quick_options: opts.iter().map(|s| (*s).to_string()).collect(),
                allow_custom_answer: true,
                answer_placeholder: placeholder.to_string(),
                roadmap_pillar: pillar.to_string(),
            });
        }
    }

    // 4. Game & Engine Context Questions: trigger ONLY on explicit game-making intent in the PRIMARY (non-example) clause
    let primary_is_game_combat = matches!(
        domain_ids.first().copied(),
        Some("game_combat" | "engine_systems")
    );
    let primary_is_non_game_app = matches!(
        domain_ids.first().copied(),
        Some("ui_app" | "web_design" | "presentations_docs")
    );
    let is_explicit_game_making =
        primary_is_game_combat && is_explicit_game_making_intent(&primary_lower);
    let is_game_intent = !is_video_intent
        && !primary_is_non_game_app
        && (is_explicit_game_making
            || [
                "game design",
                "make a game",
                "making a game",
                "build a game",
                "building a game",
                "create a game",
                "creating a game",
                "develop a game",
                "developing a game",
            ]
            .iter()
            .any(|p| primary_lower.contains(p)));

    if is_game_intent {
        let has_any = |terms: &[&str]| terms.iter().any(|t| lower.contains(t));
        let game_questions: &[(&str, &str, &str, &str, &str, bool, &[&str], &str, &str)] = &[
            (
                "game_what_game",
                "Game Concept & Genre",
                "What kind of game is this and what does the player actually do?",
                "Grounds combat/systems architecture in your genre, camera view, and minute-to-minute loop",
                "3rd-person action RPG where player timing, spacing, and stamina management drive melee encounters",
                has_any(&[
                    "soulslike", "metroidvania", "roguelike", "fps", "platformer",
                    "fighting game", "rpg", "open world", "shooter",
                ]),
                &["3rd-person Action / Soulslike", "2D Metroidvania / Platformer", "First-Person Shooter", "Top-Down Roguelike"],
                "e.g. Fast 3rd-person samurai boss rush with deflections",
                "objective",
            ),
            (
                "game_engine_stack",
                "Engine & Language Stack",
                "Which game engine and language are you building in (Unreal, Unity, Godot, Custom C++/Rust, Roblox)?",
                "Targets real engine APIs, scripting patterns, and frame-tick architecture",
                "Unreal Engine 5 / C++ or Unity / C# decoupled tick architecture",
                profile.is_some()
                    || has_any(&[
                        "unreal", "ue5", "unity", "godot", "roblox", "luau", "rust", "c++", "c#", "gdscript",
                    ]),
                &["Unreal Engine 5 (C++)", "Unity (C#)", "Godot 4 (GDScript/C#)", "Custom Rust / C++", "Roblox (Luau)"],
                "e.g. Unity 6 in C# with fixed 60Hz tick",
                "audience_context",
            ),
            (
                "game_core_features",
                "Core Gameplay Features",
                "What are the game's core features and feel pillars (e.g., parry/posture, dodge i-frames, lock-on, combo cancels, co-op)?",
                "Turns subjective feel goals like 'snappy' into explicit combat subsystems and cancel windows",
                "frame-exact parrying, input buffering, hitstop feedback, dodge i-frames, and animation cancel windows",
                has_any(&["core features", "posture", "combo cancel", "lock-on"]),
                &["Parry + Hitstop + Input Buffering", "Dodge I-Frames + Combo Cancels", "Posture Stagger + Lock-On Camera"],
                "e.g. Directional deflects + posture break finishers",
                "scope_budget",
            ),
        ];

        for &(qid, term, question, why, clause, already_known, opts, placeholder, pillar) in game_questions {
            if already_known
                || accepted_set.contains(qid)
                || accepted_set.contains(&term.to_lowercase())
                || dismissed_set.contains(qid)
                || dismissed_set.contains(&term.to_lowercase())
                || !seen_ids.insert(qid.to_string())
            {
                continue;
            }
            out.push(PromptSuggestion {
                id: qid.to_string(),
                term: term.to_string(),
                question: question.to_string(),
                why_suggested: why.to_string(),
                category: "game_context".to_string(),
                inject_keyword: term.to_string(),
                inject_clause: clause.to_string(),
                quick_options: opts.iter().map(|s| (*s).to_string()).collect(),
                allow_custom_answer: true,
                answer_placeholder: placeholder.to_string(),
                roadmap_pillar: pillar.to_string(),
            });
        }
    }

    // Rank suggestions using domain-scoped Thompson sampling + clarify priority before truncating
    let primary_dom = domain_ids.first().copied().unwrap_or("general");
    let mut ranked: Vec<(i32, usize, PromptSuggestion)> = out
        .into_iter()
        .enumerate()
        .map(|(idx, s)| {
            let base_prio = if s.category == "ai_brain" {
                24
            } else if s.category == "video" {
                20
            } else if matches!(
                s.category.as_str(),
                "game_context" | "web_design" | "presentation" | "ui_app" | "general"
            ) {
                12
            } else if s.category == "clarify" {
                10
            } else {
                0
            };
            let mem_delta = memory::term_score_delta_for_domain(mem, &s.term, primary_dom);
            (base_prio + mem_delta, idx, s)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    ranked.into_iter().take(6).map(|(_, _, s)| s).collect()
}

fn is_explicit_game_making_intent(lower: &str) -> bool {
    let explicit_phrase = [
        "game design",
        "my game",
        "our game",
        "the game we're making",
        "the game we are making",
        "make a game",
        "making a game",
        "build a game",
        "building a game",
        "create a game",
        "creating a game",
        "develop a game",
        "developing a game",
        "game dev",
        "gamedev",
    ]
    .iter()
    .any(|p| lower.contains(p));

    if explicit_phrase {
        return true;
    }

    let excluded_non_making = [
        "pc port",
        "xbox",
        "playstation",
        "ps5",
        "ps4",
        "switch",
        "nintendo",
        "emulator",
        "emulation",
        "recompil",
        "decompil",
        "modding",
        "fps unlock",
        "upscal",
        "optimize the rust code",
        "rust port",
    ]
    .iter()
    .any(|p| lower.contains(p));

    if excluded_non_making {
        return false;
    }

    let mechanic_signals = [
        "game mechanic",
        "gameplay mechanic",
        "combat system",
        "melee combat",
        "boss fight",
        "skill tree",
        "character controller",
        "level design",
        "game loop",
        "gameplay loop",
        "hitstop",
        "parry system",
        "parrying system",
        "soulslike",
        "metroidvania",
        "roguelike",
        "platformer",
    ]
    .iter()
    .any(|p| lower.contains(p));

    mechanic_signals || (lower.contains("combat") && lower.contains("snappy"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_global_illumination_question_for_bouncing_light_in_game() {
        let sugs = generate_suggestions_with_memory(
            "I want realistic bouncing light and good lighting in my game",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(sugs.iter().any(|s| s.id == "global_illumination"));
        let gi = sugs.iter().find(|s| s.id == "global_illumination").unwrap();
        assert!(gi.question.contains("Global Illumination (GI)"));
        assert!(gi.question.contains("game"));
    }

    #[test]
    fn suggests_companions_after_accepting_and_skips_dismissed() {
        let sugs = generate_suggestions_with_memory(
            "I want realistic lighting in my game",
            None,
            &["global_illumination".to_string()],
            &["ambient_occlusion".to_string()],
            &MemoryStore::default(),
        );
        assert!(!sugs.iter().any(|s| s.id == "global_illumination"));
        assert!(!sugs.iter().any(|s| s.id == "ambient_occlusion"));
        assert!(sugs
            .iter()
            .any(|s| s.id == "aces_tonemapping" || s.id == "cascaded_shadows"));
    }

    #[test]
    fn suggests_video_director_questions_for_casual_video_prompt() {
        let sugs = generate_suggestions_with_memory(
            "I want to make a cool trailer video about a robot",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(sugs.iter().any(|s| s.id == "video_dim_3d_2d"));
        assert!(sugs.iter().any(|s| s.id == "video_color_script"));
        assert!(sugs.iter().any(|s| s.id == "video_storyboard"));
    }

    #[test]
    fn suggests_game_context_questions_for_snappy_combat_prompt() {
        let sugs = generate_suggestions_with_memory(
            "I want a combat system that feels snappy",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(sugs.iter().any(|s| s.id == "game_what_game"));
        assert!(sugs.iter().any(|s| s.id == "game_engine_stack"));
        assert!(sugs.iter().any(|s| s.id == "game_core_features"));
    }

    #[test]
    fn does_not_trigger_game_design_questions_for_xbox_pc_port_optimization() {
        let sugs = generate_suggestions_with_memory(
            "We need to get xbox game to pc port to 60 fps, optimize the rust code for our pc",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(
            !sugs.iter().any(|s| s.category == "game_context"),
            "Unexpected game_context suggestions: {:?}",
            sugs
        );
    }

    #[test]
    fn generates_presentation_questions_without_video_questions_for_school_play() {
        let sugs = generate_suggestions_with_memory(
            "I am in a play for my school, I need to perform a presentation, I have record videos and transcripts in clipchamp microsoft, make sure the powerpoint looks human",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(
            !sugs.iter().any(|s| s.category == "video"),
            "Unexpected video suggestions: {:?}",
            sugs
        );
        assert!(sugs.iter().any(|s| s.category == "presentation"));
        assert!(sugs
            .iter()
            .filter(|s| s.category == "presentation")
            .all(|s| !s.quick_options.is_empty() && s.allow_custom_answer));
    }

    #[test]
    fn generates_answerable_general_questions_for_cross_domain_prompts() {
        let sugs = generate_suggestions_with_memory(
            "Plan a 4-week half-marathon training plan for me",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(sugs.iter().any(|s| s.category == "general"));
        assert!(sugs
            .iter()
            .filter(|s| s.category == "general")
            .all(|s| !s.quick_options.is_empty() && s.allow_custom_answer));
    }

    #[test]
    fn generates_ui_app_questions_without_game_context_when_game_is_in_example_clause() {
        let sugs = generate_suggestions_with_memory(
            "I want to make an application, graphically I want it like the picture I uploaded, this application I want it to be like miro board for ai agents, I want agent when they have this skill installed, use it to communicate with the prompter, and they can upload images show arrows type for example I am creating a game, I want the ai to put a picture of model on the mind board and its thoughts and the prompter can comment on the model with the tools we will make.",
            None,
            &[],
            &[],
            &MemoryStore::default(),
        );
        assert!(
            !sugs.iter().any(|s| s.category == "game_context"),
            "Unexpected game_context suggestions: {:?}",
            sugs
        );
        assert!(
            sugs.iter().any(|s| s.category == "ui_app"),
            "Expected ui_app suggestions, got: {:?}",
            sugs
        );
    }
}
