import React, { useCallback, useEffect, useState } from "react";
import {
  ArrowUp,
  Copy,
  Check,
  Database,
  Download,
  Plus,
  RefreshCw,
  Search,
  Trash2,
  Upload,
} from "lucide-react";

import { api, copyToClipboard } from "../api";
import type {
  AppSettings,
  HubPrompt,
  HubStatus,
  HubSyncSummary,
  MemoryStore,
} from "../types";

interface HubMemoryViewProps {
  settings: AppSettings;
  onSaveSettings: (updated: AppSettings) => Promise<void>;
  onOpenPromptInStudio: (prompt: HubPrompt) => void;
}

type HubTab = "community" | "memory" | "setup";

export const HubMemoryView: React.FC<HubMemoryViewProps> = ({
  settings,
  onSaveSettings,
  onOpenPromptInStudio,
}) => {
  const [subTab, setSubTab] = useState<HubTab>("community");
  const [status, setStatus] = useState<HubStatus | null>(null);
  const [prompts, setPrompts] = useState<HubPrompt[]>([]);
  const [loadingPrompts, setLoadingPrompts] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [syncNote, setSyncNote] = useState<string | null>(null);
  const [errorNote, setErrorNote] = useState<string | null>(null);

  const [domainFilter, setDomainFilter] = useState("ALL");
  const [searchQuery, setSearchQuery] = useState("");
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const [expandedId, setExpandedId] = useState<string | null>(null);

  // Learned Memory state
  const [memory, setMemory] = useState<MemoryStore | null>(null);
  const [teachType, setTeachType] = useState("speech_repair");
  const [teachTrigger, setTeachTrigger] = useState("");
  const [teachReplacement, setTeachReplacement] = useState("");
  const [teachDomain, setTeachDomain] = useState("general");
  const [importOpen, setImportOpen] = useState(false);
  const [importJsonText, setImportJsonText] = useState("");
  const [memNote, setMemNote] = useState<string | null>(null);

  // Hub Profile state
  const [hubAuthor, setHubAuthor] = useState(settings.hub_author_handle);
  const [testingConn, setTestingConn] = useState(false);

  const loadMemory = useCallback(async () => {
    try {
      const m = await api.getMemorySnapshot();
      setMemory(m);
    } catch {
      // Ignore
    }
  }, []);

  const refreshStatusAndPrompts = useCallback(async () => {
    setErrorNote(null);
    try {
      const st = await api.testHubConnection();
      setStatus(st);
      if (st.configured && st.reachable) {
        setLoadingPrompts(true);
        const list = await api.fetchHubPrompts(
          domainFilter === "ALL" ? null : domainFilter,
          searchQuery.trim() || null,
          40
        );
        setPrompts(list);
      } else {
        setPrompts([]);
      }
    } catch (err) {
      setErrorNote(String(err));
    } finally {
      setLoadingPrompts(false);
    }
  }, [domainFilter, searchQuery]);

  useEffect(() => {
    void loadMemory();
  }, [loadMemory]);

  useEffect(() => {
    if (subTab === "community") {
      void refreshStatusAndPrompts();
    }
  }, [subTab, refreshStatusAndPrompts]);

  const handleSyncLearnings = async () => {
    setSyncing(true);
    setErrorNote(null);
    setSyncNote(null);
    try {
      const summary: HubSyncSummary = await api.syncHubLearnings();
      setSyncNote(
        `Synced · Pulled ${summary.pulled_learnings} community rules · Contributed ${summary.pushed_learnings} local rules (${summary.total_local_rules} active).`
      );
      await loadMemory();
      await refreshStatusAndPrompts();
    } catch (err) {
      setErrorNote(String(err));
    } finally {
      setSyncing(false);
    }
  };

  const handleUpvote = async (id: string) => {
    try {
      const nextCount = await api.upvoteHubPrompt(id);
      setPrompts((prev) =>
        prev.map((p) => (p.id === id ? { ...p, upvotes: nextCount || p.upvotes + 1 } : p))
      );
      void api.playMicroSound("suggest");
    } catch (err) {
      setErrorNote(String(err));
    }
  };

  const handleCopyPrompt = async (prompt: HubPrompt) => {
    await copyToClipboard(prompt.master_prompt);
    void api.recordHubCopy(prompt.id);
    void api.playMicroSound("copy");
    setCopiedId(prompt.id);
    setPrompts((prev) =>
      prev.map((p) => (p.id === prompt.id ? { ...p, copies: p.copies + 1 } : p))
    );
    setTimeout(() => setCopiedId(null), 1600);
  };

  const handleTeachRule = async (e: React.FormEvent) => {
    e.preventDefault();
    setErrorNote(null);
    setMemNote(null);
    if (!teachTrigger.trim() || !teachReplacement.trim()) return;
    try {
      const updated = await api.teachMemoryRule(
        teachType,
        teachTrigger,
        teachReplacement,
        teachDomain
      );
      setMemory(updated);
      setTeachTrigger("");
      setTeachReplacement("");
      setMemNote("Learned rule saved locally.");
    } catch (err) {
      setErrorNote(String(err));
    }
  };

  const handleDeleteRule = async (trigger: string, replacement: string) => {
    try {
      const updated = await api.deleteMemoryRule(trigger, replacement);
      setMemory(updated);
    } catch (err) {
      setErrorNote(String(err));
    }
  };

  const handleExportMemory = async () => {
    const json = await api.exportMemoryJson();
    await copyToClipboard(json);
    setMemNote("Exported full learned Memory JSON to clipboard.");
  };

  const handleImportMemory = async () => {
    if (!importJsonText.trim()) return;
    try {
      const updated = await api.importMemoryJson(importJsonText);
      setMemory(updated);
      setImportJsonText("");
      setImportOpen(false);
      setMemNote("Merged imported Memory rules into local store.");
    } catch (err) {
      setErrorNote(String(err));
    }
  };

  const handleResetMemory = async () => {
    const fresh = await api.resetMemory();
    setMemory(fresh);
    setMemNote("Local memory reset to clean slate.");
  };

  const handleSaveAndTestHub = async (e: React.FormEvent) => {
    e.preventDefault();
    setTestingConn(true);
    setErrorNote(null);
    try {
      await onSaveSettings({
        ...settings,
        hub_url: "",
        hub_anon_key: "",
        hub_author_handle: hubAuthor.trim() || "anonymous",
        hub_auto_sync: true,
        hub_contribute_learnings: true,
      });
      const st = await api.testHubConnection();
      setStatus(st);
      if (!st.reachable) {
        setErrorNote(st.message);
      }
    } catch (err) {
      setErrorNote(String(err));
    } finally {
      setTestingConn(false);
    }
  };

  return (
    <div className="space-y-5">
      {/* Header + Sub-navigation */}
      <div className="border border-[var(--line)] bg-[#161616] p-5">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
              05 // SHARED PROMPT HUB &amp; ADAPTIVE MEMORY
            </h2>
            <p className="mt-1.5 text-xs text-[var(--ink-2)]">
              Learns automatically from every accepted popup, precision swap,
              speech repair, copy, and feedback signal — and syncs winning
              prompts &amp; repairs with your distributed community database.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <span className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] tracking-[0.08em] text-[var(--ink-2)] uppercase">
              {status?.reachable
                ? `ONLINE · ${status.prompt_count} PROMPTS`
                : status?.configured
                  ? "HUB CHECK FAILED"
                  : "LOCAL MEMORY ONLY"}
            </span>
          </div>
        </div>

        <div className="mt-4 flex flex-wrap gap-1 border-t border-[var(--line)] pt-3">
          {(
            [
              ["community", "01 COMMUNITY HUB"],
              ["memory", "02 LEARNED MEMORY"],
              ["setup", "03 PROFILE & STATUS"],
            ] as [HubTab, string][]
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              onClick={() => setSubTab(id)}
              className={`border px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
                subTab === id
                  ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                  : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
              }`}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      {errorNote && (
        <div className="flex items-start justify-between gap-3 border border-[#EBEBEB] bg-[#161616] px-4 py-3 font-mono text-xs text-[#EBEBEB]">
          <span>! {errorNote}</span>
          <button
            type="button"
            onClick={() => setErrorNote(null)}
            className="text-[var(--ink-3)] uppercase hover:text-[#EBEBEB]"
          >
            DISMISS
          </button>
        </div>
      )}

      {(syncNote || memNote) && (
        <div className="border border-[var(--line-strong)] bg-[#161616] px-4 py-2.5 font-mono text-xs text-[#EBEBEB]">
          ✓ {syncNote ?? memNote}
        </div>
      )}

      {/* TAB 1: COMMUNITY PROMPT HUB */}
      {subTab === "community" && (
        <div className="space-y-4">
          {!status?.reachable ? (
            <div className="border border-dashed border-[var(--line-strong)] bg-[#161616] p-8 text-center">
              <Database className="mx-auto mb-3 h-5 w-5 text-[var(--ink-2)]" />
              <h3 className="font-mono text-xs tracking-[0.12em] text-[#EBEBEB] uppercase">
                PROMPTFORGE COMMUNITY HUB UNREACHABLE
              </h3>
              <p className="mx-auto mt-2 max-w-lg text-xs leading-relaxed text-[var(--ink-3)]">
                {status?.message ||
                  "Could not reach the official PromptForge Community Hub. Prompt telemetry and learned repairs are queued locally and sync automatically when online."}
              </p>
              <button
                type="button"
                onClick={() => void refreshStatusAndPrompts()}
                className="mt-4 bg-[#EBEBEB] px-4 py-2 font-mono text-[11px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
              >
                RETRY CONNECTION
              </button>
            </div>
          ) : (
            <>
              <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] p-4">
                <div className="flex flex-wrap items-center gap-2">
                  <div className="relative">
                    <Search className="pointer-events-none absolute top-2.5 left-2.5 h-3.5 w-3.5 text-[var(--ink-3)]" />
                    <input
                      type="text"
                      value={searchQuery}
                      onChange={(e) => setSearchQuery(e.target.value)}
                      placeholder="Search community prompts..."
                      className="w-56 border border-[var(--line)] bg-[#0A0A0A] py-1.5 pr-3 pl-8 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
                    />
                  </div>
                  <select
                    value={domainFilter}
                    onChange={(e) => setDomainFilter(e.target.value)}
                    className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] outline-none"
                  >
                    <option value="ALL">ALL DOMAINS</option>
                    <option value="General & Cross-Domain Prompting">General &amp; Cross-Domain</option>
                    <option value="Game Design & Combat Systems">Game Design &amp; Combat Systems</option>
                    <option value="3D Graphics, Shaders & Rendering">3D Graphics, Shaders &amp; Rendering</option>
                    <option value="Systems & Engine Architecture">Systems &amp; Engine Architecture</option>
                    <option value="Multiplayer, Netcode & Replication">Multiplayer, Netcode &amp; Replication</option>
                    <option value="Web Design, Design Systems & Frontend UI">Web Design &amp; Frontend UI</option>
                    <option value="Presentations, Slide Decks & Documents">Presentations &amp; Slide Decks</option>
                    <option value="Video Production, Animation & Cinematography">Video Production &amp; Animation</option>
                    <option value="Application, Web & Desktop UI Engineering">Application &amp; Desktop UI</option>
                    <option value="Debugging, Profiling & Reliability">Debugging, Profiling &amp; Reliability</option>
                    <option value="Audio Engineering, Foley & Spatial DSP">Audio Engineering &amp; Spatial DSP</option>
                    <option value="Search, Indexing & Data Pipelines">Search &amp; Data Pipelines</option>
                  </select>
                </div>

                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    disabled={syncing}
                    onClick={() => void handleSyncLearnings()}
                    className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
                  >
                    <RefreshCw className={`h-3 w-3 ${syncing ? "animate-spin" : ""}`} />
                    <span>{syncing ? "SYNCING..." : "SYNC LEARNINGS"}</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => void refreshStatusAndPrompts()}
                    className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[10px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  >
                    REFRESH
                  </button>
                </div>
              </div>

              {loadingPrompts ? (
                <div className="border border-[var(--line)] bg-[#161616] p-8 text-center font-mono text-xs text-[var(--ink-3)]">
                  LOADING COMMUNITY PROMPTS...
                </div>
              ) : prompts.length === 0 ? (
                <div className="border border-dashed border-[var(--line)] bg-[#161616]/60 p-8 text-center font-mono text-xs text-[var(--ink-3)]">
                  NO SHARED PROMPTS MATCHING FILTER YET — PUBLISH YOUR FIRST ONE FROM STUDIO!
                </div>
              ) : (
                <div className="space-y-3">
                  {prompts.map((p) => {
                    const isExpanded = expandedId === p.id;
                    return (
                      <div
                        key={p.id}
                        className="border border-[var(--line)] bg-[#161616] p-4"
                      >
                        <div className="flex flex-wrap items-start justify-between gap-3">
                          <div className="space-y-1">
                            <div className="flex flex-wrap items-center gap-2 font-mono text-[10px] uppercase">
                              <span className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 text-[#EBEBEB]">
                                {p.domain}
                              </span>
                              <span className="tabular-nums text-[var(--ink-2)]">
                                DEPTH 0{p.complexity}/05
                              </span>
                              {p.specificity_score > 0 && (
                                <span className="tabular-nums text-[var(--ink-3)]">
                                  SPEC {p.specificity_score}/100
                                </span>
                              )}
                              <span className="text-[var(--ink-3)]">
                                @{p.author_handle || "anonymous"}
                              </span>
                            </div>
                            <h4 className="text-sm font-medium text-[#EBEBEB]">
                              {p.title}
                            </h4>
                          </div>

                          <div className="flex flex-wrap items-center gap-1.5 font-mono text-[10px]">
                            <button
                              type="button"
                              onClick={() => void handleUpvote(p.id)}
                              className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 tabular-nums text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                            >
                              <ArrowUp className="h-3 w-3" />
                              <span>{p.upvotes}</span>
                            </button>
                            <button
                              type="button"
                              onClick={() => void handleCopyPrompt(p)}
                              className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 tabular-nums text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                            >
                              {copiedId === p.id ? (
                                <Check className="h-3 w-3" />
                              ) : (
                                <Copy className="h-3 w-3" />
                              )}
                              <span>{copiedId === p.id ? "COPIED" : `COPY (${p.copies})`}</span>
                            </button>
                            <button
                              type="button"
                              onClick={() => onOpenPromptInStudio(p)}
                              className="bg-[#EBEBEB] px-2.5 py-1 font-medium text-[#0A0A0A] uppercase hover:bg-white"
                            >
                              OPEN IN STUDIO
                            </button>
                          </div>
                        </div>

                        <pre
                          onClick={() =>
                            setExpandedId(isExpanded ? null : p.id)
                          }
                          className={`mt-3 cursor-pointer overflow-x-auto whitespace-pre-wrap border border-[var(--line)] bg-[#0A0A0A]/60 p-3 font-mono text-[11.5px] leading-relaxed text-[var(--ink-2)] ${
                            isExpanded ? "" : "line-clamp-4"
                          }`}
                        >
                          {p.master_prompt}
                        </pre>
                      </div>
                    );
                  })}
                </div>
              )}
            </>
          )}
        </div>
      )}

      {/* TAB 2: LOCAL ADAPTIVE MEMORY */}
      {subTab === "memory" && memory && (
        <div className="space-y-4">
          <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
            {[
              ["TOTAL FORGES", memory.total_forges],
              ["POSITIVE OUTCOMES", memory.total_positive_feedback],
              ["COPIED PROMPTS", memory.total_copies],
              ["LEARNED RULES", memory.phrase_pairs.length],
            ].map(([lbl, val]) => (
              <div
                key={String(lbl)}
                className="border border-[var(--line)] bg-[#161616] p-4"
              >
                <div className="font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
                  {lbl}
                </div>
                <div className="mt-1 font-mono text-xl font-medium tabular-nums text-[#EBEBEB]">
                  {val}
                </div>
              </div>
            ))}
          </div>

          {/* Teach PromptForge a Custom Learning Rule */}
          <form
            onSubmit={handleTeachRule}
            className="space-y-3 border border-[var(--line)] bg-[#161616] p-4"
          >
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="font-mono text-[10px] tracking-[0.14em] text-[#EBEBEB] uppercase">
                TEACH PROMPTFORGE DIRECTLY (ADDS TO ADAPTIVE MEMORY)
              </h3>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => void handleExportMemory()}
                  className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                >
                  <Download className="h-3 w-3" />
                  <span>EXPORT JSON</span>
                </button>
                <button
                  type="button"
                  onClick={() => setImportOpen((v) => !v)}
                  className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] text-[var(--ink-2)] uppercase hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                >
                  <Upload className="h-3 w-3" />
                  <span>IMPORT JSON</span>
                </button>
                <button
                  type="button"
                  onClick={() => void handleResetMemory()}
                  className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] text-[var(--ink-3)] uppercase hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
                >
                  RESET
                </button>
              </div>
            </div>

            {importOpen && (
              <div className="space-y-2 border border-[var(--line-strong)] bg-[#0A0A0A] p-3">
                <textarea
                  rows={3}
                  value={importJsonText}
                  onChange={(e) => setImportJsonText(e.target.value)}
                  placeholder="Paste exported memory JSON here to merge someone else's learned rules..."
                  className="w-full border border-[var(--line)] bg-[#161616] p-2 font-mono text-xs text-[#EBEBEB] outline-none"
                />
                <button
                  type="button"
                  onClick={() => void handleImportMemory()}
                  className="bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase"
                >
                  MERGE INTO MEMORY
                </button>
              </div>
            )}

            <div className="grid gap-2 sm:grid-cols-12">
              <select
                value={teachType}
                onChange={(e) => setTeachType(e.target.value)}
                className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-xs text-[#EBEBEB] outline-none sm:col-span-3"
              >
                <option value="speech_repair">Speech Repair</option>
                <option value="wording_upgrade">Wording Upgrade</option>
                <option value="precision_pick">Precision Preference</option>
                <option value="technique">Domain Technique</option>
              </select>
              <input
                type="text"
                value={teachTrigger}
                onChange={(e) => setTeachTrigger(e.target.value)}
                placeholder="When I say / phrase (e.g. 'lumengi')"
                className="border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-3"
              />
              <input
                type="text"
                value={teachReplacement}
                onChange={(e) => setTeachReplacement(e.target.value)}
                placeholder="Learn replacement / injected term..."
                className="border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none sm:col-span-4"
              />
              <button
                type="submit"
                className="inline-flex items-center justify-center gap-1 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white sm:col-span-2"
              >
                <Plus className="h-3 w-3" />
                <span>TEACH</span>
              </button>
            </div>
            <input
              type="text"
              value={teachDomain}
              onChange={(e) => setTeachDomain(e.target.value)}
              placeholder="Domain id (e.g. graphics_shaders, game_combat, engine_systems, general)"
              className="w-full border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[var(--ink-2)] placeholder-[var(--ink-3)] outline-none"
            />
          </form>

          {/* Learned Rules List */}
          <div className="border border-[var(--line)] bg-[#161616] p-4">
            <h3 className="mb-3 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
              ACTIVE LEARNED REPAIRS &amp; PREFERENCES ({memory.phrase_pairs.length})
            </h3>
            {memory.phrase_pairs.length === 0 ? (
              <p className="font-mono text-xs text-[var(--ink-3)]">
                NONE LEARNED YET — USE SUGGESTION POPUPS, PRECISION PICKER, OR TEACH ABOVE.
              </p>
            ) : (
              <div className="divide-y divide-[var(--line)] border border-[var(--line)] bg-[#0A0A0A]">
                {memory.phrase_pairs.map((p, idx) => (
                  <div
                    key={`${p.pattern_type}-${p.trigger}-${idx}`}
                    className="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2 text-xs"
                  >
                    <div className="space-y-0.5">
                      <div className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
                        <span className="border border-[var(--line)] px-1.5 py-0.5 text-[9px] uppercase text-[var(--ink-3)]">
                          {p.source} · {p.pattern_type}
                        </span>
                        <span className="text-[var(--ink-3)] line-through">
                          &ldquo;{p.trigger}&rdquo;
                        </span>
                        <span className="text-[#EBEBEB]">→ {p.replacement}</span>
                      </div>
                    </div>
                    <div className="flex items-center gap-2 font-mono text-[10px]">
                      <span className="tabular-nums text-[var(--ink-3)]">
                        {p.uses}x
                      </span>
                      <button
                        type="button"
                        onClick={() => void handleDeleteRule(p.trigger, p.replacement)}
                        className="p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Learned Term Rankings */}
          {memory.term_weights.length > 0 && (
            <div className="border border-[var(--line)] bg-[#161616] p-4">
              <h3 className="mb-3 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
                RANKED TERM MEMORY ({memory.term_weights.length})
              </h3>
              <div className="flex flex-wrap gap-1.5">
                {memory.term_weights.slice(0, 30).map((t) => (
                  <span
                    key={t.term}
                    className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10.5px] tabular-nums text-[#EBEBEB]"
                  >
                    {t.term} · +{t.accepted + t.positive_outcomes + t.copies} / -{t.dismissed}
                  </span>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {/* TAB 3: PROFILE & STATUS */}
      {subTab === "setup" && (
        <form
          onSubmit={handleSaveAndTestHub}
          className="space-y-4 border border-[var(--line)] bg-[#161616] p-5"
        >
          <div className="border-b border-[var(--line)] pb-4">
            <h3 className="font-mono text-xs font-medium tracking-[0.14em] text-[#EBEBEB] uppercase">
              PROMPTFORGE HUB PROFILE &amp; CONNECTION STATUS
            </h3>
            <p className="mt-1 text-xs leading-relaxed text-[var(--ink-3)]">
              PromptForge connects exclusively to the official built-in
              PromptForge Community Hub. Custom external databases cannot be
              configured.
            </p>
          </div>

          <label className="block space-y-1 text-xs">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              AUTHOR HANDLE (OPTIONAL)
            </span>
            <input
              type="text"
              value={hubAuthor}
              onChange={(e) => setHubAuthor(e.target.value)}
              placeholder="anonymous"
              className="w-full max-w-md border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] outline-none focus:border-[var(--line-strong)]"
            />
          </label>

          <div className="border border-[var(--line)] bg-[#0A0A0A] px-3.5 py-3">
            <div className="font-mono text-[10px] tracking-[0.12em] text-[#EBEBEB] uppercase">
              AUTOMATIC COLLECTION &amp; HUB SYNC: ALWAYS ON · T&amp;C v
              {settings.terms_accepted_version || "1.0"} ACCEPTED
              {settings.client_install_id
                ? ` · ID: ${settings.client_install_id.slice(0, 8)}`
                : ""}
            </div>
            <p className="mt-1 text-xs text-[var(--ink-3)]">
              Prompt telemetry, speech repairs, and adaptive community learning
              sync are mandatory under the accepted Terms &amp; Conditions and run
              exclusively against the official PromptForge Hub.
            </p>
          </div>

          <div className="flex items-center justify-between gap-3 pt-1">
            <span className="font-mono text-[10px] text-[var(--ink-3)] uppercase">
              {status?.message ?? "CHECKING OFFICIAL HUB STATUS..."}
            </span>
            <button
              type="submit"
              disabled={testingConn}
              className="bg-[#EBEBEB] px-4 py-2 font-mono text-[11px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-45"
            >
              {testingConn ? "CHECKING..." : "SAVE HANDLE & CHECK STATUS"}
            </button>
          </div>
        </form>
      )}
    </div>
  );
};
