import type { Mood } from "../core/core.ts";

/** A place on the pad with a name. */
export interface Mode {
  readonly name: string;
  readonly mood: Mood;
}

/** The modes, in the order of their keys, 1 and up. */
export const MODES: readonly Mode[] = [
  { name: "Ambient", mood: { energy: 0.05, division: 0.05 } },
  { name: "Tides", mood: { energy: 0.35, division: 0.15 } },
  { name: "Roaming", mood: { energy: 0.5, division: 0.42 } },
  { name: "Creatures", mood: { energy: 0.38, division: 0.95 } },
  { name: "Hunted", mood: { energy: 0.78, division: 0.12 } },
  { name: "Frenzy", mood: { energy: 1, division: 0.85 } },
];

/** A little of everything. */
export const DEFAULT_MOOD: Mood = MODES[2]!.mood;

/** The mode that `mood` is exactly at. */
export function modeAt({ energy, division }: Mood): Mode | undefined {
  return MODES.find(({ mood }) => mood.energy === energy && mood.division === division);
}
