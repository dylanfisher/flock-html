import type { Mood } from "../core/core.ts";
import { MOST_SLICES } from "../renderer/budget.ts";
import { DEFAULT_MOOD } from "./modes.ts";

const KEY = "flock-settings";

/** What the viewer can change, kept between visits. */
export interface Settings {
  /** How many slices of particles to draw, or as many as the GPU has time for. */
  slices: number | "auto";
  savesPower: boolean;
  mood: Mood;
}

export const DEFAULTS: Settings = { slices: "auto", savesPower: false, mood: DEFAULT_MOOD };

/** The settings in `text`, or the defaults where it isn't in the shape they have now. */
export function parseSettings(text: string | null): Settings {
  if (text === null) return DEFAULTS;
  let kept: unknown;
  try {
    kept = JSON.parse(text);
  } catch {
    return DEFAULTS;
  }
  if (typeof kept !== "object" || kept === null) return DEFAULTS;
  const { slices, savesPower, mood } = kept as Record<string, unknown>;
  const isCount = typeof slices === "number" && Number.isInteger(slices) && slices >= 1 &&
    slices <= MOST_SLICES;
  if (!(slices === "auto" || isCount) || typeof savesPower !== "boolean" || !isMood(mood)) {
    return DEFAULTS;
  }
  return { slices, savesPower, mood };
}

function isMood(kept: unknown): kept is Mood {
  if (typeof kept !== "object" || kept === null) return false;
  const { energy, division } = kept as Record<string, unknown>;
  return [energy, division].every((x) => typeof x === "number" && x >= 0 && x <= 1);
}

// A browser that blocks storage throws as soon as it is touched. The settings then last as long
// as the page, which needs no message.

export function loadSettings(): Settings {
  try {
    return parseSettings(localStorage.getItem(KEY));
  } catch {
    return DEFAULTS;
  }
}

export function saveSettings(settings: Settings): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(settings));
  } catch {
    return;
  }
}
