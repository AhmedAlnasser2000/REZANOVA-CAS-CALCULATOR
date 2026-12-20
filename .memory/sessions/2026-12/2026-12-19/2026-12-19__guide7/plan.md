# GUIDE7 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
- note: the owner switched this session from Fable 5.2 to Opus 5.5 before GUIDE6's close; GUIDE7 is planned and built under Opus 5.5.

**Goal:** Prove the Guide matches the app a reader uses: every example's answer is what the workspace shows, every drawn control is explained, and every path into the Guide (page links, message search, new Explain links, Notebook's File menu) lands on the right section.

**Architecture:** The answer fragments move into the example data (`shows`), read by the unit test and a new browser spec. A browser census collects named controls in fixed states and compares them both ways with a committed list (`src/lib/guide/controls.ts`); a unit-level source scan catches labels the census never reaches. One shared `GuideExplain` component draws the Explain link beside each routed message, found through a scoped route lookup.

**Tech Stack:** TypeScript 7, React 19, Vitest (unit and UI), Playwright (Chromium only), GitHub Actions.

**Spec:** `docs/architecture/guide/guide7-plan.md` (approved 19 December 2026; owner decisions 1–6 in its §2).

## Global Constraints

- Branch `claude/guide7`; push after each task (`git push origin claude/guide7`); no pull request until the owner says.
- Commit identity: `git -c user.name="Ahmed Faisal alnasser" -c user.email="131916818+AhmedAlnasser2000@users.noreply.github.com" commit`, with the session trailers; no model names in commit bodies.
- Tools: `export PATH="$HOME/.cache/rezanova-node/node-v26.15.0-linux-x64/bin:$PATH"`; npm installs `--ignore-scripts`; no `playwright install`; stop any `vite preview` before an e2e run.
- Every code file starts with `// SPDX-License-Identifier: Apache-2.0` / `// Copyright (c) 2026 Ahmed Faisal Alnasser`; under 1,300 code lines; no colour literals in CSS (theme tokens only).
- Trusted Types: no raw HTML writes. MathLive freeze: no new MathLive importer (`src/lib/mathlive-freeze.test.ts` stays green).
- Guide section IDs never change; sections may be added.
- Screenshots go to the owner as evidence, never committed.
- Never run: `npm run test:gate`, the crusher cases, the parked slow runs, Notebook's or Integration's full suites. Run tests by file and name. The 21 static gates run one by one.
- Fault rule (decision 3): wording, label and small layout faults are fixed here with a test; behaviour changes go to `docs/architecture/guide/guide7-audit.md` and `.memory/open-questions.md`, and the Guide describes the app as it is.

## Review Focus

1. **One message text in two workspaces with different meanings** ("Verification failed" ends an Equation answer and an Integration result): each Explain must open its own workspace's section. Pinned in Task 3 by `messageRoute` scope tests.
2. **Control names that carry counts or a person's content** ("Close Equation 2", a Notebook title, a History row's math): a second tab or a saved document must not fail CI. Pinned in Task 7 by `normaliseControlName` and `isUserContent` unit tests.
3. **A message on a 360 px phone with its Explain link:** the link must not push the message sideways or off the screen. Pinned in Task 6 by an overflow check at 360 px.
4. **Explain pressed while no Guide tab is open, and while a Guide tab shows another article:** the Guide opens at the section in both cases. Pinned in Task 6.
5. **A message copied from the app with a typographic dash, or with a count in front ("1 incompatible History record was removed.")** typed into the Guide's search: it still routes. Pinned in Task 3 (lookup) and Task 3's search test (singular route).

---

### Task 1: Opening records

**Files:**
- Create: `.memory/sessions/2026-12/2026-12-19/2026-12-19__guide7/build-ledger.md`
- Modify: `.memory/decisions.md`, `.memory/current-state.md`, `.memory/journal/2026-12/2026-12-19.md` (the day's journal, whatever its exact path), `docs/architecture/guide/guide-plan.md` (GUIDE7 row: in progress, pointer to `guide7-plan.md`)

- [ ] **Step 1:** Record the six owner decisions of `guide7-plan.md` §2 in `.memory/decisions.md` with the Opus attribution block and the note that the owner switched models.
- [ ] **Step 2:** Start the build ledger (executor inline, the owner's words "Approve the design" and "approved, ask me where needed"); set current-state's GUIDE7 line; add the journal entry.
- [ ] **Step 3:** Run `npm run test:memory-protocol`. Expected: pass.
- [ ] **Step 4:** Commit ("GUIDE7: opening records and plan") with this plan and the design's approval line; push.

### Task 2: One source for what an example shows (design 5.1)

**Files:**
- Modify: `src/types/calculator/runtime-types.ts` (`GuideExample`), `src/lib/guide/content/builders.ts`, every `example(...)` call in `src/lib/guide/content/{app,article-new-equation,graphs,integrals}.ts`
- Modify: `src/lib/guide/examples.test.ts`

**Interfaces:**
- Produces: `GuideExample.shows: readonly string[]`; `example(id, title, target, explanation, steps, expected, shows)`.
  - Equation: fragments of the exact answer's Copy LaTeX.
  - Integration: fragments of Copy LaTeX (or Copy conclusion for a negative result); for an error outcome, the error title.
  - Graph: one entry per row, the row's item kind (`'relation'`, `'point-set'`, `'piecewise'`, `'assignment'`, …, as `buildVisibleGraphItem` names it).

- [ ] **Step 1: Write the failing tests** in `examples.test.ts`:

```ts
it('gives every published example at least one fragment it must show', () => {
  for (const e of GUIDE_ARTICLES.flatMap(a => a.examples)) expect(e.shows.length, e.id).toBeGreaterThan(0);
});
```
Change the per-example test to read `example.shows`: Equation `for (const f of example.shows) expect(answer).toContain(f)`; Integration compares the copy text (or the error title) with each fragment; Graph `expect(items.map(i => i.kind)).toEqual(example.shows)`. Delete the `expected` record and the `points`/`jump` ternary.

- [ ] **Step 2:** Run `npx vitest run src/lib/guide/examples.test.ts`. Expected: FAIL (type error / `shows` undefined).
- [ ] **Step 3:** Add `shows` to the type and the builder; move the 18 existing fragment lists onto their examples unchanged. For the 7 Integration examples take fragments from each result's own copy text (run the engine once in a scratch script and pick the distinctive parts: the primitive's main term, the root sum, the kept exclusion). For the 13 Graph examples write the kinds the test prints.
- [ ] **Step 4:** Run `npx vitest run src/lib/guide/examples.test.ts src/lib/guide/content.test.ts src/lib/guide/search.test.ts`. Expected: PASS, 38 example tests plus the new one.
- [ ] **Step 5:** Commit ("GUIDE7: examples carry what they must show"); push.

### Task 3: Scoped message routes and the Explain component (design 5.6, data and component)

**Files:**
- Modify: `src/lib/guide/coverage.ts` (`MESSAGE_LINKS` gains a scope and two routes)
- Create: `src/lib/guide/message-route.ts`, `src/lib/guide/message-route.test.ts`
- Create: `src/app/shell/GuideExplain.tsx`, `src/app/shell/GuideExplain.ui.test.tsx`
- Modify: `src/lib/guide/content/settings.ts` (history/notices `messages`), `src/lib/guide/content/article-new-equation.ts` (answer/status `messages`), `src/styles/app/shell.css` (`.guide-explain`)

**Interfaces:**
- Produces:
  - `type MessageScope = 'equation' | 'graphing' | 'integration' | 'notebook' | 'shell' | 'editor'` (where the message is drawn) in `coverage.ts`;
  - `MESSAGE_LINKS: readonly (readonly [message: string, path: string, scope: MessageScope])[]` — the 26 routes plus `['incompatible History record was removed.', history.notices, 'shell']` and `['Verification failed — this answer was withdrawn.', 'answer/status', 'equation']` (my call: Equation's withdrawal is a routed message the app already draws; without its own route it would borrow Integration's);
  - `messageRoute(text: string, scope: MessageScope): { article: string; section: string } | undefined` in `message-route.ts`: normalise both sides (NFKC, collapse spaces, `—`/`–`/`−` to `-`), keep routes of that scope whose message the text contains, return the longest;
  - `GuideExplain({ message, scope }: { message: string; scope: MessageScope })` in `GuideExplain.tsx`: renders `<span className="guide-explain"><GuideLink article section label="Explain" /></span>` or `null` when no route.

- [ ] **Step 1: Write the failing tests** in `message-route.test.ts`:

```ts
it('routes a message by containment within its own scope', () => {
  expect(messageRoute('1 incompatible History record was removed.', 'shell')).toEqual({article:'history', section:'notices'});
  expect(messageRoute('3 incompatible History records were removed.', 'shell')).toEqual({article:'history', section:'notices'});
  expect(messageRoute('Verification failed — this answer was withdrawn.', 'equation')).toEqual({article:'answer', section:'status'});
  expect(messageRoute('Verification failed', 'integration')).toEqual({article:'integration-help', section:'verification'});
  expect(messageRoute('Verification failed – this answer was withdrawn.', 'equation')?.section).toBe('status');
  expect(messageRoute('Verification failed', 'graphing')).toBeUndefined();
  expect(messageRoute('Nothing routed here', 'notebook')).toBeUndefined();
});
it('gives every route a scope and a section that exists', () => { /* each path resolves to an article and section in GUIDE_ARTICLES */ });
```
In `GuideExplain.ui.test.tsx`: with a `GuideLinkContext` spy, a routed message renders one button named "Explain" whose click calls `open('history','notices')`; an unrouted one renders nothing; without the context it renders nothing.

- [ ] **Step 2:** Run `npx vitest run src/lib/guide/message-route.test.ts` and `npx vitest run --config <the UI config used by test:ui> src/app/shell/GuideExplain.ui.test.tsx`. Expected: FAIL (module not found).
- [ ] **Step 3:** Implement as the Interfaces say; add the two new messages to their sections' `messages` so the existing search test (`content.test.ts`, "routes diagnostic searches") covers them; `.guide-explain` makes the chip small and inline with theme tokens.
- [ ] **Step 4:** Run the two files above plus `src/lib/guide/content.test.ts`. Expected: PASS.
- [ ] **Step 5:** Commit ("GUIDE7: scoped message routes and the Explain link"); push.

### Task 4: Explain at every drawing site, and its source check (design 5.6, placement)

**Files:**
- Modify (each draws a routed message): `src/app/new-equation/NewEquationPage.tsx`, `src/app/new-equation/NewEquationAnswer.tsx`, the component that draws `useNewEquationRuntime`'s "Choose an unknown" message; `src/app/graphing/GraphSurfaceBoundsEditor.tsx`, `GraphWorkspacePage.tsx`, `GraphComplexViewport.tsx`; `src/app/new-integration/NewIntegrationPage.tsx` (its "Understand this message" link becomes `GuideExplain`; my call: one component, one label); `src/app/shell/NotebookPage.tsx`, `src/app/shell/notebook/canvas/{NotebookParagraphControls,NotebookCanvasOverlays,NotebookRichCanvas}.tsx`, `src/app/shell/notebook/library/NotebookFileBackstage.tsx`; `src/components/MathEditor.tsx`; `src/AppMain.tsx` (the app notice, scope `shell`; move `GuideLinkContext.Provider` up so it wraps the notices — today they sit outside it)
- Create: `src/lib/guide/explain-sites.test.ts`
- Modify: tests that name "Understand this message"

**Interfaces:**
- Consumes: `GuideExplain`, `MESSAGE_LINKS` (Task 3).
- Produces: `EXPLAIN_DRAWN_BY: Record<string, string>` inside the test — for a message defined in a non-drawing file, the file that draws it (`src/lib/app-state/history-retirement-wipe.ts` → `src/AppMain.tsx`, `src/lib/notebook/media/image.ts` → `NotebookRichCanvas.tsx`, `src/lib/calculus/new-integration/{engine,runtime}.ts` and the Rust page crate → `NewIntegrationPage.tsx`, `src/app/runtime/*` → their page, …), and `EXPLAIN_EXEMPT: Record<string, string>` — file → reason. One entry, my call: `src/app/shell/WorkspaceTabs.tsx` ("Unavailable: being rebuilt" is a sign inside the Menu; a button inside a menu item breaks the menu's keys; the sign's own Guide search route stays).

- [ ] **Step 1: Write the failing test** `explain-sites.test.ts`: for each routed message, find every non-test source file under `src/` and `crates/` containing its literal; map it through `EXPLAIN_DRAWN_BY`; expect the drawing file to contain `<GuideExplain` unless it is in `EXPLAIN_EXEMPT`; expect every `EXPLAIN_DRAWN_BY` and `EXPLAIN_EXEMPT` key to still contain a routed message (no stale entries).
- [ ] **Step 2:** Run `npx vitest run src/lib/guide/explain-sites.test.ts`. Expected: FAIL listing the drawing files.
- [ ] **Step 3:** Place `<GuideExplain message={…} scope="…" />` next to each message, in the same container, after the text. For messages only the desktop app or a forced storage fault can produce (Notebook storage failures, the package notice, Editor crashed), add a UI test per file that renders the message state and expects the Explain button.
- [ ] **Step 4:** Run `explain-sites.test.ts`, the new UI tests, and by name the existing tests of each touched file (`npx vitest run <file> -t "<name>"` for Notebook files; never the full Notebook suite). Expected: PASS.
- [ ] **Step 5:** Commit ("GUIDE7: Explain beside every routed message"); push.

### Task 5: Notebook's Guide link (design 5.7)

**Files:**
- Modify: `src/app/shell/notebook/library/NotebookFileBackstage.tsx` (a "Guide" entry after Trash in the "Notebook File sections" nav, using `GuideLink article="write"` styled as the nav's buttons), its UI test file
- Modify: `src/lib/guide/content/notebook.ts` (one sentence in `library/save` or `write/structure` naming the File menu's Guide entry)

- [ ] **Step 1: Write the failing UI test:** opening the File backstage shows a button named "Guide" in the "Notebook File sections" nav; clicking it calls the context with `('write', undefined)`.
- [ ] **Step 2:** Run it by name. Expected: FAIL.
- [ ] **Step 3:** Add the entry (it closes the backstage first, then opens the Guide).
- [ ] **Step 4:** Run it and the Guide content tests. Expected: PASS.
- [ ] **Step 5:** Commit ("GUIDE7: a Guide entry in Notebook's File menu"); push.

### Task 6: Browser checks: every example and every route (design 5.2, 5.5)

**Files:**
- Create: `e2e/guide7-examples.spec.ts`, `e2e/guide7-routes.spec.ts`
- Modify: `e2e/helpers.ts` (move `article` and `launch` from `guide-reference3.spec.ts` here as `openGuideArticle(page, query, title)` and `launchGuideExample(page, id)`; `guide-reference3` imports them)

**Interfaces:**
- Consumes: `GUIDE_ARTICLES` and `example.shows` (Task 2), `MESSAGE_LINKS` (Task 3).

- [ ] **Step 1: Write `guide7-examples.spec.ts`:** `installClipboardCapture`; for each of the 38 examples, open its article (search by the example's title), press Open in New Tab, then:
  - Equation: Solve, wait for `new-equation-answer` with `data-checked="yes"`, press Copy LaTeX, read `window.__calcwizClipboardText`, expect each `shows` fragment;
  - Integration: Integrate, wait for `integration-result`; for an error outcome expect the title; otherwise press Copy LaTeX / Copy conclusion and expect each fragment;
  - Graph: wait for `.graph-status` "Ready" and expect the scene's rows to report the `shows` kinds (the rows' kind attribute or the scene test ids `guide-reference3` uses — add a `data-item-kind` attribute on the expression row if none exists; that is a test hook, not a visible change).
  - Screenshot each answer to `info.outputPath(id + '.png')`.
- [ ] **Step 2: Write `guide7-routes.spec.ts`:**
  - each page Guide link (Equation 3, Graphing 2, Integration 2, Settings 1, History 1, Notebook File 1) opens the Guide with the expected `.guide-panel-header h2` and the section scrolled into view;
  - each `MESSAGE_LINKS` message typed into the Guide's search lists its article, and choosing it opens the section;
  - each Explain a browser test can produce (Equation: an inequality in Complex, no unknown; Graphing: bad bounds, unfinished piecewise; Integration: the `independent` example, the saved-file mismatch; Notebook: indentation of mixed selection; the History notices by seeding storage as `history-persistence-parity` does) opens its section — once with no Guide tab open and once with a Guide tab showing another article (Review Focus 4);
  - at 360 × 740 with touch: each of those messages' containers has `scrollWidth <= clientWidth + 1` and the Explain chip is inside the viewport (Review Focus 3).
- [ ] **Step 3:** `npm run build`, then `npx playwright test e2e/guide7-examples.spec.ts e2e/guide7-routes.spec.ts e2e/guide-reference3.spec.ts --project=chromium`. Expected: PASS. Any failure is classified: a spec fault (fix the spec), a Guide fault (fix the text), or an app fault (5.8 rule).
- [ ] **Step 4:** Send the example screenshots to the owner (evidence for Task 10). Commit ("GUIDE7: browser checks for examples and routes"); push.

### Task 7: The control census (design 5.3)

**Files:**
- Create: `src/lib/guide/control-names.ts` and `src/lib/guide/control-names.test.ts` (the pure parts, shared with Task 8), `e2e/guide7/census.ts` (the browser collector), `e2e/guide7-census.spec.ts`
- Create: `src/lib/guide/controls.ts`
- Modify: Guide content files, for each undocumented control

**Interfaces:**
- Produces:
  - `type CensusRole = 'button' | 'link' | 'menuitem' | 'tab' | 'checkbox' | 'radio' | 'switch' | 'textbox' | 'combobox' | 'slider' | 'spinbutton'`;
  - in `control-names.ts`: `normaliseControlName(name: string): string` — trim, collapse spaces, drop a trailing `: <state>`, replace digit runs with `#`; `isUserContent(page: CensusPage, role: CensusRole, name: string): boolean` — true for Notebook document titles, History rows' math, graph expression rows' source, tab titles the person typed; each rule with a one-line reason comment;
  - in `e2e/guide7/census.ts`: `collectControls(page: Page, censusPage: CensusPage): Promise<{ page: CensusPage; role: CensusRole; name: string }[]>` — visible elements only (not `hidden`, not `aria-hidden`, non-zero box), by computed role and accessible name, normalised, user content dropped;
  - in `controls.ts`: `type CensusPage = 'equation' | 'graphing' | 'integration' | 'notebook' | 'history' | 'settings' | 'guide' | 'tabs'`; `GUIDE_CONTROLS: readonly { page: CensusPage; role: CensusRole; name: string; section?: string; reason?: string }[]` — each entry has exactly one of `section` (an `article/section` path) or `reason`.

- [ ] **Step 1: Write the failing unit tests** `control-names.test.ts`:

```ts
expect(normaliseControlName('Line and paragraph spacing: Default')).toBe('Line and paragraph spacing');
expect(normaliseControlName('Close  Equation 2')).toBe('Close Equation #');
expect(normaliseControlName('Solve')).toBe('Solve');
```
plus: every `GUIDE_CONTROLS` section path resolves to an existing article and section; no entry has both or neither of `section` and `reason`; no duplicate `(page, role, name)`.
- [ ] **Step 2:** Run `npx vitest run src/lib/guide/control-names.test.ts`. Expected: FAIL (module not found).
- [ ] **Step 3:** Implement the normaliser and collector. Write `guide7-census.spec.ts` to open each state of design 5.3 at 1280 × 800 and at 360 × 740 touch (History seeded as `history-persistence-parity` does), collect, de-duplicate, and in a first mode (`GUIDE7_CENSUS_WRITE=1`) write the raw set to the test output instead of asserting.
- [ ] **Step 4:** Run the census in write mode; build `controls.ts` from the raw set, mapping each control to the section that explains it or to a reason. A control with no section and no honest reason gets a sentence in the Guide where a reader would look, then its section.
- [ ] **Step 5:** Switch the spec to assert: drawn ⊆ list (message: page, role, name), and list ⊆ drawn across all states. Run `npx vitest run src/lib/guide/control-names.test.ts` and `npx playwright test e2e/guide7-census.spec.ts --project=chromium`. Expected: PASS.
- [ ] **Step 6:** Faults found along the way follow the 5.8 rule; each fix carries its test. Commit ("GUIDE7: control census and its list", plus separate commits for Guide sentences and fixes); push.

### Task 8: The source scan (design 5.4)

**Files:**
- Create: `src/lib/guide/control-scan.ts` (pure extractor), `src/lib/guide/control-scan.test.ts`
- Modify: `src/lib/guide/controls.ts` (`CONTROLS_ELSEWHERE`, `CONTROL_SCAN_EXCEPTIONS`)

**Interfaces:**
- Consumes: `GUIDE_CONTROLS` (`controls.ts`) and `normaliseControlName` (`control-names.ts`), both from Task 7.
- Produces:
  - `scanLabels(source: string): string[]` — string literals of JSX `aria-label`, `title` and `label` attributes, literal text children of `<button>`, `<a>`, `<option>`, and `label:` properties of object literals; template literals and expressions are skipped (the census sees those);
  - `CONTROLS_ELSEWHERE: readonly { name: string; where: 'desktop' | 'error state' | string; section: string; reason: string }[]`;
  - `CONTROL_SCAN_EXCEPTIONS: readonly { name: string; reason: string }[]`.

- [ ] **Step 1: Write the failing tests:** `scanLabels` on a fixture string returns the attribute and text labels and skips `{expr}` and template literals; then the scan over `src/app/**/*.{ts,tsx}` and `src/components/**/*.tsx` (non-test): every normalised label is in `GUIDE_CONTROLS` names, `CONTROLS_ELSEWHERE` or `CONTROL_SCAN_EXCEPTIONS`; every exception and elsewhere entry is still found by the scan (no stale entries).
- [ ] **Step 2:** Run `npx vitest run src/lib/guide/control-scan.test.ts`. Expected: FAIL listing unlisted labels.
- [ ] **Step 3:** Implement; fill `CONTROLS_ELSEWHERE` (the three desktop-check rows of `coverage.ts`'s audit belong here with their sections) and `CONTROL_SCAN_EXCEPTIONS`, each with a reason; an unexplained label gets a Guide sentence as in Task 7.
- [ ] **Step 4:** Run the scan test and Task 7's unit tests. Expected: PASS.
- [ ] **Step 5:** Commit ("GUIDE7: source scan of control labels"); push.

### Task 9: CI runs every Guide spec (design 5.9)

**Files:**
- Modify: `.github/workflows/ci.yml` (the "Run focused browser smoke" step), `tools/ci-gate-alignment-core.mjs`, `tools/validate-ci-gate-alignment.test.mjs`

**Interfaces:**
- Produces: `GUIDE_BROWSER_SPECS = ['e2e/guide-page.spec.ts', 'e2e/guide6.spec.ts', 'e2e/guide-reference3.spec.ts', 'e2e/guide7-examples.spec.ts', 'e2e/guide7-routes.spec.ts', 'e2e/guide7-census.spec.ts']` in the alignment core; the gate fails when the e2e-linux job's Playwright command misses one.

- [ ] **Step 1: Write the failing test** in `validate-ci-gate-alignment.test.mjs`: a fixture workflow whose smoke step lacks `e2e/guide7-census.spec.ts` is rejected with a message naming it; the real workflow passes.
- [ ] **Step 2:** Run `npm run test:ci-gate-alignment`. Expected: FAIL.
- [ ] **Step 3:** Add the constant and check; extend the CI command to `npx playwright test e2e/history-persistence-parity.spec.ts ${GUIDE_BROWSER_SPECS} --project=chromium`.
- [ ] **Step 4:** Run `npm run test:ci-gate-alignment` and the other static gates one by one. Expected: PASS.
- [ ] **Step 5:** Commit ("GUIDE7: CI runs every Guide browser spec"); push. The added CI time is read from the first CI run and recorded (estimate 6–9 minutes).

### Task 10: The owner's read, audit and close (design 5.10)

**Files:**
- Create: `docs/architecture/guide/guide7-audit.md`; dossier `completion-report.md`, `verification-summary.md`, `manual-checklist.md`, `commit-log.md`
- Modify: `src/lib/guide/coverage.ts` (audit rows' evidence gains `guide7`), `docs/architecture/guide/guide-plan.md`, `.memory/{decisions,current-state,open-questions}.md`, the journal

- [ ] **Step 1:** For each chapter (domain), capture every article at 1280 × 800 and at 360 px touch, with its examples' shown answers from Task 6; send them with a short checklist per chapter.
- [ ] **Step 2:** For each reply, fix (with a test) or record under the 5.8 rule; the audit records each chapter's sign-off date.
- [ ] **Step 3:** Run the Guide unit tests, the Guide browser specs, lint, the static gates one by one, `npm run test:memory-protocol`. Expected: PASS.
- [ ] **Step 4:** Commit records; push. Ask the owner for the pull request. GUIDE7 is done when CI passes with every Guide spec and every chapter is signed off.

## Self-review

- Spec coverage: 5.1 → T2; 5.2 → T6; 5.3 → T7; 5.4 → T8; 5.5 → T6 (browser) and T4 (component tests for desktop and forced faults); 5.6 → T3, T4; 5.7 → T5; 5.8 → the fault rule in Global Constraints, applied in T6–T10; 5.9 → T9; 5.10 → T10; §2 decisions recorded in T1.
- Calls of mine the owner may correct: the Equation withdrawal route (T3); the Menu sign exempt from Explain (T4); Integration's "Understand this message" renamed "Explain" (T4); the Notebook entry labelled "Guide" in the File nav (T5); a `data-item-kind` test hook on graph rows if needed (T6); digits normalised to `#` in control names (T7).
