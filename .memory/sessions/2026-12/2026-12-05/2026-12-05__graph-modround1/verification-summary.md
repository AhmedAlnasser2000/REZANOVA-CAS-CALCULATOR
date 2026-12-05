# Verification summary — GRAPH-MODROUND1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## Gate (`backend`): the two rules in the evaluators and the GPU program

| Check | Result |
| --- | --- |
| New tests, `src/lib/graphing/evaluator/remainder.test.ts` | 14 pass. They failed before the change (module missing). |
| Exact referee | The tests compare against big-integer fractions: the floored remainder is the nearest double to the exact value on 4,000 generated pairs; `floorQuotient` equals the exact floor on 24,000 generated pairs, more than 1,000 of them quotients that are not whole but round to a whole number; the interval `mod` contains the exact value at points of 3,000 generated boxes. |
| Mutation checks (7 planted wrong rules, one at a time) | each makes the tests fail: truncated remainder (3 fail), halves upward (4), floor of the rounded quotient (2), wrong side for one sign (1), no clamp to the divisor's range (1), wrap bound with the wrong sign (5), interval round upward (2) |
| `npm run test:graph-sampling` (evaluator and sampling, with the boundary ratchet) | 18 files, 146 tests pass |
| `npm run test:graph-gpu` | 6 files, 60 tests pass |
| Graphing scene, headless and proof-finder tests (`vitest run src/lib/graphing/ptx src/lib/graphing/scene src/lib/graphing/headless`) | 6 files, 54 tests pass |
| `npx tsc -b --pretty false` | exit 0 |
| `npx eslint` on the eight changed files | clean |
| `node tools/validate-file-sizes.mjs` | within caps |
| `npx playwright test e2e/graphing-gpu-parity.spec.ts --project=chromium` (the browser's WebGL2 driver against the float32 reference; a `round` and negative-divisor `mod` program added) | 1 pass |
| `npm run test:memory-protocol`, `git diff --check` | pass, clean |

## Visual check (Playwright, the built app from this branch, Chromium)

Throwaway spec and screenshots under `.task_tmp/graph-modround1/visual/` (outside git), on its own port so no other session's server was reused.

- `y = x mod 3`: a sawtooth between 0 and 3 across the whole view, negative x included; open ends at the top.
- `y = x mod (-3)`: between −3 and 0; open ends at the bottom.
- `y = round(x)`: a staircase with steps at the half-integers.
- Typing `mod(x,3)` on the keyboard: the field holds `\bmod\left(x,3\right)` and the row says "Keep typing to finish the expression"; nothing is plotted. `\operatorname{mod}\left(x,3\right)`: "not supported by the current real-function plotter". Both are as before this gate.

## Not run, and why

No full unit, UI or canary suite: the change is confined to Graphing's evaluators and GPU program, and the affected Graphing groups were run. No Integration or Equation test was run.
