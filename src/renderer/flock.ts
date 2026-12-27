import type { Core, CoreConstants, FrameRequest, Run } from "../core/core.ts";
import type { FrameTimestamps } from "./gpu_timer.ts";
import { Particles, VELOCITY_BYTES } from "./particles.ts";
import type { Pipelines } from "./pipelines.ts";
import { RenderTargets } from "./render_targets.ts";
import { shaderConstant } from "./shaders.ts";

/** The threads in a workgroup of the passes that run once a particle. */
const WORKGROUP = 256;
/** The cells a side in a workgroup of the passes that run once a cell. */
const CELL_WORKGROUP = 4;
/** The pixels a side in a workgroup of `lookAround`. */
const LOOK_WORKGROUP = 8;
/** Unseen steps sent to the GPU before waiting for it, which leaves it free for the page. */
const STEPS_AT_ONCE = 10;

const BLACK: GPUColor = { r: 0, g: 0, b: 0, a: 1 };

type Bindings = Record<number, GPUBuffer | GPUTextureView | GPUSampler>;

/** One pass over the particles or the grid. */
interface Pass {
  readonly pipeline: GPUComputePipeline;
  readonly bindings: GPUBindGroup;
  readonly groups: readonly [number, number, number];
}

/** The passes that step the flock, in order. Only the last one's size goes by the count. */
interface Step {
  readonly grid: readonly Pass[];
  readonly steer: { readonly pipeline: GPUComputePipeline; readonly bindings: GPUBindGroup };
}

/** The frame's textures, and what the passes that draw it read. */
interface Drawing {
  readonly targets: RenderTargets;
  readonly look: GPUBindGroup;
  readonly tone: GPUBindGroup;
  readonly brightTone: GPUBindGroup;
}

type GridName =
  | "grid"
  | "slopes"
  | "curls"
  | "flows"
  | "pulls"
  | "satelliteGrid"
  | "satelliteSlopes"
  | "satelliteCurls";

/** One flock: its particles on the GPU, and the passes that step and draw them. */
export class Flock {
  readonly #device: GPUDevice;
  readonly #constants: CoreConstants;
  readonly #pipelines: Pipelines;
  readonly #run: Run;
  readonly #seed: number;

  readonly #uniforms: GPUBuffer;
  readonly #clumps: GPUBuffer;
  readonly #batch: GPUBuffer;
  readonly #sortedPlaces: GPUBuffer;
  readonly #sortedVelocities: GPUBuffer;
  readonly #counts: GPUBuffer;
  readonly #sums: GPUBuffer;
  readonly #streakArguments: GPUBuffer;

  readonly #grids: Record<GridName, GPUTextureView>;
  /** The slime before a step and after it, which swap places every step. */
  readonly #slime: readonly [GPUBuffer, GPUBuffer];
  readonly #clamped: GPUSampler;
  readonly #wrapped: GPUSampler;

  #particles: Particles;
  #slices = 1;
  /** One for each way the slime's buffers can lie. */
  #steps: readonly [Step, Step];
  readonly #dots: GPUBindGroup;
  #streaks: GPUBindGroup;
  #isSwapped = false;
  #drawing: Drawing | undefined;

  /** `seed` picks where the particles start, among the clumps `run` has for them. */
  constructor(device: GPUDevice, core: Core, pipelines: Pipelines, run: Run, seed: number) {
    this.#device = device;
    this.#constants = core.constants;
    this.#pipelines = pipelines;
    this.#run = run;
    this.#seed = seed;
    const { sliceLength, gridCells, uniformsBytes, clumpsBytes } = core.constants;
    const { UNIFORM, STORAGE, COPY_DST, INDIRECT } = GPUBufferUsage;
    const buffer = (label: string, size: number, usage: number) =>
      device.createBuffer({ label, size, usage });
    const cells = gridCells ** 3;
    this.#uniforms = buffer("uniforms", uniformsBytes, UNIFORM | COPY_DST);
    this.#clumps = buffer("clumps", clumpsBytes, UNIFORM | COPY_DST);
    this.#batch = buffer("batch", 16, UNIFORM | COPY_DST);
    this.#sortedPlaces = buffer("sorted places", sliceLength * 16, STORAGE);
    this.#sortedVelocities = buffer("sorted velocities", sliceLength * VELOCITY_BYTES, STORAGE);
    this.#counts = buffer("counts", shaderConstant("sortCells") ** 3 * 4, STORAGE | COPY_DST);
    this.#sums = buffer("sums", 2 * cells * 16, STORAGE | COPY_DST);
    this.#streakArguments = buffer("streak arguments", 16, STORAGE | INDIRECT | COPY_DST);
    this.#slime = [buffer("slime 0", cells * 4, STORAGE), buffer("slime 1", cells * 4, STORAGE)];
    const grid = (label: string) =>
      device.createTexture({
        label,
        size: [gridCells, gridCells, gridCells],
        dimension: "3d",
        format: "rgba16float",
        usage: GPUTextureUsage.STORAGE_BINDING | GPUTextureUsage.TEXTURE_BINDING,
      }).createView();
    this.#grids = {
      grid: grid("grid"),
      slopes: grid("slopes"),
      curls: grid("curls"),
      flows: grid("flows"),
      pulls: grid("pulls"),
      satelliteGrid: grid("satellite grid"),
      satelliteSlopes: grid("satellite slopes"),
      satelliteCurls: grid("satellite curls"),
    };
    const sampler = (mode: GPUAddressMode) =>
      device.createSampler({
        addressModeU: mode,
        addressModeV: mode,
        addressModeW: mode,
        magFilter: "linear",
        minFilter: "linear",
      });
    this.#clamped = sampler("clamp-to-edge");
    this.#wrapped = sampler("repeat");
    // One instance; the steering counts the vertices.
    device.queue.writeBuffer(this.#streakArguments, 0, new Uint32Array([0, 1, 0, 0]));

    this.#particles = new Particles(device, sliceLength);
    this.#steps = this.#makeSteps();
    this.#dots = this.#bind(pipelines.dots, { 0: this.#uniforms });
    this.#streaks = this.#bindStreaks();
    device.queue.writeBuffer(this.#uniforms, 0, run.uniforms);
    device.queue.writeBuffer(this.#clumps, 0, run.clumps);
    this.#make(pipelines.seed, 0, sliceLength);
  }

  /** The particles drawn. */
  get count(): number {
    return this.#slices * this.#constants.sliceLength;
  }

  get slices(): number {
    return this.#slices;
  }

  /** Where the particles are, for the tests. */
  get places(): GPUBuffer {
    return this.#particles.places;
  }

  /**
   * Changes how many slices of particles there are. Each slice is an even sample of the flock, so
   * leaving some out changes only its grain, and new ones start as copies of those there are.
   */
  resize(slices: number): void {
    const before = this.count;
    this.#slices = slices;
    if (this.count <= before) return;
    if (this.count > this.#particles.count) {
      const last = this.#particles;
      this.#particles = new Particles(this.#device, this.count);
      const encoder = this.#device.createCommandEncoder();
      this.#particles.copy(last, encoder);
      this.#device.queue.submit([encoder.finish()]);
      last.destroy();
      this.#steps = this.#makeSteps();
      this.#streaks = this.#bindStreaks();
    }
    // Copies no more than there are at a time, so none is of a particle not there yet.
    for (let from = before; from < this.count; from *= 2) {
      this.#make(this.#pipelines.clone, from, Math.min(from * 2, this.count));
    }
  }

  /** Runs `steps` steps unseen, and returns the milliseconds each took. */
  async form(steps: number): Promise<number> {
    const start = performance.now();
    for (let step = 1; step <= steps; step++) {
      this.#run.form(this.#slices);
      const encoder = this.#device.createCommandEncoder();
      this.#encodeStep(encoder);
      this.#device.queue.submit([encoder.finish()]);
      if (step % STEPS_AT_ONCE === 0 || step === steps) {
        await this.#device.queue.onSubmittedWorkDone();
      }
    }
    return (performance.now() - start) / steps;
  }

  /**
   * Steps the flock on and draws it into `frame`, a texture of the size the request gives.
   * `isBright` says it is in `BRIGHT_FORMAT`.
   */
  encode(
    request: Omit<FrameRequest, "slices">,
    frame: GPUTextureView,
    isBright: boolean,
    encoder: GPUCommandEncoder,
    timestamps?: FrameTimestamps,
  ): void {
    this.#run.step({ ...request, slices: this.#slices });
    this.#encodeStep(encoder, timestamps?.first);
    const drawing = this.#fit(request.width, request.height);
    this.#encodeFrame(drawing, frame, isBright, encoder, timestamps?.last);
  }

  #encodeStep(encoder: GPUCommandEncoder, timestampWrites?: GPUComputePassTimestampWrites): void {
    this.#device.queue.writeBuffer(this.#uniforms, 0, this.#run.uniforms);
    encoder.clearBuffer(this.#counts);
    encoder.clearBuffer(this.#sums);
    encoder.clearBuffer(this.#streakArguments, 0, 4);
    const { grid, steer } = this.#steps[this.#isSwapped ? 1 : 0];
    this.#isSwapped = !this.#isSwapped;
    const pass = encoder.beginComputePass({ label: "step", timestampWrites });
    for (const { pipeline, bindings, groups } of grid) {
      pass.setPipeline(pipeline);
      pass.setBindGroup(0, bindings);
      pass.dispatchWorkgroups(...groups);
    }
    pass.setPipeline(steer.pipeline);
    pass.setBindGroup(0, steer.bindings);
    pass.dispatchWorkgroups(Math.ceil(this.count / WORKGROUP));
    pass.end();
  }

  #encodeFrame(
    { targets, look, tone, brightTone }: Drawing,
    frame: GPUTextureView,
    isBright: boolean,
    encoder: GPUCommandEncoder,
    timestampWrites?: GPURenderPassTimestampWrites,
  ): void {
    const pipelines = this.#pipelines;
    const { dots, streaks, lookAround } = pipelines;
    const marks = encoder.beginRenderPass({
      label: "marks",
      colorAttachments: [fromBlack(targets.scene.createView())],
    });
    marks.setPipeline(dots);
    marks.setBindGroup(0, this.#dots);
    marks.setVertexBuffer(0, this.#particles.dots);
    marks.draw(this.count);
    marks.setPipeline(streaks);
    marks.setBindGroup(0, this.#streaks);
    marks.drawIndirect(this.#streakArguments, 0);
    marks.end();

    const looking = encoder.beginComputePass({ label: "look around" });
    looking.setPipeline(lookAround);
    looking.setBindGroup(0, look);
    looking.dispatchWorkgroups(
      Math.ceil(targets.around.width / LOOK_WORKGROUP),
      Math.ceil(targets.around.height / LOOK_WORKGROUP),
    );
    looking.end();

    const toning = encoder.beginRenderPass({
      label: "tone",
      colorAttachments: [fromBlack(frame)],
      timestampWrites,
    });
    toning.setPipeline(isBright ? pipelines.brightTone : pipelines.tone);
    toning.setBindGroup(0, isBright ? brightTone : tone);
    toning.draw(3);
    toning.end();
  }

  /** The textures for a frame of this size, made again when the size changes. */
  #fit(width: number, height: number): Drawing {
    const last = this.#drawing;
    if (last?.targets.width === width && last.targets.height === height) return last;
    last?.targets.destroy();
    const targets = new RenderTargets(this.#device, width, height);
    const [scene, around] = [targets.scene.createView(), targets.around.createView()];
    const { lookAround, tone, brightTone } = this.#pipelines;
    const toned = { 0: this.#uniforms, 1: this.#clamped, 2: scene, 4: around };
    this.#drawing = {
      targets,
      look: this.#bind(lookAround, { 1: this.#clamped, 2: scene, 3: around }),
      tone: this.#bind(tone, toned),
      brightTone: this.#bind(brightTone, toned),
    };
    return this.#drawing;
  }

  /** Runs one of the two passes that make particles, over those from `from` up to `to`. */
  #make(pipeline: GPUComputePipeline, from: number, to: number): void {
    const { sliceLength } = this.#constants;
    this.#device.queue.writeBuffer(
      this.#batch,
      0,
      new Uint32Array([from, to, this.#seed, sliceLength]),
    );
    const { places, velocities } = this.#particles;
    // The binding numbers a shader leaves unused can't be given.
    const start: Bindings = pipeline === this.#pipelines.seed
      ? { 0: this.#uniforms, 3: this.#clumps }
      : {};
    const encoder = this.#device.createCommandEncoder();
    const pass = encoder.beginComputePass({ label: pipeline.label });
    pass.setPipeline(pipeline);
    pass.setBindGroup(
      0,
      this.#bind(pipeline, {
        1: places,
        2: velocities,
        4: this.#batch,
        ...start,
      }),
    );
    pass.dispatchWorkgroups(Math.ceil((to - from) / WORKGROUP));
    pass.end();
    this.#device.queue.submit([encoder.finish()]);
  }

  #makeSteps(): [Step, Step] {
    const [first, second] = this.#slime;
    return [this.#makeStep(first, second), this.#makeStep(second, first)];
  }

  #makeStep(slimeBefore: GPUBuffer, slimeAfter: GPUBuffer): Step {
    const { sliceLength, gridCells } = this.#constants;
    const { places, velocities, dots, streaks } = this.#particles;
    const pipelines = this.#pipelines;
    const grids = this.#grids;
    const uniforms = this.#uniforms;
    const pass = (
      pipeline: GPUComputePipeline,
      groups: Pass["groups"],
      bindings: Bindings,
    ): Pass => ({ pipeline, groups, bindings: this.#bind(pipeline, bindings) });
    const slice = [Math.ceil(sliceLength / WORKGROUP), 1, 1] as const;
    const side = gridCells / CELL_WORKGROUP;
    const cells = [side, side, side] as const;
    const sorted = { 3: this.#sortedPlaces, 4: this.#sortedVelocities };
    return {
      grid: [
        pass(pipelines.countSlice, slice, { 0: uniforms, 1: places, 5: this.#counts }),
        pass(pipelines.scanCounts, [1, 1, 1], { 5: this.#counts }),
        pass(pipelines.scatterSlice, slice, {
          0: uniforms,
          1: places,
          2: velocities,
          ...sorted,
          5: this.#counts,
        }),
        pass(pipelines.splatSlice, slice, {
          0: uniforms,
          1: places,
          2: velocities,
          ...sorted,
          6: this.#sums,
        }),
        pass(pipelines.gatherGrids, cells, {
          1: this.#sums,
          5: grids.grid,
          6: grids.satelliteGrid,
        }),
        pass(pipelines.fillSatelliteFields, cells, {
          2: grids.satelliteGrid,
          5: grids.satelliteSlopes,
          6: grids.satelliteCurls,
        }),
        pass(pipelines.fillFields, cells, {
          0: uniforms,
          2: grids.grid,
          3: slimeBefore,
          4: slimeAfter,
          5: grids.slopes,
          6: grids.curls,
          7: grids.flows,
          8: grids.pulls,
        }),
      ],
      steer: {
        pipeline: pipelines.steer,
        bindings: this.#bind(pipelines.steer, {
          0: uniforms,
          1: places,
          2: velocities,
          3: dots,
          4: streaks,
          5: this.#streakArguments,
          6: this.#clamped,
          7: this.#wrapped,
          8: grids.grid,
          9: grids.slopes,
          10: grids.curls,
          11: grids.flows,
          12: grids.pulls,
          13: grids.satelliteGrid,
          14: grids.satelliteSlopes,
          15: grids.satelliteCurls,
        }),
      },
    };
  }

  #bindStreaks(): GPUBindGroup {
    return this.#bind(this.#pipelines.streaks, { 1: this.#particles.streaks });
  }

  /** Binds each resource to its number in the shader. */
  #bind(pipeline: GPUComputePipeline | GPURenderPipeline, bindings: Bindings): GPUBindGroup {
    return this.#device.createBindGroup({
      label: pipeline.label,
      layout: pipeline.getBindGroupLayout(0),
      entries: Object.entries(bindings).map(([binding, resource]) => ({
        binding: Number(binding),
        resource: resource instanceof GPUBuffer ? { buffer: resource } : resource,
      })),
    });
  }
}

/** A pass's color target, cleared to black first. */
function fromBlack(view: GPUTextureView): GPURenderPassColorAttachment {
  return { view, loadOp: "clear", clearValue: BLACK, storeOp: "store" };
}
