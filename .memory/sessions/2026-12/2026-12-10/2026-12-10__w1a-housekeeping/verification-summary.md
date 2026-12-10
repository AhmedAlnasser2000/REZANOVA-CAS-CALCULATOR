# Verification summary — W1a housekeeping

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

## Ran and passed

All on the branch head before the PR, Equation crates only for Rust.

**Rust:**
- `cargo fmt --all --check`.
- Clippy with `-D warnings` on 64-bit and 32-bit digits (all targets), wasm32 and the SIMD build. The first run of 64-bit and 32-bit failed on the new reader test (`clippy::err_expect`); the test was rewritten with `let … else` and both reruns passed.
- Unit tests of `rezanova-contract`, `rezanova-display`, `rezanova-equation` and `rezanova-equation-wasm`: 329 passed, 10 ignored, with each digit size.
- The vectors lane (`--profile vectors … --ignored --skip slow_`): 7 passed with each digit size. All 5,695 response vectors are byte for byte. The outputs pin is unchanged: `93253224282 2608760081 fnv1a64:c4b89548fc61f78e`.
- Both WebAssembly harness builds (plain and SIMD), and `tools/equation-port/wasm-parity.mjs` on each:

  | Vectors | Exact | By meaning | Note |
  | --- | --- | --- | --- |
  | Base | 16,261 | 7 | 523 floats where V8 is not correctly rounded |
  | Polynomial | 531 | 1 | — |
  | Responses | 5,693 | 2 | — |
  | Routes | 2,904 | 0 | — |

  Every digest equals native's. The memory stop and the crash are typed as expected.
- `npm run test:equation-engine`: 5,695 responses ran through fresh workers in Chromium, 1 passed.

**TypeScript:**
- `tsc -b` and `npm run lint`.
- `npm run test:unit:ci`: 1,512 passed and 1 skipped (228 files).
- `npm run test:ui`: 292 passed and 4 skipped (47 files).
- `npm run test:golden`: 16 passed.

**Repository checks:**
- `test:memory-protocol`, `test:file-sizes`, `test:ci-gate-alignment`, and `tools/rust-core-policy.mjs`.

## CI on the PR

- **What failed:** after `main` was merged in (two Graphing PRs had landed), `ci-linux` failed in the seam-impact step on `test:feature-probes`. The W1a change touches the result contract, so that command is selected, and this was the first PR to select it since PARITY1. It ran `useNewEquationRuntime.ui.test.tsx`, which loads the Equation module, but the script built only the input module.
- **The cause:** the same gap that PARITY1 fixed in `test:app-runtime-contracts` and `test:display-contracts`; this third script was missed.
- **The fix:** the script also builds the Equation module (it does not need Integration's).
- **Not in the merge:** the user merged #98 at `eb10f914`, before the fix (`8154d2db`) was pushed. `main`'s `ci-linux` then failed the same way on the merge commit `eb3aa59c`. The fix is ported to `main` on `claude/w1a-closeout`.
- **Checked:**
  - reproduced from a clean module state, failing before the fix and passing after;
  - the whole seam plan CI runs for this PR (`npm run seam:impact -- --base origin/main --head HEAD --run`), passed from clean modules;
  - the selector's tests and CI gate alignment pass.

## Mutation checks

Each was run in the working tree, one at a time. The file was restored with `git checkout` and the tree checked clean (`git diff --quiet`) before the next one.

1. **The validator accepts `unconfirmed` again** (the case restored in `equation-schema.ts`). Caught: "refuses the deleted `unconfirmed` set kind (W1a)" fails, 1 of 5.
2. **Rust's reader reads `unconfirmed` again** (an arm restored in `result_read.rs`). Caught: `the_deleted_unconfirmed_kind_is_refused` fails.
3. **The fix removed** (`if a == b { return Ok(a); }` deleted from `sample_between` in `verify.rs`). Caught:
   - `nested_absolute_values_w1a` fails, because the verifier refuses: "a sample between equal ends".
   - `nested_absolute_values_answer_without_running_to_the_limit` fails, because there is no answer instead of x ∈ {0} ∪ [1, ∞).

   With the equal-ends guard in place, the mutated run refuses at once instead of running to the work limit.

A first attempt at mutation 3 used the wrong indentation, so nothing was mutated and the tests passed. It was rerun with the exact text; the result above is from that rerun.

## Not run

- Integration's lanes, Notebook and the crusher cases (standing instructions).
- The parked slow runs (`--skip slow_`).
- Playwright's Equation specs: the page's code did not change. The display change is covered by the engine run above and by the service test of the page text.
