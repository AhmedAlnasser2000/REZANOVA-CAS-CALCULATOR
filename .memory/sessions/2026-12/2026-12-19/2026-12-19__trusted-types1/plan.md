# TRUSTED-TYPES1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- attribution_basis: live

**Goal:** Enforce Trusted Types on the web and desktop apps with a guarded catch-all, give the desktop app a Content-Security-Policy, lock `<style>` elements, and add release provenance, fuzzing of the Rust reader and two CI supply-chain checks.

**Architecture:** One tool (`tools/security-policy.mjs`) holds the policy's directives and writes both the web header and the desktop setting. One module (`src/lib/security/trusted-types.ts`) creates every Trusted Types policy before any other script runs; our own sinks call its two helpers. An end-to-end test runs the built app with the policy enforced and fails on any report.

**Tech Stack:** TypeScript 7 (type-check), Vite 8, React 19, MathLive 0.111.4 (frozen), zod 4, Tauri 2, Playwright, WebKitGTK 4.1 (through `tools/theme-screenshots/webkitgtk.py`), GitHub Actions, `cargo-fuzz`.

**Spec:** `docs/architecture/app-shell/trusted-types1-spec.md` (decisions 1–6).

## Global Constraints

- Commits are made under the user's name, with the session's trailer; nothing is pushed without the user's word.
- Run tools with `export PATH=/opt/node24/bin:$PATH`. Install npm packages with `--ignore-scripts`, then put the root lock's `devEngines` block back.
- MathLive is frozen: only its documented `MathfieldElement.createHTML` setting is added. No patch, no new internals. `src/lib/mathlive-freeze.test.ts` must stay green (no new importer).
- Every code file starts with the licence header. No colour literals in CSS. A code file stays under 1,300 lines.
- The policy names are exactly `default`, `rezanova-html`, `rezanova-script-url`, `rezanova-inert`.
- The header adds exactly `require-trusted-types-for 'script'; trusted-types default rezanova-html rezanova-script-url rezanova-inert`, and `style-src-elem 'self'; style-src-attr 'unsafe-inline'`. `style-src 'self' 'unsafe-inline'` and `frame-ancestors 'none'` stay. No cross-origin isolation headers.
- Script addresses are allowed only on this origin, with path `/sw.js` or under `/assets/`.
- Never run: the crusher cases, the parked slow runs, Notebook's and Integration's full suites (focused tests only; the full sets run in the pull request's CI).
- Records: decisions, journal, commit log and current state per `.memory/PROTOCOL.md`, with the Fable 5.2 attribution block.

## Review Focus

1. **Pasted HTML from Word or a browser carries `<meta>`, `<link>` and sometimes `<script>`:** the paste must still work, with those parts removed, in the Notebook editor and in the math clipboard reader. (Task 2: the catch-all cleans, it does not throw. Task 4: a paste in the end-to-end test.)
2. **A browser without Trusted Types** (Safari before 26, an older WebKitGTK): the app must run exactly as today. (Task 2: helpers return plain strings when `trustedTypes` is missing.)
3. **Real MathLive markup that looks hostile to a pattern match** (the text "once = 2", an attribute value holding `>`): accepted unchanged; an `onerror` hidden behind a `>` in a quoted value is caught. (Task 2: both as unit tests.)
4. **The policy module evaluated twice** (a second bundle, a test re-import): creating a policy name twice throws in the browser. (Task 2: one creation per page, reuse after that.)
5. **A returning visitor served from the service worker's cache:** the cached page must still carry the policy. (Task 4: the offline test reads the cached navigation's header.)

---

### Task 1: One source for the policy

**Files:**
- Create: `tools/security-policy.mjs`, `tools/security-policy.test.mjs`
- Modify: `public/_headers`, `tools/check-app-identity.test.mjs`, `tools/ci-gate-alignment-core.mjs`, `tools/validate-ci-gate-alignment.test.mjs`, `package.json` (script `test:security-policy-source`), `.github/workflows/ci.yml` (static gate)

**Interfaces:**
- Produces: `WEB_DIRECTIVES: ReadonlyArray<readonly [name: string, values: readonly string[]]>`; `desktopDirectives(): same shape` (the web ones plus Tauri's sources, Task 5 fills them); `policyText(directives): string` (joined with `; `); `TRUSTED_TYPE_POLICIES = ['default', 'rezanova-html', 'rezanova-script-url', 'rezanova-inert']`; `node tools/security-policy.mjs --write` rewrites the `Content-Security-Policy:` line of `public/_headers`, `--check` exits 1 when the file differs.

- [ ] **Step 1: Write the failing test** `tools/security-policy.test.mjs`: `policyText(WEB_DIRECTIVES)` contains every directive of today's header unchanged, plus `require-trusted-types-for 'script'`, `trusted-types default rezanova-html rezanova-script-url rezanova-inert`, `style-src-elem 'self'`, `style-src-attr 'unsafe-inline'`; it has no `'unsafe-eval'` and no `Cross-Origin-Embedder-Policy`; `--check` passes on the committed `_headers` and fails on a copy with one directive edited.
- [ ] **Step 2: Run** `node --test tools/security-policy.test.mjs`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement** the module; run `--write`.
- [ ] **Step 4:** extend `check-app-identity.test.mjs` to expect the four new directives; add `npm run test:security-policy-source` (`node --test tools/security-policy.test.mjs && node tools/security-policy.mjs --check`) to `STATIC_GATE_COMMANDS`, CI and the alignment fixture.
- [ ] **Step 5: Run** `npm run test:security-policy-source && npm run test:app-identity && npm run test:ci-gate-alignment`. Expected: PASS.

(The header is written now but the app is not yet compliant; Tasks 2–3 follow in the same commit.)

### Task 2: The policies module

**Files:**
- Create: `src/lib/security/trusted-types.ts`, `src/lib/security/html-guard.ts`, `src/lib/security/html-guard.ui.test.tsx`, `src/lib/security/trusted-types.ui.test.tsx`

**Interfaces:**
- Produces:
  - `findUnsafe(html: string, parse: (html: string) => DocumentFragment): string[]` and `cleaned(fragment: DocumentFragment): string` in `html-guard.ts` (pure walkers; `FORBIDDEN_ELEMENTS = ['script', 'iframe', 'object', 'embed', 'base', 'meta', 'link']`);
  - `trustedHtml(html: string): string` (our own HTML: throws `TypeError('unsafe HTML: <what>')` on anything unsafe);
  - `trustedScriptUrl(url: string | URL): string` (throws on another origin or a path that is not `/sw.js` or under `/assets/`);
  - `installTrustedTypes(): void` (idempotent; creates the four policies once and keeps them on a module variable).
  - Both helpers return their input (as a string) where `globalThis.trustedTypes` is missing.

- [ ] **Step 1: Write the failing tests.**
  - Guard, each refused with the element or attribute named: `<script>1</script>`, `<img src=x onerror=1>`, `<img title=">" onerror=1>`, `<a href="javascript:1">`, `<a href=" JaVaScRiPt:1">`, `<iframe srcdoc="x">`, `<svg><script>1</script></svg>`, `<math><mtext><script>1</script></mtext></math>`, `<base href="//x">`, `<meta http-equiv=refresh content=0>`, `<link rel=stylesheet href=//x>`, `<form action="javascript:1">`.
  - Guard, each accepted unchanged: `<span>once = 2</span>`, `<span title="a>b">x</span>`, `<style>.a{color:red}</style><span style="top:1px">x</span>`, `<svg><use xlink:href="#svg-commit"/></svg>`, `<td>x</td>`, an empty string, and MathLive's own markup for `x^2`, a 2×2 matrix and text mode (taken from `convertLatexToMarkup`).
  - `cleaned`: `<p>a</p><script>1</script><meta charset=utf-8><b onclick=1>b</b>` becomes `<p>a</p><b>b</b>`.
  - `trustedScriptUrl`: accepts `/sw.js`, `/assets/x-123.js`, the same as absolute same-origin URLs; throws for `https://evil.test/assets/x.js`, `/other.js`, `data:text/javascript,1`, `blob:...`.
  - With a fake `trustedTypes` (records `createPolicy` calls): `installTrustedTypes()` twice creates each of the four names once; the `default` policy's `createHTML` returns the cleaned string for unsafe input and the original string for safe input, its `createScript` throws, its `createScriptURL` applies the address rule.
  - With no `trustedTypes`: both helpers return plain strings and nothing throws.
- [ ] **Step 2: Run** `npx vitest run --config vitest.ui.config.ts src/lib/security`. Expected: FAIL.
- [ ] **Step 3: Implement.** The parse is inert: `document.implementation.createHTMLDocument('')`, a `<template>` in it, its `innerHTML` set through the pass-through `rezanova-inert` policy (never exported), then `template.content` walked. `findUnsafe` checks element names, attribute names starting with `on`, `srcdoc`, and `javascript:` (after trimming and lower-casing, control characters removed) in `href`, `xlink:href`, `src`, `action`, `formaction`.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Measure the guard's cost:** in a UI test, 200 guard runs on MathLive's keyboard markup (the largest write) take under 400 ms in total. If not, add a cache keyed by the string (the last 64) and re-measure.

### Task 3: The call sites

**Files:**
- Modify: `src/main.tsx` (first import: `./lib/security/install.ts`), `src/mathlive-runtime.ts`, `src/components/MathStatic.tsx`, `src/app/shell/notebook/publication/NotebookPrintProjection.tsx`, `src/lib/clipboard/envelope.ts`, `src/lib/pwa/offline-app.ts`, the five worker sites (`src/lib/new-equation/engine-pool.ts`, `src/lib/new-equation/problem-reader.ts`, `src/lib/graphing/ooe/application-host.ts`, `src/lib/graphing/ooe/analysis-application-host.ts`, `src/lib/calculus/new-integration/engine-pool.ts`), the module that first imports zod for app state (`src/lib/app-state/schemas.ts`)
- Create: `src/lib/security/install.ts` (calls `installTrustedTypes()` and `z.config({ jitless: true })` at import)
- Test: the existing UI tests of these files, plus `src/lib/security/install.ui.test.tsx`

**Interfaces:**
- Consumes: `trustedHtml`, `trustedScriptUrl`, `installTrustedTypes` (Task 2).

- [ ] **Step 1: Write the failing test** `install.ui.test.tsx`: importing `install.ts` leaves `z.config().jitless === true` and has called `installTrustedTypes` once.
- [ ] **Step 2: Wire the sinks.** `dangerouslySetInnerHTML={{ __html: trustedHtml(markup) }}` at both sites; `MathfieldElement.createHTML = trustedHtml` in `configureMathLiveRuntime`; `container.register(trustedScriptUrl('/sw.js'), …)`; the clipboard reader parses through the inert parse of Task 2 (export `parseInert(html: string): DocumentFragment` from `trusted-types.ts`) in place of its own `DOMParser`.
- [ ] **Step 3: Workers.** Each site becomes `new Worker(trustedScriptUrl(workerUrl), { type: 'module' })` with `import workerUrl from './x.worker.ts?worker&url'` (Vite bundles the worker for this import; wrapping the `new URL(...)` form would stop Vite seeing it as a worker). Build, and confirm `dist/assets` still holds one bundled file per worker.
- [ ] **Step 4: Run** `node node_modules/@typescript/native/bin/tsc -b`, the UI tests of `src/components`, `src/lib/pwa`, `src/lib/clipboard`, `src/lib/security`, `src/app/new-equation`, `src/app/new-integration`, `src/app/graphing`, and `npx vitest run src/lib/mathlive-freeze.test.ts`. Expected: PASS.
- [ ] **Step 5:** `npm run build`, then `node tools/report-bundle-size.mjs` and the startup-closure ratchet; record the eager size before and after.
- [ ] **Step 6: Commit** Tasks 1–3 and Task 4 together as "TRUSTED-TYPES1 (2/n)".

### Task 4: The test that keeps the policy honest

**Files:**
- Create: `e2e/security-policy.spec.ts`
- Modify: `e2e/offline-app.spec.ts` (one assertion), `package.json` (script `test:security-policy`), `tools/ci-gate-alignment-core.mjs` and its test (the command in the `e2e-linux` job), `.github/workflows/ci.yml`, `.github/workflows/release-linux.yml`

**Interfaces:**
- Consumes: `policyText(WEB_DIRECTIVES)` (Task 1), imported by the spec, and applied to every response with `context.route` (the preview server does not read `_headers`).

- [ ] **Step 1: Write the spec** (Chromium, the built app, the policy **enforced**), collecting `securitypolicyviolation` events and page errors:
  - every workspace opens; Equation solves `x^2=4` to a verified answer; Integration integrates `1/(x^2+1)`; Graphing plots `x^2-4` in 2D and 3D; MathLive's keyboard opens and types; Notebook takes a typed line and a pasted HTML clipboard holding `<meta charset=utf-8><p>hi</p><script>window.__pwned = 1</script>` (the text arrives, `window.__pwned` stays undefined); Guide, History and Settings open; zero reports, zero page errors;
  - in the page: `eval('1')` throws; `document.body.insertAdjacentHTML('beforeend', '<img src=x onerror="window.__pwned = 1">')` adds an `img` with no `onerror` attribute; `new Worker('https://evil.test/w.js')` throws; `trustedTypes.createPolicy('other', {})` throws.
- [ ] **Step 2: Run** `npm run build && npx playwright test e2e/security-policy.spec.ts --trace off`. Expected: PASS.
- [ ] **Step 3: Mutations,** each making the spec fail: the catch-all's cleaning replaced by a pass-through; `rezanova-html` dropped from the header; the address rule accepting any origin; the `trustedHtml` call removed from `MathStatic.tsx`.
- [ ] **Step 4:** in `e2e/offline-app.spec.ts`, after going offline, the navigation response read from the cache has the same `Content-Security-Policy` value when the preview is run with the header (skip the assertion when the server sent none, as `vite preview` does; assert it against a response the test itself stored with the header).
- [ ] **Step 5:** add `npm run test:security-policy` to the `e2e-linux` job after the canaries and to the release workflow, and to the alignment check (`SECURITY_POLICY_COMMAND`). Run `npm run test:ci-gate-alignment`. Expected: PASS.

### Task 5: The desktop app's policy

**Files:**
- Modify: `tools/security-policy.mjs` (`desktopDirectives`, `--write` also sets `app.security.csp` and `app.security.freezePrototype` in `src-tauri/tauri.conf.json`), `tools/security-policy.test.mjs`, `src-tauri/tauri.conf.json`
- Create: `tools/desktop-policy-check.mjs` (drives `tools/theme-screenshots/webkitgtk.py`), dossier file `desktop-check.md`

**Interfaces:**
- Consumes: `WEB_DIRECTIVES`, `policyText` (Task 1).
- Produces: `desktopDirectives()` = the web directives with `connect-src 'self' ipc: http://ipc.localhost`, `img-src 'self' data: blob: asset: http://asset.localhost`, `media-src 'self' data: http://127.0.0.1:*` (the media server's origin as `src-tauri/src` builds it; read the exact scheme and host there first), and no `frame-ancestors` (it has no meaning in a webview's top page; keep it if Tauri accepts it).

- [ ] **Step 1: Failing test:** the desktop policy is the web policy plus exactly those sources; `tauri.conf.json`'s `csp` equals `policyText(desktopDirectives())` and `freezePrototype` is `true`; `--check` fails when either drifts.
- [ ] **Step 2: Implement,** run `--write`, `cargo check --manifest-path src-tauri/Cargo.toml`, `npm run test:desktop-rust`.
- [ ] **Step 3: The engine check.** `tools/desktop-policy-check.mjs` serves `dist` with the desktop policy as a response header and runs, in WebKitGTK 4.1 under `xvfb-run`, one scene per workspace (solve, integrate, plot, Notebook, Guide, History, Settings), each returning the page's policy reports. Expected: none. Record WebKitGTK's version and whether it enforces Trusted Types (`'trustedTypes' in window`).
- [ ] **Step 4: The real app.** Build the debug desktop binary and start it under `xvfb-run` for 30 seconds; it must stay up. What a script cannot see inside the Tauri window (the command channel, the asset protocol, the media server under the policy) goes to the user as a five-minute checklist in `desktop-check.md`: open each workspace, solve, plot, insert an image and a video in a Notebook, export a PDF. The pull request says this check is the user's.
- [ ] **Step 5: Commit** "TRUSTED-TYPES1 (3/n)".

### Task 6: The style lock

**Files:**
- Modify: `src/app/shell/notebook/publication/NotebookPdfExportDialog.tsx`, `src/app/shell/notebook/canvas/useNotebookPagination.tsx`, and wherever the report-only run finds the remaining Notebook `<style>` elements
- Create: `src/lib/security/sheet.ts`, `src/lib/security/sheet.ui.test.tsx`

**Interfaces:**
- Produces: `adoptSheet(target: Document | ShadowRoot, css: string): () => void` (a constructed stylesheet added to `adoptedStyleSheets`; the returned function removes it). Constructed stylesheets are made by script, not by markup, so `style-src-elem` does not govern them; Step 1 proves that in the browser before anything else is changed.

- [ ] **Step 1: Prove it** in `e2e/security-policy.spec.ts`: under the enforced policy, `adoptSheet(document, 'body{outline:0}')` raises no report, and `document.head.appendChild(Object.assign(document.createElement('style'), { textContent: 'x{}' }))` raises one `style-src-elem` report. If the first part fails, stop and bring the finding to the user (the alternative is a hash per sheet).
- [ ] **Step 2: Failing UI test** for `adoptSheet` (adds, removes, two sheets keep their order).
- [ ] **Step 3: Move** each Notebook `<style>` element to `adoptSheet`, keeping its CSS text and its lifetime (print page size, pagination).
- [ ] **Step 4: Run** Notebook's focused tests for the touched files, and the end-to-end spec (now with Notebook's print preview opened). Expected: PASS, zero reports.
- [ ] **Step 5: Commit** "TRUSTED-TYPES1 (4/n)".

### Task 7: Release provenance and the CI extras

**Files:**
- Modify: `.github/workflows/release-linux.yml`, `.github/workflows/weekly-anti-regression.yml`, `.github/workflows/ci.yml`, `tools/ci-gate-alignment-core.mjs` and its test, `SECURITY.md`

- [ ] **Step 1: Failing alignment tests:** the release workflow has a step `uses: actions/attest-build-provenance@<40-hex> # vX.Y.Z` over the three bundle globs, writes `SHA256SUMS`, attaches `sbom-npm.cdx.json` (`npm sbom --sbom-format cyclonedx`) and `sbom-rust.cdx.json`, and its job (only) has `id-token: write` and `attestations: write`; the weekly `dependency-audit` job runs `npm audit signatures` twice (root, `website`) and `zizmor`; a `workflow-lint` job in `ci.yml` runs `zizmor` when `.github/workflows/**` changes.
- [ ] **Step 2: Implement.** Resolve each action's commit with `git ls-remote https://github.com/<owner>/<repo> refs/tags/<tag>` and pin it with its tag in a comment. Pin `zizmor` to one exact version, installed with `pipx` in the job. The Rust bill of materials comes from `cargo metadata --format-version 1 --locked` shaped into CycloneDX by `tools/rust-sbom.mjs` (no new package).
- [ ] **Step 3:** run `zizmor` locally on the three workflows if it installs here; fix what it reports, or record each accepted finding with its reason in the spec.
- [ ] **Step 4:** `SECURITY.md` gains "Verifying a download": `sha256sum -c SHA256SUMS` and `gh attestation verify <file> --repo AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR`.
- [ ] **Step 5: Run** `npm run test:ci-gate-alignment`. Expected: PASS. **Commit** "TRUSTED-TYPES1 (5/n)". The release workflow itself can only be proven by a release run; the pull request says so.

### Task 8: Fuzzing

**Files:**
- Create: `fuzz/Cargo.toml`, `fuzz/rust-toolchain.toml` (one dated nightly), `fuzz/fuzz_targets/input_parse.rs`, `fuzz/fuzz_targets/input_bind.rs`, `fuzz/fuzz_targets/equation_solve.rs`, `fuzz/corpus/<target>/` (seeded from `crates/rezanova-input/tests/data` and the Equation vectors' requests), `tools/fuzz-replay.mjs`
- Modify: `.github/workflows/weekly-anti-regression.yml` (job `fuzz-weekly`), `.github/workflows/ci.yml` (job `fuzz-replay`, only when `crates/rezanova-input/**`, `crates/rezanova-equation*/**`, `crates/rezanova-contract/**` or `fuzz/**` change), `.github/dependabot.yml` (`/fuzz`), `tools/ci-gate-alignment-core.mjs`, `AGENTS.md` (the two named exceptions), the licence-header and file-size tools' scopes if they do not already see `fuzz/`

**Interfaces:**
- Consumes: `rezanova_input::parse_math(&str)`, `rezanova_input_wasm::bind_bytes(&[u8]) -> (u32, Vec<u8>)`, `rezanova_equation_wasm::solve_bytes(&[u8], &mut dyn FnMut(&[u8])) -> (u32, Vec<u8>)`.
- Each target must never panic, and must return within its limits: `-timeout=10` seconds and `-rss_limit_mb=2048` per input; `equation_solve` builds its request with the smallest work and memory limits the contract accepts, so a slow input is the engine exceeding its own limit.

- [ ] **Step 1:** the fuzz crate, outside the core's workspace (the core's `Cargo.toml` does not list it; it has its own lock). `cargo +<nightly> fuzz build` passes.
- [ ] **Step 2: Replay first.** `node tools/fuzz-replay.mjs` runs each target over its corpus with `-runs=0`. Expected: PASS on today's corpus. Add `x^{999999999}=1` as a request to `equation_solve`'s corpus: if it exceeds the limits, that is the first finding; record it, bring it to the user with the engine's own limit numbers, and keep it out of the replay set until it is fixed in the Equation track (the replay must be green on main).
- [ ] **Step 3: A first local run,** 10 minutes per target. Each crash or hang becomes a minimised input in `fuzz/findings/` and an ordinary `#[test]` in the owning crate on the pinned compiler; fixes to the reader or the engine are separate commits with the test first. Engine fixes that change mathematics go to the user first.
- [ ] **Step 4:** the weekly job (30 minutes per target, uploads new corpus entries and findings as artifacts) and the pull-request replay job; alignment tests for both.
- [ ] **Step 5: Commit** "TRUSTED-TYPES1 (6/n)".

### Task 9: Evidence, records, the pull request

- [ ] Re-read AGENTS.md; add the freeze's named addition (`MathfieldElement.createHTML`) and the core's two fuzzing exceptions.
- [ ] Spec: fill "What was built and measured" (the report-only run before and after, the guard's cost, the bundle sizes, WebKitGTK's result, findings from fuzzing). Editor pain log: MathLive's 14 plain writes.
- [ ] Equation roadmap: E3's acceptance gains "the catch-all Trusted Types policy is removed". Decisions, journal, commit log, current state.
- [ ] Run: lint, `tsc -b`, the build, `test:gate`'s static checks, the touched suites, `e2e/security-policy.spec.ts`, `e2e/offline-app.spec.ts`, `e2e/phone-keyboard.spec.ts`.
- [ ] Commit "TRUSTED-TYPES1 (7/n)". Push and open the pull request only on the user's word; its description follows `.github/pull_request_template.md`.
