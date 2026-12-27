import type { CoreConstants } from "../core/core.ts";
import { type ShaderSources, shaderSources } from "./shaders.ts";

/** The format the marks add up in, with room far past a screen's white. */
export const SCENE_FORMAT: GPUTextureFormat = "rgba16float";
/** The frame's format on a screen that can show more than white. */
export const BRIGHT_FORMAT: GPUTextureFormat = "rgba16float";
/**
 * The brightest light in such a frame, in whites. The browser doesn't say how far the screen goes, and
 * a brighter light would be cut off flat on many.
 */
export const BRIGHT_PEAK = 2.5;

/** The bytes of a `Dot` in steer.wgsl, which the marks' pass reads as a vertex. */
export const DOT_BYTES = 8;

/** The flock's compiled shaders. */
export type Pipelines = Awaited<ReturnType<typeof createPipelines>>;

/** Compiles every shader at once, off the main thread. `format` is the usual frame's. */
export async function createPipelines(
  device: GPUDevice,
  constants: CoreConstants,
  format: GPUTextureFormat,
) {
  const sources = shaderSources(constants);
  const modules = new Map<string, GPUShaderModule>();
  const module = (name: keyof ShaderSources) => {
    const made = modules.get(name) ??
      device.createShaderModule({ label: name, code: sources[name] });
    modules.set(name, made);
    return made;
  };
  const compute = (name: keyof ShaderSources, entryPoint: string) =>
    device.createComputePipelineAsync({
      label: entryPoint,
      layout: "auto",
      compute: { module: module(name), entryPoint },
    });
  const render = (
    name: keyof ShaderSources,
    vertex: string,
    fragment: string,
    topology: GPUPrimitiveTopology,
    target: GPUColorTargetState,
    buffers: GPUVertexBufferLayout[] = [],
    constants: Record<string, number> = {},
  ) =>
    device.createRenderPipelineAsync({
      label: vertex,
      layout: "auto",
      vertex: { module: module(name), entryPoint: vertex, buffers },
      fragment: { module: module(name), entryPoint: fragment, targets: [target], constants },
      primitive: { topology },
    });

  const adds: GPUBlendComponent = { srcFactor: "one", dstFactor: "one" };
  const scene: GPUColorTargetState = { format: SCENE_FORMAT, blend: { color: adds, alpha: adds } };
  const dotLayout: GPUVertexBufferLayout = {
    arrayStride: DOT_BYTES,
    attributes: [
      { shaderLocation: 0, offset: 0, format: "uint16x2" },
      { shaderLocation: 1, offset: 4, format: "uint32" },
    ],
  };
  const [
    seed,
    clone,
    countSlice,
    scanCounts,
    scatterSlice,
    splatSlice,
    gatherGrids,
    fillSatelliteFields,
    fillFields,
    steer,
    lookAround,
    dots,
    streaks,
    tone,
    brightTone,
  ] = await Promise.all([
    compute("seed", "seedParticles"),
    compute("seed", "cloneParticles"),
    compute("sort", "countSlice"),
    compute("sort", "scanCounts"),
    compute("sort", "scatterSlice"),
    compute("sort", "splatSlice"),
    compute("grid", "gatherGrids"),
    compute("grid", "fillSatelliteFields"),
    compute("grid", "fillFields"),
    compute("steer", "steerParticles"),
    compute("tone", "lookAround"),
    render("marks", "dotVertex", "markFragment", "point-list", scene, [dotLayout]),
    render("marks", "streakVertex", "markFragment", "line-list", scene),
    render("tone", "screenVertex", "toneFragment", "triangle-list", { format }),
    render("tone", "screenVertex", "toneFragment", "triangle-list", { format: BRIGHT_FORMAT }, [], {
      peak: BRIGHT_PEAK,
    }),
  ]);
  return {
    seed,
    clone,
    countSlice,
    scanCounts,
    scatterSlice,
    splatSlice,
    gatherGrids,
    fillSatelliteFields,
    fillFields,
    steer,
    lookAround,
    dots,
    streaks,
    tone,
    brightTone,
  };
}
