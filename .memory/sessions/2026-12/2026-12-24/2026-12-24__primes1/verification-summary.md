# Verification summary — PRIMES1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: implementer and reviewer subagents of this session on claude-sonnet-5-6, claude-opus-5-5 and claude-fable-5-2 (claude)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live
- commit_hash: P0 `0387ce18`; P1 is the commit that adds this file (`commit-log.md`)

## Scope

The scoped Rust-core checks for a new shared crate that nothing depends on yet (AGENTS.md, workspace-scoped verification), run under Node 26 on 2026-12-24. The full `npm run test:rust-core` suite runs in the pull request's CI.

## Results on the final code (reviewed tip `0df55629`, identical crate trees in the P1 commit)

| Check | Result |
| --- | --- |
| `cargo test -p rezanova-primes -p rezanova-primes-check`, 64-bit digits | all pass: lib 97 (2 ignored), budget 2, certificates 14, check_exponent 2, word_factor 7 (2 ignored), word_prime 10, golden 3 |
| the same with `--features rezanova-bigint/limb32` | all pass |
| `cargo test --release -p rezanova-primes -- --include-ignored`, both digit sizes | all pass, including `frozen_full` (all 23,527 frozen rows, `UNSPLIT` empty) |
| clippy `-D warnings`: native, limb32, wasm32 (and `--features bench`) | no warnings |
| `cargo fmt --check` | clean |
| `cargo doc --no-deps --document-private-items -p rezanova-primes` | 0 warnings |
| `tools/primes-wasm-check.mjs`, plain and SIMD builds | all 286 golden cases match on each |
| `node tools/rust-core-policy.mjs` | the policy holds (16 crates on today's main) |
| `node --test` on the gate, policy, scope and file-size tool tests | 37 pass, 0 fail |
| `node tools/validate-file-sizes.mjs` | within caps |
| `npm run test:memory-protocol` | validator and journal coverage pass |

## Reviews

Every task had a spec-and-quality review and fix rounds until clean. The whole branch had a final review on Fable 5.2: one Critical (composites listed as primes by `primes_in` in WebAssembly only, a 32-bit overflow), four Important, all fixed and re-reviewed. The latent fix the owner asked for before delivery had its own review. The P0 tree was also checked alone before its commit (17 + 2 tests on both digit sizes, clippy, fmt, 25 golden cases in WebAssembly, policy, tool tests, file sizes, records check).

## Not verified here

- The full `npm run test:rust-core` suite with every crate (the pull request's CI).
- The timings on quiet hardware: the 39.6 µs semiprime figure is a fastest-sample figure on a drifting VM (spec §6.1).
