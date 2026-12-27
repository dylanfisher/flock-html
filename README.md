# Flock for the browser

A slow, endlessly changing flock of up to four million particles, drawn with WebGPU. It is the
picture of the Flock screensaver for macOS, as a web page: https://flock.dylanfisher.com

Needs a browser with WebGPU, and https unless it runs on this machine. The page opens with a help
box, and the other controls come down when the pointer nears the top: modes, a pad to mix them on,
and music to react to, from the computer, a microphone or a song.

| Key | Does |
|---|---|
| `?` | Shows or hides the help |
| `/` | Shows or hides the keyboard diagram, which can also be clicked |
| `1` – `6` | Modes |
| `7` – `-` | Big changes: split, scatter, explore, hunt, a new shape. The same key again takes back all but the last |
| `R` – `P` | Colors, for as long as they are held, and a flash |
| `F` – `L` | Hits: kick, snare, sparkle, ripple, squeeze, burst |
| `C` – `M` | Held effects: slow, rush, swirl, wave, dark |
| `W` `A` `S` `D`, `Q` `E` | Fly: in and out, round, down and up. `Shift` builds up speed |
| `Z`, `X` | Auto camera on or off, and following one flock |
| `Space` | Slows the flock to a stop, or sets it off again |
| `Enter` | Full screen |

The mouse plays it too: a click strikes the flock there and two make a new shape, a drag pushes it, a
flick flings it, and a hold gathers it. The right button squeezes the whole flock, which bursts when it
is let go. Scrolling zooms. Once the camera has been moved and the viewer rests for five seconds, it slowly
goes its own way again, unless Auto camera is off.

On a phone, or in a narrow window, the controls are a sheet that a button at the bottom brings up. The
camera roams round the flock there, unless Auto camera is off or the device asks for less motion.

| Gesture | Does |
|---|---|
| Drag, flick | Pushes what is under the finger along, or flings it |
| Hold, then let go | Gathers the flock there, then springs it open |
| Tap, tap twice | A flash there, and a new shape |
| Pinch, then let go | Squeezes the flock, then bursts it. A split one joins again |
| Spread two fingers | Splits the flock in two |
| Twist two fingers | Swirls the flock |
| Slide three fingers | Turns the camera, which nothing else does |
| Tilt | Pours the flock to the low side. An iPhone asks first, from the "Use tilt" button |

## Develop

| Task | Command |
|---|---|
| Install the Rust toolchain and the git hooks | `./scripts/setup` |
| Build and serve at http://127.0.0.1:4173 | `./scripts/dev` |
| Build `dist/`, which any static host can serve | `./scripts/build` |
| Run the tests | `./scripts/test` |
| Fix formatting | `./scripts/format` |
| Full gate | `./scripts/check` |

[A workflow](.github/workflows/pages.yml) publishes each push to `main`.

Needs [rustup](https://rustup.rs) and [Deno](https://deno.com), and Chrome for the page's test.

## Where things are

| Path | What |
|---|---|
| [AGENTS.md](AGENTS.md) | Rules for coding agents |
| [docs/map.md](docs/map.md) | Where code goes |
| [docs/plan.md](docs/plan.md) | What is done and what is next |
| [docs/decisions/](docs/decisions/) | Why it is built this way |
| [docs/writing.md](docs/writing.md) | Comments, commits and versions |
| [docs/reference.md](docs/reference.md) | Where to look things up |

No license is granted.
