# Verification summary — INTEGRATION-TS-REMOVAL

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

## G0

- **Read-only:** the map was built by a scratch tool on `51861952`; nothing in the tree changed.

## G1

- Vitest on the three changed tests: 22 passed. The website's examples regenerated and diffed: the Integration text identical. ESLint and `git diff --check` clean; `npm run test:memory-protocol` passes.

## G2

- `tsc -b` clean; ESLint on the changed files clean. The static validators pass (the printer-migration ratchet after its accepted baseline; a missing lane floor counts as zero, so it stays as strict). Vitest on New Integration, compartments, the runtime probes, the golden tests and the drafts: 36 passed.

## G3 (the final code)

- **Static:** `tsc -b` clean; the full `npm run lint` clean; all 17 static validators pass (memory-protocol, codex-agent-workflow, ci-gate-alignment, seam-impact-selector, printer-migration, mathjson-coverage, clipboard-contract, app-identity, surface-protocol, ooe-boundaries, compartments-boundaries, file-sizes, license-headers, colour-literals, graph-kernel-corpus, mathfield-placeholders, canary-registry); `git diff --check` clean.
- **Unit suite** (`vitest run`): 219 files, 1,417 tests pass.
- **UI suite** (`vitest.ui.config.ts`): 47 files, 292 passed, 4 skipped (Notebook's existing skips).
- **Production build** (`tsc -b && vite build`): passes.
- **Browser (Chromium, 17 pass):** `new-integration`, `new-integration-exponential` (a version-2 file refused), `new-integration-stages`, `canonical-current-persistence` and `history-persistence-parity`.
- **Map rerun** (scratch, the base commit's archive against the final tree): the app reaches the same 558 files; the only extra files are the five generated WebAssembly modules, built locally and never committed. No remaining file became unreachable.
- **Rust:** unchanged apart from `crates/README.md`; its vectors, canonical records and the WebAssembly parity run in the pull request's `rust-core`.
