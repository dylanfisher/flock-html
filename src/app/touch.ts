import type { Run } from "../core/core.ts";

/** How far a pixel of scrolling zooms, and one of a pinch on a trackpad, which counts fewer. */
const SCROLL = 0.0015;
const PINCH = 0.01;
/** Pixels in a line, which some browsers scroll by. */
const LINE = 16;

/**
 * Hands the fingers and the mouse on the flock to the core, which tells the gestures apart. The mouse is a
 * finger, and its right button squeezes the whole flock, as a pinch does.
 */
export class Touch {
  readonly #canvas: HTMLCanvasElement;
  readonly #run: () => Run | undefined;
  /** The pointers that are down, each at the place that is its finger in the core. */
  readonly #fingers: (number | undefined)[];
  /** The pointer whose right button is down. */
  #squeezing: number | undefined;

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
      // On a Mac a click with Control is a right click.
      const isMouse = event.pointerType === "mouse";
      if (isMouse && (event.button === 2 || (event.button === 0 && event.ctrlKey))) {
        onStart();
        canvas.setPointerCapture(event.pointerId);
        this.#squeezing = event.pointerId;
        this.#run()?.play("Squeeze", true);
        return;
      }
      if (event.button !== 0) return;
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
    canvas.addEventListener("wheel", (event) => {
      // The page itself would zoom, or go back a page.
      event.preventDefault();
      const pixels = event.deltaY * (event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? 1 : LINE);
      // A browser gives a pinch on a trackpad as scrolling with Control.
      this.#run()?.zoom(pixels * (event.ctrlKey ? PINCH : SCROLL));
    }, { passive: false });
    // The menu would come up over the squeeze.
    canvas.addEventListener("contextmenu", (event) => event.preventDefault());
    // Whichever comes first: a finger that seems to stay down would make the next one a second.
    for (const end of ["pointerup", "pointercancel", "lostpointercapture"] as const) {
      canvas.addEventListener(end, (event) => {
        if (event.pointerId === this.#squeezing) {
          this.#squeezing = undefined;
          this.#run()?.play("Squeeze", false);
        }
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
