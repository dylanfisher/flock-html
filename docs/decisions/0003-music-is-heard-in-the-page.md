# 0003. Hear music in the page, and read ahead only what the page plays

- **Date:** 2026-12-27
- **Status:** accepted

## Context

The flock should move to whatever plays on the computer. It moves best when it knows what is
coming, as music-player's director does: it can gather before a drop and start a shape early. A
page can only hear what the browser hands it.

## Decision

There are three sources. Shared audio comes from the browser's screen-sharing box, a microphone
needs only a permission, and a file is played by the page itself. All go through one analyser node,
and the core hears its newest 2048 samples once a frame.

A file is also decoded whole and read by the same code into a score: beats, sections, energy and
drops. The director uses the score when there is one, and finds drops and sections by ear when
there is none. The core does all of it, so its tests run on made-up songs without a browser.

## Alternatives considered

- **Read a streaming app's cache, such as Spotify's** — not possible. A page can't open another
  app's files, and those are encrypted to stop exactly this.
- **Delay the sound to look ahead in live audio** — rejected. The page hears a copy; the original
  is already playing.
- **Port music-player's analysis and director** — rejected. They are most of its 100,000 lines. This
  takes their idea: gather, burst, and a new look for each section.
- **An audio worklet** — rejected. A frame needs only the newest sound, which the analyser holds.

## Consequences

- Sharing needs a browser that shares sound. Chrome and Edge do; Safari and Firefox share a picture
  only, and there the microphone or a file is what is left.
- By ear, the flock answers a drop when it lands and can't gather before it.
- Files over 40 minutes are heard live, since decoding one takes gigabytes.
- The browser shows that something is being shared, and the page can't hide that.
