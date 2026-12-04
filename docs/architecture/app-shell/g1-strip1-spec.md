# G1 STRIP1 — Remove the Eight Locked Workspaces

Date: 2026-12-04. Status: **built** (the first gate of the [strip-and-theme pause](strip-theme-pause-roadmap.md)).

## 1. Decision

These workspaces were already locked ("Unavailable: being rebuilt"): they could not be opened, did not run at startup (W0-PREP), and their tests were out of CI. G1 removes their code:
- Calculate;
- Table;
- Matrix and Vector;
- Trigonometry;
- Geometry;
- Statistics;
- Labs;
- the old Equation's leftovers.

Old Calculus and the calculator shell stay; another agent removes them next (OLD-CODE-REMOVAL, §9).

User decisions (2026-12-04):

| Topic | Decision |
| --- | --- |
| What stays | the mode IDs, the greyed launcher entries and the "Unavailable: being rebuilt" sign |
| Old code | git tag `pre-strip1` on the last `main` commit before removal (§2) |
| Calculate | removed whole; old Calculus's calls into it are stubbed with `retiredEngineStop()` |
| Shared files left with no users | deleted |
| Old Equation's leftovers | removed too |
| npm packages | `echarts`, `ml-matrix` and the four `@stdlib/stats-base-dists-*` packages removed |
| Settings | angle unit, complex exact form, and the old Equation's answer mode, domain intent and auto-switch removed (web and desktop); their replacements are to be discussed |
| History | the removed modes' seeds and the replay snapshot's removed settings are dropped, because the old records were wiped |
| Old Calculus's derivative family | its route `calculus.derivatives` is retired now, because Calculate's engine computed it |
| Controls | §5 |
| Pull request | one, with two commits, merged with a merge commit |

## 2. The tag

`pre-strip1` points at `e08ca8632d5b262e28da62665ec36988384429a0` on `main` ("Records: the Equation page's look, the theme token contract and the strip-and-theme pause (#65)"), the commit G1 branches from. It keeps the last version that held this code. A rebuilt workspace is written new, never restored from the tag.

## 3. What was removed

Against `e08ca863`, the strip deletes 518 files: 171 of them tests and browser specs, and about 108,000 lines under `src/`. Files reachable from the app entry fell from 1,561 to 1,249, and no file was left without users.

- **Workspaces:**
  - `src/lib/{statistics,trigonometry,geometry,linear-algebra,labs}/`;
  - `src/lib/modes/` for these modes, with their worker clients and entrypoints;
  - their screens in `src/app/workspaces/` and `src/app/shell/statistics/`;
  - their runtimes and five dormant stand-ins in `src/app/runtime/`;
  - `LabsPanel` and `SignedNumberInput`.
- **The old Equation's leftovers:** `useRetiredEquationRuntime`, `runtimeControllers` and the `'equation'` branches of the routers.
- **Code that was already dead:** `appFlowHandlers`, `modeActionHandlers`, `modeReset`, `focusRouting` and `solveSummary`.
- **Shared files left with no users:** 95, of them 20 tests that only tested them, found by an import-graph walk. They include:
  - the old `math-engine`, semantic planner and `math-analysis`;
  - the algebra transform, transform core, variable core and absolute-value modules;
  - the symbolic engine's radical, power-log and orchestrator;
  - the kernel's runtime envelope, policy and profile;
  - the OOE pilots for these modes;
  - `calculus/engine/eval.ts` and `mathjson-evidence.ts`, which only `math-engine` used.
- **App code cut from kept files:**
  - In `AppMain`: the lazy screens, adapters, badges, display props and keyboard layouts for these modes.
  - In the routers (`keypadRouter`, `softActionRouter`, `primaryActionRouter`, `expressionRouting`, `guideExampleLaunchActions`, `launcherWorkspaceActions`, `modeGuideRouting`): everything except the launcher, Guide and old Calculus. `editorRuntimeControl` went whole.
  - In the display and tabs: their branches in `DisplayPanel`, `DisplayEditorSurface`, `DisplayOutcomeShell` and `DisplayPreviewSurface`, `WorkspaceLowerPanel` (the Statistics dock), and their adapters in the tab and surface runtimes.
  - In the mode strip and keypad: `ModeStrip`'s mode tabs and quick toggles, and the keypad's matrix and vector rows and `cycle-angle` key.
- **Compartments:** their entries in `src/lib/compartments/manifest.ts`. Pages hold the hidden mode `'calculate'` and resolve to the App Shell compartment.
- **The Labs build:** the dev plugin and flags in `vite.config.ts`, the catalog scripts and tools, and the "Validate Labs catalog" CI steps.
- **Stylesheets:**
  - `trigonometry.css`, `geometry.css`, `statistics.css`, `linear-algebra.css` and `labs.css` are deleted;
  - from six shared stylesheets, the selectors whose classes lost their last user in this strip are removed (about 200 lines).

  A selector was removed only if `main`'s source mentioned its class and the stripped source did not, so third-party classes such as MathLive's are never touched.
- **Browser specs:** the specs of these workspaces, the four internals specs that drove them (`canonical-current-calculate`, `canonical-current-modern`, `clipboard-capability-audit`, `history-replay-ratchet`), `e2e/linear-algebra-scalar-driver.ts` and twelve unused helpers in `e2e/helpers.ts`.
- **npm packages:** the six above, which took 330 lockfile entries with them. The repository has no licence check; no file references these packages any more.

## 4. What stays

- **Identity and listing:**
  - the mode IDs;
  - the greyed launcher entries and the sign;
  - Rust's mode enum, its History validation and its launcher catalogue;
  - the wire-format mode lists (result `sourceMode`, the clipboard envelope).

  Together these let saved tabs and desktop data from older versions still load.
- **Guide:** examples stay listed; "Open in Tool" is refused with the sign.
- **Shared input:**
  - the virtual-keyboard catalogue (New Equation uses its `'equation'` keyboard);
  - `src/lib/input/calculate-textual-nth-root.ts` (Notebook relies on it);
  - `src/lib/surface-protocol/`.
- **Moved in commit 1, not removed:**
  - `exact-matrix-core` and `dimension-contract` to `src/lib/algebra/exact-matrix/`;
  - Trigonometry's ratio parser and trig matchers to `src/lib/algebra/domain-range/trig-forms.ts`, for the domain proofs.
- **Old Calculus and the calculator shell**, with `keypad.css` and `calculus.css`, until OLD-CODE-REMOVAL.

## 5. Controls

The old calculator key scheme goes:
- **Escape** closes only the topmost open thing (the Menu, Settings, History or Variables panel) and otherwise does nothing; it never navigates.
- **Ctrl+K** (Cmd+K on macOS) opens the Menu, the tab strip's "+" New workspace menu, from anywhere. It is caught in the capture phase, so it also works inside a focused math field. The Menu focuses its first item, moves with the arrow keys, Home and End, and on Escape closes and returns focus to its button.
- **No app-wide F1–F6, Enter or arrow keys.** Pages own their keys.
- **Kept:**
  - Ctrl+G, Ctrl+, and the Menu's own keys;
  - the calculator shell's launcher keys, and the Escape back chains of old Calculus and the developer-only Guide shell mode, which leave with the shell.

The full keyboard map is designed with W0B-1.

Notebook's "Open in tool" with an `'equation'` target opens the Menu; any other removed target gets the refusal notice.

## 6. Settings and saved data

- **Settings removed:** angle unit, complex exact form, the old Equation's answer mode, domain intent and auto-switch. They are gone from:
  - the types and defaults;
  - the Zod schemas;
  - the Settings page and panel;
  - `ModeStrip`;
  - the language strings;
  - the feature-probe registry (now 21 keys);
  - Rust's `Settings`, `SettingsPatch` and sanitizer.
- **Old Calculus** computes in radians: `CALCULUS_ANGLE_UNIT` in `src/app/runtime/calculus-angle-unit.ts`, a module of its own so the dormant Calculus stand-in can read it without loading Calculus's state at startup.
- **Old saved files still load.**
  - The web settings schema strips unknown keys.
  - Rust's serde ignores unknown fields.
  - History rows go through `sanitizeCurrentHistoryEntry` in `src/lib/app-state/tauri.ts`. It deletes these fields and writes the row back:
    - `calculateScreen`, `calculateSeed`;
    - `geometryScreen`, `geometrySeed`;
    - `trigScreen`, `trigSeed`;
    - `statisticsScreen`, `statisticsSeed`;
    - `matrixSeed`, `vectorSeed`;
    - `equationScreen`, `equationSeed`, `equationSolveTarget`, `equationAnswerMode`, `equationDomainIntent`;
    - `complexExactForm`, `numericInterval`;
    - in the replay snapshot: `angleUnit`, `equationAnswerMode`, `equationDomainIntent`, `complexExactForm`.

  Rows keep their `mode`, so they show and are refused as before. Tests: `tauri.test.ts` ("loads older rows and settings that carry fields G1 STRIP1 removed"), `settings.test.ts`, Rust's `loads_older_settings_files_that_carry_the_settings_g1_strip1_removed`, and `e2e/history-persistence-parity.spec.ts`.

## 7. Ratchet retirements

Every change went through the ratchet's own reasoned channel. No floor or frozen hash was loosened for code that still exists.

| Ratchet | Change |
| --- | --- |
| Canonical Result V2 enforcement (`tools/canonical-result-v2-enforcement-baseline.json`) | 42 frozen routes and six V1 producer files moved to `retired` with a reason; five Calculus routes stay frozen. Commit 1 retired `calculus.derivatives` and re-hashed `calculus/workspace/math-values.ts` the same way. The Trigonometry re-hash entry left with its file |
| MathJSON coverage | counts 69/41/110/365 became 20/3/23/62; baseline rewritten with `--accept --reason`; still fully proven, no exemptions |
| Display-contract inversion | seven lanes joined `RETIRED_NATIVE_DOCUMENT_LANES` with reasons; the live-repository test's counts were set to the real ones; baseline rewritten with `--accept --reason` |
| Golden and print hygiene | cases are required for each launcher leaf that opens (`isLauncherEntryAvailable`), not every leaf; the floor is now 17 (55 − 38 removed); baseline rewritten with `--accept --reason` |
| Coverage tests (`coverage.test.ts`, `result-intent-coverage.test.ts`) | counts set to 3 contract golden cases and 20 replay fixtures |
| Canaries (`e2e/canaries/canary-floor.json`) | seven workspaces moved to `retired` with reasons; the coverage check skips retired leaves, which stay listed; canary settings no longer carry the angle unit |
| Startup closure | the removed modules left `DORMANT_STARTUP_MODULES`; Calculus's three stay |
| File sizes | the deleted `AppMain.ui.test.tsx` and `appFlowHandlers.ts` left the baseline and `FROZEN_BASELINE_ENTRIES`; `AppMain.tsx` keeps its frozen cap |
| Retired tests (`tools/retired-workspace-tests.mjs`) | pruned to files that exist: 7 workspace tests, 36 old-engine tests, the `src/app/workspaces/**` folder; no browser specs |
| Seam impact | the removed lanes and paths left the registry, and its tests were moved to old Calculus's result document |
| Compartments | the removed compartments left the manifest; `OoeBackedCompartmentId` is graphing, equation, calculus and the navigation-input kernel |
| Scripts and workflows | `test:workspace-runtime-contracts` pruned; `test:clipboard-capability` and `test:history-replay:browser` removed with their specs, and the weekly workflow's step with them |

## 8. Lockfile note

npm 11.19 dropped the lockfile root's `devEngines` block (Node 24, fail closed) when it rewrote the lockfile; it was restored, and `test:ci-gate-alignment` checks it.

## 9. Handoff to OLD-CODE-REMOVAL

What G1 left for the agent that removes old Calculus and the calculator shell:

- **Calculus:**
  - `src/lib/calculus/`, `src/lib/modes/calculus*`, `src/app/workspaces/` (with Calculus's five retired UI tests);
  - `useCalculusRuntime` and its dormant stand-in;
  - `calculus-angle-unit.ts`, `calculus-runtime-state.ts`, `calculus-origin-request.ts` and `calculus-derivative-source.ts`.
- **The stubs:** `src/lib/calculus/workspace/engine.ts` calls `retiredEngineStop()` where it used to call Calculate. The derivative family (derivative, derivative at a point, implicit derivative) stops up front.
- **The calculator shell:**
  - `AppMain`'s shell half and the routers (`keypadRouter`, `softActionRouter`, `primaryActionRouter`, `expressionRouting`, `windowKeyRouter`'s launcher and back-chain branches);
  - `DisplayPanel` and its surfaces, `KeypadPanel`, `ModeStrip`, `SOFT_MENU_BY_MODE`;
  - `keypad.css`, `calculus.css` and the shell's blocks in the shared stylesheets.
- **Ratchet entries that name Calculus:**
  - the V2 enforcement baseline's last five frozen routes and two frozen files. The shape check requires at least one frozen file, so the baseline needs a decision when they go;
  - `DORMANT_STARTUP_MODULES`;
  - the retired-tests list;
  - the canary floor's `calculus` entry. Its derivative canary now meets the stop and is unrun while Calculus is locked;
  - the display-contract inversion's `calculus` lane;
  - `history-replay/fixtures/v1/calculus.json` (20 fixtures) and the two Calculus golden cases (two of the three contract golden cases; Graphing's is the third).
- **Rust:** the placeholder commands `evaluate_math`, `solve_expression`, `matrix_command`, `vector_command` and `generate_table`, with the `AngleUnit` in their request structs, in `src-tauri/src/lib.rs`.
- **Kernel:** `src/lib/kernel/runtime-hosts.ts` is now reached only by `src/lib/kernel/capabilities.ts`, which was already test-only.

## 10. Evidence

See the session dossier `.memory/sessions/2026-12/2026-12-04/2026-12-04__g1-strip1/`. It holds the gates run, the Playwright checks of the kept pages and the new keys, and the bundle report before and after.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
