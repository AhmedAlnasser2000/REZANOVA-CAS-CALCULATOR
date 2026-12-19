# RUST-CI-PERFORMANCE1 verification · 2026-12-19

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

## Handoff
- Codex's planning handoff (`completion-report.md`, this folder) was taken over by Claude on 2026-12-19 at the
  owner's word ("You, now, before 9A"; "forget codex, you now only"). Its records were uncommitted in the main folder
  on the merged `codex/guide-reference1`; they were carried to `claude/rust-ci-performance1` (from main `c77c4b2e0`)
  with main's later entries kept. The copies in the main folder were left for the owner.
- Main requires Node 26 (#136): the pinned one was installed by `node tools/install-node.mjs` into
  `~/.cache/rezanova-node`, outside the repository.

## backend
- **G1:** `npm run test:rust-core -- --all --print-scope`: 43 steps, as the handoff counted, plus CI's Rust 1.88 test
  of `rezanova-bigint`.
- **G2 measurement** (owner: optimized only), `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release-like `vectors`
  profile with debug assertions and overflow checks:
  - 64-bit digits: build 68.5 s, tests 273.0 s; 541 passed, 0 failed, 24 ignored.
  - 32-bit digits: build 68.0 s, tests 334.4 s; 541 passed, 0 failed, 24 ignored.
  - No doc tests in either crate; no `cfg` on the build profile in either crate.
  - A first run that began with the unoptimized build was stopped at the owner's word before any result.
- **G2 change:** `node --test tools/rust-core-scope.test.mjs tools/rust-core-policy.test.mjs`: 14 pass (one new).
  `--all --print-scope`: 45 steps. The scoped plan for a change to `crates/rezanova-integration/` runs its two
  optimized steps, clippy and its WebAssembly checks, and skips both unoptimized test steps; for a change to
  `crates/rezanova-bigint/` the unoptimized steps name every other crate and Integration runs optimized.
  `cargo test --workspace --exclude rezanova-integration --exclude rezanova-integration-wasm --no-run` builds, with
  no Integration test binary. ESLint on the three changed files: clean.

- **G3:** `node tools/run-rust-core.mjs --all --print-scope` equals G2's listing apart from the new `gate tests` step
  (same order and arguments); the four `--part` listings (13, 5, 14 and 14 steps) together equal it, each step once;
  `--part wasm` is refused. `node --test` of the scope, policy and gate tests: 20 pass. `npm run test:ci-gate-alignment`:
  64 pass. `bash tools/run-zizmor.sh` (offline, its own pinned environment in the scratch folder): no findings.
  ESLint on the six tool files: clean. The workers have not run on GitHub yet (owner: only at the end).

- **G4 (dropped):** in the worktree, 4 build jobs: the WebAssembly build (`build --release --target
  wasm32-unknown-unknown`, six crates) 66 s from scratch, 0 s unchanged, 67 s after `touch` on every `.rs` file (13
  crates compiled). `cargo build -Zchecksum-freshness` is refused on stable 1.100.1. Sizes: a debug target 3–11 GB,
  `vectors` 0.2–0.8 GB, WebAssembly module folders 90–140 MB each.
- **G5:** the gate tests (6) pass with the contract checks. Planted faults, each in a committed file restored by git
  afterwards, all caught by the gate and scope tests: the status accepting `failure`; `wasm-simd` left out of the
  matrix; `fail-fast: true`; the status's `if: ${{ always() }}` removed; `.result` read as `.outputs`; the SIMD build
  on `wasm-plain`; a duplicate step name; the Rust 1.88 test without its worker condition; `--exclude` passed to
  cargo; `--part` ignored (10 of 10).
- **Static validators once on the final code** (`npm run test:gate`, after building the generated Integration module
  the fresh worktree lacked): steps 0–30 pass (memory, CI alignment, file sizes, license headers, golden, 1,528 unit
  tests, 446 UI tests with 4 skipped). Its browser step: 232 pass, 2 fail, both Graphing's
  (`graphing-minimum-visible.spec.ts:74`, MathLive selection; `graphing-performance.spec.ts:90`, frame and task budgets
  under a 4× CPU slowdown), failing again when rerun alone; main's own CI passes both on `c77c4b2e0` (`e2e-linux`), and
  this branch changes no app code, so they are this machine's, reported to the owner and left to Graphing. `npm run
  lint` passes. The chain's last two steps (the desktop app's `cargo check` and Rust tests) read nothing this branch
  changes and were not run.

- **G6 run 1** (#140, run 50535994226, commit `4c6493a52`): every job a success; the four workers 15.4, 21.3, 23.8 and
  26.8 min, `rust-core` 12 s; 27 min 04 s from the first job's start to `rust-core`'s status (2 s queue). Each
  worker's log timed step by step (scratch `.task_tmp/rust-ci-performance1/g6/`): 47 distinct named steps, none
  repeated, each worker ending with its pass line.
- **The move:** Graphing's optimized 32-bit tests to `native-64`; the 21 tool tests pass, `--all` unchanged, the four
  shares (14, 5, 14, 13) equal it; ESLint clean.

- **G6 run 2** (#140, run 50538883702, commit `f561a28d0`): every job a success; workers 25.4, 25.5, 25.6 and 24.0
  min, `rust-core` 11 s; 25 min 49 s from the first job's start to `rust-core`'s status (2 s queue). 47 distinct named
  steps, none repeated, each worker ending with its pass line. The same steps ran 15–25% slower than in run 1.

## Not checked yet
- Nothing for this milestone. Not this branch's: two Graphing browser tests that fail only on this machine (above).
