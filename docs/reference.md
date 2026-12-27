# Reference sources

Where to look things up, and which source answers which kind of question. Open only the source a
question needs; don't read these ahead of time. Local sources first.

| Question | Source | Path |
|---|---|---|
| How the picture is made, and why | The screensaver | `~/projects/screensaver/Sources/{Core,Renderer}/`, `…/docs/` |
| What the visualizer it came from does | music-player | `~/projects/music-player/Sources/Features/Visualizer/` |
| What a WebGPU call or limit is | The specification | `https://www.w3.org/TR/webgpu/` |
| What WGSL allows | The specification | `https://www.w3.org/TR/WGSL/` |
| Which browsers have a feature | The implementation status | `https://github.com/gpuweb/gpuweb/wiki/Implementation-Status` |
| What a Deno command does | Deno itself | `deno help <command>` |

Two WebGPU implementations check the shaders: Deno's in the renderer's tests and Chrome's in the
page's. Chrome is stricter: `a * b ^ c` without parentheses passes in Deno and fails there.
