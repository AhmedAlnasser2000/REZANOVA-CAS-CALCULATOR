# Verification summary: PORT1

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
- Repository baseline: `b3e75a0d`

## G0

- **The corpus run:** `NODE_V8_COVERAGE=… node_modules/.bin/vite-node coverage-run.ts` (outside git) ran 55 cases in about 2 minutes 22 seconds.
  - 52 were solved, verified, exported and replayed.
  - 3 stopped at the TypeScript kernel's 2,048-bit integer cap (`integer-product-bits`) during verification.
- **Coverage reading:** functions with a positive count in kernel files, mapped to the PORT-DESIGN1 inventory's slices: 57 kernel files executed, 49 of them in PORT1's closure.
- **Results:** recorded in [g0-scope.md](g0-scope.md), with the executed functions per file.

## G1

- **Tests:** `cargo test -p rezanova-integration` passes 37 tests: 35 unit tests, the differential-vector replay and the stop sweep. `--features limb32` passes the same 37.
- **Differential vectors:** `node_modules/.bin/vite-node tools/integration-port/vectors.ts crates/rezanova-integration/tests/vectors/g1.tsv` writes 273 vectors. A rerun reproduces the file byte for byte, and Rust matches every line. A deliberately corrupted line fails the test.
- **Lint and policy:** clippy `-D warnings` passes for 64-bit, 32-bit, wasm32 and wasm32 SIMD; so do `cargo fmt --all --check`, `node tools/rust-core-policy.mjs` with its tests, `npm run test:file-sizes`, and ESLint on the exporter.
- **Timings:** see [g1-foundation.md](g1-foundation.md).

## CI gate (CI-LANES3)

Delivered as its own pull request (#50) from `main`, per the owner's decision. Its checks are in the dossier `2026-12-03__ci-lanes3`.

## G2

- **Tests:** `cargo test -p rezanova-integration` passes 38 unit tests plus 3 integration tests: the G1 vectors, the G2 vectors and the stop sweep. `--features limb32` passes the same.
- **Differential vectors:** `node_modules/.bin/vite-node tools/integration-port/vectors-g2.ts crates/rezanova-integration/tests/vectors/g2.tsv` writes 119 vectors from `corpus.json`. A rerun is identical, and Rust matches every line. A corrupted line fails the test. The G1 vectors regenerate identically after the printers moved to `tools/integration-port/text.ts`.
- **Lint, types and policy:** clippy `-D warnings` passes for 64-bit, 32-bit, wasm32 and wasm32 SIMD; so do `cargo fmt --all --check`, ESLint and a strict `tsc` check on the exporters, and `npm run test:file-sizes`.
- **Timings:** see [g2-decision.md](g2-decision.md).

## G3

- **The rebase:** before G3, the branch was rebased onto `main` at `e9235671`, with commits signed in the owner's name. The crate's tests, including the G1 and G2 vectors byte for byte, pass unchanged.
- **Tests:** `cargo test -p rezanova-integration` passes 38 unit tests plus 4 integration test files: the G1 vectors, the G2 vectors, the stop sweep (now with certify, check, encode, decode and replay), and `tests/proof.rs` with 6 tests:
  - corpus round trips;
  - tampered values;
  - tampered, truncated and extended bytes;
  - binding to the problem;
  - decoding bounds;
  - the source check that the replay path names no producer.
  
  `--features limb32` passes the same.
- **The whole Rust core:** `npm run test:rust-core` passes in the worktree, with clippy for both digit sizes, wasm32 and SIMD.
- **Sizes and records:** `npm run test:file-sizes` passes (3,950 production code lines, largest file 358); so does `npm run test:memory-protocol`.
- **Timings and sizes:** see [g3-verifier.md](g3-verifier.md).

## G4

- **Tests:** `cargo test -p rezanova-integration` passes 43 unit tests (G4 adds Q(√d), Sturm, the classic integrals' exact forms, always-true conditions and readable mutations) plus 5 integration test files. The new `tests/readable.rs` builds and checks a readable form for all 114 corpus answers and pins the coverage counts. The stop sweep now includes `readable_rational` and `check_readable`. `--features limb32` passes the same.
- **The whole Rust core:** `npm run test:rust-core` passes, with clippy for both digit sizes, wasm32 and SIMD.
- **Sizes and records:** `npm run test:file-sizes` passes (5,150 production code lines; largest file 500); so does `npm run test:memory-protocol`.
- **Coverage and timings:** see [g4-readable.md](g4-readable.md).


## G5

- **Rust tests:** `cargo test -p rezanova-integration -p rezanova-integration-wasm` passes with 64-bit and 32-bit digits:
  - 44 unit tests, plus the contract tests (a classic integral end to end with its proof replayed, typed outcomes, 16 malformed documents);
  - the parity test on the 178-case corpus (175 identical, 3 better, digest `486ef021a946d761`), and chains of 4,096 and 1,024 levels;
  - the G1 and G2 vectors through the shared `harness` module, the proof, readable and stop tests, and the boundary crate's interface tests.
- **WebAssembly:** `tools/integration-port/wasm-parity.mjs` passes on the plain and SIMD harness builds: the same digest and counts as native, the deep chains, the 273 G1 and 178 G2 vectors replayed inside the module, and typed bad input. Its `--product` mode passes on both product modules: they export only the six product functions, hold none of the harness's text, and solve a classic integral.
- **TypeScript:** the exporter's round trip reproduces today's schema-7 document for all 169 antiderivatives. `rust-records.test.ts` passes (3 tests), and ESLint and a strict `tsc` pass on the new files.
- **The whole Rust core:** `npm run test:rust-core` passes, with the new steps: the product-export checks and the harness builds with their parity runs, plain and SIMD.
- **The TypeScript kernel is unchanged:** the temporary capture hook used to collect the core tests' integrands was reverted; `git status` shows no change under `src/lib/symbolic-engine/`.
- **Sizes and records:** `npm run test:file-sizes` passes (7,143 production code lines in the two crates; largest file 500); so does `npm run test:memory-protocol`.
- **Timings and budgets:** see [g5-parity.md](g5-parity.md).
