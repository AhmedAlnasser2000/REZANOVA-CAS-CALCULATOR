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
