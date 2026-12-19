# GUIDE-REFERENCE3 verification · 2026-12-19

## Attribution
- primary_agent: codex
- primary_agent_model: gpt-6.1-sol
- primary_agent_family: sol
- recorded_by_agent: codex
- recorded_by_agent_model: gpt-6.1-sol
- recorded_by_agent_family: sol
- verified_by_agent: codex
- verified_by_agent_model: gpt-6.1-sol
- verified_by_agent_family: sol
- attribution_basis: live

## backend
- 57 unit tests passed across the five src/lib/guide test files, including all 38 example inputs, owning Rust Equation and Integration checks, graph classification, source-to-article reachability and real-graph sampling. Real graph examples sampled to complete with no stop reasons.
- Seven Guide/runtime UI tests passed. Incremental TypeScript, focused ESLint, Vite/service-worker build, file sizes and diff hygiene passed. Memory validation and license headers passed. License validation required an escalated retry because its Git subprocess was blocked by the sandbox.
- Final prose-only corrections rechecked with the seven content tests. No other workspace suites required.

## ui
- Sixteen unique Chromium scenarios passed across focused runs. These comprise nine existing Guide tests, the existing Integration staged-output test and six new GUIDE-REFERENCE3 tests.
- First run had 11 passes and four locator failures. Existing tests needed example IDs after more examples were added. New tests needed the branch editor opened and a direct page-status selector. Four selected rechecks passed.
- Strengthened complex screenshots to await actual map and analysis output. The Graphing example test passed again with complete map components and two exact-proved complex findings visible.
- Corrected the phone formula selector to inspect real guide-math elements. Shortened two long formulas, then all ten expanded articles passed at 360px without formula overflow or KaTeX errors.
- Touch-phone check uses hasTouch and isMobile. Its first attempt expected a help line that the phone CSS hides. Rechecked its visible footer gesture hint, Top view, expression drawer and slider successfully.
- Visually inspected new answer cards, conditions, original exclusions, check details, compact/full root sums, points, included/excluded region boundaries, jump endpoints, complex components and evidence, real 3D controls, the file mismatch and phone layouts. Integration checking/withdrawal states were exercised with the existing controlled worker-delivery harness.
- Physical phone and packaged native application were not tested. Existing Graphing kernel/renderer capabilities were not extended. The Complex pane’s Riemann-surface 3D button remains a placeholder.

## Evidence locations
- Unit and UI logs in .task_tmp/guide3/unit-final.log and ui.log.
- Browser evidence in browser/, recheck/, graphs-final/, phone-complete/ and touch-recheck/. Earlier failed captures remain diagnostic records.
- New e2e/guide-reference3.spec.ts reproduces example launches, conditions, file mismatch/recovery, surface controls and responsive reading checks. e2e/guide-page.spec.ts preserves the original isolation and offline assertions with explicit example selectors.
