# Flock for the browser

A slow, endlessly changing flock of up to four million particles, drawn with WebGPU. It is the
picture of the Flock screensaver for macOS, as a web page.

Needs a browser with WebGPU, and https unless it runs on this machine. The page opens with a help
box, and the other controls come down when the pointer nears the top: modes, a pad to mix them on,
and music to react to, from the computer, a microphone or a song.

| Key | Does |
|---|---|
| `?` | Shows or hides the help |
| `1` – `6` | Modes |
| `W` `A` `S` `D`, `Q` `E` | Fly: in and out, round, down and up. `Shift` builds up speed, `Esc` stops |
| `1` `2` while flying | Picks one of the two effects on offer |
| `Space` | Slows the flock to a stop, or sets it off again |
| `N` | Eases to the next resting shape |
| `F` | Full screen |

## Develop

| Task | Command |
|---|---|
| Install the Rust toolchain and the git hooks | `./scripts/setup` |
| Build and serve at http://127.0.0.1:4173 | `./scripts/dev` |
| Build `dist/`, which any static host can serve | `./scripts/build` |
| Run the tests | `./scripts/test` |
| Fix formatting | `./scripts/format` |
| Full gate | `./scripts/check` |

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

Private; no license is granted.
