import type { Mood } from "../core/core.ts";
import { countText, element, onClick } from "./dom.ts";
import { modeAt, MODES } from "./modes.ts";
import { MoodPad } from "./mood_pad.ts";
import type { Settings } from "./settings.ts";

/** How near the top edge the pointer brings the header down, in pixels. */
const REACH = 90;
/** How long the header stays once the pointer has left it, and after a tap. */
const LINGER = 600;
const TAP_LINGER = 5000;
/** How long the pointer rests before it hides. */
const IDLE_AFTER = 2500;

/** The counts the viewer can pick, in slices. */
const COUNTS = [1, 2, 4, 8, 16];

/** What the controls and their keys do. */
export interface Actions {
  /** Returns whether the flock is now paused. */
  togglePause(): boolean;
  change(settings: Settings): void;
  toggleHelp(): void;
  toggleKeyboard(): void;
  closeBoxes(): void;
  isHelpOpen(): boolean;
  /** Told the mode the mood is exactly at. */
  onMode(name: string | undefined): void;
}

/** The header, which comes down when the pointer nears the top, and the keys. */
export class Controls {
  readonly #actions: Actions;
  readonly #header = element("controls", HTMLElement);
  readonly #pause = element("pause", HTMLButtonElement);
  readonly #particles = element("particles", HTMLSelectElement);
  readonly #savesPower = element("saves-power", HTMLInputElement);
  readonly #modes = new Map<string, HTMLButtonElement>();
  readonly #pad: MoodPad;
  #settings: Settings;
  #isPaused = false;
  #hiding = 0;
  #idle = 0;

  constructor(actions: Actions, settings: Settings, sliceLength: number) {
    this.#actions = actions;
    this.#settings = settings;
    for (const slices of COUNTS) {
      this.#particles.add(new Option(countText(slices * sliceLength), String(slices)));
    }
    this.#particles.value = String(settings.slices);
    this.#savesPower.checked = settings.savesPower;
    MODES.forEach((mode, index) => {
      const button = document.createElement("button");
      const key = document.createElement("kbd");
      key.textContent = String(index + 1);
      button.type = "button";
      button.append(mode.name, " ", key);
      onClick(button, () => this.#setMood(mode.mood));
      this.#modes.set(mode.name, button);
      element("modes", HTMLElement).append(button);
    });
    this.#pad = new MoodPad(
      element("pad", HTMLElement),
      settings.mood,
      (mood) => this.#setMood(mood),
    );
    this.#showMood(settings.mood);

    const fullscreen = element("fullscreen", HTMLButtonElement);
    fullscreen.hidden = !document.fullscreenEnabled;
    onClick(this.#pause, () => this.#togglePause());
    onClick(fullscreen, toggleFullscreen);
    onClick(element("help-button", HTMLButtonElement), () => {
      this.#actions.toggleHelp();
      this.#hide();
    });
    for (const control of [this.#particles, this.#savesPower]) {
      control.addEventListener("change", () => {
        const { value } = this.#particles;
        this.#change({
          slices: value === "auto" ? value : Number(value),
          savesPower: this.#savesPower.checked,
        });
      });
    }

    addEventListener("keydown", (event) => this.#pressed(event));
    addEventListener("pointermove", (event) => this.#moved(event));
    element("flock", HTMLCanvasElement).addEventListener("pointerdown", (event) => {
      // A finger has no hover, so a tap on the flock does instead.
      if (event.pointerType === "touch") this.#reveal(TAP_LINGER);
    });
    this.#header.addEventListener("focusin", () => this.#reveal());
    this.#header.addEventListener("focusout", () => this.#leave(LINGER));
  }

  #change(changed: Partial<Settings>): void {
    this.#settings = { ...this.#settings, ...changed };
    this.#actions.change(this.#settings);
  }

  #setMood(mood: Mood): void {
    this.#showMood(mood);
    this.#change({ mood });
  }

  #showMood(mood: Mood): void {
    this.#pad.show(mood);
    const at = modeAt(mood)?.name;
    this.#actions.onMode(at);
    for (const [name, button] of this.#modes) button.ariaPressed = String(name === at);
  }

  pickMode(index: number): void {
    this.#setMood(MODES[index]!.mood);
  }

  /** Has a paused flock move again. */
  resume(): void {
    if (this.#isPaused) this.#togglePause();
  }

  #togglePause(): void {
    this.#isPaused = this.#actions.togglePause();
    this.#pause.querySelector("span")!.textContent = this.#isPaused ? "Resume" : "Pause";
  }

  #pressed(event: KeyboardEvent): void {
    if (event.ctrlKey || event.metaKey || event.altKey || event.repeat) return;
    if (event.key === "?") return this.#actions.toggleHelp();
    if (event.key === "/") {
      // Firefox would open its search.
      event.preventDefault();
      return this.#actions.toggleKeyboard();
    }
    if (event.key === "Escape") return this.#actions.closeBoxes();
    // The rest belong to a control that has the focus, which they press.
    if (event.target instanceof HTMLElement && event.target.matches("button, input, select")) {
      return;
    }
    if (event.key === "Enter") return toggleFullscreen();
    if (event.key === " ") {
      event.preventDefault();
      this.#togglePause();
    }
  }

  #moved(event: PointerEvent): void {
    document.body.classList.remove("idle");
    clearTimeout(this.#idle);
    this.#idle = setTimeout(() => document.body.classList.add("idle"), IDLE_AFTER);
    if (event.pointerType === "touch") return;
    const isOver = event.target instanceof Node && this.#header.contains(event.target);
    // The help box reaches the top, and the header would cover it.
    const isNear = event.clientY < REACH && !this.#actions.isHelpOpen();
    if (isOver || isNear) this.#reveal();
    else this.#leave(LINGER);
  }

  /** Brings the header down, for `linger` milliseconds if that is given. */
  #reveal(linger?: number): void {
    clearTimeout(this.#hiding);
    this.#hiding = 0;
    this.#header.classList.add("shown");
    if (linger !== undefined) this.#leave(linger);
  }

  /** Puts the header away in `linger` milliseconds, unless something in it is in use then. */
  #leave(linger: number): void {
    if (this.#hiding !== 0) return;
    this.#hiding = setTimeout(() => {
      this.#hiding = 0;
      if (!this.#header.matches(":has(:focus-visible, select:focus)")) {
        this.#hide();
      }
    }, linger);
  }

  #hide(): void {
    this.#header.classList.remove("shown");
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
