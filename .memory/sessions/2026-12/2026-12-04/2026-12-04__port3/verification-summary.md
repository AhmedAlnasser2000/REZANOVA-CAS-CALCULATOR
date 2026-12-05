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

## G1b

- **Unit tests:** 92 in the crate's library, 33 of them in G1's modules (series, Lecerf's bivariate and multivariate recombinations and verifiers, the line reduction, the certified univariate factorization with Zassenhaus and the knapsack lattice, integral LLL, the order replay and `verify_factored`), including tampered lifts, wrong factor counts, coarser claims, (x + y + z)^4 + 1 and the Swinnerton-Dyer octic with eight linear factors (12 modular factors).
- **Parity:** `tests/vectors_factor_g1.rs` replays 453 vectors byte for byte: the 325 of G1a, 113 factor orders (every polynomial PORT3's kernel tests factor, captured by a reverted hook; seeded products; stress cases) and 15 products where TypeScript stops, which Rust factors with a certificate that verifies. TypeScript's heavy cases ran under the owner's 3-minute ceiling; none reached it.
- **Timings (release, best of 5):** PORT3's 97 calls 83.2 ms in TypeScript, 4.8 ms in Rust (17×); 75 one-variable products 19×; 14 three-variable products 2.8× (each 1.5× to 6×); the 15 TypeScript stops take Rust 359 ms in all.
- **Stress timings:** the 5 stress cases take 97.5 ms in TypeScript and 13.3 ms in Rust (7.3×); (x + y + z)^4 + 1 is certified from the line alone (0.11 ms against 10.1 ms).
- **Suite:** `npm run test:rust-core` passes: format, clippy at both digit sizes and both WebAssembly targets, the tests at both digit sizes, and both WebAssembly builds, each replaying `factor-g1.tsv`'s 453 vectors. `npm run test:file-sizes`, `npm run test:memory-protocol` and `npx tsc -b` pass.
