import { element } from "./dom.ts";

/** How long each is up, in milliseconds. */
const SHOWN_FOR = 4000;

const GESTURES = [
  "Drag to push the flock",
  "Hold to gather it, then let go",
  "Flick to fling it",
  "Pinch to squeeze it",
  "Spread two fingers to split it",
  "Twist two fingers to swirl it",
  "Slide three fingers to look around",
  "Tap twice for a new shape",
];

/** A line above the bar that tells the gestures one after another, in place of the help box. */
export class Hints {
  readonly #line = element("hint", HTMLElement);
  #next = 0;

  tellGestures(): void {
    this.#tell(GESTURES);
  }

  say(text: string): void {
    this.#tell([text]);
  }

  #tell([text, ...rest]: readonly string[]): void {
    clearTimeout(this.#next);
    this.#line.hidden = text === undefined;
    if (text === undefined) return;
    this.#line.textContent = text;
    this.#next = setTimeout(() => this.#tell(rest), SHOWN_FOR);
  }
}
