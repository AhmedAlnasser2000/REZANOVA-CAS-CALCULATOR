# Verification summary — W0A-4 INPUT1 part 4b-2a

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

- **Binding cases** (`tests/binding.rs`, `tests/binding_rules.rs`, 20 tests, 99 cases): §12 groups 1 to 6 at reading level, each input its own problem; every rule fires once and stays quiet once; each dump pinned and every fix and switch applied and re-bound.
- **Corpus:** all 1,486 readable rows bind; 1,256 clean; 24 blocked (14 pending for 4b-2b, all `\text{…}` output rows; 8 unknown operators; 1 `\ln_{3}`; 1 `t = \sin`); rule counts pinned.
- **Sweeps:** the generator extended with 4b-2a's notations; 2,000 rows under eight declaration sets; derivative nesting at `MAX_DEPTH` on the small stacks. Six bugs found and fixed (order dependence, sin⁻¹ without argument, a set as an index, a fix's index letter, an unread erroring subscript, `\partialu`).
- **Time** (native, optimised): a 64 KB row with 5,000 chips binds in 35 ms.
- **Mutation checks:** 11, each failing 1–2 tests (spec §12).
- **Gates:** `npm run test:rust-core`, `test:file-sizes`, `test:ci-gate-alignment`, the memory validator (Node 24).
- **Integration:** no Integration test files were run (none are touched or affected).
