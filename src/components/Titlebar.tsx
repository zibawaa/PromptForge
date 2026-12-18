import React, { useEffect, useState } from "react";
import { Minus, Square, Copy, X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";

import brandIcon from "../assets/icons/brand.png";
import dictionaryIcon from "../assets/icons/dictionary.png";
import engineIcon from "../assets/icons/engine.png";
import historyIcon from "../assets/icons/history.png";
import hudIcon from "../assets/icons/hud.png";
import settingsIcon from "../assets/icons/settings.png";
import skillsIcon from "../assets/icons/skills.png";
import studioIcon from "../assets/icons/studio.png";

export type NavSection =
  | "studio"
  | "dictionary"
  | "scanner"
  | "skills"
  | "history"
  | "settings";

interface TitlebarProps {
  activeNav: NavSection;
  onSelectNav: (nav: NavSection) => void;
  skillsCount: number;
  profilesCount: number;
  onToggleMiniHud: () => void;
  onOpenTutorial: () => void;
}

const NAV_ITEMS: { id: NavSection; label: string; icon: string }[] = [
  { id: "studio", label: "STUDIO", icon: studioIcon },
  { id: "dictionary", label: "DICTIONARY", icon: dictionaryIcon },
  { id: "scanner", label: "ENGINE", icon: engineIcon },
  { id: "skills", label: "SKILLS", icon: skillsIcon },
  { id: "history", label: "HISTORY", icon: historyIcon },
  { id: "settings", label: "SETTINGS", icon: settingsIcon },
];

export const Titlebar: React.FC<TitlebarProps> = ({
  activeNav,
  onSelectNav,
  skillsCount,
  profilesCount,
  onToggleMiniHud,
  onOpenTutorial,
}) => {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    (async () => {
      try {
        const win = getCurrentWindow();
        setIsMaximized(await win.isMaximized());
        unlisten = await win.onResized(async () => {
          try {
            setIsMaximized(await win.isMaximized());
          } catch {
            // Ignore outside Tauri
          }
        });
      } catch {
        // Running outside Tauri preview
      }
    })();
    return () => unlisten?.();
  }, []);

  const handleMinimize = async () => {
    try {
      await getCurrentWindow().minimize();
    } catch {
      // Ignore outside Tauri
    }
  };

  const handleToggleMaximize = async () => {
    try {
      const win = getCurrentWindow();
      await win.toggleMaximize();
      setIsMaximized(await win.isMaximized());
    } catch {
      // Ignore outside Tauri
    }
  };

  const handleClose = async () => {
    try {
      await getCurrentWindow().close();
    } catch {
      // Ignore outside Tauri
    }
  };

  return (
    <header className="flex h-[48px] shrink-0 select-none items-center justify-between border-b border-[var(--line)] bg-[#0A0A0A] pl-3.5">
      {/* Left: Framed Bespoke Monogram + Drag Zone + Architectural Menu Rail */}
      <div
        data-tauri-drag-region
        onDoubleClick={() => void handleToggleMaximize()}
        className="flex h-full flex-1 items-center gap-4"
      >
        <div
          data-tauri-drag-region
          className="flex items-center gap-2.5 pr-1 font-mono text-[11px] tracking-[0.2em] text-[#EBEBEB]"
        >
          <span className="flex h-6 w-6 items-center justify-center border border-[var(--line-strong)] bg-[#161616]">
            <img
              src={brandIcon}
              alt="PromptForge"
              className="h-4 w-4 object-contain"
            />
          </span>
          <span className="font-medium">PROMPTFORGE</span>
        </div>

        {/* Recessed Monochrome Menu Rail with Bespoke Icons */}
        <nav className="flex items-center gap-[2px] border border-[var(--line)] bg-[#161616] p-[3px]">
          {NAV_ITEMS.map((item) => {
            const active = activeNav === item.id;
            const badge =
              item.id === "skills" && skillsCount > 0
                ? skillsCount
                : item.id === "scanner" && profilesCount > 0
                  ? profilesCount
                  : null;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => onSelectNav(item.id)}
                className={`group flex items-center gap-1.5 px-2.5 py-1.5 font-mono text-[10.5px] tracking-[0.12em] transition-colors ${
                  active
                    ? "bg-[#EBEBEB] font-medium text-[#0A0A0A]"
                    : "bg-transparent text-[var(--ink-2)] hover:bg-[#0A0A0A] hover:text-[#EBEBEB]"
                }`}
              >
                <img
                  src={item.icon}
                  alt=""
                  className={`h-3.5 w-3.5 shrink-0 object-contain transition-opacity ${
                    active
                      ? "brightness-0"
                      : "opacity-65 group-hover:opacity-100"
                  }`}
                />
                <span>{item.label}</span>
                {badge !== null && (
                  <span
                    className={`tabular-nums text-[9.5px] ${
                      active ? "text-[#0A0A0A]/70" : "text-[var(--ink-3)]"
                    }`}
                  >
                    {String(badge).padStart(2, "0")}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        {/* Remaining Drag Handle */}
        <div
          data-tauri-drag-region
          onDoubleClick={() => void handleToggleMaximize()}
          className="h-full flex-1"
        />
      </div>

      {/* Right: Quick Tour + Mini-HUD Trigger + Borderless Window Controls */}
      <div className="flex h-full items-center">
        <button
          type="button"
          onClick={onOpenTutorial}
          title="Open 3-Step Quick Demo (Say -> Cleaned Up -> Copy)"
          className="mr-1.5 inline-flex items-center gap-1 border border-[var(--line)] bg-[#161616] px-2.5 py-1.5 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase transition-colors hover:border-[#EBEBEB] hover:bg-[#0A0A0A] hover:text-[#EBEBEB]"
        >
          <span>DEMO</span>
        </button>
        <button
          type="button"
          onClick={onToggleMiniHud}
          title="Summon Borderless Floating Mini-HUD"
          className="group mr-2 inline-flex items-center gap-1.5 border border-[var(--line-strong)] bg-[#161616] px-2.5 py-1.5 font-mono text-[10px] tracking-[0.12em] text-[var(--ink-2)] uppercase transition-colors hover:border-[#EBEBEB] hover:bg-[#0A0A0A] hover:text-[#EBEBEB]"
        >
          <img
            src={hudIcon}
            alt=""
            className="h-3.5 w-3.5 shrink-0 object-contain opacity-75 transition-opacity group-hover:opacity-100"
          />
          <span>MINI-HUD</span>
        </button>
        <button
          type="button"
          onClick={() => void handleMinimize()}
          title="Minimize"
          aria-label="Minimize"
          className="flex h-full w-11 items-center justify-center text-[var(--ink-2)] transition-colors hover:bg-[#161616] hover:text-[#EBEBEB]"
        >
          <Minus className="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          onClick={() => void handleToggleMaximize()}
          title={isMaximized ? "Restore" : "Maximize"}
          aria-label={isMaximized ? "Restore" : "Maximize"}
          className="flex h-full w-11 items-center justify-center text-[var(--ink-2)] transition-colors hover:bg-[#161616] hover:text-[#EBEBEB]"
        >
          {isMaximized ? (
            <Copy className="h-3 w-3" />
          ) : (
            <Square className="h-3 w-3" />
          )}
        </button>
        <button
          type="button"
          onClick={() => void handleClose()}
          title="Close"
          aria-label="Close"
          className="flex h-full w-11 items-center justify-center text-[var(--ink-2)] transition-colors hover:bg-[#EBEBEB] hover:text-[#0A0A0A]"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
};
