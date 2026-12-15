use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use regex::Regex;
use serde::Deserialize;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::memory;
use crate::models::{MemoryStore, PstackSkill, SkillEvaluation};
use crate::storage;

#[derive(Debug, Deserialize)]
struct GitTreeResponse {
    tree: Vec<GitTreeEntry>,
}

#[derive(Debug, Deserialize)]
struct GitTreeEntry {
    path: String,
    #[serde(rename = "type")]
    entry_type: String,
}

pub fn builtin_skills() -> Vec<PstackSkill> {
    vec![
        PstackSkill {
            id: "poteto-mode".to_string(),
            name: "poteto-mode".to_string(),
            description: "Master engineering dispatch framework: pairs explicit Intent with Architecture Constraints, a concrete Check for Done, and Empirical Proof.".to_string(),
            source_path: "builtin://pstack/skills/poteto-mode/SKILL.md".to_string(),
            content: "Structure every engineering directive with: (1) Clear Intent & bounded scope, (2) Architectural placement and invariants, (3) Concrete Check-for-Done acceptance gates, and (4) Required Empirical Proof (repro commands, test assertions, profiler output, or measurable telemetry). Never ship unverified assumptions.".to_string(),
            tags: vec!["dispatch".into(), "planning".into(), "verification".into(), "coding".into(), "architecture".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "architect".to_string(),
            name: "architect".to_string(),
            description: "Design deep modules with crisp seams, clear state ownership, bounded interfaces, and explicit failure-mode handling.".to_string(),
            source_path: "builtin://pstack/skills/architect/SKILL.md".to_string(),
            content: "Prioritize deep module boundaries over fragmented helpers. Define data ownership, thread/frame lifecycle, synchronization boundaries, and explicit error propagation before writing implementation code. State trade-offs and rejected alternatives clearly.".to_string(),
            tags: vec!["architecture".into(), "design".into(), "system".into(), "engine".into(), "modules".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "how".to_string(),
            name: "how".to_string(),
            description: "Subsystem investigation discipline: trace control flow, ownership, layering, and insertion points before modifying code.".to_string(),
            source_path: "builtin://pstack/skills/how/SKILL.md".to_string(),
            content: "Map the runtime execution path end-to-end: entry point, state transitions, tick/frame ordering, GPU/CPU synchronization, and owning subsystem. Cite exact symbols, pipelines, or modules where new logic belongs instead of guessing.".to_string(),
            tags: vec!["investigation".into(), "trace".into(), "codebase".into(), "engine".into(), "runtime".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "why".to_string(),
            name: "why".to_string(),
            description: "Expose underlying invariants, performance budgets, and design constraints motivating a subsystem or behavior.".to_string(),
            source_path: "builtin://pstack/skills/why/SKILL.md".to_string(),
            content: "Explain the causal invariants behind every constraint: frame-time budgets, cache locality, deterministic replication, memory layout, or player-feel responsiveness. Avoid cargo-cult patterns.".to_string(),
            tags: vec!["reasoning".into(), "invariants".into(), "performance".into(), "design".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "tdd".to_string(),
            name: "tdd".to_string(),
            description: "Strict red-green-refactor verification loop: reproduce bugs or encode specs as failing checks before implementing fixes.".to_string(),
            source_path: "builtin://pstack/skills/tdd/SKILL.md".to_string(),
            content: "Demand a failing reproduction test or deterministic harness before implementation. Implement the minimal clean solution to pass, then refactor without weakening assertions. Report exact command output and edge-case coverage.".to_string(),
            tags: vec!["testing".into(), "debug".into(), "bug".into(), "repro".into(), "verification".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "unslop".to_string(),
            name: "unslop".to_string(),
            description: "Eliminate AI filler prose, vague buzzwords, hedged phrasing, and ungrounded fluff; enforce crisp technical specificity.".to_string(),
            source_path: "builtin://pstack/skills/unslop/SKILL.md".to_string(),
            content: "Strip empty filler ('seamless', 'robust', 'crucial', 'delve', 'leverage', vague '-ing' clauses). Replace generic adjectives with measurable thresholds, concrete data structures, exact state machines, and falsifiable acceptance criteria.".to_string(),
            tags: vec!["quality".into(), "precision".into(), "clarity".into(), "prompting".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "blast-radius".to_string(),
            name: "blast-radius".to_string(),
            description: "Analyze cross-system ripple effects, shared state coupling, serialization compatibility, and regression risk.".to_string(),
            source_path: "builtin://pstack/skills/blast-radius/SKILL.md".to_string(),
            content: "Enumerate every downstream consumer, save-state/network schema, shader binding, or frame-budget dependency affected by the change. Specify targeted regression checks across adjacent subsystems.".to_string(),
            tags: vec!["refactor".into(), "safety".into(), "regression".into(), "state".into(), "compatibility".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "show-me-your-work".to_string(),
            name: "show-me-your-work".to_string(),
            description: "Require empirical verification: benchmarks, profiler captures, shader outputs, unit tests, and observable runtime evidence.".to_string(),
            source_path: "builtin://pstack/skills/show-me-your-work/SKILL.md".to_string(),
            content: "Never accept 'should work' as completion. Specify exact validation commands, profiling telemetry (ms/frame, memory MB, draw calls), or test cases and require observed output before marking done.".to_string(),
            tags: vec!["proof".into(), "benchmark".into(), "profiling".into(), "telemetry".into(), "verification".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "prompt-engineering-patterns".to_string(),
            name: "prompt-engineering-patterns".to_string(),
            description: "2026 LLM specification craft: positive declarative constraints, structured XML/Markdown framing, falsifiable acceptance criteria, and zero filler tokens.".to_string(),
            source_path: "builtin://skills.sh/wshobson/agents/prompt-engineering-patterns/SKILL.md".to_string(),
            content: "Prefer positive declarative rules stating exact target behavior and why each constraint matters rather than vague negative prohibitions. Isolate context, objective, engine symbols, and empirical verification in distinct delimited sections so reasoning models parse instructions with zero ambiguity.".to_string(),
            tags: vec!["prompt".into(), "specification".into(), "clarity".into(), "context".into(), "structure".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "sharpen".to_string(),
            name: "sharpen".to_string(),
            description: "Make a prompt deeper, not bigger: name top-pro blind spots, rawest sources, concrete tools, and external proof before rewriting.".to_string(),
            source_path: "builtin://pstack/skills/sharpen/SKILL.md".to_string(),
            content: "Before implementing: (1) Name what a top professional would inspect here that wasn't asked for; (2) Start from the rawest artifacts rather than pre-digested summaries; (3) Name specific domain tools and methods; (4) Define what external observable signal proves the result right; (5) Prototype experimental choices cleanly and reserve taste/product calls for the human.".to_string(),
            tags: vec!["prompt-craft".into(), "prompt".into(), "deep".into(), "sharpen".into(), "planning".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "reframe".to_string(),
            name: "reframe".to_string(),
            description: "Teach the expert terminology and neighboring-field patterns for a problem, then rewrite the goal in precise domain language.".to_string(),
            source_path: "builtin://pstack/skills/reframe/SKILL.md".to_string(),
            content: "Disambiguate the underlying problem first, surface 8-12 ranked technical terms tied directly to real systems, borrow solved patterns from neighboring engineering domains (noting where analogies break), highlight unmentioned critical concerns, and restate the spec using the upgraded vocabulary.".to_string(),
            tags: vec!["prompt-craft".into(), "prompt".into(), "terminology".into(), "lexicon".into(), "reframe".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "interrogate".to_string(),
            name: "interrogate".to_string(),
            description: "Adversarial stress-test review: try to break the change or design; only findings proven by an actual command/run survive.".to_string(),
            source_path: "builtin://pstack/skills/interrogate/SKILL.md".to_string(),
            content: "Attempt to break the design or implementation against real code and state. Report only findings backed by an executed failing test, repro script, or observed run output that breaks the intent. Drop untested style/speculative nits.".to_string(),
            tags: vec!["review".into(), "audit".into(), "adversarial".into(), "verification".into(), "security".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "in-your-own-words".to_string(),
            name: "in-your-own-words".to_string(),
            description: "Restate the user's true intent, invariants, and problem shape in plain language before touching any code.".to_string(),
            source_path: "builtin://pstack/skills/in-your-own-words/SKILL.md".to_string(),
            content: "For ambiguous or noisy requests, restate the underlying problem, constraints, and intended outcome in plain direct sentences first so misunderstandings surface before any edits or architecture choices occur.".to_string(),
            tags: vec!["prompt-craft".into(), "prompt".into(), "clarity".into(), "planning".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "arena".to_string(),
            name: "arena".to_string(),
            description: "Compare multiple independent prototypes or design approaches empirically on the same fixture and let observed metrics settle the choice.".to_string(),
            source_path: "builtin://pstack/skills/arena/SKILL.md".to_string(),
            content: "Never blindly lock onto the first draft for uncertain design problems. Prototype 2-3 bounded competing options, capture visual/performance evidence or test metrics side by side, and select the winner based on observed evidence.".to_string(),
            tags: vec!["prototype".into(), "design".into(), "compare".into(), "architecture".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "figure-it-out".to_string(),
            name: "figure-it-out".to_string(),
            description: "Autonomous problem-solving without punting obvious investigation back to the human: read logs, trace code, and verify locally.".to_string(),
            source_path: "builtin://pstack/skills/figure-it-out/SKILL.md".to_string(),
            content: "Resolve empirical questions by reading source files, running local diagnostics, and inspecting observed state directly rather than guessing or asking the human questions tools can answer.".to_string(),
            tags: vec!["investigation".into(), "autonomous".into(), "debugging".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "benchmark-checklist".to_string(),
            name: "benchmark-checklist".to_string(),
            description: "Strict hardware/workload benchmarking checklist: isolated baseline vs candidate measurements, warmups, variance bounds, and artifact capture.".to_string(),
            source_path: "builtin://pstack/skills/benchmark-checklist/SKILL.md".to_string(),
            content: "Measure baseline vs modified performance on identical deterministic workloads after warmup iterations. Report P50/P95/P99 timings, frame time (ms), memory delta, and variance rather than cherry-picked single runs.".to_string(),
            tags: vec!["performance".into(), "profiling".into(), "benchmark".into(), "fps".into(), "latency".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "no-prose".to_string(),
            name: "no-prose".to_string(),
            description: "Remove narrative filler completely; specify concrete invariants, binary pass/fail Done Checks, exact types, and verification commands.".to_string(),
            source_path: "builtin://pstack/skills/no-prose/SKILL.md".to_string(),
            content: "Cut conversational padding, vague adverbs, and abstract essays. Express requirements exclusively as crisp invariants, concrete type signatures, state transitions, and binary pass/fail checks.".to_string(),
            tags: vec!["prompt-craft".into(), "prompt".into(), "precision".into(), "concise".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "no-comments".to_string(),
            name: "no-comments".to_string(),
            description: "Write self-documenting code where names and structure carry intent; add comments strictly for non-obvious WHY invariants.".to_string(),
            source_path: "builtin://pstack/skills/no-comments/SKILL.md".to_string(),
            content: "Do not emit redundant comments restating what a line of code does. Reserve inline comments strictly for subtle ordering invariants, hardware constraints, or non-obvious trade-offs.".to_string(),
            tags: vec!["quality".into(), "code".into(), "clean".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "statechart".to_string(),
            name: "statechart".to_string(),
            description: "Model complex stateful systems explicitly as deterministic states, guarded transitions, actions, and unreachable-state invariants.".to_string(),
            source_path: "builtin://pstack/skills/statechart/SKILL.md".to_string(),
            content: "Define finite states, explicit entry/exit hooks, guarded transition tables, and illegal transition rejections upfront (ideal for melee combat phases, netcode reconciliation, AI states, and UI flows) so invalid flag combinations cannot exist.".to_string(),
            tags: vec!["state".into(), "combat".into(), "animation".into(), "netcode".into(), "architecture".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-prove-it-works".to_string(),
            name: "principle-prove-it-works".to_string(),
            description: "Principle: never claim completion without executed post-edit tests, command outputs, or runtime proof verifying every assertion.".to_string(),
            source_path: "builtin://pstack/skills/principle-prove-it-works/SKILL.md".to_string(),
            content: "Principle — Prove It Works: Every implementation must end with executed verification on the final code state, pasting real test/profiler counts with zero skipped assertions or silent fallbacks.".to_string(),
            tags: vec!["principle".into(), "verification".into(), "proof".into(), "testing".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-fix-root-causes".to_string(),
            name: "principle-fix-root-causes".to_string(),
            description: "Principle: trace failures to their origin invariant and fix the root mechanism rather than masking symptoms with retries or sleeps.".to_string(),
            source_path: "builtin://pstack/skills/principle-fix-root-causes/SKILL.md".to_string(),
            content: "Principle — Fix Root Causes: Reject bandaids like arbitrary sleeps, defensive null swallows, or duplicate caches. Identify why invalid state was produced and eliminate it at the source.".to_string(),
            tags: vec!["principle".into(), "debugging".into(), "bug".into(), "root-cause".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-subtract-before-you-add".to_string(),
            name: "principle-subtract-before-you-add".to_string(),
            description: "Principle: simplify, collapse duplicate branches, and delete dead code paths before introducing new abstractions or knobs.".to_string(),
            source_path: "builtin://pstack/skills/principle-subtract-before-you-add/SKILL.md".to_string(),
            content: "Principle — Subtract Before You Add: Ask whether removing a branch, config flag, or intermediate layer solves the issue cleanly before adding new complexity.".to_string(),
            tags: vec!["principle".into(), "refactor".into(), "simplicity".into(), "architecture".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-attack-the-premise".to_string(),
            name: "principle-attack-the-premise".to_string(),
            description: "Principle: verify that the requested framing isn't solving the wrong bottleneck or carrying a false assumption before optimizing.".to_string(),
            source_path: "builtin://pstack/skills/principle-attack-the-premise/SKILL.md".to_string(),
            content: "Principle — Attack the Premise: Challenge implicit assumptions early—check if a simpler structural change removes the entire class of problem rather than polishing a broken premise.".to_string(),
            tags: vec!["principle".into(), "prompt-craft".into(), "design".into(), "planning".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-test-behavior-not-implementation".to_string(),
            name: "principle-test-behavior-not-implementation".to_string(),
            description: "Principle: write observable contract and state-transition assertions rather than brittle tests coupled to private helpers or mocks.".to_string(),
            source_path: "builtin://pstack/skills/principle-test-behavior-not-implementation/SKILL.md".to_string(),
            content: "Principle — Test Behavior Not Implementation: Assert public inputs, frame-state transitions, and persisted outputs through real boundaries so safe internal refactors keep tests green.".to_string(),
            tags: vec!["principle".into(), "testing".into(), "tdd".into(), "verification".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-experience-first".to_string(),
            name: "principle-experience-first".to_string(),
            description: "Principle: optimize for what the player or end user actually feels—input responsiveness, frame cadence, visual feedback, and clarity.".to_string(),
            source_path: "builtin://pstack/skills/principle-experience-first/SKILL.md".to_string(),
            content: "Principle — Experience First: Anchor technical choices (input buffering, hitstop curves, UI latency, audio sync) in tangible player/user feel rather than abstract elegance alone.".to_string(),
            tags: vec!["principle".into(), "combat".into(), "ux".into(), "gameplay".into(), "feel".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-model-the-domain".to_string(),
            name: "principle-model-the-domain".to_string(),
            description: "Principle: encode valid business/gameplay states cleanly in domain types so illegal combinations become unrepresentable at compile time.".to_string(),
            source_path: "builtin://pstack/skills/principle-model-the-domain/SKILL.md".to_string(),
            content: "Principle — Model the Domain: Replace loosely typed string/bool flag bags with crisp sum types/enums and owned structs that make invalid state transitions unrepresentable.".to_string(),
            tags: vec!["principle".into(), "domain".into(), "types".into(), "architecture".into(), "rust".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-sequence-verifiable-units".to_string(),
            name: "principle-sequence-verifiable-units".to_string(),
            description: "Principle: break multi-part changes into small vertical slices where every slice compiles, runs, and proves itself independently.".to_string(),
            source_path: "builtin://pstack/skills/principle-sequence-verifiable-units/SKILL.md".to_string(),
            content: "Principle — Sequence Verifiable Units: Deliver work in self-contained slices with an explicit Done Check per step instead of big-bang unverified edits.".to_string(),
            tags: vec!["principle".into(), "planning".into(), "verification".into(), "shipping".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "verify-this".to_string(),
            name: "verify-this".to_string(),
            description: "Verify a claim with fresh local evidence: restate falsifiably, capture baseline vs treatment, compare artifacts, return VERIFIED/NOT VERIFIED.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/verify-this/SKILL.md".to_string(),
            content: "Restate the technical claim in falsifiable form (condition, metric, threshold). Pick the smallest local surface that can disprove it, capture baseline vs post-change evidence, and report strictly observed results.".to_string(),
            tags: vec!["verification".into(), "proof".into(), "testing".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "run-smoke-tests".to_string(),
            name: "run-smoke-tests".to_string(),
            description: "Run end-to-end Playwright or headless smoke verification before/after changes, inspect traces on failure, and stabilize root causes.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/run-smoke-tests/SKILL.md".to_string(),
            content: "Build prerequisites, execute the focused end-to-end smoke test suite, inspect traces/logs on failure, isolate the root cause, and rerun until green.".to_string(),
            tags: vec!["testing".into(), "playwright".into(), "e2e".into(), "smoke".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "check-compiler-errors".to_string(),
            name: "check-compiler-errors".to_string(),
            description: "Run compile and type-check commands, group errors by file/category, fix highest-confidence blockers first, and re-run until clean.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/check-compiler-errors/SKILL.md".to_string(),
            content: "Run compiler and type-checker diagnostics, group errors by file and root cause, resolve upstream type/ownership errors before downstream cascades, and re-verify a clean build.".to_string(),
            tags: vec!["compiler".into(), "typecheck".into(), "build".into(), "errors".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "fix-ci".to_string(),
            name: "fix-ci".to_string(),
            description: "Inspect failing CI/GitHub Actions jobs, extract the first actionable error, apply the minimal safe fix, and loop until green.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/fix-ci/SKILL.md".to_string(),
            content: "Resolve the active CI run, inspect failing workflow logs to isolate the first root error, apply the smallest safe fix, and re-verify CI checks pass.".to_string(),
            tags: vec!["ci".into(), "pipeline".into(), "actions".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "fix-merge-conflicts".to_string(),
            name: "fix-merge-conflicts".to_string(),
            description: "Resolve git merge/rebase conflicts non-interactively while preserving intended behavior, regenerating lockfiles, and verifying builds.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/fix-merge-conflicts/SKILL.md".to_string(),
            content: "Enumerate all conflicted files, preserve non-conflicting semantics from both branches cleanly, regenerate lockfiles via package tools rather than manual edits, and verify tests/builds.".to_string(),
            tags: vec!["git".into(), "merge".into(), "rebase".into(), "conflicts".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "make-pr-easy-to-review".to_string(),
            name: "make-pr-easy-to-review".to_string(),
            description: "Improve PR reviewability by separating noisy diffs, tightening descriptions, and annotating entry points and risk areas without changing behavior.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/make-pr-easy-to-review/SKILL.md".to_string(),
            content: "Audit diff size, commit hygiene, generated files, and PR summary; separate mechanical noise from logic changes and highlight exact reviewer entry points and risk boundaries.".to_string(),
            tags: vec!["pr".into(), "review".into(), "git".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "review-and-ship".to_string(),
            name: "review-and-ship".to_string(),
            description: "Review branch diff for bugs, regressions, security issues, and intent fit, run targeted tests, and prepare clean focused release/PR artifacts.".to_string(),
            source_path: "builtin://cursor-team-kit/skills/review-and-ship/SKILL.md".to_string(),
            content: "Inspect full branch diff against intent, audit regressions and security edges, execute targeted verification suites, and package clean release/PR notes before shipping.".to_string(),
            tags: vec!["shipping".into(), "review".into(), "pr".into(), "release".into(), "team-kit".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "thermo-nuclear-review".to_string(),
            name: "thermo-nuclear-review".to_string(),
            description: "Exhaustive security and correctness audit of branch diffs targeting breaking changes, auth/permission leaks, race conditions, and silent bugs.".to_string(),
            source_path: "builtin://thermos/skills/thermo-nuclear-review/SKILL.md".to_string(),
            content: "Perform an uncompromising diff-scoped security and correctness audit: hunt for auth bypasses, unhandled edge cases, state corruption, feature-gate leaks, and breaking API regressions.".to_string(),
            tags: vec!["security".into(), "review".into(), "audit".into(), "thermos".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-the-algorithm".to_string(),
            name: "principle-the-algorithm".to_string(),
            description: "Apply the 5-step engineering sequence before building: (1) question requirements, (2) delete parts/steps, (3) simplify, (4) accelerate, (5) automate.".to_string(),
            source_path: "builtin://dyl-stack/skills/principle-the-algorithm/SKILL.md".to_string(),
            content: "Follow the ordered 5-step algorithm before designing: question every requirement first, delete unnecessary flags/layers/steps next, simplify what survives, accelerate the critical path, and automate last.".to_string(),
            tags: vec!["principle".into(), "simplicity".into(), "architecture".into(), "dyl-stack".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "ralph-loop".to_string(),
            name: "ralph-loop".to_string(),
            description: "Iterative self-referential execution loop where the task repeats cleanly until an explicit verifiable completion predicate is satisfied.".to_string(),
            source_path: "builtin://ralph-loop/skills/ralph-loop/SKILL.md".to_string(),
            content: "Structure long-running autonomous work with an explicit completion predicate, bounded iteration budget, and persistent scratchpad checkpoints so the agent never stops on partial progress.".to_string(),
            tags: vec!["autonomous".into(), "loop".into(), "iteration".into(), "ralph-loop".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "advisor".to_string(),
            name: "advisor".to_string(),
            description: "Checkpoint consultation discipline: escalate architectural choices, stubborn blockers, and final pre-ship verification for an independent second pass.".to_string(),
            source_path: "builtin://advisor/skills/advisor/SKILL.md".to_string(),
            content: "Identify high-leverage checkpoints before major irreversible decisions, after failed debugging hypotheses, and prior to calling work done for an independent critique pass.".to_string(),
            tags: vec!["planning".into(), "review".into(), "architecture".into(), "advisor".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "typescript-best-practices".to_string(),
            name: "typescript-best-practices".to_string(),
            description: "TypeScript & React rigor: discriminated unions, branded primitives, schema parsing at boundaries, narrowing over 'as' casts.".to_string(),
            source_path: "builtin://pstack/skills/typescript-best-practices/SKILL.md".to_string(),
            content: "Model variants with discriminated unions, use 'unknown' and boundary validation for external payloads, avoid unsafe 'as' assertions, and derive static types from canonical schemas.".to_string(),
            tags: vec!["typescript".into(), "frontend".into(), "react".into(), "types".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-boundary-discipline".to_string(),
            name: "principle-boundary-discipline".to_string(),
            description: "Principle: validate and parse untyped inputs strictly at external boundaries; keep internal core logic pure and thin.".to_string(),
            source_path: "builtin://pstack/skills/principle-boundary-discipline/SKILL.md".to_string(),
            content: "Principle — Boundary Discipline: Validate, narrow types, and handle malformed payloads at CLI/IPC/HTTP/DB boundaries once; keep internal domain functions pure and free of redundant defensive checks.".to_string(),
            tags: vec!["principle".into(), "api".into(), "validation".into(), "architecture".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-type-system-discipline".to_string(),
            name: "principle-type-system-discipline".to_string(),
            description: "Principle: make illegal states unrepresentable with semantic newtypes, exhausted enums/match arms, and schema-derived models.".to_string(),
            source_path: "builtin://pstack/skills/principle-type-system-discipline/SKILL.md".to_string(),
            content: "Principle — Type System Discipline: Brand distinct domain IDs/units so they cannot be mixed up, exhaustively handle variants at compile time, and parse external payloads into typed domain structs.".to_string(),
            tags: vec!["principle".into(), "types".into(), "rust".into(), "typescript".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-make-operations-idempotent".to_string(),
            name: "principle-make-operations-idempotent".to_string(),
            description: "Principle: design writes, syncs, installers, and lifecycle commands to converge cleanly regardless of partial failures or retries.".to_string(),
            source_path: "builtin://pstack/skills/principle-make-operations-idempotent/SKILL.md".to_string(),
            content: "Principle — Make Operations Idempotent: Derive state changes from observed current state, write atomically via temp-file rename, and clean up stale partial locks on retry.".to_string(),
            tags: vec!["principle".into(), "sync".into(), "reliability".into(), "storage".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-redesign-from-first-principles".to_string(),
            name: "principle-redesign-from-first-principles".to_string(),
            description: "Principle: when integrating fundamental new requirements, redesign cleanly from scratch principles rather than bolting on hacks.".to_string(),
            source_path: "builtin://pstack/skills/principle-redesign-from-first-principles/SKILL.md".to_string(),
            content: "Principle — Redesign From First Principles: Propagate new core assumptions across types, modules, docs, and UX cleanly instead of layering legacy adapters over mismatched abstractions.".to_string(),
            tags: vec!["principle".into(), "architecture".into(), "redesign".into()],
            is_builtin: true,
        },
        PstackSkill {
            id: "principle-outcome-oriented-execution".to_string(),
            name: "principle-outcome-oriented-execution".to_string(),
            description: "Principle: converge cleanly on the intended end-state architecture during scoped rewrites rather than accumulating throwaway compatibility shims.".to_string(),
            source_path: "builtin://pstack/skills/principle-outcome-oriented-execution/SKILL.md".to_string(),
            content: "Principle — Outcome-Oriented Execution: During scoped migrations, converge cleanly to the target design and require full static + runtime verification at completion.".to_string(),
            tags: vec!["principle".into(), "migration".into(), "shipping".into()],
            is_builtin: true,
        },
    ]
}

pub fn load_all_skills() -> Vec<PstackSkill> {
    let cached = storage::load_pstack_cache();
    if cached.is_empty() {
        return builtin_skills();
    }
    merge_with_builtins(cached)
}

fn merge_with_builtins(synced: Vec<PstackSkill>) -> Vec<PstackSkill> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut merged = Vec::new();
    for skill in synced {
        seen.insert(skill.id.to_lowercase());
        merged.push(skill);
    }
    for builtin in builtin_skills() {
        if !seen.contains(&builtin.id.to_lowercase()) {
            merged.push(builtin);
        }
    }
    merged
}

pub fn parse_skill_md(id: &str, source_path: &str, raw: &str, is_builtin: bool) -> PstackSkill {
    let normalized = raw.replace("\r\n", "\n");
    let mut name = id.to_string();
    let mut description = String::new();
    let mut tags: Vec<String> = Vec::new();
    let mut body = normalized.trim().to_string();

    if let Some(rest) = normalized.strip_prefix("---\n") {
        if let Some(end_idx) = rest.find("\n---") {
            let frontmatter = &rest[..end_idx];
            body = rest[end_idx + 4..].trim().to_string();

            let mut current_list_key: Option<String> = None;
            for line in frontmatter.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.starts_with("- ") && current_list_key.as_deref() == Some("tags") {
                    let val = trimmed.trim_start_matches("- ").trim().trim_matches('"').trim_matches('\'');
                    if !val.is_empty() {
                        tags.push(val.to_lowercase());
                    }
                    continue;
                }
                current_list_key = None;
                if let Some((k, v)) = trimmed.split_once(':') {
                    let key = k.trim().to_lowercase();
                    let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    match key.as_str() {
                        "name" if !val.is_empty() => name = val,
                        "description" => description = val,
                        "tags" => {
                            if val.starts_with('[') && val.ends_with(']') {
                                for item in val[1..val.len() - 1].split(',') {
                                    let t = item.trim().trim_matches('"').trim_matches('\'');
                                    if !t.is_empty() {
                                        tags.push(t.to_lowercase());
                                    }
                                }
                            } else if !val.is_empty() {
                                for item in val.split(',') {
                                    let t = item.trim();
                                    if !t.is_empty() {
                                        tags.push(t.to_lowercase());
                                    }
                                }
                            } else {
                                current_list_key = Some("tags".to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    if description.is_empty() {
        description = body
            .lines()
            .find(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with('#')
            })
            .unwrap_or("pstack engineering discipline skill")
            .trim()
            .chars()
            .take(180)
            .collect();
    }

    if tags.is_empty() {
        tags = derive_tags(&name, &description);
    }

    PstackSkill {
        id: id.to_string(),
        name,
        description,
        source_path: source_path.to_string(),
        content: body,
        tags,
        is_builtin,
    }
}

fn derive_tags(name: &str, description: &str) -> Vec<String> {
    let combined = format!("{name} {description}").to_lowercase();
    let candidates = [
        "architecture",
        "debug",
        "testing",
        "tdd",
        "performance",
        "profiling",
        "refactor",
        "review",
        "verification",
        "planning",
        "design",
        "trace",
        "slop",
        "agent",
        "prompt",
    ];
    let mut tags: Vec<String> = candidates
        .iter()
        .filter(|&&kw| combined.contains(kw))
        .map(|&s| s.to_string())
        .collect();
    for part in name.split(['-', '_']) {
        if part.len() >= 3 && !tags.iter().any(|t| t == part) {
            tags.push(part.to_lowercase());
        }
    }
    tags
}

fn github_repo_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9_.-]{1,64}/[A-Za-z0-9_.-]{1,100}$").unwrap())
}

fn github_branch_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9_./-]{1,80}$").unwrap())
}

pub fn validate_github_repo_and_branch(
    repo: &str,
    branch: &str,
) -> Result<(String, String), String> {
    let repo_clean = repo.trim().trim_matches('/').to_string();
    let branch_clean = if branch.trim().is_empty() {
        "main".to_string()
    } else {
        branch.trim().to_string()
    };

    if !github_repo_regex().is_match(&repo_clean) || repo_clean.contains("..") {
        return Err("Invalid GitHub repository format (expected owner/repo).".to_string());
    }
    if !github_branch_regex().is_match(&branch_clean)
        || branch_clean.contains("..")
        || branch_clean.starts_with('/')
        || branch_clean.ends_with('/')
    {
        return Err("Invalid GitHub branch name.".to_string());
    }

    Ok((repo_clean, branch_clean))
}

pub async fn sync_pstack_skills(
    repo: &str,
    branch: &str,
    path: &str,
    github_token: Option<&str>,
) -> Result<Vec<PstackSkill>, String> {
    let (repo_clean, branch_clean) = validate_github_repo_and_branch(repo, branch)?;
    let path_clean = path.trim().trim_matches('/');

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed creating GitHub HTTP client: {e}"))?;

    let tree_url =
        format!("https://api.github.com/repos/{repo_clean}/git/trees/{branch_clean}?recursive=1");
    let mut req = client
        .get(&tree_url)
        .header("User-Agent", "PromptForge/0.1")
        .header("Accept", "application/vnd.github+json");

    if let Some(tok) = github_token.map(str::trim).filter(|t| !t.is_empty()) {
        req = req.bearer_auth(tok);
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("GitHub API request failed: {e}"))?;
    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Failed reading GitHub API response: {e}"))?;

    if !status.is_success() {
        return Err(format!("GitHub API returned {status}: {body}"));
    }

    let tree: GitTreeResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Failed parsing GitHub tree JSON: {e}"))?;

    let mut skill_entries: Vec<(String, String)> = Vec::new();
    let scan_full_repo = path_clean.is_empty()
        || path_clean == "."
        || path_clean.eq_ignore_ascii_case("main");

    if scan_full_repo {
        let plugin_priority = |plugin: &str| -> u8 {
            match plugin {
                "pstack" => 0,
                "cursor-team-kit" => 1,
                "dyl-stack" => 2,
                "thermos" => 3,
                "ralph-loop" => 4,
                "advisor" => 5,
                _ => 6,
            }
        };

        let mut best_by_id: HashMap<String, (u8, String, String)> = HashMap::new();
        for entry in &tree.tree {
            if entry.entry_type != "blob" {
                continue;
            }
            let lower_path = entry.path.to_ascii_lowercase();
            if !lower_path.ends_with("/skill.md")
                || lower_path.starts_with("harness/")
                || lower_path.starts_with("third_party/")
                || lower_path.contains("/automations/")
            {
                continue;
            }
            let parts: Vec<&str> = entry.path.split('/').collect();
            let Some(skills_idx) = parts.iter().position(|p| p.eq_ignore_ascii_case("skills")) else {
                continue;
            };
            if skills_idx == 0 || parts.len() <= skills_idx + 2 {
                continue;
            }
            let plugin = parts[0].to_ascii_lowercase();
            let id = parts[parts.len() - 2].trim().to_string();
            if id.is_empty() {
                continue;
            }
            let prio = plugin_priority(&plugin);
            let key = id.to_ascii_lowercase();
            let replace = match best_by_id.get(&key) {
                Some((existing_prio, _, _)) => prio < *existing_prio,
                None => true,
            };
            if replace {
                best_by_id.insert(key, (prio, id, entry.path.clone()));
            }
        }
        for (_, (_, id, p)) in best_by_id {
            skill_entries.push((id, p));
        }
        skill_entries.sort_by(|a, b| a.0.cmp(&b.0));
    } else {
        let mut prefixes = vec![path_clean.to_string()];
        if path_clean == "pstack/skills" {
            prefixes.push("plugins/pstack/skills".to_string());
        }

        for prefix in &prefixes {
            let prefix_slash = format!("{prefix}/");
            for entry in &tree.tree {
                if entry.entry_type == "blob"
                    && entry.path.starts_with(&prefix_slash)
                    && entry.path.to_ascii_lowercase().ends_with("/skill.md")
                {
                    let rel = &entry.path[prefix_slash.len()..];
                    let id = rel
                        .split('/')
                        .next()
                        .unwrap_or("skill")
                        .trim()
                        .to_string();
                    if !id.is_empty() {
                        skill_entries.push((id, entry.path.clone()));
                    }
                }
            }
            if !skill_entries.is_empty() {
                break;
            }
        }
    }

    // Fallback scan for any */pstack/skills/*/SKILL.md
    if skill_entries.is_empty() {
        for entry in &tree.tree {
            if entry.entry_type == "blob"
                && entry.path.contains("pstack/skills/")
                && entry.path.to_ascii_lowercase().ends_with("/skill.md")
            {
                let parts: Vec<&str> = entry.path.split('/').collect();
                if parts.len() >= 2 {
                    let id = parts[parts.len() - 2].to_string();
                    skill_entries.push((id, entry.path.clone()));
                }
            }
        }
    }

    if skill_entries.is_empty() {
        return Err(format!(
            "No SKILL.md files found in {repo_clean}@{branch_clean} under '{path_clean}'."
        ));
    }

    let semaphore = Arc::new(Semaphore::new(8));
    let client_arc = Arc::new(client);
    let token_owned = github_token
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(ToString::to_string);

    let mut join_set = JoinSet::new();
    for (id, entry_path) in skill_entries {
        let sem = semaphore.clone();
        let cli = client_arc.clone();
        let tok = token_owned.clone();
        let raw_url = format!(
            "https://raw.githubusercontent.com/{repo_clean}/{branch_clean}/{entry_path}"
        );

        join_set.spawn(async move {
            let _permit = sem.acquire_owned().await.ok()?;
            let mut r = cli
                .get(&raw_url)
                .header("User-Agent", "PromptForge/0.1");
            if let Some(t) = tok {
                r = r.bearer_auth(t);
            }
            let res = r.send().await.ok()?;
            if !res.status().is_success() {
                return None;
            }
            let text = res.text().await.ok()?;
            Some(parse_skill_md(&id, &entry_path, &text, false))
        });
    }

    let mut synced = Vec::new();
    while let Some(joined) = join_set.join_next().await {
        if let Ok(Some(skill)) = joined {
            synced.push(skill);
        }
    }

    synced.sort_by(|a, b| a.id.cmp(&b.id));
    if synced.is_empty() {
        return Err("Found skill paths on GitHub, but failed downloading SKILL.md payloads.".to_string());
    }

    storage::save_pstack_cache(&synced)?;
    Ok(merge_with_builtins(synced))
}

pub fn skill_plugin_name(source_path: &str) -> String {
    let trimmed = source_path.trim().trim_start_matches("builtin://");
    trimmed
        .split('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("pstack")
        .to_string()
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

/// Evaluates EVERY skill in `skills` on each synthesis run and decides which ones
/// genuinely apply to the prompt, returning both the selected skills and a complete
/// per-skill inspection trace.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_all_skills(
    query_text: &str,
    domain: &str,
    target_mode: &str,
    complexity: u8,
    strict_unslop: bool,
    refinement_instruction: Option<&str>,
    skills: &[PstackSkill],
    mem: &MemoryStore,
    max_applied: usize,
) -> (Vec<PstackSkill>, Vec<SkillEvaluation>) {
    if skills.is_empty() {
        return (Vec::new(), Vec::new());
    }

    let refinement_str = refinement_instruction.unwrap_or("");
    let query_lower = format!("{query_text} {domain} {refinement_str}").to_lowercase();
    let stop_tokens: HashSet<&str> = ["for", "the", "and", "with", "our", "that", "this", "from", "into"]
        .into_iter()
        .collect();
    let tokens: HashSet<String> = query_lower
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .filter(|t| t.len() >= 3 && !stop_tokens.contains(t))
        .map(ToString::to_string)
        .collect();

    let is_video = target_mode == "video_production";
    let dom_lower = domain.to_lowercase();
    let is_presentation = target_mode == "presentation"
        || dom_lower.contains("presentation")
        || dom_lower.contains("slide");
    let is_general = dom_lower.contains("general & cross-domain") || dom_lower == "general_adaptive";
    let is_non_coding_mode = is_video || is_presentation || is_general;
    let has_bug = contains_any(&query_lower, &["bug", "fix", "crash", "drift", "repro", "jitter", "broken", "fail", "error", "panic"]);
    let has_arch = contains_any(&query_lower, &["design", "system", "engine", "architect", "architecture", "module", "subsystem", "shader", "combat", "mechanic", "feature", "pipeline", "framework"]);
    let has_state = contains_any(&query_lower, &["combat", "parry", "state", "animation", "netcode", "snappy", "fsm", "transition", "workflow"]);
    let has_review = contains_any(&query_lower, &["review", "audit", "challenge", "stress", "security", "interrogate", "diff", "vulnerability", "exploit"]);
    let has_perf = contains_any(&query_lower, &["perf", "fps", "optimi", "slow", "latency", "memory", "benchmark", "budget", "profile", "allocation"]);
    let has_refactor = contains_any(&query_lower, &["refactor", "rewrite", "migrate", "shared", "schema", "breaking", "impact", "dependents"]);
    let has_simplify = contains_any(&query_lower, &["simplify", "bloat", "cleanup", "delete", "remove", "refactor", "rewrite", "over-engineer", "yagni", "minimal"]);
    let has_ts = contains_any(&query_lower, &["typescript", "tsx", "react", "frontend", "tailwind", "vite", "component", "webview"]);
    let has_boundary = contains_any(&query_lower, &["api", "json", "ipc", "schema", "config", "validat", "auth", "database", "sql", "payload", "rpc"]);
    let has_types = contains_any(&query_lower, &["type", "struct", "enum", "schema", "rust", "typescript", "variant", "state", "contract"]);
    let has_idempotent = contains_any(&query_lower, &["sync", "retry", "crash", "atomic", "idempotent", "queue", "installer", "save", "migration", "persist"]);
    let has_redesign = contains_any(&query_lower, &["redesign", "rewrite", "migration", "replace", "from scratch", "overhaul"]);
    let has_feel = contains_any(&query_lower, &["feel", "snappy", "combat", "ui", "ux", "control", "audio", "visual", "player", "feedback", "cinematic"]);
    let has_domain = contains_any(&query_lower, &["domain", "model", "entity", "ecs", "schema", "rules", "state", "game"]);
    let has_verify = contains_any(&query_lower, &["verify", "prove", "evidence", "test", "assert", "check", "benchmark", "profile", "repro"]);
    let has_ci = contains_any(&query_lower, &["ci", "github actions", "workflow fail", "failing check", "pipeline fail"]);
    let has_compiler = contains_any(&query_lower, &["compiler", "typecheck", "type-check", "tsc", "cargo check", "build error", "syntax error"]);
    let has_merge = contains_any(&query_lower, &["merge conflict", "rebase", "conflict", "cherry-pick"]);
    let has_smoke = contains_any(&query_lower, &["playwright", "smoke test", "e2e", "end-to-end", "browser test"]);
    let has_pr = contains_any(&query_lower, &["pull request", " pr ", "reviewable", "branch diff", "commit history"]);
    let has_ship = contains_any(&query_lower, &["ship", "release", "merge pr", "deploy", "publish"]);
    let has_loop = contains_any(&query_lower, &["loop", "autonomous", "until done", "ralph", "overnight", "keep trying"]);
    let has_compare = contains_any(&query_lower, &["compare", "options", "prototype", "arena", "a/b", "competing"]);
    let has_advisor = contains_any(&query_lower, &["second opinion", "advisor", "trade-off", "tradeoff", "uncertain"]);
    let has_craft = contains_any(&query_lower, &["sharpen", "reframe", "clarify", "deep", "ambiguous", "prompt"]);
    let has_explore = contains_any(&query_lower, &["investigate", "trace", "debug", "flow", "where", "how does", "codebase", "engine"]);

    struct Evaluated<'a> {
        skill: &'a PstackSkill,
        plugin: String,
        is_candidate: bool,
        forced: bool,
        score: i32,
        reason: String,
    }

    let mut evaluated: Vec<Evaluated<'_>> = Vec::with_capacity(skills.len());

    for skill in skills {
        let id_l = skill.id.to_lowercase();
        let name_l = skill.name.to_lowercase();
        let desc_l = skill.description.to_lowercase();
        let body_l = skill.content.to_lowercase();
        let plugin = skill_plugin_name(&skill.source_path);
        let slash_cmd = format!("/{id_l}");
        let forced = query_lower.contains(&slash_cmd);

        let is_mode_blocked = is_non_coding_mode
            && !forced
            && matches!(
                id_l.as_str(),
                "poteto-mode"
                    | "architect"
                    | "how"
                    | "statechart"
                    | "tdd"
                    | "blast-radius"
                    | "no-comments"
                    | "verify-this"
                    | "run-smoke-tests"
                    | "check-compiler-errors"
                    | "fix-ci"
                    | "fix-merge-conflicts"
                    | "make-pr-easy-to-review"
                    | "review-and-ship"
                    | "thermo-nuclear-review"
                    | "typescript-best-practices"
                    | "code-review"
                    | "diagnosing-bugs"
                    | "principle-prove-it-works"
                    | "principle-fix-root-causes"
                    | "principle-test-behavior-not-implementation"
                    | "principle-model-the-domain"
                    | "principle-sequence-verifiable-units"
                    | "principle-boundary-discipline"
                    | "principle-type-system-discipline"
                    | "principle-make-operations-idempotent"
            );

        if is_mode_blocked {
            evaluated.push(Evaluated {
                skill,
                plugin,
                is_candidate: false,
                forced: false,
                score: 0,
                reason: if is_video {
                    "Skipped: not applicable in Video Director mode".to_string()
                } else {
                    "Skipped: coding discipline not applicable for presentations/documents"
                        .to_string()
                },
            });
            continue;
        }

        let mut token_score: i32 = 0;
        for tok in &tokens {
            if name_l.contains(tok) || id_l.contains(tok) {
                token_score += 10;
            }
            if skill.tags.iter().any(|tag| tag == tok || tag.contains(tok)) {
                token_score += 6;
            }
            if desc_l.contains(tok) {
                token_score += 4;
            }
            if body_l.contains(tok) {
                token_score += 1;
            }
        }
        let mem_boost = memory::skill_boost_for_domain(mem, &skill.id, domain);

        let (rule_hit, rule_score, rule_reason) = match id_l.as_str() {
            "unslop" => (
                strict_unslop || forced,
                40,
                if strict_unslop {
                    "Applicable: strict unslop filter enforces crisp non-generic language"
                } else {
                    "Skipped: strict unslop disabled"
                },
            ),
            "poteto-mode" => (
                target_mode == "coding_agent" || target_mode == "deep_spec",
                40,
                if target_mode == "coding_agent" || target_mode == "deep_spec" {
                    "Applicable: structured Intent + Constraints + Empirical Proof harness"
                } else {
                    "Skipped: reserved for coding & architecture modes"
                },
            ),
            "architect" => (
                has_arch || complexity >= 4,
                26,
                if has_arch {
                    "Applicable: system/module architecture signals matched"
                } else if complexity >= 4 {
                    "Applicable: depth >= 4 requires module boundaries & ownership"
                } else {
                    "Skipped: no system/module architecture signals"
                },
            ),
            "statechart" => (
                has_state,
                26,
                if has_state {
                    "Applicable: stateful transitions / combat / animation phases matched"
                } else {
                    "Skipped: no finite-state or transition signals"
                },
            ),
            "tdd" => (
                has_bug || has_verify,
                26,
                if has_bug || has_verify {
                    "Applicable: bug repro or test-first verification signals matched"
                } else {
                    "Skipped: no bug repro or test-first signals"
                },
            ),
            "principle-fix-root-causes" => (
                has_bug,
                22,
                if has_bug {
                    "Applicable: debugging/crash signals require root-cause elimination"
                } else {
                    "Skipped: not a bug-fixing prompt"
                },
            ),
            "how" => (
                has_explore || has_bug,
                16,
                if has_explore || has_bug {
                    "Applicable: requires tracing existing runtime path & symbols"
                } else {
                    "Skipped: no codebase tracing signals"
                },
            ),
            "why" => (
                has_arch || has_perf || complexity >= 4,
                15,
                if has_arch || has_perf || complexity >= 4 {
                    "Applicable: invariants & performance trade-offs needed"
                } else {
                    "Skipped: shallow scope does not need invariant justification"
                },
            ),
            "blast-radius" => (
                has_refactor || has_bug || has_review,
                22,
                if has_refactor || has_bug || has_review {
                    "Applicable: cross-system dependency & regression impact check"
                } else {
                    "Skipped: no refactor/regression blast-radius signals"
                },
            ),
            "show-me-your-work" => (
                has_perf || has_verify || (target_mode == "coding_agent" && complexity >= 3),
                22,
                if has_perf || has_verify || (target_mode == "coding_agent" && complexity >= 3) {
                    "Applicable: empirical command/profiler proof required"
                } else {
                    "Skipped: empirical telemetry proof not requested"
                },
            ),
            "verify-this" => (
                has_verify || has_bug || has_perf,
                24,
                if has_verify || has_bug || has_perf {
                    "Applicable: falsifiable before/after evidence verification matched"
                } else {
                    "Skipped: no falsifiable claim/repro signals"
                },
            ),
            "principle-prove-it-works" => (
                has_verify || has_perf || has_review || (target_mode == "coding_agent" && complexity >= 4),
                18,
                if has_verify || has_perf || has_review || (target_mode == "coding_agent" && complexity >= 4) {
                    "Applicable: post-edit observed output gate required"
                } else {
                    "Skipped: lower-depth task"
                },
            ),
            "benchmark-checklist" => (
                has_perf,
                28,
                if has_perf {
                    "Applicable: FPS/latency/memory budget signals matched"
                } else {
                    "Skipped: no FPS/latency/memory benchmark signals"
                },
            ),
            "interrogate" => (
                has_review || is_presentation,
                28,
                if has_review || is_presentation {
                    "Applicable: stress-test assumptions, audience context & narrative clarity"
                } else {
                    "Skipped: no audit/review signals"
                },
            ),
            "thermo-nuclear-review" => (
                has_review || has_ship,
                26,
                if has_review || has_ship {
                    "Applicable: security/diff correctness audit signals matched"
                } else {
                    "Skipped: no PR/security diff audit signals"
                },
            ),
            "principle-the-algorithm" => (
                has_simplify || has_redesign,
                22,
                if has_simplify || has_redesign {
                    "Applicable: question/delete-first simplification sequence matched"
                } else {
                    "Skipped: no simplification or redesign signals"
                },
            ),
            "principle-subtract-before-you-add" => (
                has_simplify || has_refactor,
                18,
                if has_simplify || has_refactor {
                    "Applicable: dead-path removal / simplification check matched"
                } else {
                    "Skipped: no cleanup/refactor signals"
                },
            ),
            "typescript-best-practices" => (
                has_ts,
                24,
                if has_ts {
                    "Applicable: TypeScript/React UI stack signals matched"
                } else {
                    "Skipped: no TypeScript/React signals"
                },
            ),
            "principle-boundary-discipline" => (
                has_boundary,
                18,
                if has_boundary {
                    "Applicable: external IPC/API/schema boundary validation matched"
                } else {
                    "Skipped: no external API/schema boundary signals"
                },
            ),
            "principle-type-system-discipline" => (
                has_types && (has_arch || has_refactor || has_ts),
                16,
                if has_types && (has_arch || has_refactor || has_ts) {
                    "Applicable: strong type modeling signals matched"
                } else {
                    "Skipped: no static type-system modeling signals"
                },
            ),
            "principle-make-operations-idempotent" => (
                has_idempotent,
                20,
                if has_idempotent {
                    "Applicable: sync/installer/crash-safe retry signals matched"
                } else {
                    "Skipped: no sync/retry/storage idempotency signals"
                },
            ),
            "principle-redesign-from-first-principles" => (
                has_redesign,
                20,
                if has_redesign {
                    "Applicable: greenfield/overhaul redesign signals matched"
                } else {
                    "Skipped: incremental change, not a full redesign"
                },
            ),
            "principle-outcome-oriented-execution" => (
                has_redesign || has_ship,
                16,
                if has_redesign || has_ship {
                    "Applicable: converge cleanly on target architecture"
                } else {
                    "Skipped: no migration/cutover signals"
                },
            ),
            "principle-experience-first" => (
                has_feel,
                22,
                if has_feel {
                    "Applicable: player/user feel, controls, or visual cadence signals"
                } else {
                    "Skipped: purely backend/infra without feel focus"
                },
            ),
            "principle-model-the-domain" => (
                has_domain && has_arch,
                16,
                if has_domain && has_arch {
                    "Applicable: core domain/gameplay struct modeling matched"
                } else {
                    "Skipped: no domain modeling signals"
                },
            ),
            "principle-test-behavior-not-implementation" => (
                has_bug || has_verify || has_refactor,
                14,
                if has_bug || has_verify || has_refactor {
                    "Applicable: contract-focused testing constraint"
                } else {
                    "Skipped: no testing/refactor signals"
                },
            ),
            "principle-sequence-verifiable-units" => (
                complexity >= 4 || has_arch || has_redesign,
                14,
                if complexity >= 4 || has_arch || has_redesign {
                    "Applicable: complex multi-slice delivery benefits from verifiable slices"
                } else {
                    "Skipped: single-step prompt"
                },
            ),
            "principle-attack-the-premise" => (
                has_craft || has_redesign,
                16,
                if has_craft || has_redesign {
                    "Applicable: premise-check before optimizing assumptions"
                } else {
                    "Skipped: direct execution request"
                },
            ),
            "prompt-engineering-patterns" => (
                target_mode == "deep_spec" || target_mode == "expert_general" || has_craft,
                18,
                if target_mode == "deep_spec" || target_mode == "expert_general" || has_craft {
                    "Applicable: structured prompt framing patterns matched"
                } else {
                    "Skipped: coding-agent harness already structures blocks"
                },
            ),
            "sharpen" | "reframe" | "in-your-own-words" => (
                has_craft || is_presentation || query_lower.split_whitespace().count() <= 14,
                20,
                if has_craft || is_presentation || query_lower.split_whitespace().count() <= 14 {
                    "Applicable: clarifies narrative structure and presentation constraints before drafting"
                } else {
                    "Skipped: prompt already detailed without refinement modifier"
                },
            ),
            "arena" => (
                has_compare,
                28,
                if has_compare {
                    "Applicable: option-comparison / A-B prototype signals matched"
                } else {
                    "Skipped: no multi-option comparison requested"
                },
            ),
            "no-prose" => (
                query_lower.contains("concise") || query_lower.contains("short") || query_lower.contains("binary") || query_lower.contains("no prose"),
                24,
                "Skipped: terse/no-prose mode not requested",
            ),
            "no-comments" => (
                query_lower.contains("no comment") || query_lower.contains("self-document"),
                20,
                "Skipped: no self-documenting code comment restriction requested",
            ),
            "figure-it-out" => (
                has_explore && complexity >= 3,
                14,
                if has_explore && complexity >= 3 {
                    "Applicable: autonomous source inspection prior to asking human"
                } else {
                    "Skipped: not an open codebase diagnostic"
                },
            ),
            "fix-ci" => (
                has_ci,
                28,
                if has_ci {
                    "Applicable: CI failure / workflow debugging signals matched"
                } else {
                    "Skipped: no CI/pipeline signals in prompt"
                },
            ),
            "check-compiler-errors" => (
                has_compiler,
                26,
                if has_compiler {
                    "Applicable: compiler/type-check error signals matched"
                } else {
                    "Skipped: no compiler/type-check error signals"
                },
            ),
            "fix-merge-conflicts" => (
                has_merge,
                28,
                if has_merge {
                    "Applicable: git merge/rebase conflict signals matched"
                } else {
                    "Skipped: no merge/rebase conflict signals"
                },
            ),
            "run-smoke-tests" => (
                has_smoke,
                26,
                if has_smoke {
                    "Applicable: Playwright / E2E smoke test signals matched"
                } else {
                    "Skipped: no Playwright/E2E smoke test signals"
                },
            ),
            "make-pr-easy-to-review" => (
                has_pr,
                24,
                if has_pr {
                    "Applicable: PR reviewability/diff cleanup signals matched"
                } else {
                    "Skipped: no PR/branch cleanup signals"
                },
            ),
            "review-and-ship" => (
                has_ship || has_pr,
                24,
                if has_ship || has_pr {
                    "Applicable: review-and-ship workflow signals matched"
                } else {
                    "Skipped: no PR/release shipping signals"
                },
            ),
            "ralph-loop" => (
                has_loop,
                26,
                if has_loop {
                    "Applicable: iterative autonomous loop signals matched"
                } else {
                    "Skipped: no multi-iteration loop signals"
                },
            ),
            "advisor" => (
                has_advisor || complexity >= 5,
                16,
                if has_advisor || complexity >= 5 {
                    "Applicable: high-stakes architecture/trade-off checkpoint"
                } else {
                    "Skipped: no second-opinion/advisor signals"
                },
            ),
            // Synced / external skills from GitHub: apply when keyword signals match strongly.
            _ => (
                token_score >= 12,
                0,
                if token_score >= 12 {
                    "Applicable: strong keyword/tag match from synced GitHub skill"
                } else {
                    "Skipped: insufficient keyword match in prompt"
                },
            ),
        };

        let strictly_workflow_gated = matches!(
            id_l.as_str(),
            "fix-ci"
                | "check-compiler-errors"
                | "fix-merge-conflicts"
                | "run-smoke-tests"
                | "make-pr-easy-to-review"
                | "review-and-ship"
                | "ralph-loop"
                | "no-prose"
                | "no-comments"
        );

        let is_candidate = forced || rule_hit;
        let final_score = if forced {
            200 + rule_score + token_score + mem_boost
        } else if is_candidate {
            rule_score + token_score + mem_boost + if !skill.is_builtin { 2 } else { 0 }
        } else if strictly_workflow_gated {
            0
        } else {
            (token_score / 2).min(15)
        };

        let reason = if forced {
            format!("Applicable: explicitly invoked via /{id_l}")
        } else if is_candidate {
            rule_reason.to_string()
        } else {
            rule_reason.to_string()
        };

        evaluated.push(Evaluated {
            skill,
            plugin,
            is_candidate,
            forced,
            score: final_score,
            reason,
        });
    }

    let mut ranked_candidates: Vec<usize> = evaluated
        .iter()
        .enumerate()
        .filter(|(_, e)| e.is_candidate)
        .map(|(idx, _)| idx)
        .collect();

    ranked_candidates.sort_by(|&ia, &ib| {
        let a = &evaluated[ia];
        let b = &evaluated[ib];
        b.forced
            .cmp(&a.forced)
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| a.skill.id.cmp(&b.skill.id))
    });

    let mut selected_skills = Vec::new();
    let mut selected_ids = HashSet::new();
    for &idx in ranked_candidates.iter().take(max_applied) {
        let sk = evaluated[idx].skill.clone();
        selected_ids.insert(sk.id.to_lowercase());
        selected_skills.push(sk);
    }

    let mut eval_out: Vec<SkillEvaluation> = evaluated
        .into_iter()
        .map(|e| {
            let applied = selected_ids.contains(&e.skill.id.to_lowercase());
            let reason = if e.is_candidate && !applied {
                format!("Skipped: relevant (score {}), capped to top {max_applied} highest-signal skills", e.score)
            } else {
                e.reason
            };
            SkillEvaluation {
                skill_id: e.skill.id.clone(),
                skill_name: e.skill.name.clone(),
                plugin: e.plugin,
                applicable: applied,
                score: e.score,
                reason,
            }
        })
        .collect();

    eval_out.sort_by(|a, b| {
        b.applicable
            .cmp(&a.applicable)
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| a.skill_id.cmp(&b.skill_id))
    });

    (selected_skills, eval_out)
}

#[allow(dead_code)]
pub fn match_skills(
    query_text: &str,
    domain: &str,
    skills: &[PstackSkill],
    max_count: usize,
) -> Vec<PstackSkill> {
    match_skills_for_mode(query_text, domain, "coding_agent", skills, max_count)
}

pub fn match_skills_for_mode(
    query_text: &str,
    domain: &str,
    target_mode: &str,
    skills: &[PstackSkill],
    max_count: usize,
) -> Vec<PstackSkill> {
    let mem = MemoryStore::default();
    let (selected, _) = evaluate_all_skills(
        query_text,
        domain,
        target_mode,
        4,
        true,
        None,
        skills,
        &mem,
        max_count,
    );
    selected
}

/// Extracts concise, actionable directive lines directly from a `SKILL.md` body without any LLM.
pub fn extract_skill_directives(skill: &PstackSkill, max_items: usize) -> Vec<String> {
    let mut directives = Vec::new();
    let mut in_code_fence = false;

    for raw_line in skill.content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
            continue;
        }
        if in_code_fence || trimmed.is_empty() || trimmed == "---" {
            continue;
        }
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") || trimmed.starts_with("![") {
            continue;
        }

        let cleaned = trimmed
            .trim_start_matches('#')
            .trim()
            .trim_start_matches("- ")
            .trim_start_matches("* ")
            .trim();

        // Strip leading numbered prefix like "1. "
        let cleaned = if let Some((num, rest)) = cleaned.split_once(". ") {
            if num.chars().all(|c| c.is_ascii_digit()) {
                rest.trim()
            } else {
                cleaned
            }
        } else {
            cleaned
        };

        if cleaned.len() < 20 || cleaned.len() > 240 {
            continue;
        }
        if !directives.iter().any(|d: &String| d.eq_ignore_ascii_case(cleaned)) {
            directives.push(cleaned.to_string());
        }
        if directives.len() >= max_items {
            break;
        }
    }

    if directives.is_empty() && !skill.description.trim().is_empty() {
        directives.push(skill.description.trim().to_string());
    }

    directives
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_skill_md_frontmatter_and_body() {
        let raw = r#"---
name: blast-radius
description: Analyze downstream state impact before editing shared modules.
tags: [refactor, safety, state]
---

# Blast Radius

Always check dependents and save schemas before changing shared structs.
"#;
        let parsed = parse_skill_md("blast-radius", "pstack/skills/blast-radius/SKILL.md", raw, false);
        assert_eq!(parsed.name, "blast-radius");
        assert_eq!(
            parsed.description,
            "Analyze downstream state impact before editing shared modules."
        );
        assert_eq!(parsed.tags, vec!["refactor", "safety", "state"]);
        assert!(parsed.content.contains("Always check dependents"));
        assert!(!parsed.is_builtin);
    }

    #[test]
    fn matches_relevant_skills_for_game_design_and_debugging() {
        let skills = builtin_skills();
        let game_matches = match_skills(
            "Design a responsive combat parry system with tight frame windows for our game engine",
            "game design",
            &skills,
            4,
        );
        let ids: Vec<&str> = game_matches.iter().map(|s| s.id.as_str()).collect();
        assert!(ids.contains(&"poteto-mode"));
        assert!(ids.contains(&"unslop"));
        assert!(ids.contains(&"architect"));

        let bug_matches = match_skills(
            "Fix a crash and reproduce the physics jitter bug on frame reset",
            "debugging",
            &skills,
            4,
        );
        let bug_ids: Vec<&str> = bug_matches.iter().map(|s| s.id.as_str()).collect();
        assert!(bug_ids.contains(&"tdd"));
    }

    #[test]
    fn extracts_actionable_directives_from_skill_md() {
        let skill = parse_skill_md(
            "tdd",
            "pstack/skills/tdd/SKILL.md",
            "---\nname: tdd\n---\n# TDD\n- Write a failing reproduction test before editing production code.\n```rust\nassert!(false);\n```\n- Verify exact passing test output after implementing the minimal fix.",
            false,
        );
        let directives = extract_skill_directives(&skill, 4);
        assert_eq!(directives.len(), 2);
        assert!(directives[0].contains("failing reproduction test"));
        assert!(!directives.iter().any(|d| d.contains("assert!")));
    }

    #[test]
    fn includes_expanded_pstack_library_and_routes_new_intents() {
        let skills = builtin_skills();
        assert!(skills.len() >= 26);

        let combat = match_skills(
            "Build a snappy combat state machine with parry windows",
            "game combat",
            &skills,
            5,
        );
        let combat_ids: Vec<&str> = combat.iter().map(|s| s.id.as_str()).collect();
        assert!(combat_ids.contains(&"statechart"));

        let audit = match_skills(
            "Interrogate and security audit the shared sync flow",
            "review",
            &skills,
            5,
        );
        let audit_ids: Vec<&str> = audit.iter().map(|s| s.id.as_str()).collect();
        assert!(audit_ids.contains(&"interrogate"));

        let perf = match_skills(
            "Benchmark 120 fps latency and memory allocation budget",
            "performance",
            &skills,
            5,
        );
        let perf_ids: Vec<&str> = perf.iter().map(|s| s.id.as_str()).collect();
        assert!(perf_ids.contains(&"benchmark-checklist"));
    }

    #[test]
    fn evaluates_full_cursor_plugins_library_per_prompt() {
        let skills = builtin_skills();
        assert!(skills.len() >= 44, "Expected >=44 skills, got {}", skills.len());

        let mem = MemoryStore::default();
        let (selected, evals) = evaluate_all_skills(
            "Design a responsive melee combat state machine with parry timing windows for our game engine",
            "Game Design & Combat Systems",
            "coding_agent",
            4,
            true,
            None,
            &skills,
            &mem,
            6,
        );

        assert_eq!(evals.len(), skills.len());
        let applied: Vec<&str> = selected.iter().map(|s| s.id.as_str()).collect();
        assert!(applied.contains(&"architect"));
        assert!(applied.contains(&"statechart"));

        let fix_ci_eval = evals.iter().find(|e| e.skill_id == "fix-ci").expect("fix-ci eval");
        assert!(!fix_ci_eval.applicable);
        let merge_eval = evals
            .iter()
            .find(|e| e.skill_id == "fix-merge-conflicts")
            .expect("fix-merge-conflicts eval");
        assert!(!merge_eval.applicable);

        let (_vid_sel, vid_evals) = evaluate_all_skills(
            "Create a 15s 3D CGI neon cyberpunk trailer",
            "Video Production",
            "video_production",
            3,
            true,
            None,
            &skills,
            &mem,
            6,
        );
        let tdd_vid = vid_evals.iter().find(|e| e.skill_id == "tdd").expect("tdd eval");
        assert!(!tdd_vid.applicable);
        let ci_vid = vid_evals.iter().find(|e| e.skill_id == "fix-ci").expect("fix-ci eval");
        assert!(!ci_vid.applicable);
    }

    #[test]
    fn rejects_invalid_github_repo_or_branch() {
        assert!(validate_github_repo_and_branch("cursor/plugins", "main").is_ok());
        assert!(validate_github_repo_and_branch("cursor/plugins", "release/v1.0").is_ok());
        assert!(validate_github_repo_and_branch("../../evil", "main").is_err());
        assert!(validate_github_repo_and_branch("owner/repo?foo=bar", "main").is_err());
        assert!(validate_github_repo_and_branch("cursor/plugins", "main#frag").is_err());
        assert!(validate_github_repo_and_branch("cursor/plugins", "../escape").is_err());
    }
}
