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

## CI (PR #63, merged as `45e1200b` on 2026-12-03)

- **The four shards** (run 47187724109): 10.5, 10.5, 10.6 and 15.0 minutes, all passing. Before: 48.3 and 30.5 minutes. On `main` after the merge they took 10–17 minutes.
- **"Integration slow cases"** (run 47187724475): all 3 files and 6 tests passed, side by side in 32.7 minutes:
  - `algebraic-torsion-order29`: 13.6 minutes; its one test took 815 s of its 1,200 s limit;
  - `algebraic-decision-order29`: 22.5 minutes; 1,352 s of 1,800 s;
  - `algebraic-decision-divisors`: 32.7 minutes; its slowest test ("Schultz") took 1,082 s of 1,800 s.
- **The moved isolation test** ran in `ci-linux` (7.9 s) and passed.
- **`ci-linux` failed, but not because of CI-LANES4.** It failed 8 Notebook UI tests from DEPS-SECURITY1's editor upgrade; `main` failed them the same way without CI-LANES4. NOTEBOOK-UI-TESTS1 (`9c36d2e4`) fixed them. `ci-linux` now takes about 21 minutes with DEPS-SECURITY1's desktop Rust tests, so it is the longest job.
