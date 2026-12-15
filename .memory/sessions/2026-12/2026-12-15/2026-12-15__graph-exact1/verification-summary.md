# Verification summary — GRAPH-EXACT1 X1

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

## X1a (`backend`): prime fields

| Check | Result |
| --- | --- |
| X1a tests, unoptimized (`x1a_field`, `x1a_ntt`, `x1a_chain`) | 23 pass, 5 large sets ignored there |
| X1a tests, optimized with the large sets (`--release -- --include-ignored`) | 28 pass (fields 13, transforms 8, chains 7) |
| The X1a replay digest, 2,000 rounds | `c427ef72ad269ae2` natively (64-bit and 32-bit digits, unoptimized and optimized) and in the plain and the SIMD WebAssembly harness modules; K1's digests unchanged |
| Planted faults (`.task_tmp/graph-x1/mutations/x1a-mutations.py`, on the final code) | 72 of 72 caught: 63 portable faults by the X1a tests, 9 four-lane faults by the SIMD harness module's replay (8 wrong digests, 1 trap). First run: 65 of 71 (see `x1a-results.md`) |
| `npm run test:rust-core` (scoped by the runner to `rezanova-graph` and `rezanova-graph-wasm`) | all 23 steps pass on the final code: policy, module and kernel-rule checks; format; clippy on four targets; tests for both digit sizes, unoptimized and optimized with the large sets (532 results pass, none fail); the product module in both WebAssembly builds (14 exports, no imports, the session and the corpus as natively); the harness modules' four replays, X1a's `c427ef72ad269ae2` included, in both builds. Two attempts before it did not count: the first widened to the whole workspace because I had renamed two step labels in `tools/run-rust-core.mjs`, a file the runner treats as workspace-wide (it stopped while compiling, before any other session's tests ran; the labels are reverted); the second failed on a build cache left damaged by the first one's interruption (a truncated archive and incremental-compilation errors), cleared with `cargo clean` of the two crates |
| License headers, file sizes, memory protocol, `git diff --check` | pass: license headers on 2,657 code files; file sizes within caps (2,359 files; run with the main folder's `node_modules`, which the worktree lacks); the memory-protocol validator; `git diff --check` with the new files included |
| Not run | other sessions' suites (the pull request's CI runs every set); timing (X1c measures speed) |

## X1b (`backend`): one variable over Z

| Check | Result |
| --- | --- |
| X1b tests, unoptimized (`x1b_zbasics`, `x1b_zchain`, `x1b_zgcd`, `x1b_fast`) with X1a's | pass; the large sets run in the optimized steps |
| X1b tests, optimized with the large sets | pass (with X1a's, in the full run below) |
| The X1b replay digest, 200 rounds | `d25c6e38ee8342d8` natively (64-bit and 32-bit digits) and in the plain and SIMD WebAssembly harness modules; X1a's `c427ef72ad269ae2` and K1's digests unchanged |
| Planted faults (`.task_tmp/graph-x1/mutations/x1b-mutations.py`, on the final code) | 57 of 57 caught: 55 portable faults by the tests (one by a run that does not end), 2 four-lane faults by the SIMD harness module's replay. First run: 49 of 57 (see `x1b-results.md`) |
| `npm run test:rust-core` (scoped by the runner to `rezanova-graph` and `rezanova-graph-wasm`) | all 23 steps pass on the final code: policy, module and kernel-rule checks; format; clippy on four targets; tests for both digit sizes, unoptimized and optimized with the large sets (626 results pass, none fail); the product module in both WebAssembly builds (14 exports, no imports, the session as natively); the harness modules' five replays in both builds. The attempt before it stopped at clippy (`round % 25` in the replay, a lint my own clippy runs had missed because I filtered cargo's coloured output); fixed, and clippy rerun with colour off on all four targets, exit codes 0 |
| License headers, file sizes, memory protocol, `git diff --check` | pass: license headers on 2,670 code files; file sizes within caps (2,376 files; with the main folder's `node_modules`); `git diff --check` with the new files included; the memory protocol below |
| Speed | Chrome 158 SIMD, Firefox and native: `x1b-measurements.md` |
| Not run | other sessions' suites (the pull request's CI runs every set) |
