# RUST-CI-PERFORMANCE1: a shorter Rust core check, nothing lost

**Status (2026-12-20):** complete, merged as #140 (`613476ee5`, 2026-12-19): G1–G3, G5 and G6 built and accepted; G4
dropped (measured). A third run on the pull request (its records commit) passed in 31 min 19 s, `wasm-plain` 31.0
min: the same steps vary by runner, so the check takes about 26–31 minutes. Main's first run of the new workflow
(`613476ee5`, run 50544172757) passed in 28 min 04 s. The slowest run seen since is #142's (50548841320): 34 min 42 s,
`native-64` 34.5 min, so 26–35 minutes is the honest range and the 30-minute target is not met on slow runners. The `rust-core`
check takes about 26–27 minutes from the first job's start, against 2 h 51 min on #136 main. Branch `claude/rust-ci-performance1` from main `c77c4b2e0`.
Handoff and evidence: `.memory/sessions/2026-12/2026-12-19/2026-12-19__rust-ci-performance1/`.

## 1. Why

The `rust-core` check took 2 h 51 min on main and 4 h 18 min on a pull request (#136). Integration's native tests,
run unoptimized, took 104 min of it and Integration's WebAssembly parity 18 min, about 72% of the core step; PORT4's
G16–G17 raised the job from about 122 to 166 minutes. Under 30 minutes is a target. It is never a test failure, a
solver budget or a cutoff.

## 2. Decisions (owner, 2026-12-19)

1. **Integration:** its native tests run in the optimized `vectors` profile, debug assertions and overflow checks kept,
   adopted only if the results match and the time improves. Integration's tests, fixtures, proof checks, record grouping
   and mathematics are not changed.
2. **Coverage:** every Rust check on every pull request and every push to main. No path filters, no moving tests to
   weekly runs. Local scoped runs and the full local command keep working.
3. **Parallelism:** at most four workers and one final status named `rust-core`, the ruleset's required check. Branch
   protection is not edited.
4. **Who:** Claude builds it now, before Integration's 9A; Codex is out of the repository.
5. **G2 measures the optimized build only;** the unoptimized times are CI's own.
6. **The split is by build, balanced** (§4, G3).
7. **The cache (G4) is measured** and kept only if it saves time.
8. **The local run stays sequential and scoped;** only CI uses the workers.
9. **The branch goes to GitHub only at the end:** G3 and G4 are checked locally, and CI's real times come from the final
   pull request.
10. **Every worker runs to the end** when another fails (`fail-fast: false`), so one run shows every failure.
11. **Rebalancing:** if CI's times show the workers uneven, steps may be moved between workers without asking; no step
    is added, dropped or changed, and each move is reported with the times behind it.
12. **G4 is dropped** after its measurement (below): first scoped to the two WebAssembly workers, with the pull
    request's own runs allowed to save, then "Drop G4".

## 3. Baseline (G1)

`npm run test:rust-core -- --all --print-scope` lists 43 steps; CI also tests `rezanova-bigint` on Rust 1.88. CI's
times on #136 main, from the job log's step markers:

| Stage | Time |
|---|---:|
| Native tests, 32-bit digits | 67 min 08 s |
| Native tests, 64-bit digits | 44 min 45 s |
| WebAssembly plain / SIMD, builds and checks | 18 min 14 s / 18 min 11 s |
| Graphing / Equation optimized tests | 11 min 46 s / 8 min 44 s |
| Policy, format, toolchain and clippy | 59 s |
| `rezanova-bigint` on Rust 1.88 | 39 s |

## 4. Gates

### G1: baseline (built)

The inventory above, saved with the stage times in the scratch folder.

### G2: Integration's native tests optimized (built)

- **Change:** `rezanova-integration` and `rezanova-integration-wasm` leave the unoptimized test steps (`--workspace
  --exclude …` at 64-bit digits; dropped from the 32-bit `-p` list) and run in two steps of their own, `cargo test
  --profile vectors -p rezanova-integration -p rezanova-integration-wasm`, at each digit size. Ignored tests stay
  ignored. `tools/rust-core-scope.mjs` now understands `--exclude`: a scoped run turns `--workspace` into one `-p` per
  crate in scope minus the excluded ones, drops `--exclude` (cargo accepts it only with `--workspace`), and leaves
  everything after `--` alone.
- **Measured** (this machine, 4 build jobs and 4 test threads, like CI's runner): 68 s build and 4 min 33 s tests at
  64-bit digits; 68 s and 5 min 34 s at 32-bit; 12.4 minutes for both. 541 tests pass, none fail and 24 are ignored at
  each size. Every vector file's counts and digests are checked against `records-digest.txt` by these tests, so the
  answers and proofs are unchanged. Neither crate has code that depends on the build profile, so the optimized build
  runs the same tests as the unoptimized one. CI ran the frozen algebraic records about twice as slowly as this
  machine, so about 25 minutes on CI instead of 104 is expected; G6 measures it.
- **Heaviest files now** (64-bit / 32-bit): the 51 frozen algebraic records 55 s / 94 s, the crate's unit tests
  44 s / 61 s, G15e's vectors 31 s, G9's 21 s / 27 s; everything else 15 s or less.
- **Checked:** the scope and policy tests (14 pass, a new one for `--exclude`); `--all --print-scope` (45 steps, each
  Integration test step once per digit size); a change to Integration alone runs only its two optimized steps and its
  clippy and WebAssembly checks; a change to the big integers runs the other crates unoptimized and Integration
  optimized; cargo builds the new unoptimized step with no Integration test binary; ESLint on the three files.

### G3: four workers and one status (built)

- One step list: `tools/rust-core-steps.mjs` holds every step in the local order, each named with its worker; it runs
  nothing when imported. `tools/run-rust-core.mjs` only runs the plan. `--part <worker>` keeps one worker's share
  (`tools/rust-core-scope.mjs`; an unknown worker is refused), and the scope tests run on `native-64` only. The local
  run is unchanged: without `--part` every step runs, in the same order as before, scoped as before.
- A new step, `gate tests` (`tools/rust-core-gate.test.mjs`, always run, `native-64`), proves that every step belongs
  to exactly one worker and the four shares together are every step; that each WebAssembly check runs on the worker
  that builds its module; and that the workflow lists exactly these workers.
- The workers (estimates for CI, setup included):

  | Worker | Steps | Estimate |
  |---|---|---:|
  | `native-64` | policy and its tests, format, toolchain, clippy 64, unoptimized tests of the other crates, Integration optimized, Equation vectors and fast tiers (64-bit), `rezanova-bigint` on Rust 1.88 | ~22 min |
  | `native-32` | clippy 32, unoptimized tests, Integration optimized, Equation vectors and fast tiers (32-bit) | ~24 min |
  | `wasm-plain` | clippy wasm32, the plain build and every plain module check and parity, Graphing's optimized tests (64-bit) | ~27 min |
  | `wasm-simd` | clippy SIMD, the SIMD build and every SIMD module check and parity, Graphing's optimized tests (32-bit) | ~27 min |

- The workflow: the four as a matrix (`fail-fast: false`), then the job named `rust-core`, which needs all four,
  always runs and passes only if every worker succeeded; a failed, cancelled, skipped or missing worker fails it. Its
  decision is a small script reading the results from an environment variable, unit-tested for every outcome.
- **Built:** `rust-core-part` (named `rust-core worker (<worker>)`), a matrix of the four with `fail-fast: false`,
  each running `npm run test:rust-core -- --all --part "$RUST_PART"` (the worker passed through the environment, not
  expanded in `run:`), and `native-64` also testing `rezanova-bigint` on Rust 1.88; then `rust-core`, which needs it,
  runs `if: ${{ always() }}` and passes only when `tools/rust-core-gate.mjs` reads `success` from
  `needs.rust-core-part.result` (GitHub's matrix result is `success` only when every worker succeeded); a failure, a
  cancellation, a skip or an empty result fails it.
- **Checked:** the `--all` listing equals G2's apart from the new `gate tests` step (same order, same arguments); the
  four shares (13, 5, 14 and 14 steps) together equal `--all`, each step once; `--part wasm` is refused. The scope,
  policy and gate tests (20) pass; `npm run test:ci-gate-alignment` (64) passes; zizmor finds nothing in the workflows;
  ESLint is clean. AGENTS.md's Rust bullet describes the workers. The workers' real times come from the final pull
  request's CI (G6).

### G4: the cache (dropped after measuring)

- **Scope chosen first:** the two WebAssembly workers only (their build output is about 0.3–0.5 GB, each module
  90–140 MB); a native worker's unoptimized test build is 3–11 GB, against GitHub's 10 GB for the whole repository.
  The Rust core has no outside crates (`Cargo.lock`: 13 packages, all ours), so only our own build output could be
  cached.
- **Measured:** Cargo judges a crate up to date by file timestamps, and a checkout gives every file a new one. The
  WebAssembly build took 66 s from scratch (4 jobs), 0 s unchanged, and 67 s after every source file was touched as a
  checkout does: all 13 crates recompiled, so a restored build is thrown away. Content-based freshness
  (`-Zchecksum-freshness`) is refused by the pinned stable Cargo 1.100.1. Resetting file times to their last commit
  could make Cargo reuse a build from another commit, so a check could test old code.
- **Decision:** dropped (owner). No cache; the numbering of G5 and G6 is kept.

### G5: the CI contract (built)

- Most of it came with G3 (every check once, the name `rust-core`, the final status's outcomes, AGENTS.md). G5 adds
  to the gate tests: the workflow still runs on every pull request and every push to main; `rezanova-bigint` is still
  tested on Rust 1.88, on `native-64` only; neither the workers nor the status may continue on error.
- **Planted faults, once on the final code, each caught by the tests:** the status accepting a failed worker; a
  worker left out of the matrix; fail-fast turned on; the status no longer always running; the status reading the
  wrong result; a SIMD step on the plain worker; two steps with one name; the Rust 1.88 test on every worker;
  `--exclude` passed through to cargo; `--part` ignored (10 of 10).
- **The static validators** (`npm run test:gate`) run once on the final code.

### G6: acceptance (in the pull request's CI, #140)

**Run 1** (run 50535994226, commit `4c6493a52`, every job a success): the run was created at 20:28:58 and its first
job started 2 s later; `rust-core` passed at 20:56:04, **27 min 04 s from the first job's start, against 2 h 51 min
27 s on #136 main**. All 47 named steps appear once across the workers' logs (the runner's 46 and the Rust 1.88
test), each worker ending "Rust core checks passed (worker …)".

| Worker | Time | Largest steps |
|---|---:|---|
| `native-64` | 15.4 min | Integration optimized 7.98 min; Equation vectors 3.59; other crates unoptimized 2.41 |
| `native-32` | 21.3 min | Integration optimized 12.18 min; Equation vectors 4.92; other crates unoptimized 3.32 |
| `wasm-plain` | 23.8 min | Integration parity 9.17 min; Graphing optimized (64-bit) 4.83; Equation parity 4.03 |
| `wasm-simd` | 26.8 min | Integration parity 9.30 min; Graphing optimized (32-bit) 7.62; Equation parity 3.89 |
| `rust-core` | 12 s | |

Integration's native tests took 20.2 min on CI for both digit sizes, against 104 min unoptimized. The Rust jobs' minutes
sum to 87.5, against 171.5 for #136's single job.

**The move after run 1** (owner's standing permission, decision 11): Graphing's optimized 32-bit tests, 7.62 min on
`wasm-simd`, move to `native-64`, which finished 11 min earlier; expected about 23–24 min for each of the three
longer workers. The gate test no longer ties 32-bit native steps to a worker (that was a layout, not a rule); it
still ties every WebAssembly check to the worker that builds its module.

**Run 2** (run 50538883702, commit `f561a28d0`, every job a success): created 20:58:10, first job 2 s later,
`rust-core` passed at 21:24:01: **25 min 49 s**. 47 named steps, each once.

| Worker | Run 1 | Run 2 | Largest steps in run 2 |
|---|---:|---:|---|
| `native-64` | 15.4 min | 25.4 min | Integration optimized 9.37; Graphing optimized (32-bit) 7.15; Equation vectors 4.28 |
| `native-32` | 21.3 min | 25.5 min | Integration optimized 14.59; Equation vectors 5.89; other crates unoptimized 4.01 |
| `wasm-plain` | 23.8 min | 25.6 min | Integration parity 10.31; Graphing optimized (64-bit) 5.13; Equation parity 4.31 |
| `wasm-simd` | 26.8 min | 24.0 min | Integration parity 11.80; Equation parity 5.24; the SIMD build 2.27 |

**Variance:** the same steps ran 15–25% slower in run 2 (Integration optimized 7.98 → 9.37 and 12.18 → 14.59 min;
Integration parity 9.17 → 10.31 and 9.30 → 11.80), as #136's own main and pull-request runs differed (2 h 51 min
against 4 h 18 min). Even so the balanced split finished 1 min 15 s sooner, its workers within 1.6 min of each
other; on runners as slow as run 2's, run 1's split would have taken about 32 minutes. The Rust jobs' minutes were
87.5 in run 1 and 100.7 in run 2, against 171.5 for #136's single job.

**Result:** every check runs once, on every pull request and main push, and `rust-core` passes only if all four
workers pass: **about 26 minutes instead of 2 h 51 min (about 6.6×), under the 30-minute target in both runs**, with
about 40–50% fewer runner minutes. What remains slow is mathematical: Integration's optimized 32-bit tests (12–15
min) and Integration's WebAssembly parity (9–12 min per build), Integration's to speed up at its speed pass.

#### Planned checks

Every named step found once across the four workers' logs with the same results; reported: the slowest worker, the
time from the first job's start to `rust-core`'s status (queue delay apart), the sum of every job's minutes, against
#136's 2 h 51 min, with the variance between runs. A missed target is reported as it is.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
- planning_handoff_from: codex / gpt-6 / sol (2026-12-19)
