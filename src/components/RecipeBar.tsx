import React, { useState } from "react";
import { BookmarkPlus, X } from "lucide-react";

import type { StudioRecipe } from "../types";

interface RecipeBarProps {
  recipes: StudioRecipe[];
  activeRecipeId: string | null;
  onApplyRecipe: (recipe: StudioRecipe) => void;
  onPinCurrentRecipe: (name: string) => void;
  onDeleteRecipe: (id: string) => void;
}

export const RecipeBar: React.FC<RecipeBarProps> = ({
  recipes,
  activeRecipeId,
  onApplyRecipe,
  onPinCurrentRecipe,
  onDeleteRecipe,
}) => {
  const [creating, setCreating] = useState(false);
  const [name, setName] = useState("");

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const cleaned = name.trim().toUpperCase();
    if (!cleaned) return;
    onPinCurrentRecipe(cleaned);
    setName("");
    setCreating(false);
  };

  return (
    <div className="flex flex-wrap items-center justify-between gap-2 border border-[var(--line)] bg-[#161616] px-4 py-2">
      <div className="flex flex-wrap items-center gap-1.5">
        <span className="mr-1 font-mono text-[10px] tracking-[0.14em] text-[var(--ink-3)] uppercase">
          RECIPES //
        </span>
        {recipes.map((recipe) => {
          const active = activeRecipeId === recipe.id;
          return (
            <div
              key={recipe.id}
              className={`inline-flex items-center border font-mono text-[10px] tracking-[0.08em] uppercase transition-colors ${
                active
                  ? "border-[#EBEBEB] bg-[#EBEBEB] text-[#0A0A0A]"
                  : "border-[var(--line)] bg-[#0A0A0A] text-[var(--ink-2)] hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
              }`}
            >
              <button
                type="button"
                onClick={() => onApplyRecipe(recipe)}
                title={`Depth ${recipe.complexity_override ?? "AUTO"} · ${recipe.target_mode}`}
                className="px-2.5 py-1"
              >
                {recipe.name}
              </button>
              {!recipe.is_builtin && (
                <button
                  type="button"
                  onClick={() => onDeleteRecipe(recipe.id)}
                  title={`Remove recipe ${recipe.name}`}
                  className={`pr-1.5 ${
                    active
                      ? "text-[#0A0A0A]/70 hover:text-[#0A0A0A]"
                      : "text-[var(--ink-3)] hover:text-[#EBEBEB]"
                  }`}
                >
                  <X className="h-2.5 w-2.5" />
                </button>
              )}
            </div>
          );
        })}
      </div>

      {creating ? (
        <form onSubmit={handleSubmit} className="flex items-center gap-1.5">
          <input
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="RECIPE NAME"
            autoFocus
            className="w-32 border border-[var(--line-strong)] bg-[#0A0A0A] px-2 py-0.5 font-mono text-[10px] tracking-[0.08em] text-[#EBEBEB] uppercase outline-none"
          />
          <button
            type="submit"
            className="bg-[#EBEBEB] px-2.5 py-0.5 font-mono text-[10px] font-medium text-[#0A0A0A] uppercase hover:bg-white"
          >
            PIN
          </button>
          <button
            type="button"
            onClick={() => {
              setCreating(false);
              setName("");
            }}
            className="border border-[var(--line)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--ink-3)] hover:text-[#EBEBEB]"
          >
            ×
          </button>
        </form>
      ) : (
        <button
          type="button"
          onClick={() => setCreating(true)}
          className="inline-flex items-center gap-1 border border-[var(--line)] bg-[#0A0A0A] px-2.5 py-1 font-mono text-[10px] tracking-[0.08em] text-[var(--ink-3)] uppercase transition-colors hover:border-[var(--line-strong)] hover:text-[#EBEBEB]"
        >
          <BookmarkPlus className="h-3 w-3" />
          <span>PIN CURRENT</span>
        </button>
      )}
    </div>
  );
};
