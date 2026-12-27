# AGENTS.md

Instructions for AI coding agents working in this repo. Humans: see [README.md](README.md).

**Keep this file under 700 words.** Anything longer lives in `docs/` and is linked from here.

## Stack

- **Core:** Rust, compiled to WebAssembly, with no crates; toolchain pinned in `rust-toolchain.toml`
- **Page:** TypeScript with no framework, and WGSL shaders run by WebGPU
- **Tools:** Deno formats, lints, type-checks, bundles and tests; there is no `package.json`
- **Layout:** `core/`, `src/<tier>/`, `tests/` — tiers and search recipes: [docs/map.md](docs/map.md)
- **Plan:** [docs/plan.md](docs/plan.md) — what is done and what is next
- **Version:** [Semantic Versioning](https://semver.org), in `VERSION`. Bump rules: [docs/writing.md](docs/writing.md#versioning)
- **Reference docs:** [docs/reference.md](docs/reference.md) says which local source answers which question. Check it before the web.

## Commands

| Task | Command |
|---|---|
| Install / bootstrap | `./scripts/setup` |
| Build and serve the page | `./scripts/dev` |
| Build `dist/` | `./scripts/build` |
| Fix formatting | `./scripts/format` |
| Run tests | `./scripts/test` |
| Run one suite | `./scripts/test <core\|renderer\|page>` |
| Bump the version | `./scripts/version <major\|minor\|patch>` |
| Gate without the tests: seconds | `./scripts/check --static` |
| **Full gate** | `./scripts/check` |

`./scripts/check` is the gate — see Definition of done. Iterate with one suite; run `check` once, at the end.

**Read narrowly.** Find the spot with `grep -n`, then Read about 60 lines around it (offset/limit). Read a whole file only if it's under ~200 lines.

## Principles

Non-negotiable, regardless of stack. Rationale: [docs/principles.md](docs/principles.md).

1. **Single source of truth.** Every fact — a constant, type, config value, copy string — is defined once and imported. Never re-declare, never re-derive. **Search before you create** — [docs/map.md](docs/map.md) has the recipes.
2. **Match the surrounding code.** Consistency beats personal preference. Read a neighboring file before writing a new one; map.md says which one is the neighbor.
3. **DRY on the third occurrence, not the second.** Premature abstraction costs more than duplication.
4. **Smallest change that solves the problem.** No drive-by refactors, renames, or reformatting outside the task.
5. **Fail loudly.** No empty catches, no silent fallbacks, no defaults that mask a missing value.
6. **Delete, don't comment out.** Git remembers.
7. **No new dependencies without asking first.** Say what it's for and what it replaces.
8. **Style is the formatter's job.** If a tool enforces it, it does not belong in this file or in review.
9. **Tests are deterministic.** No waiting on real time: inject the clock or wait on a condition. A flaky test gets a hunt for the cause, not a rerun.

## Boundaries

- **screensaver is read-only.** The picture comes from `~/projects/screensaver`. Copy from it; never edit it.
- **The core matches the screensaver's.** `core/tests/screensaver.rs` compares them. A deliberate difference changes the fixture and says why.
- **Uniforms are declared twice**, in `core/src/uniforms.rs` and `common.wgsl`: change both together.
- `dist/`, `target/` and `tmp/` are untracked; nothing the build or tests need lives in `tmp/`.
- A new tier goes in the Tiers table in docs/map.md, `scripts/arch` and `scripts/commit-msg` together.
- **Commit locally; never push.** The owner pushes.
- **Every commit bumps the version**, in that same commit — never a separate bump commit. [docs/writing.md](docs/writing.md#versioning) says by how much.
- **Pre-release:** breaking changes are fine. Stored data has one shape — no version fields, migrations, or compatibility shims; data that doesn't match is discarded. Delete this line at the first production release.
- **The page has no secrets.** If one appears, stop and ask.

## Definition of done

- `./scripts/check` passes clean.
- New behavior has a test that fails without the change.
- No new dependencies, no new files outside the agreed layout, no TODOs left behind.
- A choice of architecture or tooling has a record in `docs/decisions/`; behavior lives in the plan and the tests.
- Comments, docs, and commit messages follow [docs/writing.md](docs/writing.md).
