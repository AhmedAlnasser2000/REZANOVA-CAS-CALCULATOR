# SDD ledger — plan: /home/user/REZANOVA-CAS-CALCULATOR/.memory/sessions/2026-12/2026-12-19/2026-12-19__guide8/plan.md

Spec: docs/architecture/guide/guide8-plan.md (approved 2026-12-19). Owner's go to build: "yes start building" (2026-12-19).

Pre-flight:
- T1 → T2: T1 produces useGraphPageMotion({controller, cssSize, workspaceContext}) → {motion, saveRealView} and fixedView on GraphViewportHost/GraphSvgViewport; T2 consumes both. Consistent.
- T2 → T3: T3 adds the picture to the same example card T2 extends; T3 puts the parabola's picture above Try it here. Consistent.
- T3 → T4: T4 extends e2e/guide8.spec.ts created in T3. Consistent.
Task 1: Ruling: useGraphPageMotion also returns controllerRef — the Graph page passes it to every GraphExpressionRowHost and the live graph will too; returning it avoids a second ref tracking the same controller — if wrong, one more line in each caller.
Task 1: Ruling: in a fixed view the wheel listener returns before preventDefault (the article scrolls with the wheel), and the cursor is the default arrow rather than grab — a view that cannot be dragged should not look draggable — cosmetic if wrong.
Task 1: mutations: removing each of the three fixed-view guards (wheel, drag, release) fails the new test.
Task 1: complete (commits 77b03f8..08d9259, tests: npx vitest run --config vitest.ui.config.ts src/app/graphing → exit 0 —    Duration  26.86s (tests 82%, import 9%, environment 6%, transform 2%, setup 1%) (log: task-1-tests.log))
Task 2: Ruling: the store lives in its own module (live-graph-store.ts, type-only imports) and takes the fresh-session builder as an argument (start(id, fresh), reset(id, fresh)) — the shell clears it when the Guide tab closes without loading Graphing code — if wrong, callers pass one extra argument.
Task 2: Ruling: point sets draw in place; only piecewise and real-surface rows (and a complex view) show "Open in New Tab to edit this kind of row." — the Graph page has no separate point-list editor, so a point set needs none — if wrong, one condition in needsGraphTab.
Task 2: Ruling: the live graph composes GraphExpressionRow directly (not GraphExpressionRowHost); GraphExpressionRow draws Delete, the piecewise expander and the surface expander only when their actions are given (the Graph page always gives them, so it is unchanged); GraphViewportHost hides the 2D/3D switch in a fixed view — the design excludes removing rows and editors, and a fixed view is 2D — if wrong, three conditionals in Graph files.
Task 2: Ruling: an emptied row stays in the live graph (the Graph page drops it on blur) — the live graph cannot add rows back — if wrong, the reader needs Reset to recover the row.
Task 2: Ruling: returning to the article or the Guide tab shows the card closed; Try it here brings back the reader's edits; nothing samples until pressed — keeps "reading starts no computation" strict — if wrong, one useState initialiser.
Task 2: Ruling: focus after Try it here goes to the live graph region, not the first row — a phone keyboard opens only when a row is tapped — if wrong, one focus target.
Task 2: Ruling: the live container also carries the Graph page's graph-page class, so its rows and viewport get the Graph look and theme variables without new colour literals — if wrong, styles need a shared variable scope in graphing.css.
Task 2: Ruling: while the example is live, the card's own Open in New Tab is hidden; the live graph's Open in New Tab carries the current rows — two buttons with one name and different results would confuse — if wrong, one condition.
Task 2: Ruling: the scan entry for Try it here goes to CONTROLS_ELSEWHERE now (the census opens another article), with the graph/slider sentence; Task 3 moves the live controls into the census — keeps the scan green per task — if wrong, Task 3 changes it anyway.
Task 2: note: e2e/graphing-minimum-visible.spec.ts "keeps nested MathLive group and text selection readable" fails before and after GUIDE8: it expects the old minifier's "rgba(85, 152, 255, .38)" and the build writes "#5598ff61"; not in CI's e2e job; recorded, not fixed here.
Task 2: browser smoke (scratch, not committed): Try it here draws the parabola touching the axis at x = -1, status Ready, no page errors, desktop and 360 px.
