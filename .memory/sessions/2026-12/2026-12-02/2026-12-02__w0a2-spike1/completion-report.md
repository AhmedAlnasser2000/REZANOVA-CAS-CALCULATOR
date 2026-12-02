# Completion report — W0A-2 SPIKE1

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

## Outcome

- **PR #40 (W0A-1)** was squash-merged by the user. The branch continues with merge commit `e255ef5f`.
- **`crates/rezanova-equation`** is new. It holds faithful ports of the TypeScript modules the three kernels use:
  - execution, integer, rational, poly, division, modular and finite_field;
  - gcd, hensel and factor;
  - recursive, real_roots, sign and groebner.

  It has the same algorithms, primes, seeded generator and tie-breaking as TypeScript, and is metered through `Ctx`.
- **`crates/rezanova-spike`** is new and not shipped: its own JSON reader, kernel runners, raw WebAssembly exports, a counting allocator, `spike-native`, and operation loops for the size breakdown.
- **Cases and expected outputs:** `benchmarks/spike1/cases.json` and `expected.json`, both deterministic.
- **Tools:** `tools/spike1/` holds the case generator, the expected outputs, the build, the Node and Chromium runners, the bench page with its worker, the shared protocol and checkpoint, the report generator, the op bench and the WebAssembly parity check.
- **Results:** results-node, results-chromium, results-native and results-ops.
- **Docs:** the spec, the report and the local-run handoff.
- **Records:** `test:rust-core` extended; the policy allowlist covers `rezanova-spike`; roadmap, AGENTS and memory updated.
- **Checkpoint: paused.** The CAD kernel is 1.18× on Chromium and 1.67× on Node, against the 1.5× gate. Factorization and Gröbner pass on both.
  - **Cause:** large-integer multiplication on the exact-zero sign path.
  - **Porting inefficiency:** none found.
  - **User decision (2026-12-02):** option 2. BIGINT2 comes next, with the CAD checkpoint in its acceptance, plus W0A-6 SIGNREFINE1 planned separately. The JavaScriptCore run happens on the user's computer.
