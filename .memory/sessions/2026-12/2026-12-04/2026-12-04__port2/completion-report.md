# Completion report: PORT2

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
- Plan: `docs/architecture/calculus/integration-port2-spec.md` (approved 2026-12-04)

## Gates

- **G0, scope by execution: done (2026-12-04).** See [g0-scope.md](g0-scope.md).
  - 89 exponential cases ran through New Integration's service: 51 antiderivatives, 29 non-elementarity proofs, 3 rational, 5 unsupported and 1 invalid. All 79 artifacts replay.
  - **The scope to port:** 30 kernel files (2,016 code lines), plus the exponential branches of files PORT1 ported.
  - **Moved to PORT3:** 38 never-run files (3,513 code lines): the recursive RDE, limited integration and the logarithmic decision.
  - **Not ported:** TypeScript's 11 saved-format files.
- **G1, the exponential field and normalization:** next.
- **G2–G5:** not started.
