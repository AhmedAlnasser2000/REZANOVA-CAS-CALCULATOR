# Verification summary — W0A-4 INPUT1 part 4b-2b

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

- **Binding cases** (`tests/binding.rs`, `tests/binding_rules.rs`, `tests/checker.rs`, 25 tests, 186 cases): §12 groups 1 to 6 and 8 at reading level; every 4b-2b rule fires once and stays quiet once (68 cases); each dump pinned and every fix and switch applied and re-bound.
- **Corpus:** all 1,486 readable rows bind; 1,226 clean; 24 blocked (14 `\text{…}` output rows, 8 unknown operators, `\ln_{3}`, `t = \sin`); nothing pending; rule counts pinned and reviewed (the app's `x<-2\;\cup\;x>2` rows, spacing commands, K and k).
- **Sweeps:** the generator extended with 4b-2b's notations; 2,000 rows under eight declaration sets, every fix applied; nine bugs found and fixed (spec §13).
- **Time** (native, optimised): two rows of every new notation bind linearly, 61 KB in 81 ms to 488 KB in 630 ms; the name checks' quadratic scan was found and fixed.
- **Mutation checks:** 20, each caught (spec §13).
- **Gates:** `npm run test:rust-core`, `test:file-sizes`, `test:ci-gate-alignment`, the memory validator (Node 24).
- **Integration:** no Integration test files were run (none are touched or affected).
