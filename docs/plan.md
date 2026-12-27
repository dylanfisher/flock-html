# Plan

Tick a step when `./scripts/check` passes and its "Done when" holds, and add a dated **Result**
line with what was measured.

## What this is

- The Flock screensaver's picture as a web page: no music, always changing, forever.
- As fast as a browser can draw it, with a small help box that is open on arrival.

## Steps

- [x] **1. Port the flock.** The same picture as the screensaver's, by WebGPU and WebAssembly.
      Done when: the core gives the shaders the numbers the Swift does, and stills match by eye.
      **Result, 2026-12-26:** the uniforms agree over 20,000 steps of three seeds. Stills of five
      seeds match the Metal renderer's by eye, and the mean colors of the four measured are within
      4%. The owner has not looked yet.
- [x] **2. The page.** The help box, the keys, and a count of particles that suits the GPU.
      Done when: Chrome draws it at the display's rate, and it is up in under a second.
      **Result, 2026-12-26:** on an M5 Max, headless Chrome draws 4 million particles at 60 frames a
      second at 2880×1626, in 3 to 6 ms of GPU a frame, and is up 0.5 s after it opens. WebKit draws as
      many at the same rate.
- [ ] **3. Other hardware.** Nothing slower than the M5 Max has been tried, nor Windows, Linux or
      a phone.
      Done when: the automatic count settles, and frames stay smooth, on a slow laptop and a phone.
- [ ] **4. Put it online.** Decide with the owner where `dist/` is served, and over https.
