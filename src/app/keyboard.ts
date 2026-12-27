import type { Part, Run } from "../core/core.ts";
import { element, onClick } from "./dom.ts";
import { MODES } from "./modes.ts";

type Way = readonly [forward: number, right: number, up: number];

/** What a key does. */
type Deed =
  | { kind: "mode"; index: number }
  | { kind: "part"; part: Part }
  | { kind: "way"; way: Way }
  | { kind: "auto" }
  | { kind: "follow" };

interface Key {
  readonly code: string;
  readonly face: string;
  readonly label: string;
  readonly deed: Deed;
}

/** Keys next to each other that do the same sort of thing. */
interface Zone {
  readonly name: string;
  readonly keys: readonly Key[];
}

const letter = (face: string, label: string, deed: Deed): Key => (
  { code: `Key${face}`, face, label, deed }
);
const way = (face: string, label: string, ...way: Way): Key => (
  letter(face, label, { kind: "way", way })
);
const part = (face: string, part: Part): Key => letter(face, part, { kind: "part", part });
const change = (code: string, face: string, part: Part): Key => (
  { code, face, label: part, deed: { kind: "part", part } }
);

/**
 * The rows of the keyboard. By place and not by letter, so the zones stay together on every
 * layout. The left hand has the camera and the right hand plays.
 */
const ROWS: readonly { readonly name: string; readonly zones: readonly Zone[] }[] = [
  {
    name: "Looks",
    zones: [
      {
        name: "modes",
        keys: MODES.map(({ name }, index) => ({
          code: `Digit${index + 1}`,
          face: String(index + 1),
          label: name,
          deed: { kind: "mode", index },
        })),
      },
      {
        name: "changes",
        keys: [
          change("Digit7", "7", "Split"),
          change("Digit8", "8", "Scatter"),
          change("Digit9", "9", "Explore"),
          change("Digit0", "0", "Hunt"),
          change("Minus", "-", "Shape"),
        ],
      },
    ],
  },
  {
    name: "Colors",
    zones: [
      {
        name: "camera",
        keys: [way("Q", "Down", 0, 0, -1), way("W", "In", 1, 0, 0), way("E", "Up", 0, 0, 1)],
      },
      {
        name: "colors",
        keys: [
          part("R", "Red"),
          part("T", "Orange"),
          part("Y", "Yellow"),
          part("U", "Green"),
          part("I", "Blue"),
          part("O", "Violet"),
          part("P", "Flash"),
        ],
      },
    ],
  },
  {
    name: "Hits",
    zones: [
      {
        name: "camera",
        keys: [way("A", "Left", 0, -1, 0), way("S", "Out", -1, 0, 0), way("D", "Right", 0, 1, 0)],
      },
      {
        name: "hits",
        keys: [
          part("F", "Kick"),
          part("G", "Snare"),
          part("H", "Sparkle"),
          part("J", "Ripple"),
          part("K", "Squeeze"),
          part("L", "Burst"),
        ],
      },
    ],
  },
  {
    name: "Hold",
    zones: [
      {
        name: "camera",
        keys: [
          letter("Z", "Auto", { kind: "auto" }),
          letter("X", "Follow", { kind: "follow" }),
        ],
      },
      {
        name: "holds",
        keys: [
          part("C", "Slow"),
          part("V", "Rush"),
          part("B", "Swirl"),
          part("N", "Wave"),
          part("M", "Dark"),
        ],
      },
    ],
  },
];

/** What the keyboard needs from the rest of the page. */
export interface Stagehands {
  run(): Run | undefined;
  /** Has a paused flock move again, so what is played shows. */
  resume(): void;
  pickMode(index: number): void;
  /** Called as the diagram opens. */
  onOpen(): void;
}

/** Plays the flock from the keyboard, and shows which key does what. */
export class Keyboard {
  readonly #hands: Stagehands;
  readonly #box = element("keyboard", HTMLElement);
  readonly #momentum = element("momentum", HTMLElement);
  readonly #auto = element("auto-camera", HTMLButtonElement);
  readonly #keys = new Map<string, { key: Key; button: HTMLButtonElement }>();
  readonly #held = new Set<Key>();
  #isBoosted = false;
  #isAuto = true;
  /** Whether the viewer closed the diagram, which then no longer opens by itself. */
  #isUnwanted = false;

  constructor(hands: Stagehands) {
    this.#hands = hands;
    for (const row of ROWS) this.#addRow(row);
    this.#showAuto();
    onClick(this.#auto, () => this.#setAuto(!this.#isAuto));
    onClick(element("next", HTMLButtonElement), () => {
      this.#hands.resume();
      this.#hands.run()?.play("Shape", true);
    });
    onClick(element("keyboard-button", HTMLButtonElement), () => this.toggle());
    onClick(element("keyboard-close", HTMLButtonElement), () => this.toggle());

    addEventListener("keydown", (event) => {
      if (event.ctrlKey || event.metaKey || event.altKey || event.repeat) return;
      // A letter picks an option of the menu.
      if (event.target instanceof HTMLSelectElement) return;
      this.#boost(event.shiftKey);
      const found = this.#keys.get(event.code);
      if (!found) return;
      if (this.#box.hidden && !this.#isUnwanted) this.#open();
      this.#press(found.key);
    });
    addEventListener("keyup", (event) => {
      this.#boost(event.shiftKey);
      const found = this.#keys.get(event.code);
      if (found) this.#release(found.key);
      // macOS doesn't tell of keys let go while Command is down.
      if (event.key === "Meta") this.#releaseAll();
    });
    // The page isn't told of keys let go while another window has them.
    addEventListener("blur", () => this.#releaseAll());
  }

  toggle(): void {
    this.#isUnwanted = !this.#box.hidden;
    if (this.#isUnwanted) this.close();
    else this.#open();
  }

  close(): void {
    this.#box.hidden = true;
  }

  /** Puts a new run in the state the keys are in. */
  start(run: Run): void {
    this.#held.clear();
    for (const { button } of this.#keys.values()) button.classList.remove("down");
    if (!this.#isAuto) run.fly(true);
  }

  showMomentum(momentum: number): void {
    this.#momentum.style.scale = `${momentum} 1`;
  }

  /** Lights the key of the mode called `name`, or none. */
  showMode(name: string | undefined): void {
    for (const { key, button } of this.#keys.values()) {
      if (key.deed.kind === "mode") button.classList.toggle("on", key.label === name);
    }
  }

  #open(): void {
    this.#box.hidden = false;
    this.#hands.onOpen();
  }

  #addRow({ name, zones }: typeof ROWS[number]): void {
    const row = document.createElement("div");
    row.className = "row";
    for (const zone of zones) {
      const keys = document.createElement("div");
      keys.className = `zone ${zone.name}`;
      keys.append(...zone.keys.map((key) => this.#addKey(key)));
      row.append(keys);
    }
    const label = document.createElement("span");
    label.className = "row-name";
    label.textContent = name;
    row.append(label);
    element("keys", HTMLElement).append(row);
  }

  #addKey(key: Key): HTMLButtonElement {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "key";
    // The key itself is quicker to reach than Tab.
    button.tabIndex = -1;
    button.dataset.part = key.label;
    const face = document.createElement("b");
    face.textContent = key.face;
    button.append(face, key.label);
    button.addEventListener("pointerdown", (event) => {
      event.preventDefault();
      button.setPointerCapture(event.pointerId);
      this.#press(key);
    });
    for (const end of ["pointerup", "pointercancel"]) {
      button.addEventListener(end, () => this.#release(key));
    }
    this.#keys.set(key.code, { key, button });
    return button;
  }

  #press(key: Key): void {
    const run = this.#hands.run();
    if (!run || this.#held.has(key)) return;
    this.#held.add(key);
    this.#keys.get(key.code)!.button.classList.add("down");
    const { deed } = key;
    switch (deed.kind) {
      case "way":
        this.#setAuto(false);
        return this.#steer();
      case "auto":
        return this.#setAuto(!this.#isAuto);
      case "mode":
        return this.#hands.pickMode(deed.index);
      case "follow":
        this.#hands.resume();
        this.#setAuto(false);
        return run.play("Follow", true);
      case "part":
        this.#hands.resume();
        return run.play(deed.part, true);
    }
  }

  #release(key: Key): void {
    if (!this.#held.delete(key)) return;
    this.#keys.get(key.code)!.button.classList.remove("down");
    if (key.deed.kind === "way") this.#steer();
    if (key.deed.kind === "part") this.#hands.run()?.play(key.deed.part, false);
  }

  #releaseAll(): void {
    for (const key of [...this.#held]) this.#release(key);
    this.#boost(false);
  }

  #boost(isBoosted: boolean): void {
    if (this.#isBoosted === isBoosted) return;
    this.#isBoosted = isBoosted;
    this.#steer();
  }

  /** Lets the camera wander by itself, or leaves it where it is for the viewer to move. */
  #setAuto(isAuto: boolean): void {
    if (this.#isAuto === isAuto) return;
    this.#isAuto = isAuto;
    this.#hands.run()?.fly(!isAuto);
    this.#showAuto();
  }

  #showAuto(): void {
    this.#auto.ariaPressed = String(this.#isAuto);
    this.#keys.get("KeyZ")!.button.classList.toggle("on", this.#isAuto);
  }

  #steer(): void {
    const sum = [0, 0, 0];
    for (const { deed } of this.#held) {
      if (deed.kind === "way") deed.way.forEach((way, axis) => sum[axis]! += way);
    }
    const [forward, right, up] = sum;
    this.#hands.run()?.hold({
      forward: forward!,
      right: right!,
      up: up!,
      isBoosted: this.#isBoosted,
    });
  }
}
