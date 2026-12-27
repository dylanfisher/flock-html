# Code map

Where things live, and how to find one before you build a second. Read this before creating any
new file.

This file describes **shape, not contents** — conventions and search commands, never an inventory.
An inventory would be a second copy of facts the code already holds, it would rot within a week,
and it would have no error message when it diverged. If you catch yourself listing what exists
here, stop: the grep is the list.

## Find before you create

The single rule that matters. AGENTS.md principles 1–3 (single source of truth, match the
surrounding code, DRY on the third occurrence) all depend on it — none of them can be followed
against a codebase you haven't searched.

| Before adding… | Run |
|---|---|
| any named thing | `rg -i '<name>' core src` |
| a file in a tier | `ls core/src src/<tier>/` |
| a function | `rg '(fn\|function) <name>' core src` |
| a shader function or constant | `rg '(fn\|const) <name>' src/renderer/shaders/` |
| anything the picture needs | `rg -i '<name>' ~/projects/screensaver/Sources/{Core,Renderer}` — it may exist there to copy |
| a type | `rg '(struct\|enum\|class\|interface\|type) <Name>' core src` |
| a change to the architecture or tooling | `rg -il '<topic>' docs/decisions/` — read the record that governs it first |

If a search turns up something close but not identical, that's the second occurrence. Use it or
duplicate it — do not abstract yet (principle 3).

## Tiers

| Tier | Path | What belongs here | May import from |
|---|---|---|---|
| **Core** | `core/src` | Decides the picture: the wander, its rests, colors and camera, and what the shaders read. Rust with no browser or GPU, so its tests need neither. | nothing |
| **Core's binding** | `src/core` | The one place that calls the WebAssembly. | nothing |
| **Renderer** | `src/renderer` | Steps and draws the flock with WebGPU, into a texture it is given. Knows no page, so tests run it offscreen. | `src/core` |
| **App** | `src/app` | The page: the canvas, the frame loop, the help box and its settings. | `src/renderer`, `src/core` |

**Dependency direction is one-way**, and nothing comes from outside this repo. `./scripts/arch`
enforces both.

## Naming

- Rust and TypeScript files are `snake_case`, named after the main thing in them.
- Rust tests lie in `core/tests/`; the rest in `tests/<topic>_test.ts`. Test names are sentences.
- A shader's entry point has the name of its pipeline's label. Shaders use camelCase, as WGSL does.
- Put the unit in a name whose type doesn't carry it: `slime_seconds`.

## Promotion

Things move up a tier deliberately, never by accident:

- **Third occurrence** → extract to the lowest tier that all three callers can reach (principle 3).
- **A decision about the picture in TypeScript** → it moves to the core, where a test can run hours of it.

A promotion is its own commit, separate from whatever work revealed it (principle 4).

## Decision records

`docs/decisions/NNNN-slug.md`, copied from `0000-template.md`, for architecture and tooling: how the
page is built, split or hosted, and what was rejected. How the flock behaves is not recorded
there; the [plan](plan.md) and the tests hold that.

- **Find the governing record before changing the architecture or tooling** (the recipe above). A change that
  contradicts one amends it in the same commit.
- **Amend, don't pile up.** A refinement edits the record in place and adds a dated line under
  `## Amendments`. A later record that changes part of an earlier one names it in its own Status,
  and the earlier record's Status says `amended by NNNN` and what. `superseded by` is for a record
  whose decision no longer holds at all.
- **Numbers are taken in order and never reused.**

## Untracked state — `tmp/`

Git ignores `tmp/`. It holds working state that has to outlive a session but isn't part of the
project: a plan in progress, `tmp/handoff.md`, the owner's screenshots. A session's scratchpad is
wiped when the session ends or crashes; `tmp/` is not. Nothing in the build or tests reads it.

<!-- paths: core/src src/core src/renderer src/app -->
<!-- ↑ scripts/check verifies every path above exists. Keep it in sync with the Tiers table;
     a rename that misses this line fails the gate, which is the point. -->
