# OFFLINE1 commit log

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

## Commits (branch `claude/offline1`, from `main` at `81b9a271`)

1. 1/n: the specification (`docs/architecture/app-shell/offline1-spec.md`, decisions 1–9), the roadmap's "Next" (OFFLINE1 before W3), AGENTS.md (the MathLive freeze's phone exception, the web icons as platform icons from the R), the phone probe (`phone-probe.md`).
2. 2/n: the R logo as every app icon. `tools/app-icons.mjs` renders the six web icons (`public/icons/`, `--check` compares a fresh render) from `website/source-assets/logo-transparent.png`; filled icons sit on `#10191a`. `public/manifest.webmanifest`; `index.html` links the icons, manifest and theme colour (`public/vite.svg` removed); `src-tauri/icons` regenerated with `tauri icon` (same file set as before); `test:app-identity` checks the manifest.
3. 3/n: the service worker. `tools/service-worker-plan.mjs` (pure: the file plan, the version hash, the SIMD probe, the template fill), `tools/service-worker.template.js`, `tools/build-service-worker.mjs` (runs after `vite build` in `npm run build`, so Cloudflare, CI and release builds all get it), `test:offline-app` in `test:gate`, CI and release (gate alignment updated). First real build: version `ec476a743c969039`, 134 common files plus one engine build, 17.4 MB cached per browser (SIMD) or 17.5 MB (plain); rebuilding the same tree gave the same version. Not in this commit: `test:bundle-size` fails on the committed tree before this gate (eager JS 2377.60 kB over the 2148.44 kB budget; this gate's page side adds 5.39 kB); the check is not in CI.
4. 4/n: the page side. `src/lib/pwa/offline-app.ts` (registration after load with `updateViaCache: 'none'`; install state from `beforeinstallprompt`, standalone and Safari; `navigator.storage.persist()` only when installed; the update notice's state, and a reload only after Reload is clicked), `useOfflineApp`; started from `src/main.tsx` in production builds only, and never inside Tauri. Menu → Install as app (`WorkspaceTabs.tsx`, the browser's prompt or `InstallStepsDialog` with Safari's steps); the update notice (`OfflineUpdateNotice`, under the tab strip); Settings → General → Offline (`OfflineStatusPanel`: ready offline, the cached version, whether data is protected; the desktop app always offline). Strings in the English catalog; styles in `src/styles/app/offline.css` (theme tokens only). Tests: 14 unit (`offline-app.test.ts`), 8 UI (`OfflineApp.ui.test.tsx`), with a shared fake browser (`offline-app.test-support.ts`); `test:affected` 26 files, 197 tests passed. On the production preview: the worker controlled the page after 2.3 s, cache 136 entries, 17.4 MB.
5. 5/n: the phone pass (spec decisions 10–12, §6–7). Found by measuring every workspace at 360, 375 × 812 and 412 px in Chromium (the audit script and screenshots stayed in the session scratchpad); fixed: the tab strip never widens the page, its + and Menu stay pinned and the open tab scrolls into view; iOS stops zooming into fields (`maximum-scale=1` on iPhone and iPad only); MathLive's keyboard opens only from its icon on phones, the menu icon is hidden, long inputs scroll; Graphing's gestures (`graph-pointer-gesture.ts`: pan, pinch, finger trace, 3D orbit) and phone layout (list above the graph, two-row toolbar, one-line status bar, touch hints); finger-sized targets on Equation, Integration, Settings, History and the Menu; Guide fits at 360 px. Measured: a 100 px drag panned 100 px, a 40→160 px pinch zoomed 4×, lifting a finger mid-pinch did not move the view, a 3D 4× pinch brought the camera 4× closer; on the Galaxy S8 and iPhone X presets a tap left the keyboard closed, the icon opened it and one swipe scrolled a long equation. Checks: 5 gesture tests, 18 offline-app tests; `test:affected` 18 files, 160 tests; `tsc -b`, ESLint, stylelint, file sizes, licence headers, colour literals. Notebook unchanged (its suites are not run in this gate).
6. 6/n: evidence and wording. `e2e/offline-app.spec.ts` (Chromium, the built app): after one visit, offline, it solves x² = 4, integrates 1/(x²+1), plots x² − 4 and opens Guide, Notebook, History and Settings ("Ready offline"); a new `sw.js` shows the notice, nothing reloads for 2 s, Reload starts the new version (asked by message). Both pass; with service workers blocked the offline test fails (`ERR_INTERNET_DISCONNECTED`), so it tests the worker. `playwright.config.ts` blocks service workers for every other spec, so no cached answer bypasses their network mocks (guide-page and new-equation specs re-run: 10 passed). Wording: README (offline after the first visit, Install as app, supported phones, Graphing by touch) and the website's launch note and known limits (`website/src/data/site.ts`; the website's install, build and 5 tests pass).
7. Fix (`37f08527`, pushed): CI's `ci-linux` failed in `test:graph-kernel-corpus` because the graph kernel corpus counts test files and commit 5 added `graph-pointer-gesture.test.ts`; `crates/rezanova-graph/tests/vectors/corpus/k1-corpus.json` re-recorded (`testFiles` 70 → 71, nothing else). main passed the same check, so the failure was this branch's.
8. The security review's fixes (spec decisions 13–15, §9), committed locally and not pushed (user):
   - **Web headers:** `public/_headers` (CSP and the other headers; `/sw.js` no-cache), checked by `test:app-identity`. The worker's plan excludes `_headers` and `_redirects`, checked by `test:offline-app`; removing the exclusion fails one test. The production build under this policy in Chromium: every workspace works, and only zod's caught probe is reported.
   - **Notebook colours:** `src/lib/notebook/document/mark-color.ts` is used by the editor adapter (both directions), the running matter (both directions and its view), the web export, the print view and the Word export. `mark-color.test.ts` has 5 tests. Removing the check from the web export, or from the editor adapter, each fails one test.
   - **Desktop:**
     - quick-xml 0.41 (the SVG checker's deprecated call replaced by the same call), plist 1.10, serde_json 1.0.157, url 2.5.9, tokio 1.53.3, anyhow, rustix, clipboard-win and pin-project-lite;
     - `cargo audit`: no vulnerabilities (chrono and pin-utils unmaintained);
     - `cargo check` clean; storage tests 23 passed.
   - **npm:**
     - the app: `npm audit fix`, development packages only, 0 findings; `devEngines` put back in the lock; `test:ci-gate-alignment` passes;
     - the website: astro 7.5.2 and sharp 0.35.6, 3 moderate findings left (css-what chain, accepted); its check, build and 5 tests pass.
   - **Workflows:** `upload-artifact` (v4.6.2) and `action-gh-release` (v2.6.2) pinned by commit.
   - **Not run yet:** the full CI set (decision 15) waits for the user's approval. The Notebook suites in it will cover the colour change.
9. TS7, TypeScript 7.1.2 (spec decision 16, §10), committed locally and not pushed (user):
   - **Install:** `@typescript/native` = `npm:typescript@7.1.2`, exact, installed with scripts off. Its publisher and tarball hashes were checked first. The lock's `devEngines` block was put back again.
   - **Build:** `build` runs `node node_modules/@typescript/native/bin/tsc -b`; type-checking takes 2.6 s against 21.9 s.
   - **Ported to TypeScript 7's API through `tools/typescript-native.mjs`**, each with identical outputs:
     - `tools/file-sizes-core.mjs`: 949 files; a deliberate break changed 317;
     - `tools/result-intent-ratchet-core.mjs`: the repository, and a copy with 589 violations;
     - `tools/printer-migration-ratchet-core.mjs`: the checker through snapshot projects and declaration handles; a copy with 662 candidates and every origin equal; a deliberate break changed 48;
     - `src/lib/new-equation/page-isolation.test.ts`: TypeScript 7's module resolver; 132 files reached, plus two stressed runs.
   - **Checks:**
     - `tsc -b` (TypeScript 7), lint, the build;
     - `test:file-sizes`, `test:result-intent`, `test:printer-migration` and the page-isolation test;
     - `test:ci-gate-alignment`, `test:license-headers`, `test:app-identity`, `test:offline-app`;
     - a lock that `npm ci` accepts.
   - **Not run yet:** the full CI set, which waits for the user's approval.

## Commits by Claude Fable 5.2 (after the user's model switch, 2026-12-19; see `handoff-2026-12-19.md`)

10. Security testing's fixes (spec §11), committed locally and not pushed (user):
    - **The colour check's hang:** `mark-color.ts` requires separators between components and caps length at 64. `mark-color.test.ts` has 6 tests; the new one refuses 200,000-character values within 500 ms.
    - **The whole-app blank:** `math-static-markup-cache.ts` catches MathLive's refusal and shows the source as escaped text (4 tests). Re-tested in the browser: the forged History entry draws as text, the app stays up, and nothing executed after 120 hovers and clicks.
    - **`SECURITY.md`** rewritten for REZANOVA CAS, with the repository's current reporting link.
    - **The handoff note** (`handoff-2026-12-19.md`).
    - **Checks:** `tsc -b` (TypeScript 7), ESLint on the changed files, both test files, the build.
    - **Not run:** the full CI set, which waits for the user's approval.
    - **Test scripts** stayed in the session scratchpad (`sec2/`, `phone2/`).
11. Hardening (spec decision 17, §12), committed locally and not pushed (user):
    - **Worker verifies files:** `tools/service-worker-plan.mjs` (`hashesOf`; the template refuses a file without a hash), `tools/service-worker.template.js` (`verify` before anything is stored), `tools/build-service-worker.mjs`. Tests: the plan's unit tests, and a third end-to-end test that alters one byte. Mutation: without `verify`, that test fails.
    - **Crash screen:** `src/app/shell/AppCrashBoundary.tsx` with 3 UI tests, `src/styles/app/crash.css`, the `crash` strings, mounted in `src/main.tsx`. Seen in the browser at desktop and phone sizes with a renderer made to throw; the source was restored and rebuilt.
    - **Locks:**
      - `persist-credentials: false` on all 8 checkouts;
      - `.npmrc` and `website/.npmrc` with `min-release-age=7` (TypeScript 7 excluded in the app's);
      - `.github/dependabot.yml` with npm and cargo, each waiting 7 days;
      - a weekly `dependency-audit` job.
    - **`tools/ci-gate-alignment-core.mjs`** holds the locks; its test file has 17 tests.
    - **Decisions 17–21** recorded in the spec's table and `.memory/decisions.md`.
    - **Checks:** lint, `tsc -b`, `test:ci-gate-alignment`, `test:file-sizes`, `test:license-headers`, `test:colour-literals`, `test:app-identity`, `test:offline-app`, `test:memory-protocol`, the crash-screen UI tests, the build, `e2e/offline-app.spec.ts` (3).
    - **Not run:** the full CI set, which waits for the user's approval.
12. Phone fixes and the phone keyboard (spec decisions 20–25, §13), committed locally and not pushed (user):
    - **Keyboard:** `src/lib/virtual-keyboard/phone-layout.ts` (the `123`, `f(x)` and `abc` pages, the per-workspace extras, corner marks), `phone-keyboard-tip.ts` (the first-time tip), `MathEditor.tsx` (the phone pages on focus, `phoneExtras`, Enter on phones), sizes in `src/styles/app/phone.css`. Equation and Graphing pass their tested extras.
    - **Layout:** `new-equation.css` (row, header, targets), `new-integration.css` (the Instrument look), `useRevealOnPhone.ts`, `useGraphWorkbenchLayout.tsx` and `GraphWorkspacePage.tsx` (an empty graph ready to type), `WorkspaceTabs.tsx` (the Menu icon), `renderers/svg/renderer.ts` (edge axis numbers).
    - **Tests:** `phone-layout.test.ts` (6), `MathEditor.phone.ui.test.tsx` (4), `phone-keyboard-tip.ui.test.tsx` (3), `useRevealOnPhone.ui.test.tsx` (4), `e2e/phone-keyboard.spec.ts` (4). Seven mutations, each failing its test.
    - **Records:** AGENTS.md's freeze exception, four pain-log entries, decisions 22–25.
    - **Evidence scripts** stayed in the session scratchpad (`phone3/`, `phone4/`).
    - **Not run:** the full CI set, which waits for the user's approval.

## PHONE-KEYBOARD-FIX (after the merge; branch `claude/phone-keyboard-fix` from main at `d3796724`)

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **The phone keyboard opens when a field is touched, and its keys stay with that field** (spec §14, decisions 26–28).
    - **Report:** the user's iPhone 15 Pro in Chrome, on the merged build.
    - **Cause shown:** MathLive's late focus (a 60 ms timer) under iOS's focus rule, and its unfocused field ignoring touches on its icon. Reproduced in Chromium under that rule; evidence scripts stayed in the session scratchpad (`kbbug/`).
    - **Code:** `src/lib/virtual-keyboard/phone-keyboard-open.ts` (new), `MathEditor.tsx` (wiring; pages set only when they change), `src/lib/device/phone.ts` (comment), the Equation hint.
    - **Temporary:** `src/lib/virtual-keyboard/phone-keyboard-debug.ts` and its call, for the iPhone test; deleted before the merge.
    - **Tests:** `phone-keyboard-open.ui.test.tsx` (12), `MathEditor.phone.ui.test.tsx` (6, two new), `e2e/phone-keyboard.spec.ts` (7, three new; the four older ones open the keyboard by touch). Twelve mutations, each failing a test.
    - **Corrected on the way:** a stale phone-layout assertion in `e2e/new-equation.spec.ts`.
    - **Not checkable here:** a real iPhone.

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **A sweep across a phone field only scrolls it; a long press selects** (spec §14, decision 29).
    - **Report:** the user's iPhone, after confirming the keyboard fixes.
    - **Code:** `src/lib/virtual-keyboard/phone-field-swipe.ts` (new), `MathEditor.tsx` (wiring), `src/styles/app/phone.css` (an unfocused field takes touches).
    - **Tests:** `phone-field-swipe.ui.test.tsx` (8), one new test in `e2e/phone-keyboard.spec.ts` (8 in all). Eleven mutations, each failing a test.
    - **Also recorded:** the user's definition of security (decisions).
    - **Not checkable here:** a real iPhone.

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **The phone edit bar: Cut, Copy, Paste and Select all above the field when a long press ends** (spec §14, decision 30).
    - **Code:** `src/lib/virtual-keyboard/phone-edit-bar.ts`, `pasted-math-text.ts` (new); `phone-field-swipe.ts` (shows the bar; takes the touched element from the pointer event), `phone-keyboard-open.ts` (the bar is a keyboard part; the keyboard's edit icons are refreshed), `MathEditor.tsx` (the bar's Paste), `phone.css`.
    - **Tests:** `phone-edit-bar.ui.test.tsx` (8), `pasted-math-text.test.ts` (3), additions to the swipe and opening tests, one new end-to-end test (9 in all). Fifteen mutations, each failing a test.
    - **Not checkable here:** the iPhone's clipboard prompt.

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **The edit bar's Paste reads through the clipboard library** (`d7b28255`): `ci-linux` failed on the edit bar commit because the clipboard audit allows `navigator.clipboard` only inside `src/lib/clipboard`. `tools/workspace-freshness.test.mjs` corrected for the action OFFLINE1 pinned.
- **A long press is 0.7 s, and the edit bar comes up when it is recognised** (spec §14, decision 31): `phone-field-swipe.ts`; two new UI tests, a half-second pause in the sweep end-to-end test, four mutations.

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **The temporary `#kbd-debug` log removed** (decision 28): the debug commit `ef2a3fbd` reverted after the user confirmed every fix on the iPhone. `phone-keyboard-debug.ts` is deleted, with its import and call in `MathEditor.tsx` and the trace hook in `phone-keyboard-open.ts`. No behaviour changes; the keyboard, sweep and edit bar tests and the end-to-end file pass unchanged.

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **DEPS-TIDY** (spec §15, decisions 32–34), on `claude/deps-tidy`:
    - **Actions:** `setup-node` 7.2.0, `upload-artifact` 7.0.2, `action-gh-release` 3.0.5; pins in `tools/ci-gate-alignment-core.mjs` and `tools/workspace-freshness.test.mjs`.
    - **npm:** in-range updates (lock only) and `DocxBlock` in `src/lib/notebook/publication/docx.ts`; `@testing-library/jest-dom` 8.0.0.
    - **Rust:** `quick-xml` 0.42.0 and `sha2` 0.11.3; `src-tauri/src/notebook_storage/assets.rs`, `mod.rs`, new `assets_tests.rs` (4 tests, about 35 pinned cases; six mutations each fail one).
    - **Gate:** the Node rule is read from `package.json` only; one new gate test; the lock file is as npm writes it; `AGENTS.md` toolchain line.
    - **Dependabot:** `.github/dependabot.yml` (limits, exclusions from the group, ignores).
    - **Not run here:** the full CI set, the Notebook and Integration suites, the release and weekly workflows.

[agent: claude | model: claude-fable-5-2 | agent_family: fable-5.2 | primary_agent: claude | primary_agent_model: claude-fable-5-2 | primary_agent_family: fable-5.2 | recorded_by_agent: claude | recorded_by_agent_model: claude-fable-5-2 | recorded_by_agent_family: fable-5.2 | attribution_basis: live]

- **NODE26** (spec §16, decisions 34–36), on `claude/node26`:
    - **The rule:** `package.json` (`engines`, `devEngines`: `26.x`), `tools/ci-gate-alignment-core.mjs` (`NODE_VERSION_POLICY`, `assertNodeToolchain`), its tests; `@types/node` 26.6.12; README.
    - **A session's Node:** `tools/install-node.mjs`, `tools/node-toolchain.json` (26.15.0, two hashes), `tools/install-node.test.mjs` (9 tests, run by `test:ci-gate-alignment`); `AGENTS.md` toolchain line.
    - **Not checkable here:** Cloudflare's build Node.
