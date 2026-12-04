# Verification summary — PORT3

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

- **Read-only:** the coverage runs touched no tracked file; the scripts and coverage data stay in `.task_tmp/port3-g0/`.
- **The measured run:** 46 test files, 594 tests pass (154 s); each file was also run on its own, and all pass.
- **Records:** `npm run test:memory-protocol` passes.

## G1a

- **Unit tests:** 17 new tests in `modular`, `sparse` and `mv_factor` (laws, edge cases and failures; rational reconstruction checked against an exhaustive search for every residue modulo 2 to 160).
- **Parity:** `tests/vectors_factor_g1.rs` replays the 325 TypeScript vectors byte for byte; the WebAssembly harness replays them as kind 6.
- **Suite:** `npm run test:rust-core` passes: format, clippy (64- and 32-bit digits, both WebAssembly targets), the tests at both digit sizes, and both WebAssembly builds; each replays all six vector files, `factor-g1.tsv` with 325 vectors.
- **Other checks:** `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.
