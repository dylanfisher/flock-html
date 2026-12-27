# 0004. Serve the page from GitHub Pages

- **Date:** 2026-12-27
- **Status:** accepted

## Context

The page is a few static files, but browsers give it WebGPU and sound only over https. The owner
wants it at flock.dylanfisher.com, and the code is in a public GitHub repository.

## Decision

Each push to `main` runs `.github/workflows/pages.yml`, which runs the static checks, builds `dist/`
and publishes it to GitHub Pages. The domain is set in the repository's Pages settings, and a DNS
record at Cloudflare points it at `dylanfisher.github.io`.

## Alternatives considered

- **Commit `dist/` or keep it in a branch** — rejected. It is built from the source, and a second
  copy can differ from it.
- **A `CNAME` file in `dist/`** — rejected. Pages ignores it when a workflow publishes.
- **Run the tests there too** — rejected. They need a GPU and Chrome. The full gate runs on the
  owner's Mac first.

## Consequences

- A push to `main` changes the live site within minutes.
- The Deno version is in the workflow as well as on the owner's Mac. Change both together.
- Pages sets its own headers, so the page can't use anything that needs others, such as threads in
  WebAssembly.
