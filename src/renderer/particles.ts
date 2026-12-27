import { DOT_BYTES } from "./pipelines.ts";

/** A `vec4f` place with the particle's number, and a velocity as four half floats. */
const PLACE_BYTES = 16;
export const VELOCITY_BYTES = 8;
/** A `Streak` in marks-common.wgsl. */
const STREAK_BYTES = 48;

/** The buffers whose size goes by the number of particles. */
export class Particles {
  readonly places: GPUBuffer;
  readonly velocities: GPUBuffer;
  readonly dots: GPUBuffer;
  readonly streaks: GPUBuffer;

  constructor(device: GPUDevice, readonly count: number) {
    const { STORAGE, COPY_SRC, COPY_DST, VERTEX } = GPUBufferUsage;
    const kept = STORAGE | COPY_SRC | COPY_DST;
    const buffer = (label: string, size: number, usage: number) =>
      device.createBuffer({ label, size, usage });
    this.places = buffer("places", count * PLACE_BYTES, kept);
    this.velocities = buffer("velocities", count * VELOCITY_BYTES, kept);
    this.dots = buffer("dots", count * DOT_BYTES, STORAGE | VERTEX);
    // No more than about 3 in 100 particles are ever tracers.
    const streaks = Math.ceil(count / 30) + 1000;
    this.streaks = buffer("streaks", streaks * STREAK_BYTES, STORAGE);
  }

  /** Copies the particles of `other`, which holds no more than this does. */
  copy(other: Particles, encoder: GPUCommandEncoder): void {
    encoder.copyBufferToBuffer(other.places, 0, this.places, 0, other.places.size);
    encoder.copyBufferToBuffer(other.velocities, 0, this.velocities, 0, other.velocities.size);
  }

  destroy(): void {
    for (const buffer of [this.places, this.velocities, this.dots, this.streaks]) buffer.destroy();
  }
}
