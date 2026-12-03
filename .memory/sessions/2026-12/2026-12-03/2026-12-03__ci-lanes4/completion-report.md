# Completion report: CI-LANES4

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
- Gate label: backend (test setup and CI only; no kernel code)
- Plan: approved by the owner on 2026-12-03 (plan file in the session; summarized here)

## Outcome

- **The problems:**
  - **Slow pull requests:** every pull request waited for the slow Integration lane. Its shard 1 took 48 minutes (run 47163805335) and was killed once at its 60-minute cap (run 47097268577, exit 124). Shard 2 took 30 minutes.
  - **Two reasons:** three slow-cases files take 39.6, 19.4 and 17.7 minutes, and a shard cannot finish before its longest file. Vitest's `--shard` also splits files by count, ordered by a hash of the path, whatever they cost (`BaseSequencer.shard`, vitest 4.0.18).
  - **`main` was red after PORT1** (#60, `3fb17e07`): the kernel-isolation test allows kernel imports only in a reviewed list of New Integration adapters, and `rust-records.ts` was not on it.
- **The fix, commit 1:**
  - `rust-records.ts` joins the reviewed adapters (it is one by design, PORT1 spec §5);
  - the test moves to `src/lib/calculus/new-integration/kernel-isolation.test.ts`, so `npm test` and `ci-linux` run it on every change (about 5 s).
- **The fix, commit 2:**
  - **The slow cases:** `INTEGRATION_SLOW_TESTS` in `tools/integration-heavy-tests.mjs`. The slow lane's config excludes them; `vitest.integration-slow.config.ts` and `npm run test:unit:integration-slow` run them in the new workflow `.github/workflows/integration-slow.yml` ("Integration slow cases").
    - It runs by hand, or when a pull request changes them or their lane.
    - It is not part of the CI workflow or a required check.
  - **Four time-balanced shards:**
    - `tools/integration-heavy-shards.mjs` (`assignShards`) puts the heaviest file first into the lightest shard;
    - `vitest.integration-heavy.config.ts`'s `TimedSequencer` applies it to `--shard=i/4`;
    - the weights are each file's time on CI, in `tools/integration-heavy-durations.json` (run 47163805335), refreshed by `tools/integration-heavy-durations.mjs` from saved job logs.
  - **Releases** run the lane without the slow cases, with a 90-minute watchdog instead of 120.
  - **The alignment check** (`tools/ci-gate-alignment-core.mjs`) covers:
    - the four-shard matrix;
    - the slow list (each one existing file inside the lane, excluded by the lane's config, included by its own, named in its workflow's paths);
    - the guarded slow command;
    - no slow cases in the CI or release workflows.

    Its tests and the sharder's tests run in `npm run test:ci-gate-alignment`.
- **User decisions (2026-12-03):**
  - CI-LANES4 now, before SLOW-CASES;
  - whether the slow cases pass holds nothing up until they are fixed;
  - their schedule and their fix are decided after their results;
  - four shards;
  - releases leave the slow cases out;
  - the isolation fix is folded in as the first commit.

## Handoff

- **Report this pull request's CI:**
  - the four shards' times;
  - the "Integration slow cases" run's per-file times and results, for the owner's decision on their schedule and their fix.
- **SLOW-CASES** stays open.
