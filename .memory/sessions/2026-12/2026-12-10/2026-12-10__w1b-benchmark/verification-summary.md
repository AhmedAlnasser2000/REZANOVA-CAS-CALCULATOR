# Verification summary — W1b the Equation benchmark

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## The benchmark itself

- **The whole run**, the weekly lane included (`REZANOVA_BENCHMARK_WEEKLY=1`, the `vectors` profile, 64-bit digits), on the final cases: passed in 853 s, with every grade equal to `grades.tsv`. It wrote `report.md`.
  - sin x / x = 1 took 805 s to the work limit, and x¹⁰⁰¹ − x = 0 stopped after 38.9 s.
  - x/x = 1, run right after the 13-minute case, took 7.1 s. It takes 4 ms in WebAssembly and in the per-PR run: an effect of the order, not a grade.
- **The per-PR run** (the weekly cases keep their pinned grades): passed in 2.4 s.
- **Both WebAssembly builds:** plain 267 cases and SIMD 267 cases, 0 different from the pinned grades.
- **The requests:** all 344 read as stored (`requests.ts --check`). **The case file:** 344 valid.

## Ran and passed

All on the branch head before the PR, Equation crates only for Rust (`rezanova-contract`, `rezanova-display`, `rezanova-equation`, `rezanova-equation-wasm`).

**Rust:**
- The Rust policy and its tests; `cargo fmt --all --check`.
- Clippy with `-D warnings`: 64-bit and 32-bit digits (all targets), wasm32 and the SIMD build.
- Unit tests: 329 passed and 11 ignored, with each digit size.
- The vectors lane with the benchmark (`--profile vectors … --test vectors --test benchmark -- --ignored --skip slow_`): 9 passed with each digit size. All 5,695 response vectors held byte for byte, and the outputs pin is unchanged (`93253224282 2608760081 fnv1a64:c4b89548fc61f78e`).
- Both WebAssembly harness builds (plain and SIMD), and `tools/equation-port/wasm-parity.mjs` on each. The memory stop and the crash are typed as expected, and every digest equals native's:

  | Vectors | Exact | By meaning | Note |
  | --- | --- | --- | --- |
  | Base | 16,261 | 7 | 523 floats where V8 is not correctly rounded |
  | Polynomial | 531 | 1 | — |
  | Responses | 5,693 | 2 | — |
- `npm run test:equation-engine`: 1 passed (the responses through fresh workers in Chromium).
- `npm run test:equation-benchmark`: the validator, the requests check, and both builds' grades.

**TypeScript:**
- `tsc -b` and `npm run lint`.
- `npm run test:unit:ci`: 1,512 passed and 1 skipped (228 files).
- `npm run test:ui`: 292 passed and 4 skipped (47 files).
- `npm run test:golden`: 16 passed.

**Repository checks:** `test:memory-protocol`, `test:file-sizes`, `test:ci-gate-alignment`.

## Mutation checks

Each was run in the working tree, one at a time, on the final code. The file was restored with `git checkout` and the tree checked clean (`git diff --quiet`) before the next one.

1. **A wrong expected answer** (`p1-poly-001` expects x = 2, x = 4). Caught three ways:
   - the native test fails, with `p1-poly-001` graded review instead of pass;
   - the WebAssembly check fails in both builds: "267 cases, 1 differ from the pinned grades: p1-poly-001".
2. **A step down** (`p1-log-001` pinned as a pass at rung 1, while the engine refuses). Caught: the native test fails on the pins.
3. **A time-based grade** (any case over 50 ms graded a gap). Caught: the native test fails on the pins.
4. **An edited stored request** (`p1-poly-001`'s constant 6 → 7 in `requests.jsonl`). Caught: `requests.ts --check` fails, "benchmark requests differ from today's reading (344 stored, 344 read): p1-poly-001".

After the four, the unmutated per-PR run passed. Earlier versions of the same four checks, run on the first 304 cases, were caught the same way.

## Not run

- Integration's lanes, Notebook and the crusher cases (standing instructions).
- The parked slow runs (`--skip slow_`, and the benchmark never runs parked cases).
- The cross-check tools in CI: they never grade, by decision. They ran once here, and their outputs are in `crosscheck.jsonl`.
- Playwright's Equation specs: the page's code did not change.
