import type { Mood } from "../core/core.ts";
import { modeAt, MODES } from "./modes.ts";

/** How far an arrow key moves the mood. */
const KEY_STEP = 0.05;

const ARROWS: Record<string, readonly [number, number]> = {
  ArrowLeft: [-KEY_STEP, 0],
  ArrowRight: [KEY_STEP, 0],
  ArrowDown: [0, -KEY_STEP],
  ArrowUp: [0, KEY_STEP],
};

/** The square a viewer drags in to pick a mood: calm to wild across, one flock to many up. */
export class MoodPad {
  readonly #pad: HTMLElement;
  readonly #handle = document.createElement("span");
  readonly #change: (mood: Mood) => void;
  #mood: Mood;

  constructor(pad: HTMLElement, mood: Mood, change: (mood: Mood) => void) {
    this.#pad = pad;
    this.#change = change;
    this.#mood = mood;
    for (const mode of MODES) {
      const dot = document.createElement("span");
      dot.className = "place";
      place(dot, mode.mood);
      pad.append(dot);
    }
    this.#handle.className = "handle";
    pad.append(this.#handle);
    pad.addEventListener("pointerdown", (event) => {
      pad.setPointerCapture(event.pointerId);
      this.#drag(event);
    });
    pad.addEventListener("pointermove", (event) => {
      if (pad.hasPointerCapture(event.pointerId)) this.#drag(event);
    });
    pad.addEventListener("keydown", (event) => {
      const way = ARROWS[event.key];
      if (!way) return;
      event.preventDefault();
      this.#pick(this.#mood.energy + way[0], this.#mood.division + way[1]);
    });
    this.show(mood);
  }

  show(mood: Mood): void {
    this.#mood = mood;
    place(this.#handle, mood);
    const percent = (share: number) => `${Math.round(share * 100)}%`;
    this.#pad.ariaValueNow = String(Math.round(mood.energy * 100));
    this.#pad.ariaValueText = `${modeAt(mood)?.name ?? "Custom"}: ${percent(mood.energy)} wild, ${
      percent(mood.division)
    } split up`;
  }

  #drag(event: PointerEvent): void {
    const { left, bottom, width, height } = this.#pad.getBoundingClientRect();
    this.#pick((event.clientX - left) / width, (bottom - event.clientY) / height);
  }

  #pick(energy: number, division: number): void {
    const kept = (x: number) => Math.min(Math.max(x, 0), 1);
    this.#change({ energy: kept(energy), division: kept(division) });
  }
}

function place(element: HTMLElement, { energy, division }: Mood): void {
  element.style.left = `${energy * 100}%`;
  element.style.bottom = `${division * 100}%`;
}
