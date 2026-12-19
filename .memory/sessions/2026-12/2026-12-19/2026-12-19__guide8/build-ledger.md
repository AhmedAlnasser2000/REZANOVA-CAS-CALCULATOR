# SDD ledger — plan: /home/user/REZANOVA-CAS-CALCULATOR/.memory/sessions/2026-12/2026-12-19/2026-12-19__guide8/plan.md

Spec: docs/architecture/guide/guide8-plan.md (approved 2026-12-19). Owner's go to build: "yes start building" (2026-12-19).

Pre-flight:
- T1 → T2: T1 produces useGraphPageMotion({controller, cssSize, workspaceContext}) → {motion, saveRealView} and fixedView on GraphViewportHost/GraphSvgViewport; T2 consumes both. Consistent.
- T2 → T3: T3 adds the picture to the same example card T2 extends; T3 puts the parabola's picture above Try it here. Consistent.
- T3 → T4: T4 extends e2e/guide8.spec.ts created in T3. Consistent.
Task 1: Ruling: useGraphPageMotion also returns controllerRef — the Graph page passes it to every GraphExpressionRowHost and the live graph will too; returning it avoids a second ref tracking the same controller — if wrong, one more line in each caller.
Task 1: Ruling: in a fixed view the wheel listener returns before preventDefault (the article scrolls with the wheel), and the cursor is the default arrow rather than grab — a view that cannot be dragged should not look draggable — cosmetic if wrong.
Task 1: mutations: removing each of the three fixed-view guards (wheel, drag, release) fails the new test.
