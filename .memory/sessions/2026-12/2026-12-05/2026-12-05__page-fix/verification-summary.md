# Verification summary — PAGE-FIX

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

## Checks (2026-12-05, Node 24, Rust 1.100.1)

| Check | Result |
| --- | --- |
| `tsc -b`, ESLint on the changed files, stylelint on `new-equation.css` | pass |
| `vitest run` (unit lane) | 269 files, 2,329 tests pass (2 skipped) |
| `npm run test:ui` | 46 files, 276 tests pass (4 skipped) |
| `cargo test -p rezanova-input`, `cargo fmt --all --check`, clippy (native and wasm32) | pass |
| The binder module rebuilt; `tools/input-wasm-check.mjs` | 1,540 corpus rows bind as native |
| Playwright, built app, Chromium: `new-equation.spec.ts` | 6 of 6, including the new rows/empty-list/icons test |
| Playwright, the whole suite | 172 of 176 pass. The Example-picker test is fixed and now passes. `graphing-minimum-visible` and `graphing-performance` fail on `main` too. `graphing-ptx2`'s z-map dot is intermittent on a commit whose code equals `main` (2 of 5). None of these is in CI's subset |
| Mutation checks | 8 of 8 caught (see the specification, §3) |
| Memory protocol, file sizes, colour literals | pass |
