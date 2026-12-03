# Verification summary — W0A-4 INPUT1 part 4c-2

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

- **Seam 1** (`npm run report:input-seam1`):
  - 1,540 rows in about 2.5 s, and none unexplained;
  - the pinned report matches;
  - the decoder self-check refuses all seven corruptions.
- **Binder fix:**
  - `\sin(x)^2-5\sin(x)+\ln(b)^{2}=\sin^{-1}(y)^3` binds as (sin x)² − 5 sin x + (ln b)² = (arcsin y)³, with the reciprocal switch outside the power;
  - a declared f(t)² is (f(t))², asking nothing;
  - all `rezanova-input` tests pass, with the corpus contract digest re-pinned.
- **Mutation checks:** 8, each caught (spec §15):
  - three on the decoder;
  - three on the conversion;
  - one on the explanation;
  - the binder fix reverted (6 unexplained rows).
- **Gates:**
  - `npm run test:rust-core`;
  - ESLint and TypeScript on `tools/input-parity/`;
  - `test:file-sizes`, `test:ci-gate-alignment` and the memory validator (Node 24).
- **Integration:** no Integration test files were run (none are touched or affected).
