# Plan

Tick a step when `./scripts/check` passes and its "Done when" holds, and add a dated **Result**
line with what was measured.

## What this is

- The Flock screensaver's picture as a web page: always changing, forever.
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
- [x] **5. Moods.** A pad from calm to wild and from one flock to many, with six named modes on it.
      Waves, splits and predators come and go by it, and the controls are a header that comes down
      when the pointer nears the top.
      Done when: each mode looks unlike the others within seconds of picking it.
      **Result, 2026-12-26:** stills of the six differ at a glance. The rests last 35 to 70 seconds
      instead of the screensaver's 2 to 5 minutes. The owner has not looked yet.
- [x] **6. Music.** The flock moves to the computer's audio, a microphone or a song, and sees what is
      coming in a song ([0003](decisions/0003-music-is-heard-in-the-page.md)).
      Done when: made-up songs give the right beats, sections and drops, and Chrome shares a tab's
      audio with the page.
      **Result, 2026-12-27:** both hold. A 44-second song is read in 0.05 s, and stills show the
      flock gather before the drop and burst on it. No real music has been tried.
- [x] **7. Flying.** WASD takes the camera round a focal point and through it, Shift builds up speed,
      and two things for the flock to do are on offer at a time.
      Done when: no flight makes the camera or the view jump, and a picked effect happens.
      **Result, 2026-12-27:** both hold in the core's tests, and stills of a flight through the
      middle show the view turn round. The owner has not flown it yet.
- [x] **8. Playing.** The keyboard plays the flock like drums, in zones: looks on the numbers, then
      colors, hits and held effects a row each, and the camera under the left hand. A diagram shows
      them. It replaces the two offers of step 7. The camera wanders by itself, or stays where the
      viewer leaves it.
      Done when: every key changes the picture within a tenth of a second.
      **Result, 2026-12-27:** it does in the core's tests, and stills show the colors, the squeeze
      and the ripple. The owner has not played it yet.
