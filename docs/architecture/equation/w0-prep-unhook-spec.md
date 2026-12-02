# W0-PREP — Unhook the Locked Workspaces from Startup

Date: 2026-12-02. Status: **built** (the first gate of the [Phase 2 roadmap](equation-phase2-roadmap.md)).

## 1. Decision

The workspaces marked "Unavailable: being rebuilt" stay locked:
- Calculate;
- Calculus;
- Trigonometry;
- Geometry;
- Statistics;
- Matrix, Vector and Table.

**Their code is kept but no longer loads at startup** (user decision, 2026-12-02: unhook, not delete). Approaches, as decided by the user:
- **inert stand-ins** (not cutting the locked workspaces out of AppMain, and not lazy runtime hosts);
- **a permanent startup-closure guard test;**
- **the defaults moved into small `defaults.ts` files** shared by the real hooks and the stand-ins.

## 2. What loaded before

`AppMain` called the locked workspaces' runtime hooks on every render and spread about 470 of their values into the routers, panels and tab state. The locked modes can't be opened: `refuseUnavailableMode` refuses every route. Even so, the hooks pulled in their parsers, serializers, examples and request builders through static imports.

**Measured** (static import closure from `src/main.tsx`, our own code only): 357 modules and 2,306 KB of source before; **310 modules and 1,846 KB after**.

## 3. Design

- **Stand-ins (`src/app/runtime/dormant/`), one per locked hook:**
  - `useDormantCalculusRuntime`, `useDormantCalculateRuntime`, `useDormantTrigonometryRuntime`, `useDormantStatisticsRuntime`, `useDormantGeometryRuntime`, `useDormantLinearAlgebraTableShellRuntime`.
  - Each takes the real hook's parameters and returns its exact type, written as `ReturnType<typeof useXRuntime>` through `import type`. That import is erased from the bundle, so `tsc -b` keeps the kept code compiling and still matching.
  - **Values:** the real starting values.
  - **Setters and actions:** do nothing.
  - **Navigation and History restore:** return to the launcher.
  - **`capture…SurfaceState`:** returns the starting surface state.
  - No math, and nothing copied from the old engines.
  - `useRetiredEquationRuntime` was already a stand-in and is unchanged.
- **Defaults moved.** The plain starting constants moved unchanged into:
  - `lib/trigonometry/defaults.ts`;
  - `lib/statistics/defaults.ts`;
  - `lib/geometry/defaults.ts`;
  - `lib/calculus/workspace/defaults.ts`;
  - `lib/calculus/calculus-workbench-defaults.ts`;
  - `app/runtime/table-defaults.ts`.

  The original modules import them back and re-export them, so every existing importer is unchanged.
- **AppMain:**
  - the six hook calls now use the stand-ins;
  - `CalculateWorkspace` is lazy, like the other locked workspaces.
- **The guard** (`tools/startup-closure-core.mjs`, `npm run test:startup-closure`, a static gate in `ci-linux` and the release workflow):
  - It walks the static value imports from `src/main.tsx` and fails if a listed dormant module is reachable. The failure names the import chain.
  - It also fails if a listed module no longer exists, so the list cannot go stale.
  - When a workspace is rebuilt and its new runtime is hooked in, its entries are removed in the same change.

## 4. Kept at startup, by design

- **Small pieces** (about 2 KB):
  - `getAlgebraTransformLabel` and `getCalculusProvenanceBadge` have no runtime imports;
  - `namedVariableEditorLatex` is used by the Variables panel, which is open.
- **Shared by open pages,** for example `lib/algebra/variable-*` and the editor's calculus request readers.
- **Still imported directly by AppMain** (about 64 KB): the four navigation modules of the locked workspaces (`lib/{calculus/workspace,geometry,statistics,trigonometry}/navigation.ts`), used by the mode strip, menus and hotkeys. Moving them was outside this gate.
- **The stand-ins' real starting values** (about 12 KB): the moved defaults, and the linear-algebra named-value helpers.

## 5. Not reproduced, and why it is safe

- **Persistence.** The calculator-memory snapshot saves `session: {}` and none of the locked state. The locked values only marked memory dirty. Nothing saved is lost.
- **History.** The October retirement wiped the old entries, and replaying into a locked mode is refused.
- **Effects.** The real hooks' effects only copied state into refs. There were no loads, workers or registrations.
- **Derived display strings** (the Statistics dataset text, points text and sync summary) are empty in the stand-in, because deriving them would load the formatting code. The workspace cannot be opened, so they are never shown.

## 6. Evidence

See the session dossier `.memory/sessions/2026-12/2026-12-02/2026-12-02__w0-prep-unhook/`. It holds the bundle report before and after, the test results, and the Playwright smoke test.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
