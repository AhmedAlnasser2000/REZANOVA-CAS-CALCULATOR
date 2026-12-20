# Solver-first results and Graphing — 2026-12-20

## Attribution

- primary_agent: codex
- primary_agent_model: gpt-6
- primary_agent_family: sol
- recorded_by_agent: codex
- recorded_by_agent_model: gpt-6
- recorded_by_agent_family: sol
- verified_by_agent: codex
- verified_by_agent_model: gpt-6
- verified_by_agent_family: sol
- attribution_basis: live

## Focused evidence (ui)

- Vite production build, incremental TypeScript, changed-file ESLint and Stylelint, file-size validator and diff hygiene passed. Equation and Integration UI 56 tests, runtime 12, Graphing UI 31, Graphing queue/results/OOE 16. Guide routing, content, search, controls and Explain scans passed.
- Playwright Chromium 11 Equation/Integration and 4 graph checks passed. Reviewed the retained six-row diode formula with the positive assumptions and no-solution case (real solver, simulated post-preview memory stop), Integration conditions and forced rejection with Export disabled, both pickers at 2320×809, forced refinement failure, and the 3D wave. Captures in .task_tmp/solver-first/.
- Chromium and WebKit locally and Chromium on rezanova-cas.com at 2554×1250 reported Ready on z³+sin z, f(z)=z²+1, z³, sin x, circle, disk, z=x²+y², polar rose, parametric circle and 1/z. Inspected the public images. Both direct typing and MathLive insertion worked with Equation and Guide open. The cause in the original browser session remains unknown. No natural heap exhaustion test.
