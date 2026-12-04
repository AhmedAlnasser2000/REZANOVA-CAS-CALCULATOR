# Completion report — TOOLCHAIN1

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

## Outcome

- TOOLCHAIN1 built, the toolchain G2 THEME1 builds on (user decisions 2026-12-04; `docs/architecture/app-shell/strip-theme-pause-roadmap.md`). It ran beside OLD-CODE-REMOVAL, holding only toolchain files.

| Piece | From | To |
| --- | --- | --- |
| TypeScript | 5.9.3 | 6.0.3 |
| typescript-eslint | 8.48 | 8.74 |
| ESLint | 9.39 | 10.16 |
| ESLint plugins (react-hooks, react-refresh, globals) | 7.0, 0.4, 16 | 7.1.1, 0.5.8, 17 |
| Vite | 7.3.1 | 8.4.1 |
| plugin-react | 5 | 6.3.1 |
| Vitest | 4.0 | 5.1.2 |
| stylelint | none | 18.2, with the recommended rules |
| Playwright | 1.58.2 | 1.65.2 |
| esbuild, lightningcss, browserslist | indirect | explicit dependencies |
| Desktop Rust | unpinned | 1.100.1 |

- **Two pairs had to move together:** typescript-eslint 8.48 refused TypeScript 6, and Vitest 4 refused Vite 8.
- **One browser target** sits in `package.json`'s `browserslist`: Vite's widely-available baseline written out (Chrome and Edge 111, Firefox 114, Safari and iOS 16.4). It feeds `build.target` and Lightning CSS, so the output keeps its meaning.
- **Chunking** moved from the deprecated `manualChunks` function to Rolldown's `codeSplitting` groups, with `includeDependenciesRecursively: false` and `strictExecutionOrder: true`.
  - Rolldown's default dependency capture had made the 430 kB Notebook editor chunk eager.
  - Without strict execution order, the built app crashed at startup (`Cannot read properties of undefined (reading 'whatItIs')`). Only the browser tests caught it; the unit and UI suites passed.
- **Existing findings recorded, not fixed:**
  - `eslint-suppressions.json` holds 48: 19 `no-useless-assignment` and 29 React-hook findings, in Integration, Notebook, Graphing, Equation and old Calculus code.
  - `stylelint-suppressions.json` holds 386: 372 selector-order, 11 duplicate selectors and 3 deprecated properties.

  Both files only shrink. G2 fixes the stylesheet findings as it converts each stylesheet.
- **The bundle report** keeps Vite 8's web-worker bundles (`isWorker`) apart from page chunks and the app-chunk budget.
- **CI** installs the pinned Rust with `rustup toolchain install` in `ci-linux` and the Linux release.

## Left for later

- **TS7:** TypeScript 7 waits for 7.1's API and typescript-eslint's support.
- **The engine probe and any target raise** come with G2 THEME1.
- **The lockfile's `devEngines`:** npm 11.19 still drops it on every rewrite; it is restored by hand and checked by `test:ci-gate-alignment`.
