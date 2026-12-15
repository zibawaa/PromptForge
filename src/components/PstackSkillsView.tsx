import React, { useMemo, useState } from "react";
import { RefreshCw, Search, CheckSquare, Square, Loader2 } from "lucide-react";

import type { PstackSkill } from "../types";

interface PstackSkillsViewProps {
  skills: PstackSkill[];
  isSyncing: boolean;
  autoSelectSkills: boolean;
  selectedSkillIds: string[];
  pstackRepo: string;
  pstackPath: string;
  onSyncSkills: () => Promise<void>;
  onToggleAutoSelect: (auto: boolean) => void;
  onToggleSkillId: (id: string) => void;
}

export const PstackSkillsView: React.FC<PstackSkillsViewProps> = ({
  skills,
  isSyncing,
  autoSelectSkills,
  selectedSkillIds,
  pstackRepo,
  pstackPath,
  onSyncSkills,
  onToggleAutoSelect,
  onToggleSkillId,
}) => {
  const [filter, setFilter] = useState("");
  const [inspectedId, setInspectedId] = useState<string>(
    skills[0]?.id ?? "poteto-mode"
  );

  const filteredSkills = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return skills;
    return skills.filter(
      (s) =>
        s.name.toLowerCase().includes(q) ||
        s.description.toLowerCase().includes(q) ||
        s.tags.some((t) => t.toLowerCase().includes(q))
    );
  }, [skills, filter]);

  const inspectedSkill =
    skills.find((s) => s.id === inspectedId) ?? filteredSkills[0] ?? null;

  return (
    <div className="space-y-5">
      <div className="border border-[var(--line)] bg-[#161616] p-5">
        <div className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <h2 className="font-mono text-xs font-medium tracking-[0.16em] text-[#EBEBEB] uppercase">
              04 // CURSOR PSTACK/SKILLS PLAYBOOKS
            </h2>
            <p className="mt-1.5 text-xs text-[var(--ink-2)]">
              Source:{" "}
              <code className="border border-[var(--line)] bg-[#0A0A0A] px-1.5 py-0.5 text-[11px] text-[#EBEBEB]">
                github.com/{pstackRepo}/{pstackPath}
              </code>
              . Enforces Intent + Constraints + Empirical Proof + unslop
              discipline.
            </p>
          </div>

          <button
            type="button"
            disabled={isSyncing}
            onClick={onSyncSkills}
            className="inline-flex items-center gap-2 bg-[#EBEBEB] px-4 py-2 font-mono text-[11px] font-medium tracking-[0.1em] text-[#0A0A0A] uppercase transition-colors hover:bg-white disabled:opacity-45"
          >
            {isSyncing ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                <span>SYNCING</span>
              </>
            ) : (
              <>
                <RefreshCw className="h-3.5 w-3.5" />
                <span>SYNC FROM GITHUB</span>
              </>
            )}
          </button>
        </div>

        <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
          <div className="relative flex-1 min-w-[240px]">
            <Search className="pointer-events-none absolute top-2.5 left-3 h-3.5 w-3.5 text-[var(--ink-3)]" />
            <input
              type="text"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filter skills by name, description, or tag..."
              className="w-full border border-[var(--line)] bg-[#0A0A0A] py-2 pr-3 pl-8 font-mono text-xs text-[#EBEBEB] placeholder-[var(--ink-3)] outline-none focus:border-[var(--line-strong)]"
            />
          </div>

          <label className="flex cursor-pointer items-center gap-2 border border-[var(--line)] bg-[#0A0A0A] px-3 py-2 font-mono text-[11px] text-[var(--ink-2)]">
            <input
              type="checkbox"
              checked={autoSelectSkills}
              onChange={(e) => onToggleAutoSelect(e.target.checked)}
            />
            <span>AUTO-MATCH PER PROMPT</span>
          </label>
        </div>
      </div>

      <div className="grid gap-5 lg:grid-cols-3">
        <div className="max-h-[540px] space-y-2 overflow-y-auto pr-1">
          {filteredSkills.map((skill) => {
            const isInspected = inspectedSkill?.id === skill.id;
            const isChecked = selectedSkillIds.includes(skill.id);
            return (
              <div
                key={skill.id}
                onClick={() => setInspectedId(skill.id)}
                className={`cursor-pointer border p-3 transition-colors ${
                  isInspected
                    ? "border-[#EBEBEB] bg-[#161616]"
                    : "border-[var(--line)] bg-[#161616]/60 hover:border-[var(--line-strong)]"
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="font-mono text-xs font-medium text-[#EBEBEB]">
                    /{skill.name}
                  </div>
                  <div className="flex items-center gap-1.5">
                    <span className="border border-[var(--line)] bg-[#0A0A0A] px-1.5 py-0.5 font-mono text-[9px] text-[var(--ink-3)] uppercase">
                      {skill.is_builtin ? "BUILTIN" : "GITHUB"}
                    </span>
                    {!autoSelectSkills && (
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          onToggleSkillId(skill.id);
                        }}
                        className="text-[var(--ink-2)] hover:text-[#EBEBEB]"
                      >
                        {isChecked ? (
                          <CheckSquare className="h-4 w-4 text-[#EBEBEB]" />
                        ) : (
                          <Square className="h-4 w-4" />
                        )}
                      </button>
                    )}
                  </div>
                </div>
                <p className="mt-1 line-clamp-2 text-[11px] text-[var(--ink-3)]">
                  {skill.description}
                </p>
              </div>
            );
          })}
        </div>

        {inspectedSkill && (
          <div className="space-y-3 border border-[var(--line)] bg-[#161616] p-5 lg:col-span-2">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--line)] pb-3">
              <div>
                <h3 className="font-mono text-sm font-medium text-[#EBEBEB]">
                  /{inspectedSkill.name}
                </h3>
                <p className="font-mono text-[10px] text-[var(--ink-3)]">
                  {inspectedSkill.source_path}
                </p>
              </div>
              <div className="flex flex-wrap gap-1">
                {inspectedSkill.tags.map((tag) => (
                  <span
                    key={tag}
                    className="border border-[var(--line)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] text-[var(--ink-2)]"
                  >
                    #{tag}
                  </span>
                ))}
              </div>
            </div>

            <p className="text-xs text-[var(--ink-2)]">
              {inspectedSkill.description}
            </p>

            <pre className="max-h-[400px] overflow-y-auto whitespace-pre-wrap border border-[var(--line)] bg-[#0A0A0A] p-4 font-mono text-xs leading-relaxed text-[#EBEBEB]">
              {inspectedSkill.content}
            </pre>
          </div>
        )}
      </div>
    </div>
  );
};
