/** What `core/src/exports.rs` exports. A pointer is a number: an address in the memory. */
interface Exports {
  memory: WebAssembly.Memory;
  create_run(seed: number, flockSeed: number): number;
  form(run: number, slices: number): void;
  step(
    run: number,
    dt: number,
    moves: boolean,
    width: number,
    height: number,
    slices: number,
  ): void;
  is_still(run: number): number;
  set_mood(run: number, energy: number, division: number): void;
  skip(run: number): void;
  uniforms(run: number): number;
  clumps(run: number): number;
  glance(run: number): number;
  glance_bytes(): number;
  uniforms_bytes(): number;
  clumps_bytes(): number;
  most_clumps(): number;
  most_groups(): number;
  most_predators(): number;
  orb_count(): number;
  satellite_count(): number;
  slice_length(): number;
  grid_cells(): number;
  grid_half_width(): number;
}

/** The numbers that the core decides and the shaders and buffers are made to fit. */
export interface CoreConstants {
  readonly uniformsBytes: number;
  readonly clumpsBytes: number;
  readonly mostClumps: number;
  readonly mostGroups: number;
  readonly mostPredators: number;
  readonly orbCount: number;
  readonly satelliteCount: number;
  /** The particles in a slice. The flock is a whole number of slices. */
  readonly sliceLength: number;
  readonly gridCells: number;
  readonly gridHalfWidth: number;
}

/** How the flock behaves: how wild it is, and how far it lives as many flocks. Both 0 to 1. */
export interface Mood {
  readonly energy: number;
  readonly division: number;
}

/** A frame to step the flock to. */
export interface FrameRequest {
  /** Real seconds since the last frame. */
  dt: number;
  /** Whether the flock moves, or slows to a stop and stays. */
  moves: boolean;
  width: number;
  height: number;
  slices: number;
}

/** The resting shapes, in the order of `RestKind` in `core/src/rest.rs`. */
const SHAPES = ["Haze", "Sheets", "Veins", "Loose sphere", "Clumps"] as const;

export type Shape = typeof SHAPES[number];

/** The parts of the picture that wander, each from 0 to 1 over its own range. */
export interface Bars {
  spread: number;
  speed: number;
  wind: number;
  streaks: number;
  closeness: number;
}

export type Happening = "splitting up" | "rolling waves" | "predators";

/** What the flock is doing, for a person to read. */
export interface Glance {
  shape: Shape;
  /** The shape it is easing from, while it does. */
  from: Shape | undefined;
  bars: Bars;
  /** What is happening on top of the shape, each strong enough to see. */
  happenings: Happening[];
  /** The palette, each color as red, green and blue from 0 to 1 in Display P3. */
  colors: number[][];
}

/** Bytes in the core's memory. They are good until the next call into the core. */
export type CoreBytes = Uint8Array<ArrayBuffer>;

/** The WebAssembly core, which decides the picture for every frame. */
export class Core {
  readonly constants: CoreConstants;
  readonly #exports: Exports;

  constructor(instance: WebAssembly.Instance) {
    // The compiler can't see into the module; the tests call every one of these.
    const core = instance.exports as unknown as Exports;
    this.#exports = core;
    this.constants = {
      uniformsBytes: core.uniforms_bytes(),
      clumpsBytes: core.clumps_bytes(),
      mostClumps: core.most_clumps(),
      mostGroups: core.most_groups(),
      mostPredators: core.most_predators(),
      orbCount: core.orb_count(),
      satelliteCount: core.satellite_count(),
      sliceLength: core.slice_length(),
      gridCells: core.grid_cells(),
      gridHalfWidth: core.grid_half_width(),
    };
  }

  /** Compiles the module as it downloads. */
  static async load(response: Promise<Response>): Promise<Core> {
    const { instance } = await WebAssembly.instantiateStreaming(response);
    return new Core(instance);
  }

  /** `seed` picks the wander, and `flockSeed` where the particles start. */
  createRun(seed: number, flockSeed: number): Run {
    return new Run(this.#exports, this.constants, seed, flockSeed);
  }
}

/** The fields of `Glance` in `core/src/glance.rs`, in order. */
type Glanced = [
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  ...number[],
];

/** One run of the flock. Each step leaves what the shaders read in `uniforms`. */
export class Run {
  readonly #core: Exports;
  readonly #constants: CoreConstants;
  readonly #run: number;

  constructor(core: Exports, constants: CoreConstants, seed: number, flockSeed: number) {
    this.#core = core;
    this.#constants = constants;
    this.#run = core.create_run(seed, flockSeed);
  }

  /** Steps the flock on without showing it. */
  form(slices: number): void {
    this.#core.form(this.#run, slices);
  }

  step({ dt, moves, width, height, slices }: FrameRequest): void {
    this.#core.step(this.#run, dt, moves, width, height, slices);
  }

  /** Whether the last step left the flock still, so the next frame would be the same. */
  get isStill(): boolean {
    return this.#core.is_still(this.#run) !== 0;
  }

  /** Has the flock ease into another mood. */
  setMood({ energy, division }: Mood): void {
    this.#core.set_mood(this.#run, energy, division);
  }

  /** Eases to the next resting shape without waiting for this visit to end. */
  skip(): void {
    this.#core.skip(this.#run);
  }

  get glance(): Glance {
    const { buffer, byteOffset, byteLength } = this.#bytes(
      this.#core.glance(this.#run),
      this.#core.glance_bytes(),
    );
    const [
      shape,
      last,
      share,
      spread,
      speed,
      wind,
      streaks,
      closeness,
      split,
      wave,
      predator,
      ...rgb
    ] = new Float32Array(
      buffer,
      byteOffset,
      byteLength / 4,
    ) as Iterable<number> as Glanced;
    const happenings: [Happening, number][] = [
      ["splitting up", split],
      ["rolling waves", wave],
      ["predators", predator],
    ];
    return {
      shape: SHAPES[shape]!,
      from: share < 1 && last !== shape ? SHAPES[last] : undefined,
      bars: { spread, speed, wind, streaks, closeness },
      happenings: happenings.filter(([, strength]) => strength > 0.2).map(([name]) => name),
      colors: [rgb.slice(0, 3), rgb.slice(3, 6), rgb.slice(6, 9)],
    };
  }

  get uniforms(): CoreBytes {
    return this.#bytes(this.#core.uniforms(this.#run), this.#constants.uniformsBytes);
  }

  get clumps(): CoreBytes {
    return this.#bytes(this.#core.clumps(this.#run), this.#constants.clumpsBytes);
  }

  /** A view, not a copy. Made anew each time, since memory that grows detaches old views. */
  #bytes(address: number, length: number): CoreBytes {
    return new Uint8Array(this.#core.memory.buffer as ArrayBuffer, address, length);
  }
}
