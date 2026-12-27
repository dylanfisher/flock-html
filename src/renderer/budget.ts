/** Past this many slices, four million particles, more no longer show. */
export const MOST_SLICES = 16;

/** The GPU times to aim between, as shares of the time a frame has. */
const TOO_LONG = 0.7;
const HAS_ROOM = 0.35;
/** The longest time a frame counts as having, however slow the display or the page is. */
const LONGEST_FRAME = 1000 / 60;
/** The timed frames each decision is made on. */
const WINDOW = 30;

/** How much a frame draws. */
export interface Load {
  readonly slices: number;
  /** Whether the frame is drawn at half its width and height. */
  readonly isCoarse: boolean;
}

/**
 * How many slices to start with, from how long one unseen step took with one slice and with
 * `slices` of them. A step has a part that doesn't grow with the count, and showing a particle
 * costs about as much again as stepping it.
 */
export function openingSlices(oneSlice: number, slices: number, moreSlices: number): number {
  const each = Math.max((moreSlices - oneSlice) / (slices - 1), 0.001);
  const fixed = Math.max(oneSlice - each, 0);
  const fits = (HAS_ROOM * LONGEST_FRAME - fixed) / (2 * each);
  return Math.min(Math.max(Math.floor(fits), 1), MOST_SLICES);
}

/**
 * Keeps the flock as large as the GPU has time for. A browser won't say what the GPU is, so this
 * goes by how long the frames take on it.
 */
export class Budget {
  #load: Load;
  /** One less than a count that proved too slow, so the flock doesn't swing back to it. */
  #most: number;
  #times: number[] = [];

  constructor(slices: number, most: number) {
    this.#most = most;
    this.#load = { slices: Math.min(slices, most), isCoarse: false };
  }

  get load(): Load {
    return this.#load;
  }

  /** Forgets what was too slow, for a frame of another size. */
  reset(most: number): void {
    this.#most = most;
    this.#times = [];
    this.#load = { slices: Math.min(this.#load.slices, most), isCoarse: false };
  }

  /** Takes in one timed frame. `interval` is the time from one frame to the next. */
  observe(gpuTime: number, interval: number): void {
    this.#times.push(gpuTime);
    if (this.#times.length < WINDOW) return;
    const median = this.#times.sort((a, b) => a - b)[WINDOW / 2]!;
    this.#times = [];
    const share = median / Math.min(interval, LONGEST_FRAME);
    const { slices, isCoarse } = this.#load;
    if (share > TOO_LONG) {
      if (slices === 1) {
        this.#load = { slices, isCoarse: true };
        return;
      }
      this.#most = slices - 1;
      const fits = Math.floor(slices * TOO_LONG / share);
      this.#load = { slices: Math.min(Math.max(fits, 1), this.#most), isCoarse };
    } else if (share < HAS_ROOM) {
      const more = slices + Math.ceil(slices / 4);
      this.#load = { slices: Math.min(more, this.#most), isCoarse };
    }
  }
}
