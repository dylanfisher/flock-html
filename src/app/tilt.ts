import type { Run } from "../core/core.ts";
import { element, onClick } from "./dom.ts";

/** Milliseconds for the way the screen is held to count as level. */
const LEVELS_IN = 12_000;
/** How soon the motion comes, in milliseconds, where the page needn't ask. */
const UNASKED_WITHIN = 500;
/** How much of its weight a side of the screen takes on when it is tipped all the way. */
const FULL = 0.45;

/**
 * How much of its weight the screen has toward its right side and its top, each from -1 to 1. `beta`
 * and `gamma` are a `DeviceOrientationEvent`'s, and `angle` is the screen's own, all in degrees.
 */
export function weight(beta: number, gamma: number, angle: number): [number, number] {
  const [b, g, a] = [beta, gamma, angle].map((x) => x * Math.PI / 180) as [number, number, number];
  // Toward the right side and the top of the device as it is held upright.
  const right = Math.sin(g) * Math.cos(b);
  const top = -Math.sin(b);
  return [
    right * Math.cos(a) - top * Math.sin(a),
    right * Math.sin(a) + top * Math.cos(a),
  ];
}

/** Safari has a page ask before it hears of the device's motion, and only from a tap. */
interface AskingEvent {
  requestPermission?(): Promise<PermissionState>;
}

/** Tips the flock as the device is tipped, from however it is usually held. */
export class Tilt {
  readonly #run: () => Run | undefined;
  readonly #button = element("tilt", HTMLButtonElement);
  #level: [number, number] | undefined;
  #angle = 0;
  #heardAt = 0;

  /** `say` tells the viewer something. */
  constructor(run: () => Run | undefined, say: (text: string) => void) {
    this.#run = run;
    // Missing where the page isn't served over https.
    if (!("DeviceOrientationEvent" in globalThis)) return;
    addEventListener("deviceorientation", (event) => this.#tipped(event));
    const asking = DeviceOrientationEvent as AskingEvent;
    if (!asking.requestPermission || !matchMedia("(pointer: coarse)").matches) return;
    // Some browsers have the question and tell the page of the motion without it.
    setTimeout(() => this.#button.hidden = this.#level !== undefined, UNASKED_WITHIN);
    onClick(this.#button, () => {
      asking.requestPermission!().then((answer) => {
        this.#button.hidden = true;
        say(answer === "granted" ? "Tip your phone to pour the flock" : "Tilt stays off");
      }).catch((error: unknown) => {
        console.error(error);
        say("Tilt doesn’t work here");
      });
    });
  }

  #tipped({ beta, gamma, timeStamp }: DeviceOrientationEvent): void {
    // A computer without the sensor sends one event with nothing in it.
    if (beta === null || gamma === null) return;
    const { angle } = screen.orientation;
    const now = weight(beta, gamma, angle);
    if (!this.#level || angle !== this.#angle) this.#level = now;
    const share = 1 - Math.exp(-Math.max(timeStamp - this.#heardAt, 0) / LEVELS_IN);
    [this.#angle, this.#heardAt] = [angle, timeStamp];
    const level = this.#level;
    for (const i of [0, 1] as const) level[i] += share * (now[i] - level[i]);
    this.#run()?.tip((now[0] - level[0]) / FULL, (now[1] - level[1]) / FULL);
  }
}
