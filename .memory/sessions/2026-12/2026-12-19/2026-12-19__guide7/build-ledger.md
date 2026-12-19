# SDD ledger — plan: .memory/sessions/2026-12/2026-12-19/2026-12-19__guide7/plan.md

Executor: inline (owner: "Build as planned (Recommended)"; earlier "approved, ask me where needed"). Branch claude/guide7 from main c77c4b2e. Spec: docs/architecture/guide/guide7-plan.md.

Setup rulings:
- Ruling: the ledger is kept in the plan workspace and copied to the dossier as build-ledger.md with each task's commit, as TRUSTED-TYPES1 did — the workspace is git-ignored and would be lost with the container — none.
- Ruling: owner answers fold into the plan: the Menu sign is exempt from Explain (EXPLAIN_EXEMPT), Equation's withdrawal routes to answer/status (28 routes) — as the owner chose — none.
- Ruling: no final-review subagent (standing owner instruction: no agents unless asked); the final review is a self-review — weaker than a fresh reviewer; the owner decides.
- Ruling: owner pronouns in the design were made neutral (he/his → the owner's) — the owner's pronouns are not stated — none.

Pre-flight (shared interfaces):
- T2 -> T6: T2 produces GuideExample.shows (Equation/Integration copy fragments, error title, Graph item kinds); T6 reads Copy LaTeX in the browser and needs each row's kind visible to the test. Found: graph rows may expose no kind; T6 may add a data-item-kind hook (plan allows). No conflict.
- T3 -> T4: GuideExplain({message, scope}), MESSAGE_LINKS 3-tuples, MessageScope. T4 needs GuideLinkContext around AppMain's notices (they sit outside the Provider today); T4 moves the Provider. No conflict.
- T3 -> T6: MESSAGE_LINKS for search-route checks; 28 entries after T3. No conflict.
- T5 -> T6: Notebook's File-menu Guide entry is one of the page links T6 opens. No conflict.
- T7 -> T8: controls.ts (GUIDE_CONTROLS, CensusPage, CensusRole) and control-names.ts (normaliseControlName); T8 adds CONTROLS_ELSEWHERE and CONTROL_SCAN_EXCEPTIONS to controls.ts. No conflict.
- T6, T7 -> T9: spec file names e2e/guide7-examples.spec.ts, e2e/guide7-routes.spec.ts, e2e/guide7-census.spec.ts. No conflict.
Task 1: complete (commits ffdd15f..e44697a, tests: npm run -s test:memory-protocol → exit 0 — journal coverage passed (1 day(s) with commits on this branch, each with an entry) (log: task-1-tests.log))
- note: Task 1's commit was amended to carry the ledger; its real head is 455f1444 (the line above names the pre-amend e44697a). Later tasks commit the ledger in a following commit, not by amending.
- Task 2: Ruling: Integration's fragments are taken from the Copy LaTeX text (readIntegrationPresentation(document).copy()), the same text the button copies — the browser check reads the same text — none.
- Task 2: note: the probe found rational's answer is a root sum whose logs are log(x ± i), matching the Guide's text (roots i and −i); no fault.
Task 2: complete (commits 455f144..cf9cd5b, tests: npx vitest run src/lib/guide → exit 0 —    Duration  1.85s (tests 62%, import 27%, transform 10%, worker 1%) (log: task-2-tests.log))
- Task 3: Ruling: the Explain styles live in guide.css (where the Guide's chip styles were consolidated in G2), not shell.css as the plan said — guide.css is loaded app-wide through App.css — none.
- Task 3: Ruling: the Explain link gets its own class (GuideLink gains an optional className, default 'guide-chip') instead of overriding the chip — overriding broke stylelint's specificity order rule — none; every other GuideLink keeps 'guide-chip'.
- Task 3: Ruling: GuideExplain draws nothing when no Guide opener is in context (not even its wrapper) — an empty span would add a gap beside messages drawn outside the Guide's provider — none.
- Task 3: note: route lookup folds case, dashes (— – −), spacing and NFKC before matching; the longest routed text in the scope wins.
Task 3: complete (commits cf9cd5b..49b3e8c, tests: bash -c 'npx vitest run src/lib/guide && npx vitest run --config vitest.ui.config.ts src/app/shell/GuideExplain.ui.test.tsx' → exit 0 —    Duration  840ms (environment 58%, tests 24%, setup 12%, transform 3%, import 1%, worker 1%) (log: task-3-tests.log))
- Task 4: Ruling: Equation's existing links beside its two routed messages ("Why Real?" and "Choose a name") stay; the source check accepts a GuideLink to the route's own section as well as GuideExplain — they already open the right sections with more telling labels — cost if wrong: two labels differ from "Explain".
- Task 4: Ruling: Integration's "Understand this message" becomes GuideExplain with fallbackArticle="integration-help", so error titles without a route (e.g. "Invalid input") still open the article top as before — keeps every link the page had — none.
- Task 4: Ruling: the indentation message is exempt (EXPLAIN_EXEMPT): it is only the tooltip of the ribbon's indent buttons, and a link would join the ribbon and come and go with the selection — follows the owner's Menu answer — cost if wrong: that message keeps only its Guide search route. To raise with the owner.
- Task 4: Ruling: "Portable Notebook packages are available in the desktop app" was only a tooltip on two disabled buttons; on the web it is now also a short note under them in the File backstage, with Explain — touch screens show no tooltips — cost if wrong: one line of text in Notebook's File view on the web. To raise with the owner.
- Task 4: Ruling: GuideLinkContext.Provider in AppMain moved up to wrap the app notices (they sat outside it) — needed for the History notices' Explain — none; WorkspaceTabs stays outside.
- Task 4: Ruling: no literal space before an Explain link; its CSS margin spaces it — a literal space stayed in the text when no Guide is present and broke an exact-text test — none.
- Task 4: note: the per-site UI tests (open failure, failed save, desktop-only packages, editor crash, fallback) each failed when their Explain line was removed (6 mutations, all caught); the source check failed before placement with all 31 drawing sites listed.
Task 4: complete (commits 49b3e8c..b4e2558, tests: bash -c 'npx vitest run src/lib/guide && npx vitest run --config vitest.ui.config.ts src/app/shell/GuideExplain.ui.test.tsx src/app/shell/NotebookPage.recovery.ui.test.tsx src/components/MathEditor.ui.test.tsx src/app/new-equation/NewEquationAnswer.ui.test.tsx src/AppMain.status.ui.test.tsx && npx vitest run --config vitest.ui.config.ts src/app/shell/notebook/library/NotebookLibrary.ui.test.tsx -t "explains desktop-only packages"' → exit 0 —    Duration  2.15s (tests 45%, import 21%, environment 20%, transform 10%, setup 4%) (log: task-4-tests.log))
- Task 5: Ruling: the test expects openGuide('write') (no second argument) rather than ('write', undefined) — the entry opens the article top, and toHaveBeenCalledWith tells a missing argument from undefined — none.
- Task 5: Ruling: the Guide entry is the last button in the File view's section list and closes the File view (without restoring focus) before opening the Guide; it uses the list's own button style — none.
- Task 5: Ruling: the Guide sentence naming File → Guide goes in write/structure, the chapter's first section — where a reader lands — none.
