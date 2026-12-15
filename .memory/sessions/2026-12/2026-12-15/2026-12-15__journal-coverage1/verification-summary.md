# JOURNAL-COVERAGE1 verification summary

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live
- commit_hash: recorded in the pull request (a commit cannot hold its own hash)

## Scope
- The new check, its test, the memory-protocol script, AGENTS.md, `.memory/PROTOCOL.md` and the records.

## Commands
- `node --test tools/validate-journal-coverage.test.mjs`: 10 of 10, with a stand-in for git (no temporary repositories, so no commits signed or unsigned).
- The check on real branches:
  - PORT4's `claude/port4-g2` against `main` just before #103's merge: 2026-12-09, 12-10 and 12-11 reported (G2a to G7 had no entries);
  - `claude/port4-g11` against `main` just before #111's merge: 2026-12-12 and 12-13 reported;
  - `claude/port4-g14` at `e4b3f27f`, before the journal fill: 2026-12-13, 12-14 and 12-15 reported; at its head, after the fill: passed;
  - this branch: passed.
- Once on the final change: the 17 static gates of `tools/ci-gate-alignment-core.mjs` (`test:memory-protocol` with 35 tests and the new check, `test:codex-agent-workflow`, `test:ci-gate-alignment`, `test:license-headers`, `test:file-sizes` and the rest) passed; eslint on the two new files and `git diff --check` clean. The heavier CI gates (desktop Rust, browser canaries, the Equation engine, the Tauri build, the unit suite) are untouched by this change and run in CI.
- After the commit, the check on this branch: 2026-12-15 with its entry, passed.
