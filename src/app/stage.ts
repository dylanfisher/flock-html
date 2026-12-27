import type { Core, Run } from "../core/core.ts";
import { Budget, type Load, MOST_SLICES, openingSlices } from "../renderer/budget.ts";
import { Flock } from "../renderer/flock.ts";
import { GpuTimer } from "../renderer/gpu_timer.ts";
import { BRIGHT_FORMAT, createPipelines } from "../renderer/pipelines.ts";
import type { Settings } from "./settings.ts";

/** Saving power draws half the frames a usual display shows, and half the particles at most. */
const SAVING_FRAME = 1000 / 30;
const SAVING_SLICES = MOST_SLICES / 2;
/** A display's frames don't come exactly on time. */
const EARLY = 2;

/**
 * The steps the flock runs before it is first shown, a thirtieth of a second each. It forms small
 * and so quickly, is timed at two sizes, and has the last ones to settle at its full size.
 */
const FORMING = { small: 240, timed: 40, whole: 80 };
const TIMED_SLICES = 4;

/** Whether the screen shows light brighter than a page's white. It changes with the window's screen. */
const brightScreen = matchMedia("(dynamic-range: high)");

/** How the last second went, for the help box. */
export interface Stats {
  particles: number;
  framesPerSecond: number;
  /** Milliseconds a frame takes on the GPU, once one has been timed. */
  gpuTime: number | undefined;
}

/** The canvas and the flock on it: draws a frame for each the display shows. */
export class Stage {
  readonly #canvas: HTMLCanvasElement;
  readonly #context: GPUCanvasContext;
  readonly #device: GPUDevice;
  /** What the canvas holds, and what the shaders take it for. */
  readonly #stored: GPUTextureFormat;
  readonly #format: GPUTextureFormat;
  readonly run: Run;
  readonly #flock: Flock;
  readonly #budget: Budget;
  readonly #timer: GpuTimer;
  readonly #observer: ResizeObserver;
  readonly #onFrame: (run: Run, dt: number) => void;

  #settings: Settings;
  #isPaused = false;
  /** Whether the canvas takes light brighter than white. */
  #isBright = false;
  /** Whether a still picture has to be drawn once more, for a new size or count. */
  #isStale = true;
  #size = { width: 0, height: 0 };
  #drawnAt = performance.now();
  /** The usual time from one frame to the next. */
  #interval = 1000 / 60;
  #gpuTime: number | undefined;
  #next = 0;

  /**
   * Compiles the shaders and forms the flock, then starts to draw. `onFrame` is called before
   * each frame, and `onEnd` is told why when the browser takes the GPU away.
   */
  static async open(
    canvas: HTMLCanvasElement,
    core: Core,
    settings: Settings,
    onFrame: (run: Run, dt: number) => void,
    onEnd: (reason: string) => void,
  ): Promise<Stage> {
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
    if (!adapter) throw new Error("the browser found no GPU it can use");
    const device = await adapter.requestDevice({
      requiredFeatures: adapter.features.has("timestamp-query") ? ["timestamp-query"] : [],
    });
    device.addEventListener("uncapturederror", (event) => {
      console.error(event.error.message);
    });
    const context = canvas.getContext("webgpu");
    if (!context) throw new Error("the canvas has no WebGPU context");
    const stored = navigator.gpu.getPreferredCanvasFormat();
    const format = `${stored}-srgb` as GPUTextureFormat;
    const [seed, flockSeed] = crypto.getRandomValues(new Uint32Array(2));
    const pipelines = await createPipelines(device, core.constants, format);
    const run = core.createRun(seed!, flockSeed!);
    run.setMood(settings.mood);
    const flock = new Flock(device, core, pipelines, run, flockSeed!);
    const small = await flock.form(FORMING.small);
    flock.resize(TIMED_SLICES);
    const timed = await flock.form(FORMING.timed);
    const budget = new Budget(
      openingSlices(small, TIMED_SLICES, timed),
      mostSlices(settings),
    );
    flock.resize(settings.slices === "auto" ? budget.load.slices : settings.slices);
    await flock.form(FORMING.whole);

    const stage = new Stage(
      canvas,
      context,
      device,
      stored,
      format,
      run,
      flock,
      budget,
      settings,
      onFrame,
    );
    device.lost.then(({ reason, message }) => {
      stage.#close();
      onEnd(`${reason}: ${message}`);
    });
    return stage;
  }

  private constructor(
    canvas: HTMLCanvasElement,
    context: GPUCanvasContext,
    device: GPUDevice,
    stored: GPUTextureFormat,
    format: GPUTextureFormat,
    run: Run,
    flock: Flock,
    budget: Budget,
    settings: Settings,
    onFrame: (run: Run, dt: number) => void,
  ) {
    this.#canvas = canvas;
    this.#context = context;
    this.#device = device;
    this.#stored = stored;
    this.#format = format;
    this.#configure();
    brightScreen.addEventListener("change", this.#configure);
    this.run = run;
    this.#flock = flock;
    this.#budget = budget;
    this.#settings = settings;
    this.#onFrame = onFrame;
    this.#timer = new GpuTimer(device, (milliseconds) => {
      this.#gpuTime = milliseconds;
      if (this.#settings.slices === "auto") this.#budget.observe(milliseconds, this.#interval);
    });
    this.#observer = new ResizeObserver(([entry]) => this.#resized(entry!));
    try {
      this.#observer.observe(canvas, { box: "device-pixel-content-box" });
    } catch {
      // Safari has no such box, and `#resized` works the pixels out.
      this.#observer.observe(canvas);
    }
    this.#next = requestAnimationFrame(this.#animate);
  }

  get stats(): Stats {
    return {
      particles: this.#flock.count,
      framesPerSecond: this.#isStill ? 0 : 1000 / this.#interval,
      gpuTime: this.#gpuTime,
    };
  }

  /** Slows the flock to a stop, or sets it off again. Returns whether it is now paused. */
  togglePause(): boolean {
    this.#isPaused = !this.#isPaused;
    return this.#isPaused;
  }

  apply(settings: Settings): void {
    const { slices, savesPower } = this.#settings;
    this.#settings = settings;
    this.run.setMood(settings.mood);
    if (slices === settings.slices && savesPower === settings.savesPower) return;
    this.#budget.reset(mostSlices(settings));
    this.#isStale = true;
  }

  get #isStill(): boolean {
    return this.#isPaused && this.run.isStill;
  }

  /** How much to draw: what the viewer picked, or what the GPU has time for. */
  get #load(): Load {
    const { slices } = this.#settings;
    return slices === "auto" ? this.#budget.load : { slices, isCoarse: false };
  }

  /**
   * Sets the canvas up for the screen it is on. The shaders write light in the wide colors of Apple
   * displays, which the browser maps to what the display has.
   */
  #configure = (): void => {
    const usual: GPUCanvasConfiguration = {
      device: this.#device,
      format: this.#stored,
      viewFormats: [this.#format],
      colorSpace: "display-p3",
      alphaMode: "opaque",
    };
    this.#isStale = true;
    this.#isBright = brightScreen.matches;
    if (this.#isBright) {
      this.#context.configure({
        ...usual,
        format: BRIGHT_FORMAT,
        viewFormats: [],
        toneMapping: { mode: "extended" },
      });
      // A browser that doesn't know the setting leaves it out here, and would cut the light off.
      this.#isBright = this.#context.getConfiguration?.()?.toneMapping?.mode === "extended";
    }
    if (!this.#isBright) this.#context.configure(usual);
  };

  #animate = (now: number): void => {
    this.#next = requestAnimationFrame(this.#animate);
    const since = now - this.#drawnAt;
    if (this.#settings.savesPower && since < SAVING_FRAME - EARLY) return;
    this.#drawnAt = now;
    // The canvas keeps showing its last frame, so a still flock costs no GPU time.
    if (this.#isStill && !this.#isStale) return;
    if (this.#size.width === 0 || this.#size.height === 0) return;
    this.#isStale = false;
    // A hidden tab gets no frames, and the gap it leaves says nothing about the display.
    if (since > 0 && since < 250) this.#interval += 0.05 * (since - this.#interval);

    const { slices, isCoarse } = this.#load;
    if (slices !== this.#flock.slices) this.#flock.resize(slices);
    const { width, height } = this.#fit(isCoarse ? 2 : 1);
    const frame = this.#context.getCurrentTexture().createView({
      format: this.#isBright ? BRIGHT_FORMAT : this.#format,
    });
    const request = { dt: since / 1000, moves: !this.#isPaused, width, height };
    this.#onFrame(this.run, request.dt);
    this.#timer.submit((encoder, timestamps) => {
      this.#flock.encode(request, frame, this.#isBright, encoder, timestamps);
    });
  };

  /** Sizes the canvas to the display's pixels, or to one for each `side` by `side` of them. */
  #fit(side: number): HTMLCanvasElement {
    const largest = this.#device.limits.maxTextureDimension2D;
    const shrink = Math.max(side, this.#size.width / largest, this.#size.height / largest);
    const width = Math.max(Math.floor(this.#size.width / shrink), 1);
    const height = Math.max(Math.floor(this.#size.height / shrink), 1);
    // Setting either clears the canvas, even to what it was.
    if (this.#canvas.width !== width) this.#canvas.width = width;
    if (this.#canvas.height !== height) this.#canvas.height = height;
    return this.#canvas;
  }

  #resized(entry: ResizeObserverEntry): void {
    const pixels = entry.devicePixelContentBoxSize?.[0];
    this.#size = pixels ? { width: pixels.inlineSize, height: pixels.blockSize } : {
      width: Math.round(entry.contentRect.width * devicePixelRatio),
      height: Math.round(entry.contentRect.height * devicePixelRatio),
    };
    this.#budget.reset(mostSlices(this.#settings));
    this.#isStale = true;
  }

  #close(): void {
    brightScreen.removeEventListener("change", this.#configure);
    cancelAnimationFrame(this.#next);
    this.#observer.disconnect();
  }
}

function mostSlices({ savesPower }: Settings): number {
  return savesPower ? SAVING_SLICES : MOST_SLICES;
}
