import type { Bars, Glance } from "../core/core.ts";
import type { Settings } from "./settings.ts";
import type { Stats } from "./stage.ts";

/** How often the numbers in the box change. */
const STATS_EVERY = 500;
/** How long the pointer rests before it and the open button hide. */
const IDLE_AFTER = 2500;

/** The counts the viewer can pick, in slices. */
const COUNTS = [1, 2, 4, 8, 16];

/** The bars in the box, from the top. */
const BARS: (keyof Bars)[] = ["spread", "speed", "wind", "streaks", "closeness"];

/** What the box and its keys do. */
export interface HelpActions {
  togglePause(): void;
  skip(): void;
  change(settings: Settings): void;
  /** What to show in the box, or undefined until the flock is up. */
  state(): { stats: Stats; glance: Glance; isPaused: boolean } | undefined;
}

/** The box of help and settings, and the keys, which work with it open or closed. */
export class HelpBox {
  readonly #actions: HelpActions;
  readonly #box = element("help", HTMLElement);
  readonly #open = element("open", HTMLButtonElement);
  readonly #stats = element("stats", HTMLElement);
  readonly #pause = element("pause", HTMLButtonElement);
  readonly #particles = element("particles", HTMLSelectElement);
  readonly #savesPower = element("saves-power", HTMLInputElement);
  readonly #shape = element("shape", HTMLElement);
  readonly #colors = element("colors", HTMLElement);
  readonly #bars = new Map<keyof Bars, HTMLElement>();
  #idle = 0;

  constructor(actions: HelpActions, settings: Settings, sliceLength: number) {
    this.#actions = actions;
    for (const slices of COUNTS) {
      this.#particles.add(new Option(countText(slices * sliceLength), String(slices)));
    }
    this.#particles.value = String(settings.slices);
    this.#savesPower.checked = settings.savesPower;

    for (const name of BARS) this.#addBar(name);
    const fullscreen = element("fullscreen", HTMLButtonElement);
    fullscreen.hidden = !document.fullscreenEnabled;
    this.#onClick(this.#pause, () => this.#togglePause());
    this.#onClick(element("next", HTMLButtonElement), () => this.#actions.skip());
    this.#onClick(fullscreen, toggleFullscreen);
    this.#onClick(element("close", HTMLButtonElement), () => this.#toggle());
    this.#onClick(this.#open, () => this.#toggle());
    for (const control of [this.#particles, this.#savesPower]) {
      control.addEventListener("change", () => this.#changed());
    }
    addEventListener("keydown", (event) => this.#pressed(event));
    addEventListener("pointermove", () => this.#stirred());
    addEventListener("pointerdown", () => this.#stirred());
    setInterval(() => this.#show(), STATS_EVERY);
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

  #onClick(button: HTMLButtonElement, act: () => void): void {
    button.addEventListener("click", (event) => {
      act();
      // A button that keeps the focus after a mouse click would take the next Space for itself.
      if (event.detail > 0) button.blur();
    });
  }

  #toggle(): void {
    const opens = this.#box.hidden;
    this.#box.hidden = !opens;
    this.#open.hidden = opens;
    this.#stirred();
    this.#show();
  }

  #togglePause(): void {
    this.#actions.togglePause();
    this.#show();
  }

  #changed(): void {
    const { value } = this.#particles;
    this.#actions.change({
      slices: value === "auto" ? value : Number(value),
      savesPower: this.#savesPower.checked,
    });
  }

  #pressed(event: KeyboardEvent): void {
    if (event.ctrlKey || event.metaKey || event.altKey || event.repeat) return;
    if (event.key === "?") return this.#toggle();
    if (event.key === "Escape" && !this.#box.hidden) return this.#toggle();
    // The rest belong to a control that has the focus: Space presses it, and a letter picks an
    // option of the menu.
    if (event.target instanceof HTMLSelectElement) return;
    switch (event.key.toLowerCase()) {
      case " ":
        if (event.target instanceof HTMLElement && event.target.matches("button, input")) return;
        event.preventDefault();
        return this.#togglePause();
      case "n":
        return this.#actions.skip();
      case "f":
        return toggleFullscreen();
    }
  }

  /** Shows the pointer, and hides it again once it rests over the flock alone. */
  #stirred(): void {
    document.body.classList.remove("idle");
    clearTimeout(this.#idle);
    if (!this.#box.hidden) return;
    this.#idle = setTimeout(() => document.body.classList.add("idle"), IDLE_AFTER);
  }

  #show(): void {
    const state = this.#actions.state();
    if (this.#box.hidden || !state) return;
    const { stats: { particles, framesPerSecond, gpuTime }, glance, isPaused } = state;
    this.#showGlance(glance);
    this.#pause.querySelector("span")!.textContent = isPaused ? "Resume" : "Pause";
    const parts = [
      `${countText(particles)} particles`,
      framesPerSecond === 0 ? "still" : `${Math.round(framesPerSecond)} fps`,
    ];
    if (gpuTime !== undefined) parts.push(`${gpuTime.toFixed(1)} ms GPU`);
    this.#stats.textContent = parts.join(" · ");
  }

  #showGlance({ shape, from, bars, colors }: Glance): void {
    this.#shape.textContent = from ? `${from} → ${shape}` : shape;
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
}

function toggleFullscreen(): void {
  if (!document.fullscreenEnabled) return;
  const change = document.fullscreenElement
    ? document.exitFullscreen()
    : document.documentElement.requestFullscreen();
  // The browser may refuse, and the page works the same without it.
  change.catch((error: unknown) => console.warn("full screen was refused:", error));
}

/** 1500000 as "1.5 million". */
function countText(count: number): string {
  const [size, unit] = count >= 1e6 ? [1e6, "million"] : [1e3, "thousand"];
  return `${Number((count / size).toFixed(2))} ${unit}`;
}

/** The element of index.html with this `id`. */
export function element<T extends HTMLElement>(id: string, type: new () => T): T {
  const found = document.getElementById(id);
  if (!(found instanceof type)) throw new Error(`index.html has no ${type.name} #${id}`);
  return found;
}
