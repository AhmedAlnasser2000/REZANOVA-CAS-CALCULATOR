# CORE-BENCH1 plan: one speed benchmark for the Rust core

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Status: **approved by the owner, 2026-12-24.** Kind: `backend`. Repository: `main` at `177a8f6a`.

**Goal:** one benchmark that tells, for any change to the Rust core, whether real problems in Equation, Graphing and Integration got faster or slower. It replaces SPIKE1 in the rule for changing `rezanova-bigint`.

**How it works:** it builds the core twice, from a base commit and from the current tree, loads both builds into one Chromium page, and runs every problem on both in turn. Answers must be byte-identical. Equation and Integration are timed through the same WebAssembly modules the app ships.

**Delivery:** its own pull request, merged before BIGINT5 (owner, 2026-12-24).

## 1. Decided by the owner (2026-12-24)

- The benchmark holds problems people type **and** heavy ones.
- SPIKE1's crate and tool are removed once this works. Its Gröbner and CAD problems move here. Its old result files stay as history.
- No problem may get more than 2% slower.

## 2. Limits that bind every task

- No outside crates. `#![forbid(unsafe_code)]` everywhere except the listed boundary crates.
- Timing never runs in CI. The timing tool refuses any Node except `package.json`'s `engines` version (26.x).
- Rust files: at most 1,300 code lines; test files 1,500.
- The benchmark changes no product code, no engine answer and no `rezanova-bigint` line.
- Text in the tool's report is plain and short: the owner reads it.

## 3. The problems

| Group | Source (already in the repo) | Count |
|---|---|---|
| Equation, typed | `benchmarks/equation/requests.jsonl`, without the parked cases, those that finish within 5 s | at most 288 |
| Equation, heavy | `benchmarks/equation/w2e-stress-requests.jsonl`, those that finish within 5 s; plus SPIKE1's three CAD, three CAD-zero and three Gröbner cases | up to 46 |
| Integration, typed | `crates/rezanova-integration/tests/vectors/page.tsv`, successful answers whose name does not start with `seeded` | 212 |
| Integration, heavy | the same file, names starting with `seeded` | 86 |
| Graphing, heavy | new fixed cases: a resultant (degrees 100 and 99, 256-bit coefficients), curves of degree 16 and 15, a square-free split of a degree-182 resultant, a remainder tree of 2,048 primes over 122,880 bits | 4 |

- Problems are **not copied**: `benchmarks/core/problems.json` lists sources and names only.
- **The 5-second limit** keeps the run usable. One trial run in Chromium found `adv-domain-003` and `w2e-katsura-7` taking over a minute and `w2e-katsura-6` 6 s. Task 2 scans every problem once and lists the ones left out by name in `problems.json`, for the owner to see.
- **Parked** Equation cases are left out too: they have no agreed answer, and some take over a minute (`L60/real`: 64 s).
- Graphing has no typed group yet, because the app does not use its exact tier. X2's polynomials join when X2 is built. The numerics and primes crates join when they have code.

## 4. The verdict

**Changed while building (2026-12-24).** The first design (one copy of each build, 5 rounds, median of the ratios) failed its own test: the same build against itself gave 4 false failures and a group 5.5% "faster". `verification-summary.md` has the measurements. The rule is now:
1. **First pass:** three copies of each build in one page with a 5 µs clock, 3 rounds over all six. A side counts by its fastest run.
2. **Repeats:** each problem of at least 1 ms whose ratio is below 0.98 runs again, 12 rounds, up to twice, each time in a new browser. It **fails** if it is below 0.98 every time.
3. **Group check:** each group's geometric mean must be at least 0.99. Problems under 1 ms count only here.
4. **Any answer that differs fails,** whatever its speed.

The tool first proves itself: the same build against itself must pass (Task 3).

## 5. Tasks

### Task 1: the benchmark crate
**Files:** create `crates/rezanova-bench/{Cargo.toml,src/lib.rs,src/graph_cases.rs,src/equation_cases.rs}` and `tests/answers.rs`; read cases with `rezanova-contract`'s JSON (SPIKE1's own reader is not moved); take the CAD and Gröbner parts of `rezanova-spike/src/kernels.rs`.
**Interface:** `bn_alloc(len) -> *mut u8`, `bn_free(ptr, len)`, `bn_load(ptr, len) -> u32` (0 ready, 2 refused), `bn_run() -> u32` (0 done, 3 engine failure), `bn_out_ptr()`, `bn_out_len()`. A case is JSON with `id` and `kernel`: `cad`, `groebner`, `graph-resultant`, `graph-curves`, `graph-squarefree` or `graph-crt`.
- [ ] Write `tests/answers.rs`: every case runs natively and its answer's FNV-1a digest equals the one pinned in `benchmarks/core/answers.txt`. Run it: it fails, no crate yet.
- [ ] Build the crate until the test passes with 64-bit and 32-bit digits. The digests must be equal for both.
- [ ] Add the crate to `crates/Cargo.toml`, to `UNSAFE_ALLOWED` in `tools/rust-core-policy-core.mjs`, and to the WebAssembly build and 32-bit test steps in `tools/rust-core-steps.mjs`.

### Task 2: the verdict and the problem list
**Files:** create `tools/core-bench-core.mjs`, `tools/core-bench.test.mjs`, `benchmarks/core/problems.json`.
**Interface:** `loadProblems(root) -> [{group, id, module, input}]`; `verdict(rows) -> {failures, rerun, groups}` with `rows = [{group, id, baseMs, ratios, same}]`.
- [ ] Tests for `verdict`: 0.97 on a 5 ms problem asks for a rerun; still 0.97 after 21 rounds fails; 0.97 on a 0.4 ms problem does not fail alone; a group mean of 0.985 fails; a differing answer fails even at 2.0×.
- [ ] Scan every problem once in Chromium, and list each one over 5 s by name and time in `problems.json`.
- [ ] Tests for `loadProblems`: no parked problem and none from the over-5-s list, 212 and 86 Integration problems, every id unique, every listed name exists in its source.

### Task 3: the runner
**Files:** create `tools/core-bench.mjs`, `benchmarks/core/README.md`.
**Usage:** `node tools/core-bench.mjs [--base <commit>] [--group <name>] [--same] [--record <name>]`. `--base` defaults to the merge base with `origin/main`; `--same` compares the current build with itself.
- [ ] It checks the base out with `git worktree` under `.task_tmp/core-bench/`, and gives **each build its own target folder, built from clean**. A copied target folder can silently reuse old code: that produced a false "no gain" result while this plan was prepared.
- [ ] Before timing, it stops with an error if the two builds' modules are identical although their sources differ.
- [ ] It prints progress for each group, then a short table, and writes `benchmarks/core/results-<name>.json` with `--record`.
- [ ] Run `--same`: it must pass. If it does not, stop and report the noise to the owner.

### Task 4: retire SPIKE1
- [ ] Delete `crates/rezanova-spike/`, `tools/spike1/` and `benchmarks/spike1/cases.json`; keep `benchmarks/spike1/results-*.json` with a one-line README saying what they are.
- [ ] Update `tools/rust-core-policy-core.mjs`, `tools/rust-core-steps.mjs`, `tools/rust-core-scope.mjs` (`benchmarks/core/` belongs to `rezanova-bench`), `tools/rust-core-scope.test.mjs`, `tools/run-rust-core.mjs`, `tools/wasm-builds.mjs`, `crates/Cargo.toml`, `crates/Cargo.lock` and `crates/README.md`.
- [ ] `AGENTS.md`: in **Changing `rezanova-bigint`**, "re-runs the SPIKE1 cases and the tier sweeps" becomes "re-runs the core benchmark and the tier sweeps"; in the Rust core rule, `rezanova-spike` becomes `rezanova-bench`; and new crossover measurements use BIGINT3's confirmation-window rule from now on (owner, 2026-12-24).

### Task 5: proof and records
- [ ] `npm run test:rust-core`, `npm run test:memory-protocol`, `npm run test:file-sizes`, `npm run test:dead-code`.
- [ ] Record today's speed: `--same --record baseline-2026-12`.
- [ ] Decisions, journal, current state and dossier; then the report. Commits go to the session's own branch freely; the pull request waits for the owner's word (2026-12-24).

## 6. What could go wrong

- **A real change hidden by noise:** the 21-round second pass, and `--same` as the control.
- **A stale build compared with itself:** clean target folders and the identical-module check.
- **A problem that hits its work limit:** its answer is still compared, and it is timed like any other if it stays under 5 s.
- **Too slow to use:** `--group` runs one workspace. The full run's length is measured in Task 3 and written in the README.
- **The base commit has no `rezanova-bench` yet:** Graphing's group is skipped with a clear message, not a crash.
