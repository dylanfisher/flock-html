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
- [ ] **4. Put it online.** GitHub Pages serves it at flock.dylanfisher.com
      ([0004](decisions/0004-github-pages-serves-the-page.md)).
      Done when: the page opens there over https and hears a shared tab.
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
      flock gather before the drop and burst on it.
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
- [x] **9. Hits like music-player's.** A kick sends a wave out from the middle, throws each particle
      its own way and dims the middle. A snare throws them to one side, then to the other. A hat
      makes a few spark. From kicks and snares a flash runs out through the flock. Hits are harder
      the more the music drives, and kicks lead for four seconds after a drop. Kicks are told from
      bass notes as music-player's `DrumTracker` does.
      Done when: a steady kick in a real song is heard once a beat, the light answers it within a
      tenth of a second, and frames stay as fast as they were.
      **Result, 2026-12-27:** twelve of music-player's test songs were heard. Techno and house give
      one kick a beat. A dubstep kick under a held bass is missed, and "Billie Jean" still has some
      bass notes among its kicks. Four million particles run at 60 frames a second in Chrome, as
      before. The owner has not watched it with music yet.
- [ ] **10. Touch.** On a phone the controls are a sheet in reach of a thumb, one-line hints stand in
      for the help box, and fingers and tilt move the flock. "Loading…" shows until it is up. The
      automatic camera roams there, as its drift is too slow to see and there are no keys to fly by.
      Done when: each gesture and the tilt do what the README says on a real iPhone and Android phone,
      and frames stay smooth there.
      **Result so far, 2026-12-27:** they do in the core's tests and in Chrome's emulated phone. No real
      phone has been tried.
- [ ] **11. Light past white.** On a screen with extra range the brightest parts go up to 2.5 times a
      page's white, and the middle tones aren't dimmed to leave them room.
      Done when: the owner sees it on such a screen in Chrome and Safari.
      **Result so far, 2026-12-27:** offscreen frames pass white and stay under the peak, and Chrome
      takes the canvas's setting.
- [ ] **12. The mouse.** It plays the flock as a finger does, its right button squeezes, and scrolling zooms.
      Five seconds after the viewer last did anything, a moved camera goes its own way again, slowly.
      Done when: the owner likes how a click, a drag and the way back feel.
      **Result so far, 2026-12-27:** all work in the tests, and stills show a click's flash and dent.
