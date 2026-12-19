# GUIDE-REFERENCE1 verification · 2026-12-19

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
- 40 focused tests passed in src/lib/guide and the Equation panel model. Input rule IDs and titles match the 78 WebAssembly entries. Equation and Integration use Rust for example checks. Graph examples passed row classification and real browser inspection.
- Native TypeScript incremental build, Vite build, service worker, focused ESLint and stylelint, file sizes, license headers, offline app, colour literals, compartment boundaries and diff hygiene passed.
- Chromium development build, 20 examples, 12 mixed queries repeated 50 times after warmup. Median 0.6 ms and p95 0.7 ms for search alone before the final expandable message lists. No Rust comparison or device benchmark.

## ui
- 77 focused UI checks across seven files, including all 17 Equation page checks after separating the message from the link. The AppMain tab tests pass but log a caught MathEditor focus setter error under jsdom. Real Chromium editing and launches worked.
- 7 Chromium tests passed on the built preview. Checked navigation and message lookup, preserved Equation and Integration drafts, phone restart and reset, offline slider graph, refused Integration recovery and Equation exclusions.
- Playwright evidence in ignored .task_tmp/guide/ includes visual.log, extra.log, browser.log, answer cards, conditions, verification, refusal and graph captures. Inspected 9 Equation, 4 Integration and 7 graph launches. Opened all 28 articles at 360 px without horizontal overflow. No physical phone, Safari or native desktop run. No full suites.
- Before the local checkpoint, opened the production preview in a visible Chromium window and confirmed the contextual Guide link reached the New Equation article.
