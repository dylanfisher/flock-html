import { EFFECTS, type Glance, type Run } from "../core/core.ts";
import { element, onClick } from "./dom.ts";

/** What each held key does. By place on the keyboard, so other layouts fly with the same fingers. */
const WAYS: Record<string, readonly [forward: number, right: number, up: number]> = {
  KeyW: [1, 0, 0],
  KeyS: [-1, 0, 0],
  KeyA: [0, -1, 0],
  KeyD: [0, 1, 0],
  KeyE: [0, 0, 1],
  KeyQ: [0, 0, -1],
};

/** Flying: the keys, and the two effects on offer at the bottom of the page. */
export class Flight {
  readonly #run: () => Run | undefined;
  readonly #onStart: () => void;
  readonly #box = element("flight", HTMLElement);
  readonly #offers = element("offers", HTMLElement);
  readonly #momentum = element("momentum", HTMLElement);
  readonly #buttons = [
    element("offer-1", HTMLButtonElement),
    element("offer-2", HTMLButtonElement),
  ];
  readonly #held = new Set<string>();
  #isBoosted = false;
  #isFlying = false;

  /** Made before anything else that listens for keys, as it keeps some of them while flying. */
  constructor(run: () => Run | undefined, onStart: () => void) {
    this.#run = run;
    this.#onStart = onStart;
    this.#buttons.forEach((button, index) => onClick(button, () => this.#run()?.pick(index)));
    onClick(element("fly", HTMLButtonElement), () => this.#isFlying ? this.stop() : this.#start());
    onClick(element("land", HTMLButtonElement), () => this.stop());
    addEventListener("keydown", (event) => this.#pressed(event));
    addEventListener("keyup", (event) => {
      this.#isBoosted = event.shiftKey;
      this.#held.delete(event.code);
      this.#tell();
    });
    // The page isn't told of keys let go while another window has them.
    addEventListener("blur", () => {
      this.#held.clear();
      this.#isBoosted = false;
      this.#tell();
    });
  }

  stop(): void {
    this.#isFlying = false;
    this.#held.clear();
    this.#box.hidden = true;
    this.#run()?.fly(false);
  }

  /** Shows what is on offer now. */
  show({ offers, momentum }: Glance): void {
    if (!this.#isFlying) return;
    this.#offers.classList.toggle("shown", offers !== undefined);
    // The last pair stays while it fades out.
    offers?.forEach((effect, index) => {
      const label = this.#buttons[index]!.querySelector("span")!;
      if (label.textContent !== EFFECTS[effect]) label.textContent = EFFECTS[effect]!;
    });
    this.#momentum.style.scale = `${momentum} 1`;
  }

  #start(): void {
    const run = this.#run();
    if (!run) return;
    this.#isFlying = true;
    this.#box.hidden = false;
    run.fly(true);
    this.#onStart();
  }

  #pressed(event: KeyboardEvent): void {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.target instanceof HTMLSelectElement) return;
    this.#isBoosted = event.shiftKey;
    if (event.code in WAYS) {
      if (!this.#isFlying) {
        // Q and E alone would be a strange way to take off.
        if (event.code === "KeyQ" || event.code === "KeyE") return;
        this.#start();
      }
      this.#held.add(event.code);
    } else if (this.#isFlying && event.key === "Escape") {
      this.stop();
      event.stopImmediatePropagation();
    } else if (this.#isFlying && /^Digit\d$/.test(event.code)) {
      // The modes have these keys otherwise.
      event.stopImmediatePropagation();
      const index = Number(event.code.slice(-1)) - 1;
      if (index < this.#buttons.length && !event.repeat) this.#run()?.pick(index);
    }
    this.#tell();
  }

  #tell(): void {
    if (!this.#isFlying) return;
    const sum = [0, 0, 0];
    for (const code of this.#held) WAYS[code]?.forEach((way, axis) => sum[axis]! += way);
    const [forward, right, up] = sum;
    this.#run()?.hold({ forward: forward!, right: right!, up: up!, isBoosted: this.#isBoosted });
  }
}
