# W2's close-out (decisions 107–109)

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Date: 2026-12-13, after the user merged #112 (merge commit `bcfafc28`). The spec's record is `docs/architecture/equation/w2-spec.md` §9.

## The user's decisions

| Question | Answer | Spec decision |
| --- | --- | --- |
| How to package the close-out | "One close-out PR (Recommended)" | 107 |
| Profile L430 over ℂ now | "Profile it now (Recommended)" | 108 |
| F4 with the walk, and W2e's three stopped systems | "Close F4, stops to SLOWRUNS1 (Recommended)" | 109 |

## Checks on the merge (`bcfafc28`)

- **The weekly lane:** `REZANOVA_BENCHMARK_WEEKLY=1 cargo test --profile vectors -p rezanova-equation --test benchmark -- --ignored --exact benchmark_grades_hold`, from `crates/`. Every grade holds: 1 passed in 818.8 s (13 min 39 s wall).
- **L430 over ℂ** (decision 108):
  - **The command:** `cargo test --profile vectors -p rezanova-equation --features profile --test profile -- --ignored --exact profile_the_claimed_slow_runs --nocapture`.
  - **Raw output:** `raw/closeout-l430-complex-profile.md`.
  - **Outcome:** stopped, 19,999,999,431 units, 49.6 s natively with the profile's bookkeeping.

  | Share of the work | W2a (2026-12-11) | Close-out |
  | --- | --- | --- |
  | Real-root isolation (with its certificate) | 47% | 0.7% |
  | Factorizations over ℤ | 31% | 38% (26 of them; degrees 400 and 380 finish) |
  | Complex-root isolation (`complex_roots.rs`) | — | 30% |
  | Arithmetic with algebraic numbers (`arithmetic.rs`) | — | 21% |

  W2a's profile attributed the work by caller, and this one attributes it by file: the shares compare by step, not exactly.
  It stays parked for W4 (complex roots) and W5 (the trig reduction).
- **CI on the merge:**
  - **`ci-linux` failed in one test:** `src/lib/display/print-hygiene.test.ts` (1 of 1,513 tests). Its golden held step 5's old intervals for x² + x − 5's roots: (−6, 0) and (0, 6), where the engine now gives (−4, 0) and (0, 4). This is decision 102's change.
  - **Why the W2e checks missed it:** `test:affected` selects tests by import, and this test reaches the engine only at run time.
  - **The fix:** the golden is updated with its own tool (`npm run update:print-hygiene -- --accept --reason …`). The diff is the reason line and the two interval ends, and the test passes locally (7 of 7).
  - **The steps after the unit tests** (`test:ui`, lint, the build) did not run in that job. Locally:
    - the six Equation UI test files pass (42 tests);
    - ESLint passes on the changed tools;
    - `tsc -b` passes.
  - `e2e-linux`, `integration-heavy` (four shards) and the others passed. `rust-core` was still running when this was written.

## The cleanup (decisions 105–106)

- **Removed:**
  - `crates/rezanova-spike/tests/parity.rs`;
  - `tools/spike1/wasm-parity.mjs`, with `tools/spike1/page/wasm-runner.mjs`, which only it used;
  - `benchmarks/spike1/expected.json`.
- **The runner:** the two "spike WebAssembly parity" steps leave `tools/run-rust-core.mjs`, and their `EXTERNAL_INPUTS` entries leave `tools/rust-core-scope.mjs`. The scope test that named the spike's parity script now names the BigInt check (same assertion: a node step outside the scope is skipped).
- **`spike-native`:**
  - `--expected` and `--check-only` are gone;
  - every timed run must repeat the first run's output;
  - the crate's description and its docs drop the TypeScript comparison.
- **The vectors' wording:**
  - the tests are `*_match_their_record` (five in `tests/vectors.rs`, two leaf-case tests);
  - "the recording mode" replaces "the referee mode";
  - `float::with_recorded_values` and `recorded_value` replace the referee names;
  - the harness's texts say "the record";
  - the WebAssembly product check looks for "with the recorded floats";
  - the Equation port tools' comments and message follow.
- **Pinned text:** one line changes, `responses-slow-tally.txt` ("where the record stopped"). Its test runs in no lane, so it is pinned by hand to the harness's new text.

## Checks of the cleanup

Recorded in `commit-log.md`'s entry and the pull request. The runner's own files changed, so `npm run test:rust-core` would select every crate. Integration's tests are never run by habit (AGENTS.md), so the three touched crates' steps were run by hand, and CI's `rust-core --all` runs the full set.
