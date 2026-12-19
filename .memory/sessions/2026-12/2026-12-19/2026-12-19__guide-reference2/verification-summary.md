# GUIDE-REFERENCE2 verification · 2026-12-19

## Attribution
- primary_agent: codex
- primary_agent_model: gpt-6-astra
- primary_agent_family: astra
- recorded_by_agent: codex
- recorded_by_agent_model: gpt-6-astra
- recorded_by_agent_family: astra
- verified_by_agent: codex
- verified_by_agent_model: gpt-6-astra
- verified_by_agent_family: astra
- attribution_basis: live

## backend
- 47 focused unit tests passed. Checked 29 examples across Equation, graph input and Integration. Audit links and source inventories checked in content.test.ts.
- Incremental TypeScript, Vite and service worker build, focused ESLint and stylelint, colours, file sizes, compartment boundaries, license headers and offline checks passed.

## ui
- 64 focused UI tests passed and four Notebook image tests skipped. 37 tests passed in the affected subset rerun.
- Chromium Guide, Notebook ribbon and Graphing suites passed across runs. Initially 39 passed and two stale locators failed. All 11 selected rechecks including both corrections passed.
- Inspected nine added answers, conditions and verification details, the complex inequality alert and its Why Real? destination. After shortening formulas, all 11 expanded input and Equation articles fit at 360px with no formula overflow or rendering errors.
- Desktop and emulated phone captures in .task_tmp/guide2/. Phone Graphing hint truncates to fit. No physical phone or native desktop test.
