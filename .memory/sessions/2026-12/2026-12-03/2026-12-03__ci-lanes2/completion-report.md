# Completion report: CI-LANES2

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

## Outcome

- **The problem:** after PR #47, `ci-linux` (run 47034969188) was again killed at its 30-minute watchdog (exit 124), while `integration-heavy` passed in 17 min 49 s.
  - The run reported 531 of the default lane's files before the kill, and the earlier run only 395. Each found slow kernel files the other had not reached: for example `algebraic-torsion-wire` (478 s), `construction-height-transcendental` (452 s) and `algebraic-geometric-replay` (361 s), plus timing measurements.
  - One test failed outright, unseen until now: an old-engine test expecting `e^{` since `a36c555b` (2026-10-06) changed the output to `\exp`.
- **The slow lane holds the whole kernel** (user decision): `tools/integration-heavy-tests.mjs` lists the pattern `src/lib/symbolic-engine/integration/core/**/*.test.ts` (220 files).
  - The `integration-heavy` CI job runs it as two parallel shards (`--shard=1/2`, `2/2`) under a 60-minute watchdog each. The release workflow runs it unsharded under 120 minutes.
  - 48 more hard-coded timeouts below 300 s in kernel tests were raised to 300 s; nothing else in those tests changed.
- **Deleted** (user decision): the old Integration engine's 94 tests, the old Calculus library's 30 tests and its 6 browser specs.
  - The retired-test lists, the evidence entries in `src/lib/algebra/capability-readiness.ts` and the `test:calculus-limits-corpus` script no longer refer to them.
  - The old code stays until its own milestone (OLD-CODE-REMOVAL), because 63 imports from the app shell, the old Calculus worker and shared modules still reach it.
- **Guards:** `tools/ci-gate-alignment-core.mjs` accepts patterns (each must match test files) and checks the two-shard matrix and the release command.
- **PORT-DESIGN1's text** now says the old engine's tests are deleted and the whole kernel runs in the slow lane.

## Handoff

- **Close the `ci-linux` open question** once this pull request's CI is green.
- **OLD-CODE-REMOVAL** is planned and needs its own plan and the user's approval.
