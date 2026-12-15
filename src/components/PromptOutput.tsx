import React, { useEffect, useMemo, useState } from "react";
import {
  Check,
  Copy,
  ExternalLink,
  Pencil,
  Plus,
  Send,
  X,
  ChevronDown,
  ChevronUp,
  ArrowRight,
} from "lucide-react";

import { api, copyToClipboard } from "../api";
import type { PromptBlock, QualityPillar, SynthesizeResult } from "../types";

const DOMAIN_SWITCH_OPTIONS: { id: string; name: string }[] = [
  { id: "general_adaptive", name: "General & Cross-Domain Prompting" },
  { id: "presentations_docs", name: "Presentations, Slide Decks & Documents" },
  { id: "web_design", name: "Web Design, Design Systems & Frontend UI" },
  { id: "game_combat", name: "Game Design & Combat Systems" },
  { id: "graphics_shaders", name: "3D Graphics, Shaders & Rendering" },
  { id: "engine_systems", name: "Systems & Engine Architecture" },
  { id: "netcode_multiplayer", name: "Multiplayer, Netcode & Replication" },
  { id: "ui_app", name: "Application, Web & Desktop UI Engineering" },
  { id: "debug_perf", name: "Debugging, Profiling & Reliability" },
  { id: "audio_dsp", name: "Audio Engineering, Foley & Spatial DSP" },
  { id: "search_data", name: "Search, Indexing & Data Pipelines" },
  { id: "video_production", name: "Video Production, Animation & Cinematography" },
];

interface PromptOutputProps {
  result: SynthesizeResult;
  isSynthesizing: boolean;
  extraKeywords: string[];
  excludedKeywords: string[];
  onAddExtraKeyword: (kw: string) => void;
  onExcludeKeyword: (kw: string) => void;
  onRestoreExcludedKeyword: (kw: string) => void;
  onRefine: (instruction: string) => void;
  onForgeCorrection?: (feedback: string) => void;
  onSwitchDomain?: (domainId: string) => void;
  onOpenRoadmapQuestion?: (pillar: QualityPillar) => void;
  onOpenEngineTab?: () => void;
  openSuggestionsCount?: number;
  onFeedback?: (worked: boolean) => void;
}

type OutputTab = "master" | "poteto" | "xml" | "compact" | "gdd" | "upgrades";

function buildSyntheticBlocks(result: SynthesizeResult): PromptBlock[] {
  if (result.blocks && result.blocks.length > 0) {
    return result.blocks;
  }
  return [
    {
      id: "full",
      index: "01",
      title: "SPEC",
      content: result.master_prompt,
      enabled: true,
    },
  ];
}

function formatXml(blocks: PromptBlock[], result: SynthesizeResult): string {
  const inner = blocks
    .map(
      (b) =>
        `  <section index="${b.index}" id="${b.id}" title="${b.title}">\n${b.content
          .split("\n")
          .map((line) => `    ${line}`)
          .join("\n")}\n  </section>`
    )
    .join("\n");
  return `<prompt_spec domain="${result.intent.detected_domain}" depth="${result.intent.inferred_complexity}/5">\n${inner}\n</prompt_spec>`;
}

function formatCompact(blocks: PromptBlock[]): string {
  return blocks
    .map((b) =>
      b.content
        .split("\n")
        .map((l) => l.replace(/^#{1,4}\s+/, "").replace(/^[-*]\s+/, "").trim())
        .filter(Boolean)
        .join(" ")
    )
    .join(" — ")
    .replace(/\s{2,}/g, " ")
    .trim();
}

function formatGddSpec(blocks: PromptBlock[], result: SynthesizeResult): string {
  const header = [
    `# TECHNICAL GDD & ARCHITECTURE SPECIFICATION`,
    `Domain: ${result.intent.detected_domain} | Depth: ${result.intent.inferred_complexity}/5`,
    result.engine_keywords_used.length > 0
      ? `Engine Symbols: ${result.engine_keywords_used.slice(0, 8).join(", ")}`
      : null,
    `---`,
  ]
    .filter(Boolean)
    .join("\n");

  const body = blocks
    .map((b) => `### [${b.index}] ${b.title}\n${b.content}`)
    .join("\n\n");
  return `${header}\n\n${body}`;
}

export const PromptOutput: React.FC<PromptOutputProps> = ({
  result,
  isSynthesizing,
  extraKeywords,
  excludedKeywords,
  onAddExtraKeyword,
  onExcludeKeyword,
  onRestoreExcludedKeyword,
  onRefine,
  onForgeCorrection,
  onSwitchDomain,
  onOpenRoadmapQuestion,
  onOpenEngineTab,
  openSuggestionsCount = 0,
  onFeedback,
}) => {
  const [activeTab, setActiveTab] = useState<OutputTab>("master");
  const [copied, setCopied] = useState(false);
  const [feedbackSent, setFeedbackSent] = useState<"good" | "bad" | null>(null);
  const [confirmingDb, setConfirmingDb] = useState(false);
  const [newKw, setNewKw] = useState("");
  const [refineText, setRefineText] = useState("");
  const [correctionOpen, setCorrectionOpen] = useState(false);
  const [correctionText, setCorrectionText] = useState("");
  const [showTerms, setShowTerms] = useState(false);
  const [showGithubSkills, setShowGithubSkills] = useState(false);
  const [showSkillEval, setShowSkillEval] = useState(false);
  const [copiedSkillId, setCopiedSkillId] = useState<string | null>(null);
  const [showResearch, setShowResearch] = useState(false);
  const [isEditingPrompt, setIsEditingPrompt] = useState(false);
  const [editedPromptText, setEditedPromptText] = useState("");
  const [learnedEditCount, setLearnedEditCount] = useState<number | null>(null);
  const [disabledIds, setDisabledIds] = useState<Record<string, boolean>>({});

  useEffect(() => {
    const initial: Record<string, boolean> = {};
    for (const b of result.blocks ?? []) {
      if (!b.enabled) initial[b.id] = true;
    }
    setDisabledIds(initial);
    setFeedbackSent(null);
    setConfirmingDb(false);
    setIsEditingPrompt(false);
    setEditedPromptText("");
    setLearnedEditCount(null);
  }, [result.id, result.blocks]);

  const allBlocks = useMemo(() => buildSyntheticBlocks(result), [result]);
  const enabledBlocks = useMemo(
    () => allBlocks.filter((b) => !disabledIds[b.id] && b.content.trim()),
    [allBlocks, disabledIds]
  );

  const displayedPrompt = useMemo(() => {
    const joined = enabledBlocks.map((b) => b.content.trim()).join("\n\n");
    switch (activeTab) {
      case "poteto": {
        const skillsNote =
          result.matched_skills.length > 0
            ? result.matched_skills.join(", ")
            : "poteto-mode, unslop, show-me-your-work";
        return `/poteto-mode Execute the specification below rigorously using [${skillsNote}]. Inspect/trace relevant subsystems first, enforce all invariants, and provide empirical verification output before finishing.\n\n${joined}`;
      }
      case "xml":
        return formatXml(enabledBlocks, result);
      case "compact":
        return formatCompact(enabledBlocks);
      case "gdd":
        return formatGddSpec(enabledBlocks, result);
      default:
        return joined;
    }
  }, [activeTab, enabledBlocks, result]);

  const handleToggleBlock = (id: string) => {
    setDisabledIds((prev) => ({ ...prev, [id]: !prev[id] }));
  };

  const activeOutputText = isEditingPrompt ? editedPromptText : displayedPrompt;

  const handleCopy = async () => {
    const textToCopy = activeOutputText.trim() || displayedPrompt;
    await copyToClipboard(textToCopy);
    void api.playMicroSound("copy");
    void api.recordPromptCopied(
      result.intent.detected_domain,
      result.matched_skills,
      result.injected_keywords
    );
    if (
      isEditingPrompt &&
      editedPromptText.trim() &&
      editedPromptText.trim() !== displayedPrompt.trim()
    ) {
      const learned = await api.learnFromUserEdit(
        displayedPrompt,
        editedPromptText,
        result.intent.detected_domain
      );
      if (learned && learned[1] > 0) {
        setLearnedEditCount(learned[1]);
        setTimeout(() => setLearnedEditCount(null), 2600);
      }
    }
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const handleAddKw = (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = newKw.trim();
    if (!cleaned) return;
    onAddExtraKeyword(cleaned);
    setNewKw("");
  };

  const handleRefineSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = refineText.trim();
    if (!cleaned || isSynthesizing) return;
    onRefine(cleaned);
    setRefineText("");
  };

  const lvl = Math.min(5, Math.max(1, result.intent.inferred_complexity || 3));

  return (
    <section className="space-y-4">
      {/* Output Document Sheet */}
      <div className="border border-[var(--line)] bg-[#161616]">
        {/* Minimal Architectural Header */}
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--line)] px-5 py-3">
          <div className="flex flex-wrap items-center gap-2 font-mono text-[11px] tracking-[0.08em] uppercase">
            {onSwitchDomain ? (
              <select
                aria-label="Override detected prompt domain"
                title="Switch detected domain and re-forge"
                disabled={isSynthesizing}
                value={
                  DOMAIN_SWITCH_OPTIONS.find(
                    (opt) =>
                      opt.name.toLowerCase() ===
                        result.intent.detected_domain.toLowerCase() ||
                      opt.id === result.intent.detected_domain.toLowerCase()
                  )?.id ?? "general_adaptive"
                }
                onChange={(e) => onSwitchDomain(e.target.value)}
                className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[11px] text-[#EBEBEB] uppercase outline-none hover:border-[#EBEBEB] focus:border-[#EBEBEB]"
              >
                {DOMAIN_SWITCH_OPTIONS.map((opt) => (
                  <option key={opt.id} value={opt.id} className="bg-[#0A0A0A]">
                    {opt.name}
                  </option>
                ))}
              </select>
            ) : (
              <span className="border border-[var(--line-strong)] px-2 py-0.5 text-[#EBEBEB]">
                {result.intent.detected_domain}
              </span>
            )}
            <span className="border border-[var(--line)] px-2 py-0.5 tabular-nums text-[var(--ink-2)]">
              DEPTH 0{lvl}/05
            </span>
            {result.lint_report && (
              <span className="tabular-nums text-[var(--ink-3)]">
                ~{result.lint_report.prompt_tokens}T
              </span>
            )}
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            {result.matched_skills.slice(0, 3).map((skillId) => (
              <span
                key={skillId}
                className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] tracking-[0.06em] text-[var(--ink-2)]"
              >
                /{skillId}
              </span>
            ))}
            {result.matched_skills.length > 3 && (
              <span className="font-mono text-[10px] text-[var(--ink-3)]">
                +{result.matched_skills.length - 3}
              </span>
            )}
          </div>
        </div>

        {/* Secret Scrubber Alert Banner */}
        {result.scrub_report?.had_secrets && (
          <div className="border-b border-[#EBEBEB] bg-[#0A0A0A] px-5 py-2 font-mono text-[10px] text-[#EBEBEB] uppercase">
            [!] REDACTED {result.scrub_report.total_redactions} SECRET
            {result.scrub_report.total_redactions === 1 ? "" : "S"} LOCALLY (
            {result.scrub_report.findings.map((f) => f.category).join(" · ")})
          </div>
        )}

        {/* Contradiction Linter Strip (shown only when issues exist) */}
        {result.lint_report && result.lint_report.issues.length > 0 && (
          <div className="space-y-1.5 border-b border-[var(--line)] bg-[#0A0A0A]/45 px-5 py-2.5">
            {result.lint_report.issues.map((issue) => (
              <div
                key={issue.id}
                className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line-strong)] bg-[#161616] px-3 py-1.5 text-[11px]"
              >
                <span className="font-mono text-[10px] text-[#EBEBEB] uppercase">
                  [{issue.severity}] {issue.title}
                </span>
                <button
                  type="button"
                  disabled={isSynthesizing}
                  onClick={() => onRefine(issue.resolution_hint)}
                  className="shrink-0 border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[9.5px] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-35"
                >
                  RESOLVE
                </button>
              </div>
            ))}
          </div>
        )}

        {/* Compact Prompt Quality Scale (0-10 / 0-100%) */}
        {result.completeness && (() => {
          const comp = result.completeness;
          const outOf10 =
            typeof comp.score_out_of_10 === "number" && comp.score_out_of_10 > 0
              ? comp.score_out_of_10
              : Math.max(1, Math.min(10, Math.floor(comp.score / 10)));
          const unticked = comp.unticked_features ?? [];
          return (
            <div className="space-y-2.5 border-b border-[var(--line)] bg-[#0A0A0A]/55 px-5 py-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap items-center gap-2 font-mono text-[10px] tracking-[0.12em] uppercase">
                  <span className="text-[var(--ink-2)]">QUALITY:</span>
                  <span
                    className={`border px-2 py-0.5 tabular-nums font-medium ${
                      comp.score >= 100
                        ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                        : "border-[var(--line-strong)] bg-[#161616] text-[#EBEBEB]"
                    }`}
                  >
                    {outOf10}/10 · {comp.score}%
                  </span>
                  {comp.tier_label && (
                    <span className="border border-[var(--line)] bg-[#161616] px-2 py-0.5 text-[#EBEBEB]">
                      {comp.tier_label}
                    </span>
                  )}
                  {learnedEditCount !== null && (
                    <span className="border border-[#EBEBEB] bg-[#EBEBEB] px-2 py-0.5 text-[#0A0A0A]">
                      LEARNED {learnedEditCount} EDIT{learnedEditCount === 1 ? "" : "S"}
                    </span>
                  )}
                </div>
                {openSuggestionsCount > 0 && (
                  <span className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
                    {openSuggestionsCount} POPUP{openSuggestionsCount === 1 ? "" : "S"} OPEN
                  </span>
                )}
              </div>

              {/* Quality Bar */}
              <div className="h-1.5 w-full border border-[var(--line)] bg-[#161616]">
                <div
                  className="h-full bg-[#EBEBEB] transition-all duration-300"
                  style={{ width: `${Math.min(100, Math.max(5, comp.score))}%` }}
                />
              </div>

              {/* Explicit Score Cap Notice (e.g. Stays at 9/10 without Engine/Codebase) */}
              {comp.cap_reason && (
                <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line-strong)] bg-[#161616] px-3 py-1.5 font-mono text-[10px] text-[#EBEBEB]">
                  <span>{comp.cap_reason}</span>
                  {onOpenEngineTab &&
                    /engine|codebase/i.test(comp.cap_reason) && (
                      <button
                        type="button"
                        onClick={onOpenEngineTab}
                        className="shrink-0 bg-[#EBEBEB] px-2.5 py-0.5 text-[9.5px] font-medium tracking-[0.08em] text-[#0A0A0A] uppercase hover:bg-white"
                      >
                        SCAN ENGINE -&gt;
                      </button>
                    )}
                </div>
              )}

              {/* Compact 6-Pillar Checklist Chips */}
              {comp.pillars && comp.pillars.length > 0 && (
                <div className="flex flex-wrap items-center gap-1.5">
                  {comp.pillars.map((pillar) => (
                    <button
                      key={pillar.id}
                      type="button"
                      disabled={isSynthesizing || pillar.passed}
                      onClick={() => {
                        if (pillar.passed) return;
                        if (onOpenRoadmapQuestion) {
                          onOpenRoadmapQuestion(pillar);
                        } else if (pillar.quick_fill) {
                          onRefine(pillar.quick_fill);
                        }
                      }}
                      title={
                        pillar.passed
                          ? `${pillar.label}: ${pillar.detail}`
                          : `${pillar.detail} — Click to answer`
                      }
                      className={`border px-2 py-0.5 font-mono text-[9.5px] tracking-[0.08em] uppercase transition-colors ${
                        pillar.passed
                          ? "border-[var(--line)] bg-[#161616]/50 text-[var(--ink-3)]"
                          : "cursor-pointer border-[var(--line-strong)] bg-[#161616] text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                      }`}
                    >
                      {pillar.passed ? "[✓]" : "[○]"} {pillar.label}
                    </button>
                  ))}
                </div>
              )}

              {/* Unticked Feature Reminders */}
              {unticked.length > 0 && (
                <div className="flex flex-wrap items-center gap-1.5 font-mono text-[9.5px] uppercase">
                  <span className="text-[var(--ink-3)]">UNTICKED:</span>
                  {unticked.map((feat) => {
                    const isEngine = /engine|codebase/i.test(feat);
                    return isEngine && onOpenEngineTab ? (
                      <button
                        key={feat}
                        type="button"
                        onClick={onOpenEngineTab}
                        className="border border-dashed border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                      >
                        + {feat}
                      </button>
                    ) : (
                      <span
                        key={feat}
                        className="border border-dashed border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 text-[var(--ink-2)]"
                      >
                        ○ {feat}
                      </span>
                    );
                  })}
                </div>
              )}
            </div>
          );
        })()}

        {/* Collapsible Injected Terminology Drawer */}
        <div className="border-b border-[var(--line)] bg-[#0A0A0A]/40">
          <button
            type="button"
            onClick={() => setShowTerms((v) => !v)}
            className="flex w-full items-center justify-between px-5 py-2 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase hover:text-[#EBEBEB]"
          >
            <span>
              TERMS ({result.injected_keywords.length})
              {excludedKeywords.length > 0 ? ` · ${excludedKeywords.length} EXCLUDED` : ""}
            </span>
            {showTerms ? (
              <ChevronUp className="h-3 w-3" />
            ) : (
              <ChevronDown className="h-3 w-3" />
            )}
          </button>

          {showTerms && (
            <div className="flex flex-wrap items-center gap-1.5 border-t border-[var(--line)] px-5 py-2.5">
              {result.injected_keywords.map((kw) => {
                const isExtra = extraKeywords.some(
                  (ex) => ex.toLowerCase() === kw.toLowerCase()
                );
                return (
                  <span
                    key={kw}
                    className={`inline-flex items-center gap-1.5 border px-2 py-0.5 font-mono text-[11px] ${
                      isExtra
                        ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                        : "border-[var(--line)] bg-[#0A0A0A] text-[#EBEBEB]"
                    }`}
                  >
                    <span>{kw}</span>
                    <button
                      type="button"
                      onClick={() => onExcludeKeyword(kw)}
                      title={`Exclude "${kw}"`}
                      className={
                        isExtra
                          ? "text-[#0A0A0A]/70 hover:text-[#0A0A0A]"
                          : "text-[var(--ink-3)] hover:text-[#EBEBEB]"
                      }
                    >
                      <X className="h-2.5 w-2.5" />
                    </button>
                  </span>
                );
              })}

              {excludedKeywords.map((kw) => (
                <button
                  key={`excluded-${kw}`}
                  type="button"
                  onClick={() => onRestoreExcludedKeyword(kw)}
                  title="Click to restore"
                  className="border border-dashed border-[var(--line)] px-2 py-0.5 font-mono text-[11px] text-[var(--ink-3)] line-through hover:text-[#EBEBEB]"
                >
                  {kw}
                </button>
              ))}

              <form onSubmit={handleAddKw} className="inline-flex items-center gap-1">
                <input
                  type="text"
                  value={newKw}
                  onChange={(e) => setNewKw(e.target.value)}
                  placeholder="+ add term"
                  className="w-28 border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
                />
                {newKw.trim() && (
                  <button
                    type="submit"
                    className="bg-[#EBEBEB] p-1 text-[#0A0A0A] hover:bg-white"
                  >
                    <Plus className="h-3 w-3" />
                  </button>
                )}
              </form>
            </div>
          )}
        </div>

        {/* Modular Blueprint Blocks Bar */}
        {allBlocks.length > 1 && (
          <div className="flex flex-wrap items-center gap-1.5 border-b border-[var(--line)] bg-[#0A0A0A]/25 px-5 py-2.5">
            <span className="mr-1 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
              BLOCKS:
            </span>
            {allBlocks.map((b) => {
              const active = !disabledIds[b.id];
              return (
                <button
                  key={b.id}
                  type="button"
                  onClick={() => handleToggleBlock(b.id)}
                  title={active ? `Mute ${b.title}` : `Enable ${b.title}`}
                  className={`border px-2 py-0.5 font-mono text-[10px] tracking-[0.06em] uppercase transition-colors ${
                    active
                      ? "border-[var(--line-strong)] bg-[#0A0A0A] text-[#EBEBEB]"
                      : "border-dashed border-[var(--line)] bg-transparent text-[var(--ink-3)] line-through"
                  }`}
                >
                  {b.index} {b.title}
                </button>
              );
            })}
          </div>
        )}

        {/* Output Mode Tabs + Copy Action */}
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] px-5">
          <div className="flex flex-wrap items-center gap-1">
            {(
              [
                ["master", "MARKDOWN"],
                ["poteto", "/POTETO-MODE"],
                ["xml", "CLAUDE XML"],
                ["compact", "COMPACT"],
                ["gdd", "GDD / SPEC"],
                [
                  "upgrades",
                  `DIFFS (${result.wording_upgrades?.length ?? 0})`,
                ],
              ] as [OutputTab, string][]
            ).map(([tabId, label]) => {
              const active = activeTab === tabId;
              return (
                <button
                  key={tabId}
                  type="button"
                  onClick={() => setActiveTab(tabId)}
                  className={`relative px-2.5 py-3 font-mono text-[10.5px] tracking-[0.1em] uppercase transition-colors ${
                    active
                      ? "text-[#EBEBEB]"
                      : "text-[var(--ink-3)] hover:text-[var(--ink-2)]"
                  }`}
                >
                  <span>{label}</span>
                  {active && (
                    <span className="absolute right-2.5 bottom-0 left-2.5 h-[1px] bg-[#EBEBEB]" />
                  )}
                </button>
              );
            })}
          </div>

          {activeTab !== "upgrades" && (
            <div className="flex flex-wrap items-center gap-1.5">
              <button
                type="button"
                onClick={() => {
                  if (!isEditingPrompt) {
                    setEditedPromptText(displayedPrompt);
                    setIsEditingPrompt(true);
                  } else {
                    setIsEditingPrompt(false);
                  }
                }}
                title="Edit prompt directly before copying"
                className={`inline-flex items-center gap-1.5 border px-2.5 py-1.5 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
                  isEditingPrompt
                    ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                    : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                }`}
              >
                <Pencil className="h-3 w-3" />
                <span>{isEditingPrompt ? "DONE EDIT" : "EDIT"}</span>
              </button>
              <button
                type="button"
                onClick={handleCopy}
                className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[10px] tracking-[0.12em] text-[#EBEBEB] uppercase transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
              >
                {copied ? (
                  <>
                    <Check className="h-3 w-3" />
                    <span>COPIED</span>
                  </>
                ) : (
                  <>
                    <Copy className="h-3 w-3" />
                    <span>COPY</span>
                  </>
                )}
              </button>
            </div>
          )}
        </div>

        {/* Body Content */}
        {activeTab === "upgrades" ? (
          <div className="space-y-6 p-6 text-xs">
            {result.wording_upgrades && result.wording_upgrades.length > 0 && (
              <div>
                <h4 className="mb-3 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
                  SPOKEN WORDING → PRACTITIONER WORDING
                </h4>
                <div className="divide-y divide-[var(--line)] border border-[var(--line)] bg-[#0A0A0A]">
                  {result.wording_upgrades.map((diff, idx) => (
                    <div key={idx} className="space-y-1 p-3.5">
                      <div className="flex flex-wrap items-center gap-2 font-mono text-[12px]">
                        <span className="text-[var(--ink-3)] line-through">
                          &ldquo;{diff.original}&rdquo;
                        </span>
                        <ArrowRight className="h-3 w-3 shrink-0 text-[var(--ink-3)]" />
                        <span className="text-[#EBEBEB]">{diff.upgraded}</span>
                      </div>
                      <p className="text-[11px] text-[var(--ink-3)]">
                        {diff.reason}
                      </p>
                    </div>
                  ))}
                </div>
              </div>
            )}

            <div>
              <h4 className="mb-2 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
                SYNTHESIS CHANGELOG
              </h4>
              <ul className="space-y-1.5 text-xs text-[var(--ink-2)]">
                {result.upgrade_summary.map((u, idx) => (
                  <li key={idx} className="flex items-start gap-2.5">
                    <span className="font-mono text-[10px] text-[var(--ink-3)]">
                      {String(idx + 1).padStart(2, "0")}
                    </span>
                    <span>{u}</span>
                  </li>
                ))}
              </ul>
            </div>

            {result.intent.implicit_requirements.length > 0 && (
              <div>
                <h4 className="mb-2 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
                  INFERRED IMPLICIT REQUIREMENTS
                </h4>
                <ul className="space-y-1 text-xs text-[var(--ink-3)]">
                  {result.intent.implicit_requirements.map((req, idx) => (
                    <li key={idx}>— {req}</li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        ) : isEditingPrompt ? (
          <textarea
            rows={14}
            value={editedPromptText}
            onChange={(e) => setEditedPromptText(e.target.value)}
            className="w-full resize-y bg-[#0A0A0A]/80 p-6 font-mono text-[12.5px] leading-[1.72] text-[#EBEBEB] outline-none"
          />
        ) : (
          <pre className="max-h-[460px] overflow-y-auto whitespace-pre-wrap bg-[#0A0A0A]/50 p-6 font-mono text-[12.5px] leading-[1.72] text-[#EBEBEB]">
            {displayedPrompt}
          </pre>
        )}

        {/* Explicit 2-Step Confirmation Gate Before Learning DB Submission */}
        {onFeedback && (
          <div className="flex flex-wrap items-center justify-between gap-2.5 border-t border-[var(--line)] bg-[#0A0A0A]/80 px-5 py-2.5">
            {feedbackSent === "good" ? (
              <span className="inline-flex items-center gap-1.5 font-mono text-[10.5px] tracking-[0.1em] text-[#EBEBEB] uppercase">
                <Check className="h-3.5 w-3.5" />
                <span>CONFIRMED GOOD — ADDED TO LEARNING DATABASE</span>
              </span>
            ) : feedbackSent === "bad" ? (
              <span className="font-mono text-[10.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
                × NOT ADDED TO DATABASE — REFINE OR USE FIX AI OUTPUT BELOW
              </span>
            ) : confirmingDb ? (
              <>
                <span className="font-mono text-[10.5px] tracking-[0.1em] text-[#EBEBEB] uppercase">
                  CONFIRM: DID THIS GET WHAT YOU WANTED? SAVE TO LEARNING DB?
                </span>
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    onClick={() => setConfirmingDb(false)}
                    className="border border-[var(--line)] bg-[#161616] px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  >
                    CANCEL
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setConfirmingDb(false);
                      setFeedbackSent("good");
                      onFeedback(true);
                    }}
                    className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
                  >
                    <Check className="h-3 w-3" />
                    <span>CONFIRM &amp; ADD TO DB</span>
                  </button>
                </div>
              </>
            ) : (
              <>
                <span className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase">
                  DID THIS PROMPT WORK? (ONLY CONFIRMED PROMPTS SAVE TO LEARNING DB)
                </span>
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    onClick={() => {
                      setFeedbackSent("bad");
                      onFeedback(false);
                      if (onForgeCorrection) setCorrectionOpen(true);
                    }}
                    className="border border-[var(--line)] bg-[#161616] px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  >
                    × NOT QUITE
                  </button>
                  <button
                    type="button"
                    onClick={() => setConfirmingDb(true)}
                    className="inline-flex items-center gap-1.5 border border-[#EBEBEB] bg-[#0A0A0A] px-3 py-1 font-mono text-[10px] font-medium tracking-[0.1em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                  >
                    <Check className="h-3 w-3" />
                    <span>YES, IT WORKED</span>
                  </button>
                </div>
              </>
            )}
          </div>
        )}

        {/* Refinement Bar + Follow-Up Correction Mode */}
        <div className="border-t border-[var(--line)] bg-[#0A0A0A]/60">
          <form
            onSubmit={handleRefineSubmit}
            className="flex flex-wrap items-center gap-3 px-5 py-3"
          >
            <input
              type="text"
              value={refineText}
              onChange={(e) => setRefineText(e.target.value)}
              placeholder="Refine prompt (e.g. 'Make deeper / AAA', 'Shorter', 'Add rollback netcode', 'Exclude TAA')..."
              className="min-w-[200px] flex-1 bg-transparent font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none"
            />
            {onForgeCorrection && (
              <button
                type="button"
                onClick={() => setCorrectionOpen((v) => !v)}
                className={`border px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
                  correctionOpen
                    ? "border-[#EBEBEB] bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                    : "border-[var(--line)] bg-[#161616] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                }`}
              >
                {correctionOpen ? "HIDE CORRECTION" : "FIX AI OUTPUT"}
              </button>
            )}
            <button
              type="submit"
              disabled={!refineText.trim() || isSynthesizing}
              className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] px-3 py-1.5 font-mono text-[10px] tracking-[0.12em] text-[#EBEBEB] uppercase transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-35"
            >
              <Send className="h-3 w-3" />
              <span>APPLY</span>
            </button>
          </form>

          {onForgeCorrection && correctionOpen && (
            <div className="space-y-2.5 border-t border-[var(--line)] bg-[#161616] px-5 py-3.5">
              <div className="flex flex-wrap items-center justify-between gap-2 font-mono text-[10px] tracking-[0.12em] text-[#EBEBEB] uppercase">
                <span>FOLLOW-UP CORRECTION MODE // PASTE WHAT THE AI GOT WRONG</span>
                <span className="text-[var(--ink-3)]">
                  LOCKS PRIOR INVARIANTS · GENERATES SURGICAL DELTA PROMPT
                </span>
              </div>
              <textarea
                rows={3}
                value={correctionText}
                onChange={(e) => setCorrectionText(e.target.value)}
                placeholder="Paste the error message, stack trace, wrong slide/design output, or broken behavior the AI produced..."
                className="w-full resize-y border border-[var(--line)] bg-[#0A0A0A] p-2.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
              />
              <div className="flex justify-end">
                <button
                  type="button"
                  disabled={!correctionText.trim() || isSynthesizing}
                  onClick={() => {
                    const clean = correctionText.trim();
                    if (!clean) return;
                    onForgeCorrection(clean);
                    setCorrectionText("");
                    setCorrectionOpen(false);
                  }}
                  className="bg-[#EBEBEB] px-4 py-1.5 font-mono text-[10.5px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-35"
                >
                  FORGE CORRECTION PROMPT -&gt;
                </button>
              </div>
            </div>
          )}
        </div>
      </div>

      {/* Collapsible Star-Ranked Applicable GitHub Skills */}
      {result.recommended_github_skills &&
        result.recommended_github_skills.length > 0 && (
          <div className="border border-[var(--line)] bg-[#161616]">
            <button
              type="button"
              onClick={() => setShowGithubSkills((v) => !v)}
              className="flex w-full items-center justify-between px-5 py-2.5 text-left font-mono text-[10.5px] tracking-[0.1em] text-[var(--ink-2)] uppercase transition-colors hover:text-[#EBEBEB]"
            >
              <span>
                GITHUB SKILLS ({result.recommended_github_skills.length})
              </span>
              {showGithubSkills ? (
                <ChevronUp className="h-3.5 w-3.5" />
              ) : (
                <ChevronDown className="h-3.5 w-3.5" />
              )}
            </button>
            {showGithubSkills && (
              <div className="divide-y divide-[var(--line)] border-t border-[var(--line)] bg-[#0A0A0A]">
                {result.recommended_github_skills.map((sk) => {
                  const starsText =
                    sk.stars >= 1000
                      ? `${(sk.stars / 1000).toFixed(1)}k ★`
                      : `${sk.stars} ★`;
                  return (
                    <div
                      key={`${sk.repo}:${sk.id}`}
                      className="flex flex-col gap-1.5 px-5 py-2.5 sm:flex-row sm:items-center sm:justify-between"
                    >
                      <div className="min-w-0 space-y-1">
                        <div className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
                          <span className="border border-[#EBEBEB] bg-[#EBEBEB] px-1.5 py-0.5 text-[9.5px] font-medium text-[#0A0A0A]">
                            {starsText}
                          </span>
                          <span className="font-medium text-[#EBEBEB]">
                            {sk.id}
                          </span>
                          <a
                            href={sk.url}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#161616] px-1.5 py-0.5 text-[9.5px] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                          >
                            <span>{sk.repo}</span>
                            <ExternalLink className="h-2.5 w-2.5" />
                          </a>
                        </div>
                        <p className="text-[11px] leading-snug text-[var(--ink-3)]">
                          {sk.reason}
                        </p>
                      </div>
                      <button
                        type="button"
                        onClick={async () => {
                          await copyToClipboard(sk.install_cmd);
                          setCopiedSkillId(`${sk.repo}:${sk.id}`);
                          setTimeout(() => setCopiedSkillId(null), 1600);
                        }}
                        className="shrink-0 inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#161616] px-2.5 py-1 font-mono text-[9.5px] tracking-[0.08em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                      >
                        {copiedSkillId === `${sk.repo}:${sk.id}` ? (
                          <>
                            <Check className="h-2.5 w-2.5" />
                            <span>COPIED</span>
                          </>
                        ) : (
                          <>
                            <Copy className="h-2.5 w-2.5" />
                            <span>INSTALL CMD</span>
                          </>
                        )}
                      </button>
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        )}

      {/* Collapsible Auto-Evaluated Cursor Plugins Skills Trace */}
      {result.skill_evaluations && result.skill_evaluations.length > 0 && (
        <div className="border border-[var(--line)] bg-[#161616]">
          <button
            type="button"
            onClick={() => setShowSkillEval((v) => !v)}
            className="flex w-full items-center justify-between px-5 py-3 text-left font-mono text-[11px] tracking-[0.1em] text-[var(--ink-2)] uppercase transition-colors hover:text-[#EBEBEB]"
          >
            <span>
              AUTO-EVALUATED SKILLS ·{" "}
              {result.skill_evaluations.filter((e) => e.applicable).length}/
              {result.skill_evaluations.length} APPLICABLE (CLICK TO INSPECT)
            </span>
            {showSkillEval ? (
              <ChevronUp className="h-3.5 w-3.5" />
            ) : (
              <ChevronDown className="h-3.5 w-3.5" />
            )}
          </button>

          {showSkillEval && (
            <div className="max-h-[340px] divide-y divide-[var(--line)] overflow-y-auto border-t border-[var(--line)] bg-[#0A0A0A]">
              {result.skill_evaluations.map((ev) => (
                <div
                  key={ev.skill_id}
                  className="flex flex-wrap items-center justify-between gap-2 px-5 py-2.5 text-xs"
                >
                  <div className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
                    <span
                      className={`border px-1.5 py-0.5 text-[9.5px] uppercase ${
                        ev.applicable
                          ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                          : "border-[var(--line)] bg-[#161616] text-[var(--ink-3)]"
                      }`}
                    >
                      {ev.applicable ? "APPLIED" : "SKIPPED"}
                    </span>
                    <span
                      className={
                        ev.applicable ? "text-[#EBEBEB]" : "text-[var(--ink-2)]"
                      }
                    >
                      /{ev.skill_id}
                    </span>
                    <span className="border border-[var(--line)] bg-[#161616] px-1.5 py-0.5 text-[9px] text-[var(--ink-3)] uppercase">
                      {ev.plugin}
                    </span>
                  </div>
                  <span
                    className={`font-mono text-[10.5px] ${
                      ev.applicable ? "text-[var(--ink-2)]" : "text-[var(--ink-3)]"
                    }`}
                  >
                    {ev.reason}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* Collapsible Live Web Research Sources */}
      {result.research && (
        <div className="border border-[var(--line)] bg-[#161616]">
          <button
            type="button"
            onClick={() => setShowResearch((v) => !v)}
            className="flex w-full items-center justify-between px-5 py-3 text-left font-mono text-[11px] tracking-[0.1em] text-[var(--ink-2)] uppercase transition-colors hover:text-[#EBEBEB]"
          >
            <span>
              LIVE WEB RESEARCH · {result.research.sources.length} SOURCES ·{" "}
              {result.research.techniques.length} TECHNIQUES
            </span>
            {showResearch ? (
              <ChevronUp className="h-3.5 w-3.5" />
            ) : (
              <ChevronDown className="h-3.5 w-3.5" />
            )}
          </button>

          {showResearch && (
            <div className="space-y-4 border-t border-[var(--line)] p-5 text-xs">
              {result.research.techniques.length > 0 && (
                <div>
                  <div className="mb-1.5 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
                    MINED TECHNIQUES
                  </div>
                  <ul className="space-y-1 text-[var(--ink-3)]">
                    {result.research.techniques.map((t, i) => (
                      <li key={i}>— {t}</li>
                    ))}
                  </ul>
                </div>
              )}

              {result.research.anti_patterns.length > 0 && (
                <div>
                  <div className="mb-1.5 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
                    PITFALLS AVOIDED
                  </div>
                  <ul className="space-y-1 text-[var(--ink-3)]">
                    {result.research.anti_patterns.map((ap, i) => (
                      <li key={i}>— {ap}</li>
                    ))}
                  </ul>
                </div>
              )}

              {result.research.sources.length > 0 && (
                <div className="grid gap-2 sm:grid-cols-2">
                  {result.research.sources.map((src, i) => (
                    <a
                      key={i}
                      href={src.url}
                      target="_blank"
                      rel="noreferrer"
                      className="group border border-[var(--line)] bg-[#0A0A0A] p-3 transition-colors hover:border-[var(--line-strong)]"
                    >
                      <div className="flex items-start justify-between gap-2 font-medium text-[#EBEBEB]">
                        <span className="line-clamp-1">{src.title}</span>
                        <ExternalLink className="h-3 w-3 shrink-0 text-[var(--ink-3)] group-hover:text-[#EBEBEB]" />
                      </div>
                      <p className="mt-1 line-clamp-2 text-[11px] text-[var(--ink-3)]">
                        {src.snippet}
                      </p>
                    </a>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </section>
  );
};
