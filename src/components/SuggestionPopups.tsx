import React from "react";
import { Check, X } from "lucide-react";

import type { PromptSuggestion } from "../types";

interface SuggestionPopupsProps {
  suggestions: PromptSuggestion[];
  onAccept: (suggestion: PromptSuggestion) => void;
  onDismiss: (suggestion: PromptSuggestion) => void;
}

export const SuggestionPopups: React.FC<SuggestionPopupsProps> = ({
  suggestions,
  onAccept,
  onDismiss,
}) => {
  if (suggestions.length === 0) {
    return null;
  }

  const visible = suggestions.slice(0, 2);

  return (
    <div className="grid gap-3 md:grid-cols-2">
      {visible.map((s) => (
        <div
          key={s.id}
          className="flex flex-col justify-between border border-[var(--line)] border-l-2 border-l-[#EBEBEB] bg-[#161616] p-4"
        >
          <div className="space-y-1.5">
            <div className="flex items-center justify-between gap-2 font-mono text-[10px] tracking-[0.12em] uppercase">
              <span className="text-[var(--ink-2)]">
                {s.category === "clarify" ? "DID YOU MEAN" : "SUGGESTION"} //{" "}
                <span className="text-[#EBEBEB]">{s.term}</span>
              </span>
            </div>

            <p className="text-[13px] font-medium leading-snug text-[#EBEBEB]">
              {s.question}
            </p>
            <p className="text-[11px] leading-relaxed text-[var(--ink-3)]">
              {s.why_suggested}
            </p>
          </div>

          <div className="mt-3 flex items-center justify-end gap-2 border-t border-[var(--line)] pt-2.5">
            <button
              type="button"
              onClick={() => onDismiss(s)}
              className="inline-flex items-center gap-1 border border-[var(--line)] px-2.5 py-1 font-mono text-[10px] tracking-[0.1em] text-[var(--ink-2)] uppercase transition-colors hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
            >
              <X className="h-3 w-3" />
              <span>NOT THIS</span>
            </button>
            <button
              type="button"
              onClick={() => onAccept(s)}
              className="inline-flex items-center gap-1 bg-[#EBEBEB] px-3 py-1 font-mono text-[10px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase transition-colors hover:bg-white"
            >
              <Check className="h-3 w-3" />
              <span>YES, ADD</span>
            </button>
          </div>
        </div>
      ))}
    </div>
  );
};
