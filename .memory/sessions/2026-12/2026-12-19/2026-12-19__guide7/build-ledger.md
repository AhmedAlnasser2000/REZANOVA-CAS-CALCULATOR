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
