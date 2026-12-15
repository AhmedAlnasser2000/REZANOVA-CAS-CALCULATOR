# Completion report — INTEGRATION-TS-REMOVAL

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

## Outcome

- **C0, PORT4 closed (records): done.** #118 merged G16–G17 (`51861952`); PORT4 (G0–G17) is complete.
- **G0, the dependency map: done (2026-12-15).** A scratch tool (TypeScript's own module resolution, 1,878 files) found 757 files to remove (537 production, 42,696 code lines; 220 tests, 14,155 code lines). The app reached none of them, nothing else was left dead, and 14 files imported them. The owner gave the go and decided the tools, the corpus inputs, the Rust comments and the presentation tests.
- **G1, the couplings cut: done.** The printer's integration test checks exact values with its own BigInt evaluator; the two presentation tests take their documents from Rust; `tools/website-examples.ts` runs Rust and the website's examples are regenerated.
- **G2, the engine with its tools and CI lanes: done.** Committed with the planned G3 so that every commit builds (the tools and validators imported the engine). 782 files deleted.
- **G3, records and the report: done** (this commit).
- **Totals against `51861952`:** 812 files changed (782 deleted, 4 added, 26 edited); 67,440 lines removed, 283 added.

  | Area | Files | Lines |
  | --- | ---: | ---: |
  | The engine (`src/lib/symbolic-engine/integration/`) | 480 | 37,947 |
  | Its tests | 219 | 15,041 |
  | The referee modules (`src/lib/calculus/new-integration/`) | 13 | 1,132 |
  | Their tests | 10 | 552 |
  | The referee and generator tools (`tools/integration-port/`) | 43 | 7,007 |
  | Their corpus inputs (`corpus*.json`) | 7 | 4,893 |
  | The integration-heavy and slow-cases lanes | 10 | 497 |

- **CI lanes removed:** the four `integration-heavy` shards, the `integration-slow.yml` workflow, the release's slow Integration step, and the npm scripts `test:unit:integration-heavy` and `test:unit:integration-slow`.
- **The app:** unchanged; it reaches the same 558 files as before.

## Kept on purpose

- Rust's frozen data: the vectors, canonical records and digests under `crates/rezanova-integration/tests/vectors/`.
- `tools/integration-port/wasm-parity.mjs` (Rust only; `rust-core` runs it).
- The doc comments in Rust that name the removed tools, as provenance, with one note in `crates/README.md` (owner).
- The engine itself, in git at the tag `pre-integration-ts-removal` (on `51861952`).

## Left as history

- The dated specs, audits, checklists and handoffs that name the removed paths (`docs/architecture/calculus/`, `docs/architecture/symbolic-engine/`, `.memory/research/`, `.memory/sources/`).

## After the merge

- My own working notes from the referee era (the TypeScript 3-minute ceiling, no TypeScript test runs, not waiting for the integration-heavy lanes) are retired.
