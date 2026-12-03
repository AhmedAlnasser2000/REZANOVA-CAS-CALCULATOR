# Verification summary: PORT1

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
- Repository baseline: `b3e75a0d`

## G0

- **The corpus run:** `NODE_V8_COVERAGE=… node_modules/.bin/vite-node coverage-run.ts` (outside git) ran 55 cases in about 2 minutes 22 seconds.
  - 52 were solved, verified, exported and replayed.
  - 3 stopped at the TypeScript kernel's 2,048-bit integer cap (`integer-product-bits`) during verification.
- **Coverage reading:** functions with a positive count in kernel files, mapped to the PORT-DESIGN1 inventory's slices: 57 kernel files executed, 49 of them in PORT1's closure.
- **Results:** recorded in [g0-scope.md](g0-scope.md), with the executed functions per file.
