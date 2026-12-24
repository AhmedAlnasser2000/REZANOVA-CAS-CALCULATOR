# Verification summary — CORE-BENCH1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Gate (backend), in progress

| Check | Result |
|---|---|
| Policy, scope, gate and benchmark rule tests (28) | pass |
| Rust core policy | pass: 13 crates, our own code only |
| `rezanova-bench` tests, 64-bit digits, optimized and unoptimized (4 s) | pass |
| The same answers with 32-bit digits | pass for all 13 cases |
| The nine CAD and Gröbner answers against SPIKE1's own crate | equal |
| The two resultants, by Euclid's algorithm modulo three primes in Python | equal |
| The square-free split and the rebuilt integer | multiply back and rebuild to their inputs (unit tests) |
| `--scan`: 650 problems once in Chromium 159 | 20 over 5 s, listed in `benchmarks/core/problems.json` |
| `--same`: the build against itself | running |
| `npm run test:rust-core`, file sizes, dead code | not run yet |
