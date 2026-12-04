# Verification summary: PORT2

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

- **The run:** `.task_tmp/2026-12-04__port2/coverage-run.ts` (outside git) ran all 89 corpus cases through `executeIntegration` (solve, verify, export) and replayed the 79 saved artifacts. The outcomes match the TypeScript service's documents: `exponential-antiderivative`, `non-elementary` (both obstructions), `rational-antiderivative`, and the "Unsupported structure" and "Invalid input" errors.
- **The scope:** `coverage-read.mjs` compared the executed functions with the 84-file closure from PORT-DESIGN1's inventory, PORT1's ported and deferred files, and PORT3 and PORT4. The counts add up:
  - 46 of the closure's files run, 8 of them already in Rust;
  - 38 do not run;
  - 3 of PORT1's deferred files run;
  - no file from PORT3 or PORT4 runs.
- **Imports into the files that never run** were checked one by one. Each serves another class. The RDE's `resonance` branch is shown unreachable for k·a′(x) (see [g0-scope.md](g0-scope.md)).
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.

## G1

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - 50 unit tests, 6 of them new (the derivation's laws, the Q(x) GCD, canonical powers and fractions; admission scaling, refusals and the check's rejections);
  - `tests/vectors_exp_g1.rs` (86 corpus and 34 law vectors);
  - the stop sweep with the four new stages;
  - every PORT1 test: the G1 and G2 vectors, the proof and readable tests, and the records at 175 identical and 3 better, with the digest re-pinned to `187e053e0d49885f`.
- **Usage only:** a scratch comparison with `09aaa9d3`'s crate, outside git, showed every one of the 178 full results byte-identical apart from usage.
- **WebAssembly:** `wasm-parity.mjs` passes on the plain and SIMD harness builds, now also replaying `exp-g1.tsv` (86) and `exp-laws.tsv` (34). The product modules export only the six product functions and hold no harness code.
- **The whole Rust core:** `npm run test:rust-core` passes, with clippy for 64-bit, 32-bit, wasm32 and SIMD, and formatting.
- **TypeScript:** ESLint and a strict `tsc` pass on the exporters and `text.ts`. The exporter regenerates both files identically.
- **Sizes and records:** `npm run test:file-sizes` and `npm run test:memory-protocol` pass. `git status` lists only the milestone's files; the scratch tools stay in the ignored `.task_tmp/`.
- **Timings:** see [g1-exponential-field.md](g1-exponential-field.md).

## G2a

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - 52 unit tests, 2 of them new (Hermite's special power, identity and broken-reduction check);
  - `tests/vectors_exp_g2.rs`: 80 vectors, and Hermite's identity on every corpus integrand;
  - the stop sweep with Hermite and the residues;
  - every PORT1 and G1 test.
- **WebAssembly:** `wasm-parity.mjs` passes on the plain and SIMD harness builds, now also replaying `exp-g2.tsv` (80). The product module holds no harness code.
- **Lint and types:** clippy passes for 64-bit, 32-bit, wasm32 and SIMD, and so does formatting. ESLint and a strict `tsc` pass on the exporters, `lowered-text.ts` and `text.ts`. G1's exporter, now on the shared head, regenerates its vectors identically.
- **Sizes and records:** `npm run test:file-sizes` and `npm run test:memory-protocol` pass.

## G2b

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - 4 new unit tests (the Risch equation's solutions, absence, refused resonance and stops; the sum's grouping branches);
  - `tests/vectors_exp_g2.rs`: 80 vectors with the candidate, Hermite's identity, and the candidate laws (each elementary answer differentiates to its integrand, each Risch solution solves its equation, each remainder is laurent + residual − D(logs));
  - the stop sweep with the candidate and the Risch equation;
  - every PORT1, G1 and G2a test.
- **WebAssembly:** `wasm-parity.mjs` passes on the plain and SIMD harness builds with the extended `exp-g2.tsv` (80). The product module holds no harness code.
- **Lint and types:** clippy passes for 64-bit, 32-bit, wasm32 and SIMD, and so does formatting. ESLint and a strict `tsc` pass on the exporter.
- **Sizes and records:** `npm run test:file-sizes` and `npm run test:memory-protocol` pass.
- **Timing:** scratch timers in `.task_tmp/port2-g2b/`, not committed.

## G3a

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - `tests/proof_exp.rs`:
    - round trips on all 51 answers;
    - tampered values and bytes;
    - consistent non-canonical answers;
    - another integrand;
    - bounds;
    - the no-producer source test;
  - the stop sweep through certify, check, encode, decode and replay;
  - every PORT1, G1 and G2 test, including the 80 G2 vectors after the move of the answer types to `exp_primitive`.
- **WebAssembly:** `wasm-parity.mjs` passes on the plain and SIMD harness builds.
- **Lint:** clippy passes in four configurations, and so does formatting.
- **Sizes and records:** `npm run test:file-sizes` and `npm run test:memory-protocol` pass.

## G3b

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - `tests/proof_negative.rs`:
    - round trips on all 29 proofs;
    - tampered values and bytes;
    - other integrands and kinds;
    - bounds;
    - the no-producer source test;
  - the stop sweeps for both kinds;
  - every earlier test, including the 80 G2 vectors after the Risch solver keeps its evidence.
- **Lint:** clippy passes in four configurations, and so does formatting.
- **Sizes and records:** `npm run test:file-sizes` and `npm run test:memory-protocol` pass.
- **Timing:** scratch timers in `.task_tmp/port2-g3/`, not committed.

## G4

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - 3 new unit tests (the textbook forms, x next to eˣ with the condition flags, tampered forms);
  - the half-line Sturm test;
  - `tests/readable_exp.rs`, with the coverage pinned;
  - the stop sweeps;
  - PORT1's readable and contract tests, unchanged after the refactor.
- **Lint:** clippy passes, and so does formatting.
- **Sizes and records:** `npm run test:file-sizes` and `npm run test:memory-protocol` pass.
- **Timing:** a scratch timer, not committed.
- **Replay:** after the scratch area was cleared, G4 was replayed and the tests rerun in the new worktree, with the same results.

## G5a

- **The exporters:** `records-exp.ts` and `records.ts` (through the shared referee) report every round trip byte-identical: 83 exponential, 171 rational.
- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes:
  - `tests/records.rs` on both corpora, at both digit sizes;
  - `tests/contract.rs`: typed outcomes, exponential stops, and every exponential proof replaying;
  - every earlier test.
- **TypeScript:** `rust-records.test.ts` passes, with 5 exponential round trips. ESLint and a strict `tsc` pass on the adapter, the referee and the exporters.
- **Lint and sizes:** clippy passes; `npm run test:file-sizes` and `npm run test:memory-protocol` pass.
- **WebAssembly:** `wasm-parity.mjs` replays both record files in the plain and SIMD builds, run by the Rust core suite in the background.

## G5b

- **The exporters on the widened corpus:**
  - `vectors-exp-g1.ts`: 108 corpus and 34 law vectors;
  - `vectors-exp-g2.ts`: 101;
  - `records-exp.ts`: 108 records, 105 round trips byte-identical.
  - Existing lines are unchanged; only new cases were added.
- **Rust tests:** `cargo test` passes on every PORT2 test with the widened corpus and the updated pinned counts.
- **WebAssembly:** `wasm-parity.mjs` passes on the plain and SIMD builds: 178 rational and 108 exponential problems, the digests equal to native, and the exponential-atom check corrected.
- **The full suite:** `npm run test:rust-core` runs in the background, per the owner's rule.
- **The capture hook:** reverted with `git checkout` before any commit; `git status` shows the kernel file unchanged.
