/** Frames between two that are timed: often enough to steer by, and nearly free. */
const EVERY = 4;

/** The two times a frame writes: as its first pass starts, and as its last one ends. */
export interface FrameTimestamps {
  first: GPUComputePassTimestampWrites;
  last: GPURenderPassTimestampWrites;
}

/**
 * Times the GPU's work on some of the frames. Where the browser has no timestamps, it takes the
 * time from handing a frame over until it is done, which is a little longer.
 */
export class GpuTimer {
  readonly #device: GPUDevice;
  readonly #report: (milliseconds: number) => void;
  readonly #queries: { set: GPUQuerySet; resolved: GPUBuffer; read: GPUBuffer } | undefined;
  #frames = 0;
  #isBusy = false;

  constructor(device: GPUDevice, report: (milliseconds: number) => void) {
    this.#device = device;
    this.#report = report;
    if (!device.features.has("timestamp-query")) return;
    this.#queries = {
      set: device.createQuerySet({ type: "timestamp", count: 2 }),
      resolved: device.createBuffer({
        size: 16,
        usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC,
      }),
      read: device.createBuffer({
        size: 16,
        usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
      }),
    };
  }

  /**
   * Has `encode` encode a frame, timed when it is a frame's turn, and submits it.
   */
  submit(encode: (encoder: GPUCommandEncoder, timestamps?: FrameTimestamps) => void): void {
    const encoder = this.#device.createCommandEncoder();
    const isTimed = !this.#isBusy && this.#frames++ % EVERY === 0;
    const queries = isTimed ? this.#queries : undefined;
    if (!queries) {
      encode(encoder);
      this.#device.queue.submit([encoder.finish()]);
      if (isTimed) this.#timeByClock();
      return;
    }
    encode(encoder, {
      first: { querySet: queries.set, beginningOfPassWriteIndex: 0 },
      last: { querySet: queries.set, endOfPassWriteIndex: 1 },
    });
    encoder.resolveQuerySet(queries.set, 0, 2, queries.resolved, 0);
    encoder.copyBufferToBuffer(queries.resolved, 0, queries.read, 0, 16);
    this.#device.queue.submit([encoder.finish()]);
    this.#finish(async () => {
      await queries.read.mapAsync(GPUMapMode.READ);
      const [start, end] = new BigUint64Array(queries.read.getMappedRange());
      queries.read.unmap();
      return Number(end! - start!) / 1e6;
    });
  }

  #timeByClock(): void {
    const start = performance.now();
    this.#finish(async () => {
      await this.#device.queue.onSubmittedWorkDone();
      return performance.now() - start;
    });
  }

  async #finish(measure: () => Promise<number>): Promise<void> {
    this.#isBusy = true;
    try {
      const milliseconds = await measure();
      // Some drivers give a pair out of order now and then.
      if (milliseconds > 0) this.#report(milliseconds);
    } catch (error) {
      // A lost device rejects these, and whoever made the device hears of that from it.
      const isLost = error instanceof DOMException &&
        (error.name === "AbortError" || error.name === "OperationError");
      if (!isLost) throw error;
    } finally {
      this.#isBusy = false;
    }
  }
}
