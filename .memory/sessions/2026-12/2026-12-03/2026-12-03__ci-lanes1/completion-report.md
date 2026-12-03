# Completion report: CI-LANES1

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
- Gate label: backend (test setup and CI only; no kernel or app code)

## Outcome

- **The problem:** `ci-linux` was red on `main`. In run 47026611254 (`63d86e9f`), "Run unit tests" was killed by its 30-minute watchdog (exit 124). Twenty Integration test files took 60 s or more each, 4,754 of the 6,433 worker-seconds logged before the kill. Ten tests in six of them failed by exceeding a per-test timeout: the CLI's 120 s or a hard-coded 60 s.
- **The lane:** the 20 files (19 in `src/lib/symbolic-engine/integration/core/`, plus `integration-lowrisk-unlocks.test.ts`) are listed in `tools/integration-heavy-tests.mjs`.
  - `vitest.config.ts` excludes them.
  - `vitest.integration-heavy.config.ts` runs only them (four workers, 300 s per test) through `npm run test:unit:integration-heavy`.
- **CI:** a new independent `integration-heavy` job runs the lane on every pull request and push to `main` under a 60-minute watchdog (user decision 2026-12-03). The release workflow runs it after the unit tests.
- **Timeouts:** the 24 hard-coded timeouts below 300 s in those files (60 s, 120 s, 250 s) were raised to 300 s. Nothing else in the tests changed. The slowness belongs to the frozen TypeScript kernel, and the Rust port addresses it.
- **Guards:** `tools/ci-gate-alignment-core.mjs` now checks the `integration-heavy` job (present, guarded, independent of `ci-linux`), the release step, and the list (files exist, no duplicates, both configs use it). Three new test cases cover these. `tools/seam-impact-registry.mjs` lists the new config with the other Vitest configs as shared configuration.

## Handoff

- **Close the `ci-linux` open question** (2026-12-01) once this pull request's CI is green.
- **Durable memory updated:** this dossier, the 2026-12-03 journal, `.memory/decisions.md`, `.memory/open-questions.md`, and the roadmap's CI-LANES1 row.
