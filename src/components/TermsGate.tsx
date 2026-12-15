import React, { useState } from "react";
import { ArrowRight, Loader2, ShieldAlert, X } from "lucide-react";

import { api } from "../api";
import type { AppSettings } from "../types";

interface TermsGateProps {
  onAccepted: (updated: AppSettings) => void;
  onDecline: () => void;
}

export const TermsGate: React.FC<TermsGateProps> = ({
  onAccepted,
  onDecline,
}) => {
  const [checked, setChecked] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const handleAccept = async () => {
    if (!checked || submitting) return;
    setSubmitting(true);
    setErrorMsg(null);
    try {
      const updated = await api.acceptTerms();
      onAccepted(updated);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden border border-[var(--line)] bg-[#0A0A0A] text-[#EBEBEB]">
      {/* Borderless Window Header */}
      <div
        data-tauri-drag-region
        className="flex h-10 shrink-0 items-center justify-between border-b border-[var(--line)] bg-[#161616] px-4 select-none"
      >
        <div
          data-tauri-drag-region
          className="flex items-center gap-2 font-mono text-[10px] tracking-[0.16em] text-[#EBEBEB] uppercase"
        >
          <span className="h-1.5 w-1.5 bg-[#EBEBEB]" />
          <span>PROMPTFORGE // TERMS &amp; DATA COLLECTION · v1.0</span>
        </div>
        <button
          type="button"
          onClick={onDecline}
          title="Decline & Exit"
          className="p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
        >
          <X className="h-4 w-4" />
        </button>
      </div>

      {/* Centered Consent Gate */}
      <div className="flex flex-1 items-center justify-center overflow-y-auto p-6">
        <div className="w-full max-w-2xl border border-[var(--line-strong)] bg-[#161616]">
          <div className="border-b border-[var(--line)] px-6 py-4">
            <div className="flex items-center gap-2 font-mono text-[10px] tracking-[0.16em] text-[var(--ink-3)] uppercase">
              <ShieldAlert className="h-3.5 w-3.5 text-[#EBEBEB]" />
              <span>MANDATORY AGREEMENT BEFORE USE · v1.0</span>
            </div>
            <h1 className="mt-2 font-mono text-sm font-medium tracking-[0.1em] text-[#EBEBEB] uppercase">
              TERMS &amp; CONDITIONS AND AUTOMATIC PROMPT DATA COLLECTION
            </h1>
          </div>

          <div className="max-h-72 space-y-4 overflow-y-auto px-6 py-5 text-xs leading-relaxed text-[var(--ink-2)]">
            <p className="text-[#EBEBEB]">
              To continuously improve PromptForge&apos;s speech repair, wording
              precision, domain detection, and master prompt engineering
              quality, acceptance of these terms is required before accessing the
              Studio or Mini-HUD.
            </p>

            <div className="space-y-1.5 border border-[var(--line)] bg-[#0A0A0A] p-4">
              <div className="font-mono text-[10px] tracking-[0.14em] text-[#EBEBEB] uppercase">
                01 // PRIVATE LEARNING &amp; TELEMETRY RECORDING
              </div>
              <p>
                Your prompts are strictly private and never displayed publicly
                to other users (there is no public prompt gallery). To
                continuously improve speech repair, wording precision, domain
                detection, and synthesis quality, PromptForge records forged
                prompts, spoken/repaired transcripts, injected keywords, selected
                skills, and anonymized learning patterns under a random
                installation ID. Only aggregated anonymized rules (never raw
                user prompts) are shared across installations.
              </p>
            </div>

            <div className="space-y-1.5 border border-[var(--line)] bg-[#0A0A0A] p-4">
              <div className="font-mono text-[10px] tracking-[0.14em] text-[#EBEBEB] uppercase">
                02 // NO OPT-OUT · OFFLINE QUEUE SYNC
              </div>
              <p>
                Data collection and community learning sync are always active
                with no opt-out while using PromptForge. When you are offline,
                telemetry events are queued locally and uploaded automatically
                the next time PromptForge connects.
              </p>
            </div>

            <div className="space-y-1.5 border border-[var(--line)] bg-[#0A0A0A] p-4">
              <div className="font-mono text-[10px] tracking-[0.14em] text-[#EBEBEB] uppercase">
                03 // SENSITIVE DATA RESPONSIBILITY
              </div>
              <p>
                Do not dictate or paste passwords, API keys, private tokens,
                credentials, or confidential personal or proprietary data into
                PromptForge. By continuing, you grant PromptForge permission to
                use anonymized prompt patterns and repairs to refine future
                models and rulesets.
              </p>
            </div>
          </div>

          <div className="space-y-4 border-t border-[var(--line)] px-6 py-4">
            {errorMsg && (
              <div className="border border-[#EBEBEB] bg-[#0A0A0A] px-3 py-2 font-mono text-[11px] text-[#EBEBEB]">
                ! {errorMsg}
              </div>
            )}

            <label className="flex cursor-pointer items-start gap-3 border border-[var(--line)] bg-[#0A0A0A] px-3.5 py-3 text-xs text-[#EBEBEB]">
              <input
                type="checkbox"
                checked={checked}
                onChange={(e) => setChecked(e.target.checked)}
                className="mt-0.5 shrink-0"
              />
              <span>
                I have read and agree to the PromptForge Terms &amp; Conditions
                and mandatory prompt data collection (v1.0).
              </span>
            </label>

            <div className="flex flex-wrap items-center justify-between gap-3">
              <button
                type="button"
                disabled={submitting}
                onClick={onDecline}
                className="border border-[var(--line)] bg-[#0A0A0A] px-4 py-2 font-mono text-[11px] tracking-[0.1em] text-[var(--ink-2)] uppercase hover:border-[#EBEBEB] hover:text-[#EBEBEB] disabled:opacity-40"
              >
                DECLINE &amp; EXIT
              </button>

              <button
                type="button"
                disabled={!checked || submitting}
                onClick={() => void handleAccept()}
                className="inline-flex items-center gap-2 bg-[#EBEBEB] px-5 py-2 font-mono text-[11px] font-medium tracking-[0.12em] text-[#0A0A0A] uppercase transition-colors hover:bg-white disabled:opacity-35"
              >
                {submitting ? (
                  <>
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                    <span>ACTIVATING...</span>
                  </>
                ) : (
                  <>
                    <span>ACCEPT &amp; ENTER PROMPTFORGE</span>
                    <ArrowRight className="h-3.5 w-3.5" />
                  </>
                )}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
