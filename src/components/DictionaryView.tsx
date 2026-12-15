import React, { useEffect, useState } from "react";
import { Plus, Search, Trash2 } from "lucide-react";

import { api } from "../api";
import type { DictionaryMatch, EngineProfile, ShorthandEntry } from "../types";

interface DictionaryViewProps {
  currentTranscript: string;
  activeProfileId: string | null;
  activeProfile: EngineProfile | null;
  extraKeywords: string[];
  onAddKeywordToPrompt: (kw: string) => void;
}

export const DictionaryView: React.FC<DictionaryViewProps> = ({
  currentTranscript,
  activeProfileId,
  activeProfile,
  extraKeywords,
  onAddKeywordToPrompt,
}) => {
  const [query, setQuery] = useState("");
  const [entries, setEntries] = useState<DictionaryMatch[]>([]);
  const [liveMatches, setLiveMatches] = useState<DictionaryMatch[]>([]);
  const [shorthands, setShorthands] = useState<ShorthandEntry[]>([]);
  const [shTrigger, setShTrigger] = useState("");
  const [shExpansion, setShExpansion] = useState("");

  useEffect(() => {
    api.listShorthands().then(setShorthands).catch(() => {});
  }, []);

  useEffect(() => {
    api
      .searchDictionary(query, 150)
      .then(setEntries)
      .catch(() => {});
  }, [query]);

  useEffect(() => {
    if (!currentTranscript.trim()) {
      setLiveMatches([]);
      return;
    }
    api
      .lookupDictionaryMatches(currentTranscript, activeProfileId)
      .then(setLiveMatches)
      .catch(() => {});
  }, [currentTranscript, activeProfileId]);

  const handleAddShorthand = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!shTrigger.trim() || !shExpansion.trim()) return;
    const saved = await api.saveShorthand({
      id: `sh-${Date.now()}`,
      trigger: shTrigger.trim(),
      expansion: shExpansion.trim(),
      domain: "general",
    });
    setShorthands(saved);
    setShTrigger("");
    setShExpansion("");
  };

  const handleDeleteShorthand = async (id: string) => {
    const updated = await api.deleteShorthand(id);
    setShorthands(updated);
  };

  return (
    <div className="space-y-5">
      {/* Personal Spoken Shorthand Expansion Dictionary */}
      <div className="border border-[var(--line)] bg-[#161616] p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
              PERSONAL SHORTHAND TRIGGERS ({shorthands.length})
            </h2>
            <p className="mt-1 text-xs text-[var(--ink-3)]">
              Speak a custom trigger phrase (like &ldquo;my combat baseline&rdquo;)
              and PromptForge auto-expands it into your full engineering baseline.
            </p>
          </div>
        </div>

        <form onSubmit={handleAddShorthand} className="mt-3 grid gap-2 sm:grid-cols-12">
          <input
            type="text"
            value={shTrigger}
            onChange={(e) => setShTrigger(e.target.value)}
            placeholder="Spoken trigger (e.g. my shader baseline)"
            className="border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)] sm:col-span-4"
          />
          <input
            type="text"
            value={shExpansion}
            onChange={(e) => setShExpansion(e.target.value)}
            placeholder="Full technical expansion rule..."
            className="border border-[var(--line)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)] sm:col-span-6"
          />
          <button
            type="submit"
            disabled={!shTrigger.trim() || !shExpansion.trim()}
            className="inline-flex items-center justify-center gap-1 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-40 sm:col-span-2"
          >
            <Plus className="h-3 w-3" />
            <span>ADD RULE</span>
          </button>
        </form>

        {shorthands.length > 0 && (
          <div className="mt-3 divide-y divide-[var(--line)] border border-[var(--line)] bg-[#0A0A0A]">
            {shorthands.map((sh) => (
              <div
                key={sh.id}
                className="flex items-start justify-between gap-3 px-3.5 py-2.5 text-xs"
              >
                <div className="space-y-0.5">
                  <div className="font-mono text-[11px] text-[#EBEBEB]">
                    &ldquo;{sh.trigger}&rdquo;
                  </div>
                  <div className="text-[11px] text-[var(--ink-3)]">
                    → {sh.expansion}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => void handleDeleteShorthand(sh.id)}
                  title="Delete shorthand"
                  className="p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Auto-Learned Scanned Engine Symbols */}
      {activeProfile && activeProfile.symbols.length > 0 && (
        <div className="border border-[var(--line)] bg-[#161616] p-4">
          <div className="mb-2 flex items-center justify-between font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
            <span>
              AUTO-LEARNED SYMBOLS FROM &lsquo;{activeProfile.name}&rsquo;
            </span>
            <span>{activeProfile.symbols.length} SYMBOLS</span>
          </div>
          <div className="flex flex-wrap gap-1.5">
            {activeProfile.symbols.slice(0, 28).map((sym) => (
              <button
                key={sym}
                type="button"
                onClick={() => onAddKeywordToPrompt(sym)}
                title="Click to inject symbol into prompt"
                className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[11px] text-[var(--ink-2)] transition-colors hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
              >
                + {sym}
              </button>
            ))}
          </div>
        </div>
      )}

      <div className="border border-[var(--line)] bg-[#161616] p-5">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
              02 // CONTEXT-AWARE ENGINEERING DICTIONARY
            </h2>
            <p className="mt-1.5 text-xs text-[var(--ink-2)]">
              Full offline practitioner lexicon across lighting, combat,
              netcode, AI, engine systems, audio DSP, UI, and pstack debugging.
              Disambiguates spoken words and Whisper mishearings automatically.
            </p>
          </div>
          <span className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] tabular-nums tracking-[0.1em] text-[var(--ink-2)] uppercase">
            {entries.length} ENTRIES
          </span>
        </div>

        <div className="relative mt-4">
          <Search className="pointer-events-none absolute top-2.5 left-3 h-3.5 w-3.5 text-[var(--ink-3)]" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search full dictionary (global illumination, parry, behavior tree, lag, culling)..."
            className="w-full border border-[var(--line)] bg-[#0A0A0A] py-2 pr-3 pl-8 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
          />
        </div>
      </div>

      {liveMatches.length > 0 && (
        <div className="border border-[var(--line)] border-l-2 border-l-[#EBEBEB] bg-[#161616] p-4">
          <h3 className="mb-2.5 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-2)] uppercase">
            MATCHED FROM CURRENT SPOKEN PROMPT ({liveMatches.length})
          </h3>
          <div className="flex flex-wrap gap-1.5">
            {liveMatches.map((m) => (
              <span
                key={m.canonical}
                className="inline-flex items-center gap-1.5 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[11px] text-[#EBEBEB]"
              >
                <span>{m.canonical}</span>
                <span className="text-[10px] text-[var(--ink-3)]">
                  ← &ldquo;{m.spoken_token}&rdquo; ({m.match_kind})
                </span>
              </span>
            ))}
          </div>
        </div>
      )}

      <div className="grid gap-3 md:grid-cols-2">
        {entries.map((item) => {
          const alreadyAdded = extraKeywords.some(
            (k) => k.toLowerCase() === item.canonical.toLowerCase()
          );
          return (
            <div
              key={item.canonical}
              className="flex flex-col justify-between border border-[var(--line)] bg-[#161616] p-4"
            >
              <div className="space-y-2">
                <div className="flex items-start justify-between gap-2">
                  <h4 className="text-sm font-medium text-[#EBEBEB]">
                    {item.canonical}
                  </h4>
                  <span className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] text-[var(--ink-3)] uppercase">
                    {item.domain}
                  </span>
                </div>
                <p className="text-xs leading-relaxed text-[var(--ink-2)]">
                  {item.definition}
                </p>
                <p className="border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1.5 font-mono text-[11px] text-[var(--ink-2)]">
                  {item.prompt_phrase}
                </p>
              </div>

              <div className="mt-3 flex items-center justify-between border-t border-[var(--line)] pt-2.5 font-mono text-[10px]">
                <span className="text-[var(--ink-3)]">
                  CUE: &ldquo;{item.spoken_token}&rdquo;
                </span>
                <button
                  type="button"
                  disabled={alreadyAdded}
                  onClick={() => onAddKeywordToPrompt(item.canonical)}
                  className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-2.5 py-1 tracking-[0.08em] text-[#EBEBEB] uppercase transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-35"
                >
                  <Plus className="h-3 w-3" />
                  <span>{alreadyAdded ? "ADDED" : "ADD"}</span>
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};
