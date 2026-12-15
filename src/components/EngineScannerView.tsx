import React, { useState } from "react";
import { FolderSearch, Loader2, Trash2, Check } from "lucide-react";

import { pickFolder } from "../api";
import type { EngineProfile } from "../types";

interface EngineScannerViewProps {
  profiles: EngineProfile[];
  activeProfileId: string | null;
  isScanning: boolean;
  onScanFolder: (path: string) => Promise<void>;
  onSelectProfile: (id: string | null) => void;
  onDeleteProfile: (id: string) => Promise<void>;
}

export const EngineScannerView: React.FC<EngineScannerViewProps> = ({
  profiles,
  activeProfileId,
  isScanning,
  onScanFolder,
  onSelectProfile,
  onDeleteProfile,
}) => {
  const [manualPath, setManualPath] = useState("");
  const [inspectedId, setInspectedId] = useState<string | null>(
    activeProfileId ?? profiles[0]?.id ?? null
  );

  const inspectedProfile =
    profiles.find((p) => p.id === inspectedId) ?? profiles[0] ?? null;

  const handleBrowseAndScan = async () => {
    const folder = await pickFolder();
    if (folder) {
      setManualPath(folder);
      await onScanFolder(folder);
    }
  };

  const handleManualScan = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!manualPath.trim() || isScanning) return;
    await onScanFolder(manualPath.trim());
  };

  return (
    <div className="space-y-5">
      <div className="border border-[var(--line)] bg-[#161616] p-5">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
              03 // GAME ENGINE &amp; CODEBASE SCANNER
            </h2>
            <p className="mt-1.5 text-xs text-[var(--ink-2)]">
              Scan any local Unreal, Unity, Godot, Roblox, Rust/Bevy, C++/DX12,
              or custom engine folder. Extracts real subsystems, shaders, and
              symbols so forged prompts speak your engine&apos;s exact vocabulary.
            </p>
          </div>

          <button
            type="button"
            disabled={isScanning}
            onClick={handleBrowseAndScan}
            className="inline-flex items-center gap-2 bg-[#EBEBEB] px-4 py-2 font-mono text-[11px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase transition-colors hover:bg-white disabled:opacity-45"
          >
            {isScanning ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                <span>SCANNING</span>
              </>
            ) : (
              <>
                <FolderSearch className="h-3.5 w-3.5" />
                <span>BROWSE &amp; SCAN</span>
              </>
            )}
          </button>
        </div>

        <form onSubmit={handleManualScan} className="mt-4 flex gap-2">
          <input
            type="text"
            value={manualPath}
            onChange={(e) => setManualPath(e.target.value)}
            placeholder="Or paste folder path (e.g. C:\Games\MyEngine)..."
            className="flex-1 border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
          />
          <button
            type="submit"
            disabled={!manualPath.trim() || isScanning}
            className="border border-[var(--line-strong)] bg-[#0A0A0A] px-4 py-2 font-mono text-[11px] tracking-[0.1em] text-[#EBEBEB] uppercase transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A] disabled:opacity-35"
          >
            SCAN
          </button>
        </form>
      </div>

      {profiles.length === 0 ? (
        <div className="border border-dashed border-[var(--line)] bg-[#161616]/50 p-10 text-center font-mono text-xs text-[var(--ink-3)]">
          NO SCANNED ENGINE PROFILES YET. SELECT A FOLDER ABOVE TO INDEX ITS
          SYMBOLS AND SUBSYSTEMS.
        </div>
      ) : (
        <div className="grid gap-5 lg:grid-cols-3">
          <div className="space-y-2">
            <h3 className="font-mono text-[10px] tracking-[0.14em] text-[var(--ink-3)] uppercase">
              INDEXED PROFILES ({profiles.length})
            </h3>
            {profiles.map((p) => {
              const isSelected = inspectedProfile?.id === p.id;
              const isActive = activeProfileId === p.id;
              return (
                <div
                  key={p.id}
                  onClick={() => setInspectedId(p.id)}
                  className={`cursor-pointer border p-3.5 transition-colors ${
                    isSelected
                      ? "border-[#EBEBEB] bg-[#161616]"
                      : "border-[var(--line)] bg-[#161616]/60 hover:border-[var(--line-strong)]"
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <div>
                      <div className="flex items-center gap-2 text-xs font-medium text-[#EBEBEB]">
                        <span>{p.name}</span>
                        {isActive && (
                          <span className="bg-[#EBEBEB] px-1.5 py-0.5 font-mono text-[9px] font-medium text-[#0A0A0A] uppercase">
                            ACTIVE
                          </span>
                        )}
                      </div>
                      <div className="mt-0.5 line-clamp-1 font-mono text-[10px] text-[var(--ink-3)]">
                        {p.root_path}
                      </div>
                    </div>
                    <button
                      type="button"
                      onClick={(e) => {
                        e.stopPropagation();
                        onDeleteProfile(p.id);
                      }}
                      title="Delete profile"
                      className="p-1 text-[var(--ink-3)] hover:text-[#EBEBEB]"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>

                  <div className="mt-2.5 flex flex-wrap gap-1 font-mono text-[10px]">
                    {p.detected_engines.slice(0, 3).map((eng) => (
                      <span
                        key={eng}
                        className="border border-[var(--line)] bg-[#0A0A0A] px-1.5 py-0.5 text-[var(--ink-2)]"
                      >
                        {eng}
                      </span>
                    ))}
                    <span className="border border-[var(--line)] bg-[#0A0A0A] px-1.5 py-0.5 tabular-nums text-[var(--ink-3)]">
                      {p.file_count} files
                    </span>
                  </div>
                </div>
              );
            })}
          </div>

          {inspectedProfile && (
            <div className="space-y-4 border border-[var(--line)] bg-[#161616] p-5 lg:col-span-2">
              <div className="flex flex-wrap items-start justify-between gap-3 border-b border-[var(--line)] pb-4">
                <div>
                  <h3 className="text-base font-medium text-[#EBEBEB]">
                    {inspectedProfile.name}
                  </h3>
                  <p className="font-mono text-[11px] text-[var(--ink-3)]">
                    {inspectedProfile.root_path}
                  </p>
                </div>

                <button
                  type="button"
                  onClick={() =>
                    onSelectProfile(
                      activeProfileId === inspectedProfile.id
                        ? null
                        : inspectedProfile.id
                    )
                  }
                  className={`inline-flex items-center gap-1.5 border px-3 py-1.5 font-mono text-[10px] tracking-[0.1em] uppercase transition-colors ${
                    activeProfileId === inspectedProfile.id
                      ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                      : "border-[var(--line-strong)] bg-[#0A0A0A] text-[#EBEBEB] hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
                  }`}
                >
                  <Check className="h-3 w-3" />
                  <span>
                    {activeProfileId === inspectedProfile.id
                      ? "ACTIVE IN STUDIO · DETACH"
                      : "USE IN STUDIO"}
                  </span>
                </button>
              </div>

              {inspectedProfile.architecture_notes.length > 0 && (
                <div className="space-y-1 border border-[var(--line)] bg-[#0A0A0A] p-3 text-xs text-[var(--ink-2)]">
                  {inspectedProfile.architecture_notes.map((n, i) => (
                    <div key={i}>— {n}</div>
                  ))}
                </div>
              )}

              <div>
                <h4 className="mb-2 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
                  EXTRACTED ENGINE KEYWORDS ({inspectedProfile.keywords.length})
                </h4>
                <div className="flex max-h-52 flex-wrap gap-1.5 overflow-y-auto">
                  {inspectedProfile.keywords.map((kw) => (
                    <span
                      key={kw.term}
                      className="inline-flex items-center gap-1.5 border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[11px] text-[#EBEBEB]"
                    >
                      <span>{kw.term}</span>
                      <span className="text-[9px] text-[var(--ink-3)] uppercase">
                        {kw.category}
                      </span>
                    </span>
                  ))}
                </div>
              </div>

              {inspectedProfile.symbols.length > 0 && (
                <div>
                  <h4 className="mb-2 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase">
                    CODEBASE SYMBOLS ({inspectedProfile.symbols.length})
                  </h4>
                  <div className="flex flex-wrap gap-1.5">
                    {inspectedProfile.symbols.map((sym) => (
                      <code
                        key={sym}
                        className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[11px] text-[var(--ink-2)]"
                      >
                        {sym}
                      </code>
                    ))}
                  </div>
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
};
