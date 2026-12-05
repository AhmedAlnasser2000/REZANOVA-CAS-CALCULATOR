# Verification summary — W0A-6 SIGNREFINE1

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

## Checks (2026-12-05, Rust 1.100.1, Node 24)

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | pass |
| clippy `-D warnings`: workspace (64-bit), equation and spike with 32-bit digits, wasm32 plain and SIMD | pass |
| `cargo test -p rezanova-equation -p rezanova-spike`, 64-bit and 32-bit digits | pass (`tests/refine.rs` 6, `tests/ported.rs` 17, spike 9) |
| Mutation checks: no second sign check; N never squared; fallback keeps the wrong half | all three caught |
| Spike parity natively, 64-bit and 32-bit digits | 14 of 14 byte-identical to TypeScript |
| Spike WebAssembly parity, plain and SIMD | 8 of 8 |
| Rust core policy and its tests | pass |
| Spike re-measure: Node, Chromium 158, native, plus native bisection | `benchmarks/spike1/results-*-signrefine1*.json` (spec §6) |
| `test:memory-protocol`, `test:codex-agent-workflow` | pass |

## Not run

- The full `npm run test:rust-core`: its Integration steps and slow lanes are not waited on locally (the owner's rule). Every step that touches the changed crates was run directly (above), and CI runs it in full.
- TypeScript suites: TypeScript is unchanged.
