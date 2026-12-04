# Verification summary — W0A-9 BIGINT4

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

1. `1b36f4ed` The specification, for the Graphing session's review.

## Checks (2026-12-04, Rust 1.100.1)

| Check | Result |
| --- | --- |
| Policy tests and policy (no outside crates) | pass |
| `cargo fmt --all --check` | pass |
| clippy `-D warnings`: 64-bit, 32-bit, wasm32, wasm32 SIMD | pass |
| `cargo test -p rezanova-bigint -p rezanova-bigint-check`, 64-bit and 32-bit digits | 97 passed, 5 ignored (large sizes, run optimized below) |
| Fast tiers optimized, ignored sizes included, 64-bit and 32-bit | pass |
| WebAssembly (plain) against JavaScript BigInt | 211,728 checks pass |
| WebAssembly (SIMD) against JavaScript BigInt | 212,033 checks pass |
| Mutation checks (ties to even, crossing Lehmer step, Nearest refusal) | all three caught |
| `test:memory-protocol`, `test:codex-agent-workflow` | pass |

## Not run

- The workspace's Equation, Input and Integration suites: their code and the integer paths they call are unchanged.
- The slow Integration lanes (the owner's rule). CI runs `test:rust-core` in full.
