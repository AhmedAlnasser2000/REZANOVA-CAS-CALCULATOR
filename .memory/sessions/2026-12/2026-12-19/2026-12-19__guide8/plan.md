# GUIDE8 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The parabola example becomes a small live graph in its Guide article, and the other eight 2D graph examples show a drawn picture of their result.

**Architecture:** The live graph is a compact Guide component built from the Graph page's own parts (controller, rows, viewport, slider motion), holding an in-memory session that is never saved. The pictures are extracted from what the app's own SVG renderer draws, stored as allowlisted data, drawn by the Guide with React SVG and theme tokens, and checked against a fresh render in CI.

**Tech Stack:** React 19, TypeScript 7, Vitest (unit and UI configs), Playwright (Chromium).

**Spec:** `docs/architecture/guide/guide8-plan.md` (approved 19 December 2026). Owner decision after approval: the Graph page's slider-motion wiring (~55 lines) moves into a shared hook ("Move it to a shared hook").

## Global Constraints

- Branch `claude/guide8`; push after each task; no pull request until the owner says.
- Commits as `Ahmed Faisal alnasser <131916818+AhmedAlnasser2000@users.noreply.github.com>`, trailers `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and the session line.
- Reading an article starts no computation; practice never reaches drafts, History, settings or Graph tabs' storage.
- Graphing behaviour unchanged: the only Graph page change is moving the motion wiring into the shared hook; the viewport gains one optional `fixedView` setting, off by default.
- Repo rules: file cap 1,300 code lines; licence header; theme tokens only; Trusted Types (no raw HTML); MathLive freeze (no new MathLive importers); SVG only; Guide IDs stable; screenshots go to the owner, never into the repo.
- Local runs: focused tests by name; never the crusher cases or Notebook's/Integration's full suites; static gates one by one, never `npm run test:gate`.
- Tooling: `export PATH="$HOME/.cache/rezanova-node/node-v26.15.0-linux-x64/bin:$PATH"`; type check `node node_modules/@typescript/native/bin/tsc -b`; UI tests `npx vitest run --config vitest.ui.config.ts <file>`; e2e `npx playwright test <spec> --project=chromium --trace off --reporter=line` after `npm run -s build` and stopping any `vite preview`.

## Review Focus

- A Graph tab drawing in another tab while the reader practises: the shared worker supersedes its run; returning to the Graph tab must show it Ready again (Task 4 test).
- The reader empties or breaks a row: the live graph shows the row's own message, never crashes, and Reset recovers (Task 2 test).
- Reset while a sample is in flight: no curve from before Reset is drawn afterwards (Task 4 test).
- On a 360 px touch phone a finger on the live graph scrolls the article; tapping a row opens the app's phone keyboard (Task 4 test).
- Picture data stays small and safe: each file under 60 KB, and no element or attribute outside the allowlist is ever drawn (Task 3 tests).

---

### Task 1: Records, the shared slider hook and the fixed view

**Files:**
- Create: `src/app/graphing/motion/useGraphPageMotion.ts`; dossier `build-ledger.md`
- Modify: `src/app/graphing/GraphWorkspacePage.tsx`, `src/app/graphing/GraphViewportHost.tsx`, `src/app/graphing/GraphSvgViewport.tsx`, `src/styles/app/graphing.css`; `docs/architecture/guide/guide8-plan.md` (§2 gains decision 5, the shared hook); `.memory/decisions.md`, `.memory/current-state.md`, the journal, `docs/architecture/guide/guide-plan.md` (GUIDE8 row: in progress)
- Test: `src/app/graphing/GraphSvgViewport.ui.test.tsx`

**Interfaces:**
- Produces: `useGraphPageMotion({ controller, cssSize, workspaceContext }): { motion: GraphMotion; saveRealView: (viewport: GraphViewportV1) => void }` — the page's `commitLiveValues`, `useGraphLiveLane` call, the `subscribeMotion` effect, the live-picture hand-back effect and `saveRealView`, moved unchanged. `GraphViewportHost` and `GraphSvgViewport` accept `fixedView?: boolean`.

- [ ] **Step 1: Records.** Decisions entry (GUIDE8's design choices and the shared-hook answer, owner's words), current state, journal, the plan row, the design's §2; `npm run -s test:memory-protocol` passes.
- [ ] **Step 2: Failing test** in `GraphSvgViewport.ui.test.tsx`, "holds the view fixed: a drag and a wheel leave the viewport unchanged, and a tap still traces": with `fixedView`, `onViewportChange` is never called after a pointer drag and a wheel; a tap on a curve still selects it; the root has class `is-fixed-view`. Run it: FAIL.
- [ ] **Step 3: Implement `fixedView`.** Pointer pan, pinch and wheel return early when set; taps unchanged; `.graph-svg-viewport.is-fixed-view { touch-action: pan-y; }`. Run: PASS.
- [ ] **Step 4: Move the motion wiring** into `useGraphPageMotion` and use it from `GraphWorkspacePage`. No behaviour change: `npx vitest run --config vitest.ui.config.ts src/app/graphing` and `npx vitest run src/app/graphing/motion` pass; `npx playwright test e2e/graphing-motion1.spec.ts` passes.
- [ ] **Step 5:** tsc, eslint on changed files, file sizes; commit "GUIDE8: shared slider motion and a fixed view for the Guide"; push.

### Task 2: The live parabola

**Files:**
- Create: `src/app/workspaces/guide/live-graph-session.ts`, `src/app/workspaces/guide/GuideLiveGraph.tsx`, their tests (`live-graph-session.test.ts`, `GuideLiveGraph.ui.test.tsx`); styles in `src/styles/app/guide.css`
- Modify: `src/app/workspaces/GuideWorkspace.tsx` (the example card), the Guide page's runtime props (where `onLaunch` is wired), the Guide page's close path

**Interfaces:**
- Consumes: Task 1's `useGraphPageMotion` and `fixedView`; `createGraphWorkspaceSessionState`, `graphSessionWithExample` (`src/app/graphing`).
- Produces:
  - `GUIDE_LIVE_EXAMPLE_IDS = ['parabola'] as const`
  - `guideLiveGraphSession(example: GuideExample): GraphWorkspaceSessionStateV7` — instance id `guide.live.<example id>`, the example's rows, viewport, real 2D view, a = 2.
  - `guideLiveStore`: `{ active(): string | null; start(id): GraphWorkspaceSessionStateV7; get(id); set(id, session); reset(id): GraphWorkspaceSessionStateV7; close(id); clear() }` — in memory only; `start` closes any other active example and keeps its edits; `clear` on the Guide page's close.
  - `liveSessionForTab(session, instanceId, title): GraphWorkspaceSessionStateV7` — the reader's current rows, viewport and parameter values in a fresh Graph session with the tab's own ids.
  - `<GuideLiveGraph example session generation onChange onReset onClose onOpenInNewTab />` — rows (no blank row, no + Add item), sliders, `GraphViewportHost` with `fixedView`, buttons **Reset**, **Open in New Tab**, **Close**; remounted on `generation` so Reset starts a fresh controller; focus moves within its own rows only.

- [ ] **Step 1: Failing unit tests** (`live-graph-session.test.ts`): the session has instance id `guide.live.parabola`, two items (a parameter `a` at 2 and the relation), the example's viewport; `start('parabola')` twice returns the same edited session; `reset` restores a = 2; starting another id closes the first and keeps its edits; `liveSessionForTab` carries an edited `a = 3` and the edited row, with ids prefixed by the tab's id; `clear()` empties the store. Run: FAIL.
- [ ] **Step 2: Implement** `live-graph-session.ts`. Run: PASS.
- [ ] **Step 3: Failing UI tests** (`GuideLiveGraph.ui.test.tsx`): shows the two rows, the slider and the graph; Reset, Open in New Tab and Close call their handlers; `onChange` is called on an edit and `localStorage` is unchanged; a row typed as a piecewise or a point list shows the row's message and the text "Open in New Tab to edit this kind of row"; an emptied row shows its message without throwing. Run: FAIL.
- [ ] **Step 4: Implement** `GuideLiveGraph` and wire the card: for an id in `GUIDE_LIVE_EXAMPLE_IDS` the card adds **Try it here**; pressed, it renders `GuideLiveGraph` under the example's text. Run the UI tests and `npx vitest run src/lib/guide`: PASS.
- [ ] **Step 5:** tsc, eslint, file sizes, colour literals, mathlive freeze; commit "GUIDE8: the parabola, live in its article"; push.

### Task 3: Pictures of the 2D graph examples, Guide text and CI

**Files:**
- Create: `src/lib/guide/pictures/types.ts`, `src/lib/guide/pictures/index.ts`, nine `src/lib/guide/pictures/<id>.json`, `src/app/workspaces/guide/GuidePicture.tsx`, `GuidePicture.ui.test.tsx`, `e2e/guide8/picture-extract.ts`, `e2e/guide8.spec.ts`
- Modify: `GuideWorkspace.tsx` (picture in the card), `src/styles/app/guide.css`, `src/lib/guide/content/graphs.ts` and `app.ts` (sentences), `src/lib/guide/controls.ts` and `e2e/guide7-census.spec.ts` (the new controls, the census opening the graph article and pressing Try it here), `tools/ci-gate-alignment-core.mjs` and `.github/workflows/ci.yml` (add `e2e/guide8.spec.ts`)

**Interfaces:**
- Produces:
  - `GuidePictureNode = { t: GuidePictureTag; a?: Readonly<Record<string, string>>; c?: readonly GuidePictureNode[]; s?: string }`; `GuidePictureData = { exampleId: string; viewBox: string; nodes: readonly GuidePictureNode[] }`; `GUIDE_PICTURE_TAGS` and `GUIDE_PICTURE_ATTRIBUTES` (allowlists; no `style`, no `on*`, no `href`); colours replaced by `data-series` 1–8 or the classes `grid`, `axis`, `tick`.
  - `GUIDE_PICTURE_IDS` (points, parabola, jump, region, circle, rose, path, integrand-view, poles) and `loadGuidePicture(id): Promise<GuidePictureData | null>` (one dynamic import per picture, so none enters the startup bundle).
  - `extractGuidePicture(page): Promise<GuidePictureData>` — reads `.graph-svg-renderer-host svg` and the asymptote layer of a Graph tab drawn with GPU rendering off at 1280 × 800, allowlists, rounds numbers to one decimal.
  - `<GuidePicture data alt />` — React SVG with `role="img"` and `aria-label`.

- [ ] **Step 1: Failing UI tests** (`GuidePicture.ui.test.tsx`): renders a path with `data-series="1"` as class `guide-picture-series-1`; refuses `script`, `foreignObject`, `style`, `onload` and `href` (drops the node or attribute and never renders it); has `role="img"` and the given label. Run: FAIL.
- [ ] **Step 2: Implement** `types.ts`, `GuidePicture.tsx`, series and grid tokens in `guide.css`. Run: PASS.
- [ ] **Step 3: Extraction and data.** `e2e/guide8.spec.ts` "each picture is what Graphing draws": for each id, open the example in a Graph tab (GPU off, seeded settings), wait for Ready, extract; with `GUIDE8_PICTURES_WRITE=1` write the JSON, otherwise compare with the stored JSON. Run with the variable to write the nine files, then without it: PASS. Unit test in `src/lib/guide/pictures/index.test.ts`: every id has a file, each under 60 KB, every node and attribute allowlisted.
- [ ] **Step 4: Card and text.** Each of the nine cards shows its picture (loaded on the article's open; the parabola's above Try it here). Sentences: graph/slider names Try it here, Reset, Open in New Tab and that nothing changed there is saved; welcome/guide says some examples show a picture and one can be tried in place. Census lists the new controls; `npx vitest run src/lib/guide` and the census spec pass.
- [ ] **Step 5: CI.** Add `e2e/guide8.spec.ts` to `GUIDE_BROWSER_SPECS` and `ci.yml` (the alignment test fails first); `npm run -s test:ci-gate-alignment` passes. Check the build output: picture JSON only in its own chunks. Commit "GUIDE8: pictures of the graph examples"; push.

### Task 4: Browser checks, the owner's read and the close

**Files:**
- Modify: `e2e/guide8.spec.ts`; `docs/architecture/guide/guide-plan.md`; `src/lib/guide/coverage.ts` (evidence `guide8` on the graph rows)
- Create: `docs/architecture/guide/guide8-audit.md`; dossier `completion-report.md`, `verification-summary.md`, `manual-checklist.md`, `commit-log.md`

- [ ] **Step 1: Browser tests** in `guide8.spec.ts`, each failing first where the behaviour is new:
  - opening the graph article sends no sampling request (count requests on the shared host through a page hook);
  - Try it here draws; moving the slider and editing the row redraw; Reset restores a = 2 and both rows; Close stops it;
  - Reset while a sample is in flight: the curve after Reset is a = 2's;
  - Back or another article mid-run: no page error, no drawing elsewhere;
  - another tab and back keeps the edits; reload clears them;
  - Open in New Tab carries the current rows and a; tabs that were open are unchanged;
  - a Graph tab drawing before practice is Ready again when the reader returns to it;
  - localStorage after practice equals before, apart from `rezanova.guide.reading.v1`;
  - 360 px touch phone: a swipe over the live graph scrolls the article; tapping a row opens the phone keyboard; the controls fit.
- [ ] **Step 2: Checks.** All Guide browser specs (CI's browser step), the Guide unit tests, the Graphing UI tests, tsc, `npm run lint`, the static gates one by one, `npm run -s test:memory-protocol`.
- [ ] **Step 3: The owner's read.** Desktop and 360 px captures of the parabola before, during and after a try and of the nine pictures, on a private page; fix (with a test) or record what the owner finds.
- [ ] **Step 4: Close.** Audit, inventory evidence, plan row, dossier, records; commit "GUIDE8: audit and closing records"; push; ask the owner about the pull request.
