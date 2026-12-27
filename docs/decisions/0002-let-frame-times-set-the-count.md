# 0002. Let the frame times set the particle count

- **Date:** 2026-12-26
- **Status:** accepted

## Context

The screensaver picks its count from the GPU's family and cores. A browser hides both. A count too
high stutters, and one too low wastes a good GPU on a sparse picture.

## Decision

The flock is a whole number of slices of 250,000 particles, 1 to 16. It forms unseen at two small
sizes, and those timings pick the opening count. From then on the GPU time of every fourth frame
sets it: more while a frame takes under 35% of its time, fewer past 70%. A count that was too slow
isn't tried again until the window or a setting changes. With one slice left and still too slow,
the frame is drawn at half its width and height.

Every slice is an even sample of the flock, so slices can be left out at any moment. New ones start
as copies of those there are, nudged by about a pixel, and the noise parts them within seconds. The
light of a particle goes by the count, so the picture keeps its brightness.

## Alternatives considered

- **Look up the GPU's name** — rejected. Browsers give little or nothing, and lists go stale.
- **Watch for dropped frames only** — rejected. It says nothing about how much room is left.
- **Make the flock again at the new count** — rejected. The picture would start over.

## Consequences

- Timings need the optional `timestamp-query` feature. Without it the time from handing over a
  frame until it is done stands in, which is a little long and so leads to fewer particles.
- GPUs slow their clocks when they have little to do, so the same frame takes longer then. The gap
  between 35% and 70% is wide to allow for that.
