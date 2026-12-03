# Verification summary: CI-LANES1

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
- Repository baseline: `63d86e9f`

## Evidence

- **Diagnosis:** `gh run view 47026611254 --log-failed`. Exit 124 at the 30-minute watchdog; per-file and per-test durations read from the log; ten failed tests, all at or above their timeouts.
- **`npm run test:ci-gate-alignment`:** 19 of 19 tests pass, and the validator reports "19 static gates plus workspace canaries; 20 slow Integration test files in their own lane".
- **The split** (`vitest list --filesOnly`): the default config selects 641 files, none of the 20; `vitest.integration-heavy.config.ts` selects exactly the 20.
- **The test edits:** all 24 changed lines in the test files are identical apart from the timeout number (checked by script).
- **`eslint`** on both Vitest configs and the touched test files: clean.
- **`npm run test:seam-impact-selector`:** 24 of 24 tests pass after the registry gained the new config.

## Not run locally

- **The slow lane itself** (about 20 minutes of four workers) and the full unit suite. Under AGENTS.md's resource policy, the pull request's CI run is the evidence: `ci-linux` and `integration-heavy`.
