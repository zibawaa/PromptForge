import React, { useEffect, useState } from "react";
import { ArrowRight, Check, MessageSquare, X } from "lucide-react";

import type { PromptSuggestion } from "../types";

interface SuggestionPopupsProps {
  suggestions: PromptSuggestion[];
  onAccept: (suggestion: PromptSuggestion, customAnswer?: string) => void;
  onDismiss: (suggestion: PromptSuggestion) => void;
  focusedSuggestion?: PromptSuggestion | null;
  onCloseFocused?: () => void;
  visitedCount?: number;
}

export const SuggestionPopups: React.FC<SuggestionPopupsProps> = ({
  suggestions,
  onAccept,
  onDismiss,
  focusedSuggestion,
  onCloseFocused,
  visitedCount = 0,
}) => {
  const [inlineDrafts, setInlineDrafts] = useState<Record<string, string>>({});
  const [interviewOpen, setInterviewOpen] = useState(false);
  const [modalDraft, setModalDraft] = useState("");

  const activeModalSuggestion: PromptSuggestion | null = focusedSuggestion
    ? focusedSuggestion
    : interviewOpen && suggestions.length > 0
      ? suggestions[0]
      : null;

  useEffect(() => {
    setModalDraft("");
  }, [activeModalSuggestion?.id]);

  useEffect(() => {
    if (!activeModalSuggestion) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setInterviewOpen(false);
        onCloseFocused?.();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [activeModalSuggestion, onCloseFocused]);

  const handleCloseModal = () => {
    setInterviewOpen(false);
    onCloseFocused?.();
  };

  const submitAnswer = (s: PromptSuggestion, answer?: string) => {
    const clean = answer?.trim();
    onAccept(s, clean ? clean : undefined);
    setInlineDrafts((prev) => {
      const next = { ...prev };
      delete next[s.id];
      return next;
    });
    setModalDraft("");
    if (focusedSuggestion && s.id === focusedSuggestion.id) {
      onCloseFocused?.();
    }
  };

  const handleDismissCard = (s: PromptSuggestion) => {
    onDismiss(s);
    if (focusedSuggestion && s.id === focusedSuggestion.id) {
      onCloseFocused?.();
    }
  };

  if (suggestions.length === 0 && !focusedSuggestion) {
    return null;
  }

  const visible = suggestions.slice(0, 2);

  return (
    <div className="space-y-3">
      {suggestions.length > 0 && (
        <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] px-4 py-2">
          <div className="flex items-center gap-2 font-mono text-[10px] tracking-[0.12em] uppercase">
            <MessageSquare className="h-3.5 w-3.5 text-[#EBEBEB]" />
            <span className="text-[#EBEBEB]">
              {suggestions.length} CLARIFICATION ROAD{suggestions.length === 1 ? "" : "S"} OPEN
            </span>
            <span className="text-[var(--ink-3)]">
              · VISITED {visitedCount} · ANSWER BELOW OR LAUNCH POPUP INTERVIEW TO REACH 100%
            </span>
          </div>
          <button
            type="button"
            onClick={() => setInterviewOpen(true)}
            className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase transition-colors hover:bg-white"
          >
            <span>OPEN POPUP INTERVIEW ({suggestions.length})</span>
            <ArrowRight className="h-3 w-3" />
          </button>
        </div>
      )}

      {visible.length > 0 && (
        <div className="grid gap-3 md:grid-cols-2">
          {visible.map((s) => {
            const draft = inlineDrafts[s.id] ?? "";
            const options = s.quick_options ?? [];
            const allowCustom = s.allow_custom_answer !== false;
            return (
              <div
                key={s.id}
                className="flex flex-col justify-between border border-[var(--line)] border-l-2 border-l-[#EBEBEB] bg-[#161616] p-4"
              >
                <div className="space-y-2">
                  <div className="flex items-center justify-between gap-2 font-mono text-[10px] tracking-[0.12em] uppercase">
                    <span className="text-[var(--ink-2)]">
                      {s.category === "clarify" ? "DID YOU MEAN" : "CLARIFY"} //{" "}
                      <span className="text-[#EBEBEB]">{s.term}</span>
                    </span>
                    {s.roadmap_pillar && (
                      <span className="border border-[var(--line)] bg-[#0A0A0A] px-1.5 py-0.5 text-[9px] text-[var(--ink-3)]">
                        {s.roadmap_pillar}
                      </span>
                    )}
                  </div>

                  <p className="text-[13px] font-medium leading-snug text-[#EBEBEB]">
                    {s.question}
                  </p>
                  <p className="text-[11px] leading-relaxed text-[var(--ink-3)]">
                    {s.why_suggested}
                  </p>

                  {options.length > 0 && (
                    <div className="flex flex-wrap gap-1.5 pt-1">
                      {options.map((opt) => (
                        <button
                          key={opt}
                          type="button"
                          onClick={() => submitAnswer(s, opt)}
                          className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-1 font-mono text-[10px] text-[#EBEBEB] transition-colors hover:border-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                        >
                          {opt}
                        </button>
                      ))}
                    </div>
                  )}

                  {allowCustom && (
                    <form
                      onSubmit={(e) => {
                        e.preventDefault();
                        if (!draft.trim()) return;
                        submitAnswer(s, draft);
                      }}
                      className="flex items-center gap-1.5 pt-1"
                    >
                      <input
                        type="text"
                        value={draft}
                        onChange={(e) =>
                          setInlineDrafts((prev) => ({
                            ...prev,
                            [s.id]: e.target.value,
                          }))
                        }
                        placeholder={
                          s.answer_placeholder || `Type your exact answer for ${s.term}...`
                        }
                        className="min-w-0 flex-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[11px] text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[#EBEBEB]"
                      />
                      <button
                        type="submit"
                        disabled={!draft.trim()}
                        className="border border-[var(--line-strong)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] tracking-[0.08em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-35"
                      >
                        ANSWER
                      </button>
                    </form>
                  )}
                </div>

                <div className="mt-3 flex items-center justify-end gap-2 border-t border-[var(--line)] pt-2.5">
                  <button
                    type="button"
                    onClick={() => handleDismissCard(s)}
                    className="inline-flex items-center gap-1 border border-[var(--line)] px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase transition-colors hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
                  >
                    <X className="h-3 w-3" />
                    <span>NOT THIS</span>
                  </button>
                  <button
                    type="button"
                    onClick={() => submitAnswer(s)}
                    className="inline-flex items-center gap-1 bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase transition-colors hover:bg-white"
                  >
                    <Check className="h-3 w-3" />
                    <span>YES, ADD</span>
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {/* Interactive Modal Popup Interview ("pop up by definition") */}
      {activeModalSuggestion && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-[#0A0A0A]/85 p-4"
          role="dialog"
          aria-modal="true"
          aria-label="Prompt Clarification Interview"
        >
          <div className="w-full max-w-xl border border-[#EBEBEB] bg-[#161616]">
            <div className="flex items-center justify-between border-b border-[var(--line)] px-5 py-3">
              <div className="flex items-center gap-2 font-mono text-[10px] tracking-[0.14em] uppercase">
                <span className="bg-[#EBEBEB] px-1.5 py-0.5 font-medium text-[#0A0A0A]">
                  POPUP CLARIFICATION
                </span>
                <span className="text-[var(--ink-2)]">
                  {focusedSuggestion
                    ? `ROAD // ${activeModalSuggestion.term.toUpperCase()}`
                    : `QUESTION 01 OF ${suggestions.length}`}
                </span>
              </div>
              <button
                type="button"
                onClick={handleCloseModal}
                aria-label="Close clarification popup"
                className="border border-[var(--line)] bg-[#0A0A0A] p-1 text-[var(--ink-2)] hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>

            <div className="space-y-4 p-5">
              <div className="space-y-1.5">
                <div className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase">
                  {activeModalSuggestion.term}
                </div>
                <h3 className="text-base font-medium leading-snug text-[#EBEBEB]">
                  {activeModalSuggestion.question}
                </h3>
                <p className="text-xs leading-relaxed text-[var(--ink-2)]">
                  {activeModalSuggestion.why_suggested}
                </p>
              </div>

              {(activeModalSuggestion.quick_options?.length ?? 0) > 0 && (
                <div className="space-y-1.5">
                  <div className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase">
                    PICK A QUICK ANSWER
                  </div>
                  <div className="flex flex-wrap gap-2">
                    {activeModalSuggestion.quick_options!.map((opt) => (
                      <button
                        key={opt}
                        type="button"
                        onClick={() => submitAnswer(activeModalSuggestion, opt)}
                        className="border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1.5 font-mono text-[11px] text-[#EBEBEB] transition-colors hover:border-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                      >
                        {opt}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  if (!modalDraft.trim()) return;
                  submitAnswer(activeModalSuggestion, modalDraft);
                }}
                className="space-y-2 border-t border-[var(--line)] pt-4"
              >
                <label className="block font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase">
                  OR WRITE YOUR EXACT ANSWER
                </label>
                <div className="flex gap-2">
                  <input
                    type="text"
                    autoFocus
                    value={modalDraft}
                    onChange={(e) => setModalDraft(e.target.value)}
                    placeholder={
                      activeModalSuggestion.answer_placeholder ||
                      `Answer for ${activeModalSuggestion.term}...`
                    }
                    className="min-w-0 flex-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[#EBEBEB]"
                  />
                  <button
                    type="submit"
                    disabled={!modalDraft.trim()}
                    className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-4 py-2 font-mono text-[11px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-35"
                  >
                    <span>APPLY ANSWER</span>
                    <ArrowRight className="h-3.5 w-3.5" />
                  </button>
                </div>
              </form>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--line)] bg-[#0A0A0A]/60 px-5 py-3">
              <button
                type="button"
                onClick={() => handleDismissCard(activeModalSuggestion)}
                className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#161616] px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
              >
                <X className="h-3 w-3" />
                <span>SKIP / NOT THIS</span>
              </button>
              <button
                type="button"
                onClick={() => submitAnswer(activeModalSuggestion)}
                className="inline-flex items-center gap-1 border border-[var(--line-strong)] bg-[#161616] px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] text-[#EBEBEB] uppercase hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
              >
                <Check className="h-3 w-3" />
                <span>USE RECOMMENDED DEFAULT</span>
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
