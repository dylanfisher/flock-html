import type { CoreConstants } from "../core/core.ts";
import common from "./shaders/common.wgsl" with { type: "text" };
import filaments from "./shaders/filaments.wgsl" with { type: "text" };
import flow from "./shaders/flow.wgsl" with { type: "text" };
import grid from "./shaders/grid.wgsl" with { type: "text" };
import light from "./shaders/light.wgsl" with { type: "text" };
import marks from "./shaders/marks.wgsl" with { type: "text" };
import marksCommon from "./shaders/marks-common.wgsl" with { type: "text" };
import seed from "./shaders/seed.wgsl" with { type: "text" };
import sort from "./shaders/sort.wgsl" with { type: "text" };
import steer from "./shaders/steer.wgsl" with { type: "text" };
import tone from "./shaders/tone.wgsl" with { type: "text" };

/** The steps between whole numbers in the grid's sums. */
const SPLAT_SCALE = 16384;

export interface ShaderSources {
  seed: string;
  sort: string;
  grid: string;
  steer: string;
  marks: string;
  tone: string;
}

/** The source of each shader module, with the core's constants ahead of it. */
export function shaderSources(constants: CoreConstants): ShaderSources {
  const shared = `
const gridCells = ${constants.gridCells};
const gridHalfWidth = ${constants.gridHalfWidth};
const orbCount = ${constants.orbCount}u;
const satelliteCount = ${constants.satelliteCount}u;
const mostClumps = ${constants.mostClumps}u;
const mostGroups = ${constants.mostGroups}u;
const mostPredators = ${constants.mostPredators}u;
const fingerCount = ${constants.fingers}u;
const splatScale = f32(${SPLAT_SCALE});
${common}`;
  return {
    seed: shared + seed,
    sort: shared + sort,
    grid: shared + flow + grid,
    steer: shared + flow + filaments + light + marksCommon + steer,
    marks: shared + marksCommon + marks,
    tone: shared + tone,
  };
}

/** A number a shader declares as a constant, so TypeScript can size things by it. */
export function shaderConstant(name: "aroundSide" | "sortCells"): number {
  const found = new RegExp(`const ${name} = (\\d+)u;`).exec(common + tone);
  if (!found) throw new Error(`no shader declares ${name}`);
  return Number(found[1]);
}
