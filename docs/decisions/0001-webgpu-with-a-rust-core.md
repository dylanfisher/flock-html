# 0001. WebGPU for the particles, Rust in WebAssembly for the decisions

- **Date:** 2026-12-26
- **Status:** accepted

## Context

The screensaver steps up to four million particles a frame in Metal compute shaders, and decides
the picture in a small Swift core. The owner asked for a browser version that uses WebAssembly and
anything else that makes it as fast as possible.

## Decision

The particles live on the GPU and are stepped and drawn by WebGPU, with the Metal shaders rewritten
in WGSL. The core is Rust compiled to WebAssembly: the wander, and every number the shaders read,
which the GPU's buffer is filled with straight from the WebAssembly memory. The page is TypeScript
with no framework. Deno does the formatting, linting, type checks, bundling and tests.

Adapted from the screensaver: the gate, the hooks, the watchdog, the versioning and the docs.

## Alternatives considered

- **Step the particles in WebAssembly**, with threads and vector instructions — rejected. A CPU has
  a small part of the throughput, and four million particles would cross to the GPU every frame.
- **WebGL 2** — rejected. It has no compute shaders or atomics, which the sort and the grid need.
- **A slower WebAssembly and WebGL version for browsers without WebGPU** — left out. It would be a
  second simulation that looks different. Those browsers get a message.
- **Compile the Swift core to WebAssembly** — rejected. It would share the source, but needs a
  second Swift toolchain, and its runtime makes a far larger download.
- **Draw from a worker** — rejected. A frame costs the main thread almost nothing, and nothing else
  on the page competes with it.
- **npm, Vite and Playwright** — rejected. One tool that was already installed does all of it.
- **The screensaver's duplicate and unused-API checks** — left out. They parse Swift. Clippy, the
  Deno linter and the compiler's unused checks cover part of what they did.

## Consequences

- A browser without WebGPU can't show it at all, and neither can a page on plain http.
- The core is a second copy of the screensaver's. `core/tests/screensaver.rs` holds them together
  through a fixture the Swift wrote; it has to be made again when the Swift changes.
- WGSL has no 16-bit types without an optional feature, so velocities are packed by hand.
