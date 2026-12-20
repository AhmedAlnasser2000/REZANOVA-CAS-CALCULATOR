# README1 and BENCHMARKS1 — verification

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

## 2026-12-20

- UI. Playwright Chromium against the existing local production build in the rust-ci-performance1 worktree (same tracked tree as 613476ee5). Visually inspected the open exact verification for the real quantified parabola, its graph at a = 2, both exponential integral outcomes with conditions and verification details expanded, and the unsupported sine input. Expected statuses, readable formulas and no obvious horizontal overflow at 1420 × 930. Scratch captures in .task_tmp/readme-benchmarks1/.
- Backend. Compared the report against the original Equation and Integration migration records, including the narrower timing boundaries for CI and proof replay. Checked 13 aggregate ratios against rounded times. No benchmark reruns.
- Markdown. Checked local links, heading targets, source line ranges, assets, tables and npm commands in the README and report. No application sources changed.
- Local checks passed on 20 December. Markdown validation covered 85 local references, 13 tables and 10 npm script references. All 12 README formulas parsed in KaTeX. Git diff hygiene and npm run test:memory-protocol passed.

- Pre-commit recheck at e4a8bceea on 2026-12-20. Revalidated Markdown links and ratios, file sizes, CI alignment, incremental TypeScript, Vite build with unchanged WebAssembly artifacts, worker generation, offline and policy checks and four isolated Chromium cases. Website sources and lockfile unchanged since the six checks per build mode.
