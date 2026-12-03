# Verification summary: PORT2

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

## G0

- **The run:** `.task_tmp/2026-12-04__port2/coverage-run.ts` (outside git) ran all 89 corpus cases through `executeIntegration` (solve, verify, export) and replayed the 79 saved artifacts. The outcomes match the TypeScript service's documents: `exponential-antiderivative`, `non-elementary` (both obstructions), `rational-antiderivative`, and the "Unsupported structure" and "Invalid input" errors.
- **The scope:** `coverage-read.mjs` compared the executed functions with the 84-file closure from PORT-DESIGN1's inventory, PORT1's ported and deferred files, and PORT3 and PORT4. The counts add up:
  - 46 of the closure's files run, 8 of them already in Rust;
  - 38 do not run;
  - 3 of PORT1's deferred files run;
  - no file from PORT3 or PORT4 runs.
- **Imports into the files that never run** were checked one by one. Each serves another class. The RDE's `resonance` branch is shown unreachable for k·a′(x) (see [g0-scope.md](g0-scope.md)).
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.
