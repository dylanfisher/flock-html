/// <reference lib="deno.ns" />
import { Core, type Run } from "../src/core/core.ts";
import { Flock } from "../src/renderer/flock.ts";
import { createPipelines, type Pipelines } from "../src/renderer/pipelines.ts";

/** The format the page's canvas is drawn in, but for the order of its channels. */
const FORMAT: GPUTextureFormat = "rgba8unorm-srgb";

/** A seed that opens in each of the five resting shapes. */
export const SEEDS = { Haze: 2, Sheets: 3, Veins: 1, "Loose sphere": 7, Clumps: 9 };

export interface Gpu {
  device: GPUDevice;
  core: Core;
  pipelines: Pipelines;
}

export async function loadCore(): Promise<Core> {
  const bytes = await Deno.readFile(new URL("../dist/core.wasm", import.meta.url));
  const { instance } = await WebAssembly.instantiate(bytes);
  return new Core(instance);
}

export async function openGpu(): Promise<Gpu> {
  const adapter = await navigator.gpu.requestAdapter();
  if (!adapter) throw new Error("these tests need a GPU");
  const device = await adapter.requestDevice();
  const core = await loadCore();
  return { device, core, pipelines: await createPipelines(device, core.constants, FORMAT) };
}

/** A flock drawn with no screen and no waiting on real time. */
export class OffscreenFlock {
  readonly flock: Flock;
  readonly run: Run;
  readonly #device: GPUDevice;
  readonly #frame: GPUTexture;

  constructor({ device, core, pipelines }: Gpu, seed: number, width = 320, height = 200) {
    this.#device = device;
    this.run = core.createRun(seed, seed);
    this.flock = new Flock(device, core, pipelines, this.run, seed);
    this.#frame = device.createTexture({
      size: [width, height],
      format: FORMAT,
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC,
    });
  }

  /** Draws `count` frames a thirtieth of a second apart. */
  async draw(count: number): Promise<void> {
    const { width, height } = this.#frame;
    const view = this.#frame.createView();
    for (let frame = 1; frame <= count; frame++) {
      const encoder = this.#device.createCommandEncoder();
      this.flock.encode({ dt: 1 / 30, moves: true, width, height }, view, encoder);
      this.#device.queue.submit([encoder.finish()]);
      if (frame % 10 === 0) await this.#device.queue.onSubmittedWorkDone();
    }
  }

  /** The frame's red, green, blue and alpha, in rows from the top. */
  async light(): Promise<Uint8Array> {
    const { width, height } = this.#frame;
    // A row of a copy has to be a multiple of 256 bytes.
    const stride = Math.ceil(width * 4 / 256) * 256;
    const rows = await this.#read(stride * height, (encoder, buffer) => {
      const to = { buffer, bytesPerRow: stride };
      encoder.copyTextureToBuffer({ texture: this.#frame }, to, [width, height]);
    });
    const light = new Uint8Array(width * height * 4);
    for (let row = 0; row < height; row++) {
      const start = row * stride;
      light.set(new Uint8Array(rows, start, width * 4), row * width * 4);
    }
    return light;
  }

  /** Every particle's place and its number, one after another. */
  async places(): Promise<Float32Array> {
    const size = this.flock.count * 16;
    return new Float32Array(
      await this.#read(size, (encoder, buffer) => {
        encoder.copyBufferToBuffer(this.flock.places, 0, buffer, 0, size);
      }),
    );
  }

  async #read(
    size: number,
    copy: (encoder: GPUCommandEncoder, to: GPUBuffer) => void,
  ): Promise<ArrayBuffer> {
    const buffer = this.#device.createBuffer({
      size,
      usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    });
    const encoder = this.#device.createCommandEncoder();
    copy(encoder, buffer);
    this.#device.queue.submit([encoder.finish()]);
    await buffer.mapAsync(GPUMapMode.READ);
    const bytes = buffer.getMappedRange().slice(0);
    buffer.destroy();
    return bytes;
  }
}
