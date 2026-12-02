# Verification summary — W0A-1 BIGINT1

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

## Checks

- `npm run test:rust-core`: passes in about 6 s.
  - policy tests (5/5) and the policy;
  - `cargo fmt --check`;
  - clippy `-D warnings` for 64-bit digits, 32-bit digits and wasm32;
  - native tests for both digit sizes: 5 unit, 8 arithmetic, 8 number theory, 9 pitfalls, 6 text/float/cost, 2 check-crate;
  - the WebAssembly release build (82 KB check module);
  - 145,791 checks against JavaScript BigInt, all passing.
- Pitfall evidence: test-only counters prove that Knuth's add-back and the q̂ = B − 1 branch ran on crafted inputs.
- Mutation checks:
  - disabling a 3/2 correction fails `three_by_two_matches_long_division`;
  - rounding float ties away from zero fails the harness on 9007199254740993.
- Gates:
  - `npm run test:file-sizes` (11/11 tests, Rust files included);
  - `test:ci-gate-alignment`;
  - the memory validator.
- No Integration test files were run.
