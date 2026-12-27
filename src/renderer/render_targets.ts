import { SCENE_FORMAT } from "./pipelines.ts";
import { shaderConstant } from "./shaders.ts";

/** The textures a frame is drawn in on its way to the screen, for one size of frame. */
export class RenderTargets {
  /** Where the particles' marks add up. */
  readonly scene: GPUTexture;
  /** The light around each block of the scene's pixels. */
  readonly around: GPUTexture;

  constructor(device: GPUDevice, readonly width: number, readonly height: number) {
    const side = shaderConstant("aroundSide");
    this.scene = device.createTexture({
      label: "scene",
      size: [width, height],
      format: SCENE_FORMAT,
      usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING,
    });
    this.around = device.createTexture({
      label: "around",
      size: [Math.ceil(width / side), Math.ceil(height / side)],
      format: "rgba16float",
      usage: GPUTextureUsage.STORAGE_BINDING | GPUTextureUsage.TEXTURE_BINDING,
    });
  }

  destroy(): void {
    this.scene.destroy();
    this.around.destroy();
  }
}
