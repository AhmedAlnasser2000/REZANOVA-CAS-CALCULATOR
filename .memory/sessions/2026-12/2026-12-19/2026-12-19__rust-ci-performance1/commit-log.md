# RUST-CI-PERFORMANCE1 commit log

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5

## Commits (branch `claude/rust-ci-performance1`)
1. G1–G2 (2026-12-19): the handoff's records, the spec, the baseline, and Integration's native tests optimized
   (`tools/run-rust-core.mjs`, `tools/rust-core-scope.mjs` and its test): `fc809c188`.
2. G3 (2026-12-19): one step list with each step's worker (`tools/rust-core-steps.mjs`), `--part`, the four CI
   workers and the final `rust-core` (`.github/workflows/ci.yml`, `tools/rust-core-gate.mjs` and its test), AGENTS.md's
   Rust bullet: `ee0dbb332`.
3. G4–G5 (2026-12-19): G4 dropped with its measurement; the CI contract in the gate tests, the planted faults and
   the static validators: `4c6493a52`. Pushed with G1–G3 (owner: "yes push branch"); pull request #140.
4. G6, the move after run 1 (2026-12-19): Graphing's optimized 32-bit tests from `wasm-simd` to `native-64`:
   `f561a28d0`, pushed to #140.
5. G6's records (2026-12-20): run 2, the variance, the result and the completion section. Pushed to #140.
