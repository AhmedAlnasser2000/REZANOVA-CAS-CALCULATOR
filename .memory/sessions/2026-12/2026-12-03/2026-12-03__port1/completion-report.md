# Completion report: PORT1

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
- Gate labels: G0–G5 backend
- Plan: `docs/architecture/calculus/integration-port1-spec.md` (approved 2026-12-03)

## Gates

- **G0, scope by execution: done (2026-12-03).** See [g0-scope.md](g0-scope.md).
  - The rational path executes 49 of the 85 closure files (4,188 code lines), plus the classification part of exponential normalization.
  - Univariate factorization over Q is added for G4, and 29 files are deferred to later slices.
  - 3 corpus cases stop at the TypeScript kernel's 2,048-bit cap.
- **G1, the foundation: done and committed (`8f8a6704`).** See [g1-foundation.md](g1-foundation.md). 273 vectors match the TypeScript kernel byte for byte; Rust is 42× faster natively.
- **CI gate (CI-LANES3): delivered as its own pull request (#50),** by the owner's decision. It fixes the slow lane's missing output folder and low per-test limits; the raised limits are a stopgap (SLOW-CASES). Dossier `2026-12-03__ci-lanes3`.
- **G2, the rational decision: done and committed (owner's OK, 2026-12-03).** See [g2-decision.md](g2-decision.md). 119 corpus vectors match byte for byte; Rust is 111× faster natively on normalization and candidate.
- **G3, the verifier and Rust's proof format: done and committed (owner's OK, 2026-12-03).** See [g3-verifier.md](g3-verifier.md). Every corpus answer certifies and replays; tampering is rejected. Verification is 75× faster natively, saved proofs 230× smaller, and the three TypeScript cap cases now verify.
- **G4, the readability algebra: done and committed (owner's OK, 2026-12-03).** See [g4-readable.md](g4-readable.md). On the corpus, 85 of 114 answers have fully familiar forms and 145 of 293 conditions are proved always true, all checked by differentiation.
- **G5, the boundary, the referee harness and parity: done (2026-12-03), reported before the commit.** See [g5-parity.md](g5-parity.md).
  - The contract and the boundary crate `rezanova-integration-wasm` (the owner's "real boundary now").
  - On the 178-case corpus, 175 records are identical to TypeScript's and 3 are better; there are no mismatches. The results are identical natively and in both WebAssembly builds.
  - All 169 TypeScript answers round-trip from their records into today's schema-7 document.
  - Plain WebAssembly is 50× faster than TypeScript overall; the budgets keep TypeScript's stop times.

## Exit criteria (spec §6)

1. G0's scope list is recorded and the roadmap's PORT rows are updated: done in G0.
2. Every G1–G3 module passes its laws, edge cases and resource stops at both digit sizes and in WebAssembly: the crate's tests pass at both digit sizes, and the G1 and G2 vectors replay inside both WebAssembly builds (G3's verifier runs inside every WebAssembly answer).
3. G4's readable forms pass the derivative check on the corpus: all 172 answers (`tests/readable.rs`).
4. Parity: every corpus case gives a byte-identical record natively and in both WebAssembly builds, or a better one where TypeScript stops; stops are never worse.
5. Budgets re-measured and timings recorded: `g5-parity.md`.
6. The memory records are complete; then one pull request, after the owner's separate OK.

## Status

PORT1 is complete at parity once G5 is committed. The app switch-over of rational answers waits for the loader (W0C-1).
