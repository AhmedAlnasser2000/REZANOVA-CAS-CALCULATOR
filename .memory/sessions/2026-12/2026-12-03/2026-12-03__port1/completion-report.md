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
- **G1, the foundation: done and committed (`80f03dfd`).** See [g1-foundation.md](g1-foundation.md). 273 vectors match the TypeScript kernel byte for byte; Rust is 42× faster natively.
- **CI gate (CI-LANES3): delivered as its own pull request (#50),** by the owner's decision. It fixes the slow lane's missing output folder and low per-test limits; the raised limits are a stopgap (SLOW-CASES). Dossier `2026-12-03__ci-lanes3`.
- **G2, the rational decision: done and committed (owner's OK, 2026-12-03).** See [g2-decision.md](g2-decision.md). 119 corpus vectors match byte for byte; Rust is 111× faster natively on normalization and candidate.
- **G3, the verifier and Rust's proof format: done and committed (owner's OK, 2026-12-03).** See [g3-verifier.md](g3-verifier.md). Every corpus answer certifies and replays; tampering is rejected. Verification is 75× faster natively, saved proofs 230× smaller, and the three TypeScript cap cases now verify.
- **G4, the readability algebra: done and committed (owner's OK, 2026-12-03).** See [g4-readable.md](g4-readable.md). On the corpus, 85 of 114 answers have fully familiar forms and 145 of 293 conditions are proved always true, all checked by differentiation.
- **G5:** not started.
