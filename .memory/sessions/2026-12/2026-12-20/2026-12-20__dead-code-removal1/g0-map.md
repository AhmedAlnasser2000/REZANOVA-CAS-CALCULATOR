# DEAD-CODE-REMOVAL1 G0: the map (read-only, 2026-12-20, main `613476ee5`)

Method: the import graph from `src/main.tsx` (workers, WebAssembly `?url` imports, lazy imports followed), every name
checked again by a text search of the repository. Sweep output: `out.json`; test-only detail: `test-only.txt`.

## A. Dead files (remove), with what each removal touches

| File | Lines | Used by | Also touches |
|---|---:|---|---|
| `src/lib/display/printer/equation.ts` | 395 | its own test only | its test `equation.test.ts` |
| `src/lib/display/printer/producer-profile.ts` | ~80 | its own test only | its test; `printer/index.ts`'s re-export; the printer-migration validator's list of the 11 profile names (`tools/printer-migration-registry.mjs` 269–279) and one ratchet test case |
| `src/lib/virtual-keyboard/lessons.ts` | 170 | nothing | nothing |
| `NotebookPictureFormatControls.tsx` | 419 | nothing (kept, decision 3) | allow-listed in the check |

## B. Dead names (remove): 42 values and 18 types, none named anywhere else

Virtual keyboard 5 (milestone labels); app state 3 (schemas); app pages 4; Notebook 9 (model helpers, selection
moves, a rotation list, a type); Graphing 6; Graphing's kept complex-sampling 9; Guide 3; OoE bridge types 13;
others 8 (`warmIntegrationEngine`, `roundedApproxNumberValue`, `containsEquationImaginaryUnitLatex`, `rangeAtOffset`,
`buildOoeStageAttemptTraceEvent`, `requireCanonicalAnswer`, `WorkspaceInstanceStateSlotUpdater`,
`GraphRevisionSetV1`). No test uses any of them.

## C. Test-only names (92), sorted

**Leftovers, to remove with their tests (about 30):**
- the 11 profile functions (file A);
- the old calculator kernel's request types `EvaluateRequest`, `GuardedSolveRequest`, `RuntimeExecutionProfile`,
  `AbsoluteValueEquationFamilyKind` (April; only `runtime-contracts.test.ts`);
- the old Equation engine's complex readback `complexPrincipalRootReadback`, `complexAllRootsReadback`,
  `areComplexClose` (COMPLEX-CORE1, June);
- `isShellModeAvailable` (the removed calculator shell's modes);
- the first Guide's `getGuideParentRoute`, `moveGuideIndex` (March baseline);
- `trimHarmlessTrailingMathSpacing` (EDITOR-KEYFLOW1, never called);
- `formatPendingRuntimeStatusLabel`, `formatReadyRuntimeElapsedLabel` (June timer labels, replaced);
- OoE helpers only their own tests call: `listBuiltinOoePlanDescriptors`, `listBuiltinOoeHostDescriptors`,
  `assessOoeCommitWithoutJob`, `runtimeShellEvidenceLines`, `getLatestOoeEvent`, `configureOoeEventLimit`;
- `getCompartmentManifestEntry`, `SINGLETON_PAGE_SURFACE_POLICIES`.

**Staged, to keep (about 22):**
- Equation: `rebuildProblemRecord`, `sameProblem` (W0B-2: "History's use of it is the H gate");
- Notebook (its rebuild, as decision 3): the math-aware text actions (4), `NOTEBOOK_PACKAGE_BOUNDARY`,
  `migrateNotebookVersionSnapshotV1`, `createInMemoryNotebookPersistencePort`;
- Graphing (an active session): the piecewise branch helpers (2), `hitTestGraphScene`, the document and contract
  validators (6), `validateSampledSceneRuntime`, `validateGraphAnalysisRequest`, `evaluateCompiledGraphExpression`,
  `inspectHeadlessGraphScene`.

**Test infrastructure, to keep (about 40):** the reset, clear and statistics hooks (module loader, Notebook node
views, the markup cache, the offline app, the OoE outbox, job registry and diagnostics); helpers the validators, the
golden harness and tools import (`collectCanonicalResultMathValues`, `resolveCanonicalResultForConsumer`, the MathJSON
route registry, `createCanonicalRuntimeResult`, `summarizeCanonicalRuntimeOutcome`, the graph workloads, the
performance gate, the runtime probes, `minimumSamplingLimits`); the surface-protocol spine's OoE subscriptions;
`findUnsafe` (TRUSTED-TYPES1); the clipboard capability audit; `isGraphWorkspaceSessionState`,
`APP_PAGE_WORKSPACE_KINDS`, `OOE_EVENT_COMPARTMENT_OPTIONS`.

## D. Export clutter

- Re-exports: 144 unused by the app; **71 imported by nothing (remove)**, 73 imported through the index by tests or
  tools (keep).
- `export` on names used only in their own file: 672; **485 imported by nothing else (drop the keyword)**, 187
  imported by a test or tool (keep). The 485 sit in 171 files: Graphing 160 (`src/lib/graphing` 125,
  `src/app/graphing` 35), Notebook 89, OoE 42, result contract 32, shell 25, the rest under 25 each.

## E. Packages

`decimal.js` and `@typescript-eslint/eslint-plugin` leave `package.json`; both stay in the lock file as dependencies of
Compute Engine and `typescript-eslint`, so nothing installed changes.

## F. Stale tooling found on the way (outside the app)

The printer-migration validator (`npm run test:printer-migration`, in the static gate list) still scans current code,
but its registry keeps producer slices of removed workspaces (each counting 0) and matchers for folders that no longer
exist (`src/lib/equation/guarded/`, `src/lib/labs/`).

## G. The owner's answers (2026-12-20)

1. The stale validator entries: cleaned, and the validator's parts left with nothing to do trimmed.
2. Notebook's 9 dead names: removed; its toolbar and staged names stay.
3. Graphing's export clutter: left to its session.
4. The test-only sorting: approved after the full list (36 leftovers, 21 staged, 35 test infrastructure).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
