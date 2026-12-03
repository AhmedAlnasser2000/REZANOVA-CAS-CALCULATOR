# Verification summary: CI-LANES4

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

## Checks (local, 2026-12-03)

- **The isolation fix:**
  - unchanged `main` fails the test exactly as CI did (7 imports from `rust-records.ts`);
  - with the fix it passes;
  - in its new place it runs in the regular lane (New Integration's tests: 99 passed, 1 skipped).
- **The sharder through Vitest's own API** (`createVitest` with the lane's config and `--shard=i/4`):
  - all 216 lane files are covered, none twice, no slow case, and the isolation test is gone from the lane;
  - each shard is 35.5–35.6 test-minutes by the table.
- **The four shards, run for real side by side:** 54, 55, 53 and 54 files, all passing (5 skipped files, as on CI), in 300, 287, 307 and 290 s.
- **`npm run test:ci-gate-alignment`:** 28 tests pass (22 alignment, 6 sharder), and the repository is valid: 219 kernel test files, 3 of them slow cases on their own.
- **Also passing:** ESLint on every changed tool and config, and `npm run test:file-sizes`.

- **The slow cases through their own config** (`npm run test:unit:integration-slow`): all 3 files and 6 tests pass, in 16.9 minutes on this machine, side by side:
  - `algebraic-torsion-order29`: 6.7 minutes;
  - `algebraic-decision-order29`: 12.0 minutes;
  - `algebraic-decision-divisors`: 16.9 minutes.

  On CI they took 17.7, 19.4 and 39.6 minutes.

## Pending

- This pull request's CI: the four shards' times, and the "Integration slow cases" run.
