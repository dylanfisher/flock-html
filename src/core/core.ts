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
  sound(run: number): number;
  sound_length(): number;
  hear(run: number, rate: number, dt: number, songSeconds: number): void;
  hush(run: number): void;
  fly(run: number, isFlying: boolean): void;
  roam(run: number, isOn: boolean): void;
  zoom(run: number, amount: number): void;
  hold(run: number, forward: number, right: number, up: number, isBoosted: boolean): void;
  play(run: number, part: number, isDown: boolean): void;
  touch(run: number, index: number, x: number, y: number, isDown: boolean): void;
  tip(run: number, right: number, top: number): void;
  fingers(): number;
  change_music(run: number, score: number): void;
  start_score(rate: number, partLength: number): number;
  score_part(reading: number): number;
  read_score(reading: number, length: number): void;
  finish_score(reading: number): number;
  drop_score(score: number): void;
  sections(score: number): number;
  section_count(score: number): number;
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
  readonly soundLength: number;
  readonly mostGroups: number;
  readonly mostPredators: number;
  /** The fingers a run follows at once. */
  readonly fingers: number;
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

/** What a viewer can play on the keyboard, in the order of `Part` in `core/src/play.rs`. */
export const PARTS = [
  "Kick",
  "Snare",
  "Sparkle",
  "Ripple",
  "Squeeze",
  "Burst",
  "Red",
  "Orange",
  "Yellow",
  "Green",
  "Blue",
  "Violet",
  "Flash",
  "Slow",
  "Rush",
  "Swirl",
  "Wave",
  "Dark",
  "Split",
  "Scatter",
  "Explore",
  "Hunt",
  "Follow",
  "Shape",
] as const;

export type Part = typeof PARTS[number];

/** What a flying viewer holds down, each way from -1 to 1. */
export interface Keys {
  forward: number;
  right: number;
  up: number;
  isBoosted: boolean;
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
  /** The music as it is heard, each 0 to 1. */
  level: number;
  kick: number;
  /** What a flying viewer has built up by the boost, 0 to 1. */
  momentum: number;
  /** Whether the viewer has the camera. */
  isFlown: boolean;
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
      soundLength: core.sound_length(),
      mostGroups: core.most_groups(),
      mostPredators: core.most_predators(),
      fingers: core.fingers(),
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

  /** Starts to read a track at `rate` samples a second, at most `partLength` of them at a time. */
  startScore(rate: number, partLength: number): ScoreReading {
    return new ScoreReading(this.#exports, rate, partLength);
  }

  /** Frees a score that no run took. */
  dropScore(score: Score): void {
    this.#exports.drop_score(score.address);
  }
}

/** A stretch of a track that sounds alike, as `Section` in `core/src/score.rs`. */
export interface Section {
  /** Seconds into the track. */
  start: number;
  end: number;
  /** Against the rest of the track, 0 to 1. */
  energy: number;
  /** How hard the track drops into it, 0 where it doesn't. */
  drop: number;
}

/** A whole track read ahead of time. */
export interface Score {
  /** Where it lies in the core's memory. */
  readonly address: number;
  readonly sections: Section[];
}

/** A track being read. It has to be finished, which frees it. */
export class ScoreReading {
  readonly #core: Exports;
  readonly #reading: number;

  constructor(core: Exports, rate: number, partLength: number) {
    this.#core = core;
    this.#reading = core.start_score(rate, partLength);
  }

  /** Reads the next part, given as the same stretch of every channel. */
  read(channels: Float32Array[]): void {
    const length = channels[0]!.length;
    const { memory } = this.#core;
    const part = new Float32Array(memory.buffer, this.#core.score_part(this.#reading), length);
    part.fill(0);
    for (const channel of channels) {
      for (let i = 0; i < length; i++) part[i]! += channel[i]! / channels.length;
    }
    this.#core.read_score(this.#reading, length);
  }

  finish(): Score {
    const address = this.#core.finish_score(this.#reading);
    const count = this.#core.section_count(address);
    const { buffer } = this.#core.memory;
    const fields = new Float32Array(buffer, this.#core.sections(address), 4 * count);
    const sections = Array.from({ length: count }, (_, i) => {
      const [start, end, energy, drop] = fields.subarray(4 * i, 4 * i + 4);
      return { start: start!, end: end!, energy: energy!, drop: drop! };
    });
    return { address, sections };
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

  /** Hands the camera to the viewer, or takes it back. */
  fly(isFlying: boolean): void {
    this.#core.fly(this.#run, isFlying);
  }

  /** Has the automatic camera roam about, or only drift. */
  roam(isOn: boolean): void {
    this.#core.roam(this.#run, isOn);
  }

  /** Takes the camera further off, or nearer below 0: `amount` is the logarithm of how many times. */
  zoom(amount: number): void {
    this.#core.zoom(this.#run, amount);
  }

  /** Moves the camera, which goes back to its own way once the viewer has rested. */
  hold({ forward, right, up, isBoosted }: Keys): void {
    this.#core.hold(this.#run, forward, right, up, isBoosted);
  }

  /** Strikes a part, or lets it go. */
  play(part: Part, isDown: boolean): void {
    this.#core.play(this.#run, PARTS.indexOf(part), isDown);
  }

  /** Puts finger `index` on the frame, `x` and `y` from -1 to 1 across and up, or lifts it. */
  touch(index: number, x: number, y: number, isDown: boolean): void {
    this.#core.touch(this.#run, index, x, y, isDown);
  }

  /** Tips the screen: how far down its right side and its top are, each from -1 to 1. */
  tip(right: number, top: number): void {
    this.#core.tip(this.#run, right, top);
  }

  /** Hears the newest sound, `dt` seconds after the last, `songSeconds` into the score's track. */
  hear(
    fill: (sound: Float32Array<ArrayBuffer>) => void,
    rate: number,
    dt: number,
    songSeconds: number,
  ): void {
    const { buffer, byteOffset } = this.#bytes(this.#core.sound(this.#run), 0);
    fill(new Float32Array(buffer, byteOffset, this.#core.sound_length()));
    this.#core.hear(this.#run, rate, dt, songSeconds);
  }

  /** Takes the music for paused until it is heard again. */
  hush(): void {
    this.#core.hush(this.#run);
  }

  /** Starts on other music, or none. The run takes the score, which can't be used again. */
  changeMusic(score?: Score): void {
    this.#core.change_music(this.#run, score?.address ?? 0);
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
      level,
      kick,
      momentum,
      isFlown,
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
      level,
      kick,
      momentum,
      isFlown: isFlown !== 0,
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
