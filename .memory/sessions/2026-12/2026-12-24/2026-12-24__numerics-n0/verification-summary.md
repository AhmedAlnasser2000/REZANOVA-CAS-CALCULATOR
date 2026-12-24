# Verification summary: NUMERICS N0

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: one subagent per proof tool (same session, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Specification: `docs/architecture/numerics/n0-spec.md`. Kind: `backend`.

## Part B, the empty crate (2026-12-24): built

- **Contents:** `rezanova-numerics` holds the work meter and the cost module (version 0). `rezanova-numerics-check` is test-only. Nothing loads either of them.
- **For the two new crates,** on Rust 1.100.1: format; clippy with 64-bit digits, 32-bit digits and wasm32; 11 native tests at each digit size; the plain and the SIMD WebAssembly build against 92 golden cases in Node 26.15.0. All pass.
- **Planted faults,** one at a time, each caught by the unit tests and by the golden files: a refused charge that still takes the work; a budget that refuses its last unit; memory named before work; 64 bits counted as two words; totals that wrap around.
- **The library rule** (specification §2 A): the policy check now fails if a file in `src/`, `crates/` or `src-tauri/` refers to `proofs/`. Its test was written first and failed first.
- **Repository checks:** policy, scope and gate tests (22), file sizes, license headers, CI alignment, dead code, the memory check.
- **Not run here:** the other crates' suites. The workspace file changed, so the pull request's CI runs every crate.
- **Found on the way:** one expected value in a new test was wrong (the size of 2^64 − 64 bits is 2^58 − 1 words). The code was right.

## Part A, the proof-tool trials: done (2026-12-24)

Results, the session's own checks and the corrections: `proof-tool-trials.md`. The owner allowed `cache.mathlib.org`, and Mathlib's ready-built files came in 37 seconds.

## Part C: waits for the owner's choice of tool
