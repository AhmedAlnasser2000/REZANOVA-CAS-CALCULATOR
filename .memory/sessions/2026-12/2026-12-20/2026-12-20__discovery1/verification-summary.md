# DISCOVERY1 — verification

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

- Backend. Node 26 and locked dependencies in a temporary copy of the branch base. Vite build and service-worker generation used existing WebAssembly artifacts from the matching tracked tree. Offline plan tests, policy checks, CI alignment and focused ESLint passed. No engine rebuild.
- Website. Astro check clean. Six website tests passed on each preview and production build. Invalid launch origins and missing production configuration were rejected. Verified six sitemap URLs, language alternates and the 404 exclusion.
- UI. First Playwright attempt reused another session’s port 4173. The served worker differed. On a dedicated port (48739, reuse disabled) all four focused Chromium checks passed, covering JavaScript-disabled identification, direct crawler documents, offline policy and updates. Confirmed the link and modal on both localized homepages. All six pages fit at 375 and 1320 CSS pixels. Inspected the English desktop and Arabic phone renders. No changes to precomputed examples. Scratch evidence in .task_tmp/discovery1/.
- Verified GitHub About data with the repository API. Production site responses await deployment.

- Pre-commit recheck at e4a8bceea on 2026-12-20. Revalidated Markdown links and ratios, file sizes, CI alignment, incremental TypeScript, Vite build with unchanged WebAssembly artifacts, worker generation, offline and policy checks and four isolated Chromium cases. Website sources and lockfile unchanged since the six checks per build mode.

- 2026-12-20 (backend). PR #143 failed app identity on the longer browser title. Restored REZANOVA CAS, keeping descriptive Open Graph metadata. With main at bfbed93ff, verified 85 local README/report references, calculator JSON-LD and crawler URLs, app identity, offline plan, CI alignment, memory, file sizes and diff hygiene. No change to the website build or Guide. Remote CI still needs a new run.

- Incremental e2e TypeScript passed. The PR diff against origin/main passes whitespace checks. The extra trailing blank line in src/lib/guide/content.test.ts compared with the old PR head is unchanged from main.
