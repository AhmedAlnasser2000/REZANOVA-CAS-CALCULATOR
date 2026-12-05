# Verification summary — TIDY1 (with CANONICAL-RESULT-RETIREMENT1)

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

## Checks for TIDY1 (2026-12-05, Node 24)

| Check | Result |
| --- | --- |
| Equation, display, golden and contract suites after steps 1–4 | 97 files, 1,237 tests pass |
| Printer, layout, service and parameters tests after the corpus corrections | 204 tests pass |
| Corpus before/after, 3,080 runs a side (`tidy1-corpus-diff.md`) | 0 outcome kinds changed; 183 texts changed, each read; `-(-` 30 → 0; no "Otherwise" beside a root definition |
| Playwright, Chromium, built app at `2216bcab`: `new-equation.spec.ts` declaration rows (the diode) | pass: "If I > -I_s:" and "Otherwise:" copied and shown |
| Mutation checks: a factor of unknown sign dropped; a flip without a proven sign; isolation by a negative coefficient not flipping; "Otherwise" without the complement check or the one-condition guard; the verifier's equivalence always true | all caught |

## Not run

- Integration's slow lanes, Notebook suites and crusher cases (the owner's rules).
