import React, { useState } from "react";
import { Check, ArrowRight } from "lucide-react";

import type { PrecisionReport, PrecisionSpan } from "../types";

interface PrecisionEditorProps {
  transcript: string;
  report: PrecisionReport | null;
  onReplaceSpan: (span: PrecisionSpan, replacement: string) => void;
}

export const PrecisionEditor: React.FC<PrecisionEditorProps> = ({
  transcript,
  report,
  onReplaceSpan,
}) => {
  const [selectedIdx, setSelectedIdx] = useState<number | null>(null);

  if (!transcript.trim() || !report) {
    return null;
  }

  const weakSpans = report.spans.filter((s) => s.kind === "weak");
  const selectedSpan =
    selectedIdx !== null && selectedIdx < report.spans.length
      ? report.spans[selectedIdx]
      : null;

  // Build segmented token line from UTF-16 indices returned by Rust
  const segments: React.ReactNode[] = [];
  let cursor = 0;
  report.spans.forEach((span, idx) => {
    if (span.start > cursor) {
      segments.push(
        <span key={`plain-${cursor}`}>{transcript.slice(cursor, span.start)}</span>
      );
    }
    const tokenText = transcript.slice(span.start, span.end);
    if (span.kind === "weak") {
      segments.push(
        <button
          key={`span-${idx}`}
          type="button"
          onClick={() =>
            setSelectedIdx((prev) => (prev === idx ? null : idx))
          }
          title={`${span.definition} (Click to upgrade)`}
          className={`inline cursor-pointer border-b border-dotted px-0.5 text-left transition-colors ${
            selectedIdx === idx
              ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
              : "border-[#EBEBEB]/60 text-[var(--ink-2)] hover:text-[#EBEBEB]"
          }`}
        >
          {tokenText}
        </button>
      );
    } else {
      segments.push(
        <span
          key={`span-${idx}`}
          title={span.definition}
          className={`border-b px-0.5 text-[#EBEBEB] ${
            span.kind === "symbol"
              ? "border-[#EBEBEB] font-mono text-[12px]"
              : "border-[var(--line-strong)]"
          }`}
        >
          {tokenText}
        </span>
      );
    }
    cursor = span.end;
  });
  if (cursor < transcript.length) {
    segments.push(<span key="plain-tail">{transcript.slice(cursor)}</span>);
  }

  return (
    <div className="border-t border-[var(--line)] bg-[#0A0A0A]/55">
      {/* Annotated Precision Strip + Inline Picker when spans exist */}
      {report.spans.length > 0 && (
        <div className="space-y-2.5 border-b border-[var(--line)] px-5 py-3">
          <div className="flex flex-wrap items-center justify-between gap-2 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-3)] uppercase">
            <span>
              PRECISION INSPECTOR ·{" "}
              {weakSpans.length > 0
                ? `${weakSpans.length} CLICK-TO-UPGRADE DOTTED WORDS`
                : "ALL DETECTED TERMS SHARP"}
            </span>
            <span>DOTTED = VAGUE · SOLID = TECHNICAL / SYMBOL</span>
          </div>

          <div className="text-[13px] leading-relaxed text-[var(--ink-2)]">
            {segments}
          </div>

          {selectedSpan && selectedSpan.alternatives.length > 0 && (
            <div className="border border-[#EBEBEB] bg-[#0A0A0A] p-3">
              <div className="mb-2 flex flex-wrap items-center justify-between gap-2 font-mono text-[10px] tracking-[0.1em] uppercase">
                <span className="text-[#EBEBEB]">
                  UPGRADE &ldquo;{selectedSpan.text}&rdquo; →
                </span>
                <span className="text-[var(--ink-3)]">
                  {selectedSpan.definition}
                </span>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {selectedSpan.alternatives.map((alt) => (
                  <button
                    key={alt}
                    type="button"
                    onClick={() => {
                      onReplaceSpan(selectedSpan, alt);
                      setSelectedIdx(null);
                    }}
                    className="inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-2.5 py-1 font-mono text-[11px] text-[#EBEBEB] transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                  >
                    <ArrowRight className="h-3 w-3" />
                    <span>{alt}</span>
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {/* Live Braun-Style Readout Telemetry Strip */}
      <div className="flex flex-wrap items-center justify-between gap-3 px-5 py-2 font-mono text-[10px] tracking-[0.14em] uppercase">
        <div className="flex flex-wrap items-center gap-4">
          <span className="tabular-nums text-[#EBEBEB]">
            SPECIFICITY {String(report.specificity_score).padStart(2, "0")}/100
          </span>
          <span className="tabular-nums text-[var(--ink-2)]">
            SLOP {report.slop_count}
          </span>
          <span className="inline-flex items-center gap-1 text-[#EBEBEB]">
            VERIFIABLE{" "}
            {report.verifiable ? (
              <Check className="inline h-3 w-3" />
            ) : (
              <span className="text-[var(--ink-3)]">—</span>
            )}
          </span>
        </div>

        <div className="h-1 w-28 bg-[#161616]">
          <div
            className="h-full bg-[#EBEBEB] transition-all duration-200"
            style={{ width: `${report.specificity_score}%` }}
          />
        </div>
      </div>
    </div>
  );
};
