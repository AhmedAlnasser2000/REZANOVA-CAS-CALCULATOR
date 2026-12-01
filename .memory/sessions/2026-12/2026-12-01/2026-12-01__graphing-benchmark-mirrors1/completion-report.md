# GRAPHING-BENCHMARK-MIRRORS1: Desmos joins Move 33; Equation.io and GeoGebra re-cloned and runnable

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

## Authority and outcome

- Route: DIRECT. Gate type: backend (docs, mirror metadata and local research setup only; no product code).
- User request (2026-12-01): add Desmos to the Move 33 benchmark, clone the latest Equation.io and GeoGebra with the dependencies needed to run them, and install anything the repo is missing.
- Move 33 `GRAPHING-GPU-CLOSEOUT1` now compares Equation.io, GeoGebra and Desmos. Desmos is observed on the live desmos.com calculator only (see `decisions.md`, 2026-12-01).
- Every local mirror clone was missing. Equation.io: fresh clone `f6f7a5c` (2026-11-14), pnpm 12.18.0 via corepack, frozen lockfile with scripts off, `web:build` passes, loopback preview answered HTTP 200 on 127.0.0.1:4177.
- GeoGebra: fresh shallow clone `aff8e4c` (2026-11-30) at `mirrors/geogebra/`. A SHA-256-verified Temurin 21.0.13.1 JDK and Gradle 9.9.1 live in its `.research-cache/` (2.1 GB with Gradle dependencies and the Java 17 toolchain), excluded through the clone's `.git/info/exclude`. `:web:run -Pgbind=127.0.0.1` served `graphing.html` (HTTP 200). A headless Chromium load showed the Graphing Calculator with 2 canvases and no page errors.
- All mirror servers and watchers were stopped afterwards; ports 4177, 8888 and 9876 are closed.
- Repo dependencies: nothing missing. `npm ls` is clean, all Rust crates are cached, Playwright Chromium and WebKit are installed, and `libavif16`/`libwoff1` are present, so Playwright WebKit launches (26.0). This clears the blocker in the 2026-09-27 open question; the `@gpu` WebKit project itself was not run.

## Verification

- `npm run test:source-mirrors`: pass (27 mirrors).
- `npm run test:memory-protocol`: run after this dossier was written.

## Durable memory updated

- `.memory/journal/2026-12/2026-12-01.md`, `.memory/decisions.md`, `.memory/current-state.md`, this dossier.
