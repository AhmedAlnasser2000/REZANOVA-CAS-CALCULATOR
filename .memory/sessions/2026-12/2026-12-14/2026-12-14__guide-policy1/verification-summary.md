# GUIDE-POLICY1 verification · 2026-12-14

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

## ui · pass
- Playwright Chromium on the existing local app at localhost:1420, main 4c1549953. Open New Graph, enter y=x^2+ax+1 and choose Create slider for a. Real 2D SVG view reached Ready with five distinct paths. Inspected the plots, axes, expression, slider and values with no clipping. At 0 the curve stays above the axis, at 2 and −2 it touches at x = −1 and 1 respectively, and at 3 and −3 it crosses twice. Screenshots in .task_tmp/guide-policy1/.
- The plots illustrate the strict boundary. Completing the square gives minimum 1 − a²/4. The preceding Equation check showed the verified open interval (−2, 2). GuideWorkspace.tsx supports copying a worked example and internal navigation. It has no direct Graphing launch. No Graphing or Guide feature was added.

## backend · pass
- npm run test:memory-protocol and git diff --check passed.
- Policy and records only. No runtime suites needed.
