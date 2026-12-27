import type { Bars, Glance } from "../core/core.ts";
import { countText, element, onClick } from "./dom.ts";
import type { Stats } from "./stage.ts";

/** How often what the box shows changes. */
const SHOW_EVERY = 250;

/** The bars in the box, from the top. */
const BARS: (keyof Bars)[] = ["spread", "speed", "wind", "streaks", "closeness"];

/** The box that says which keys there are and what the flock is doing. */
export class HelpBox {
  readonly #box = element("help", HTMLElement);
  readonly #shape = element("shape", HTMLElement);
  readonly #happenings = element("happenings", HTMLElement);
  readonly #colors = element("colors", HTMLElement);
  readonly #stats = element("stats", HTMLElement);
  readonly #bars = new Map<keyof Bars, HTMLElement>();

  /** `state` gives what to show, or undefined until the flock is up. */
  constructor(state: () => { stats: Stats; glance: Glance } | undefined) {
    for (const name of BARS) this.#addBar(name);
    onClick(element("close", HTMLButtonElement), () => this.close());
    setInterval(() => {
      const now = this.#box.hidden ? undefined : state();
      if (!now) return;
      this.#showGlance(now.glance);
      this.#showStats(now.stats);
    }, SHOW_EVERY);
  }

  get isOpen(): boolean {
    return !this.#box.hidden;
  }

  toggle(): void {
    this.#box.hidden = !this.#box.hidden;
  }

  close(): void {
    this.#box.hidden = true;
  }

  #addBar(name: keyof Bars): void {
    const label = document.createElement("span");
    label.textContent = name;
    const bar = document.createElement("span");
    bar.className = "bar";
    bar.role = "meter";
    bar.ariaLabel = name;
    bar.ariaValueMin = "0";
    bar.ariaValueMax = "100";
    this.#bars.set(name, bar);
    element("bars", HTMLElement).append(label, bar);
  }

  #showGlance({ shape, from, bars, happenings, colors }: Glance): void {
    this.#shape.textContent = from ? `${from} → ${shape}` : shape;
    this.#happenings.textContent = happenings.join(", ") || "nothing more";
    const stops = colors.map((rgb) =>
      `color(display-p3 ${rgb.map((x) => x.toFixed(3)).join(" ")})`
    );
    this.#colors.style.background = `linear-gradient(to right, ${stops.join(", ")})`;
    for (const [name, bar] of this.#bars) {
      const percent = Math.round(bars[name] * 100);
      bar.style.setProperty("--at", `${percent}%`);
      bar.ariaValueNow = String(percent);
    }
  }

  #showStats({ particles, framesPerSecond, gpuTime }: Stats): void {
    const parts = [
      `${countText(particles)} particles`,
      framesPerSecond === 0 ? "still" : `${Math.round(framesPerSecond)} fps`,
    ];
    if (gpuTime !== undefined) parts.push(`${gpuTime.toFixed(1)} ms GPU`);
    this.#stats.textContent = parts.join(" · ");
  }
}
