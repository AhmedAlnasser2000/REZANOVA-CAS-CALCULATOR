# SPONSOR1 — 2026-12-20 · verification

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

## Checks run

- `src/lib/support/support-link.test.ts` (5 passed): the address; the web tab; the desktop hand-off; a quiet failure; the desktop permission pinned to the two addresses. Both new tests failed before the code existed.
- `src/app/shell/WorkspaceTabs.ui.test.tsx` (11 passed): the item opens `https://www.patreon.com/REZANOVACAS` with `_blank` and `noopener,noreferrer` and closes the Menu.
- `src/lib/guide` unit tests (92 passed), including the control source scan and section names.
- Chromium on the built app: `e2e/guide7-census.spec.ts`, `e2e/security-policy.spec.ts` and `e2e/offline-app.spec.ts` (14 passed).
- The Menu seen at 1280 and 360 px wide (screenshots kept as evidence outside the repository): the item reads clearly below New Integration, and choosing it opens the page and closes the Menu.
- TypeScript (`tsc -b`), ESLint on the changed files, `npm run test:dead-code`, the clipboard capability audit.
- `cargo check --manifest-path src-tauri/Cargo.toml`: passes with the plugin, no warnings.

## Not checked here

- The desktop app opening the page for real: the WebKitGTK app was not launched here, so this is left for a check on the owner's desktop.
