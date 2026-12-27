import type { Run } from "../core/core.ts";
import { compact } from "./compact.ts";

/** Hands the fingers on the flock to the core, which tells the gestures apart. */
export class Touch {
  readonly #canvas: HTMLCanvasElement;
  readonly #run: () => Run | undefined;
  /** The pointers that are down, each at the place that is its finger in the core. */
  readonly #fingers: (number | undefined)[];

  /** `onStart` is called as a finger comes down. */
  constructor(
    canvas: HTMLCanvasElement,
    mostFingers: number,
    run: () => Run | undefined,
    onStart: () => void,
  ) {
    this.#canvas = canvas;
    this.#run = run;
    this.#fingers = Array(mostFingers).fill(undefined);
    canvas.addEventListener("pointerdown", (event) => {
      // In a wide window the mouse is for the header, and the keyboard plays the flock.
      if (event.pointerType === "mouse" && !compact.matches) return;
      const free = this.#fingers.indexOf(undefined);
      if (free === -1) return;
      onStart();
      canvas.setPointerCapture(event.pointerId);
      this.#fingers[free] = event.pointerId;
      this.#touch(free, event, true);
    });
    canvas.addEventListener("pointermove", (event) => {
      const finger = this.#fingers.indexOf(event.pointerId);
      if (finger !== -1) this.#touch(finger, event, true);
    });
    // Whichever comes first: a finger that seems to stay down would make the next one a second.
    for (const end of ["pointerup", "pointercancel", "lostpointercapture"] as const) {
      canvas.addEventListener(end, (event) => {
        const finger = this.#fingers.indexOf(event.pointerId);
        if (finger === -1) return;
        this.#fingers[finger] = undefined;
        this.#touch(finger, event, false);
      });
    }
  }

  #touch(finger: number, { clientX, clientY }: PointerEvent, isDown: boolean): void {
    const { left, top, width, height } = this.#canvas.getBoundingClientRect();
    const across = 2 * (clientX - left) / width - 1;
    const up = 1 - 2 * (clientY - top) / height;
    this.#run()?.touch(finger, across, up, isDown);
  }
}
