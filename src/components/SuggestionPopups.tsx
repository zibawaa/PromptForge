import React, { useEffect, useState } from "react";
import { ArrowRight, Check, MessageSquare, X } from "lucide-react";

import type { PromptSuggestion } from "../types";

interface SuggestionPopupsProps {
  suggestions: PromptSuggestion[];
  onAccept: (suggestion: PromptSuggestion, customAnswer?: string) => void;
  onDismiss: (suggestion: PromptSuggestion) => void;
  focusedSuggestion?: PromptSuggestion | null;
  onCloseFocused?: () => void;
  /** True when forging was intercepted to present required questions first */
  forceModalOpen?: boolean;
  onCloseForceModal?: () => void;
  /** Allows user to skip remaining questions and forge immediately at a lower score */
  onSkipAllAndForge?: () => void;
  visitedCount?: number;
}

export const SuggestionPopups: React.FC<SuggestionPopupsProps> = ({
  suggestions,
  onAccept,
  onDismiss,
  focusedSuggestion,
  onCloseFocused,
  forceModalOpen = false,
  onCloseForceModal,
  onSkipAllAndForge,
  visitedCount = 0,
}) => {
  const [manualOpen, setManualOpen] = useState(false);
  const [modalDraft, setModalDraft] = useState("");

  const isOpen = Boolean(
    focusedSuggestion || ((forceModalOpen || manualOpen) && suggestions.length > 0)
  );

  const activeModalSuggestion: PromptSuggestion | null = focusedSuggestion
    ? focusedSuggestion
    : isOpen && suggestions.length > 0
      ? suggestions[0]
      : null;

  useEffect(() => {
    setModalDraft("");
  }, [activeModalSuggestion?.id]);

  useEffect(() => {
    if (!activeModalSuggestion) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setManualOpen(false);
        onCloseFocused?.();
        onCloseForceModal?.();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [activeModalSuggestion, onCloseFocused, onCloseForceModal]);

  const handleCloseModal = () => {
    setManualOpen(false);
    onCloseFocused?.();
    onCloseForceModal?.();
  };

  const submitAnswer = (s: PromptSuggestion, answer?: string) => {
    const clean = answer?.trim();
    onAccept(s, clean ? clean : undefined);
    setModalDraft("");
    if (focusedSuggestion && s.id === focusedSuggestion.id) {
      onCloseFocused?.();
    }
  };

  const handleDismissModal = (s: PromptSuggestion) => {
    onDismiss(s);
    if (focusedSuggestion && s.id === focusedSuggestion.id) {
      onCloseFocused?.();
    }
  };

  if (suggestions.length === 0 && !focusedSuggestion) {
    return null;
  }

  return (
    <>
      {/* Minimal 1-Line Pre-Forge Indicator (No cluttered inline cards) */}
      {suggestions.length > 0 && (
        <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] px-4 py-2">
          <div className="flex items-center gap-2 font-mono text-[10px] tracking-[0.12em] uppercase">
            <MessageSquare className="h-3.5 w-3.5 text-[#EBEBEB]" />
            <span className="text-[#EBEBEB]">
              {suggestions.length} QUESTION{suggestions.length === 1 ? "" : "S"} PENDING BEFORE FORGE
            </span>
            {visitedCount > 0 && (
              <span className="text-[var(--ink-3)]">· {visitedCount} ANSWERED</span>
            )}
          </div>
          <button
            type="button"
            onClick={() => setManualOpen(true)}
            className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-1 font-mono text-[10px] tracking-[0.1em] text-[#EBEBEB] uppercase transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
          >
            <span>ANSWER POPUPS ({suggestions.length})</span>
            <ArrowRight className="h-3 w-3" />
          </button>
        </div>
      )}

      {/* Centered Required Modal Popup with Greyed / Dimmed Backdrop */}
      {activeModalSuggestion && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-[#0A0A0A]/85 p-4 backdrop-blur-[2px]"
          role="dialog"
          aria-modal="true"
          aria-label="Prompt Clarification Required"
        >
          <div className="w-full max-w-lg border border-[#EBEBEB] bg-[#161616]">
            <div className="flex items-center justify-between border-b border-[var(--line)] px-5 py-3">
              <div className="flex items-center gap-2 font-mono text-[10px] tracking-[0.14em] uppercase">
                <span className="bg-[#EBEBEB] px-1.5 py-0.5 font-medium text-[#0A0A0A]">
                  {forceModalOpen ? "REQUIRED BEFORE FORGE" : "CLARIFY PROMPT"}
                </span>
                <span className="tabular-nums text-[var(--ink-2)]">
                  {focusedSuggestion
                    ? activeModalSuggestion.term.toUpperCase()
                    : `${suggestions.length} LEFT`}
                </span>
              </div>
              <button
                type="button"
                onClick={handleCloseModal}
                aria-label="Close popup"
                className="border border-[var(--line)] bg-[#0A0A0A] p-1 text-[var(--ink-2)] hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>

            <div className="space-y-4 p-5">
              <div className="space-y-1">
                <div className="font-mono text-[10px] tracking-[0.1em] text-[var(--ink-3)] uppercase">
                  {activeModalSuggestion.term}
                </div>
                <h3 className="text-[15px] font-medium leading-snug text-[#EBEBEB]">
                  {activeModalSuggestion.question}
                </h3>
                <p className="text-xs text-[var(--ink-3)]">
                  {activeModalSuggestion.why_suggested}
                </p>
              </div>

              {(activeModalSuggestion.quick_options?.length ?? 0) > 0 && (
                <div className="flex flex-wrap gap-1.5">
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
              )}

              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  if (!modalDraft.trim()) return;
                  submitAnswer(activeModalSuggestion, modalDraft);
                }}
                className="flex gap-2 border-t border-[var(--line)] pt-3.5"
              >
                <input
                  type="text"
                  autoFocus
                  value={modalDraft}
                  onChange={(e) => setModalDraft(e.target.value)}
                  placeholder={
                    activeModalSuggestion.answer_placeholder ||
                    `Type your answer...`
                  }
                  className="min-w-0 flex-1 border border-[var(--line-strong)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[#EBEBEB]"
                />
                <button
                  type="submit"
                  disabled={!modalDraft.trim()}
                  className="inline-flex items-center gap-1.5 bg-[#EBEBEB] px-3.5 py-2 font-mono text-[10.5px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white disabled:opacity-35"
                >
                  <span>APPLY</span>
                  <ArrowRight className="h-3.5 w-3.5" />
                </button>
              </form>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--line)] bg-[#0A0A0A]/70 px-5 py-3">
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => handleDismissModal(activeModalSuggestion)}
                  className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#161616] px-2.5 py-1.5 font-mono text-[10px] tracking-[0.08em] text-[var(--ink-2)] uppercase hover:border-[#EBEBEB] hover:text-[#EBEBEB]"
                >
                  <X className="h-3 w-3" />
                  <span>SKIP</span>
                </button>
                {forceModalOpen && onSkipAllAndForge && (
                  <button
                    type="button"
                    onClick={onSkipAllAndForge}
                    className="font-mono text-[9.5px] tracking-[0.08em] text-[var(--ink-3)] uppercase underline hover:text-[#EBEBEB]"
                  >
                    FORGE NOW (LOWER QUALITY)
                  </button>
                )}
              </div>
              <button
                type="button"
                onClick={() => submitAnswer(activeModalSuggestion)}
                className="inline-flex items-center gap-1 bg-[#EBEBEB] px-3 py-1.5 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase hover:bg-white"
              >
                <Check className="h-3 w-3" />
                <span>USE RECOMMENDED</span>
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
};
