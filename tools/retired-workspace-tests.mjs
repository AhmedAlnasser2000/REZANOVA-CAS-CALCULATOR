/**
 * Tests of the retired workspaces, kept on disk but not run (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B, user decisions
 * 2026-10-15). Equation (New Equation), New Integration, Graphing, Notebook, Settings, History and Guide keep their
 * tests; so do the internals (OOE, Surface Protocol, compartments, goldens, ratchets), New Integration and its rebuilt
 * kernel (src/lib/symbolic-engine/integration/core/). Each file comes back when its workspace is rebuilt on a new engine.
 * The old Integration engine's tests and the old Calculus tests were deleted outright (user decision 2026-12-03; their
 * code is removed in its own milestone). G1 STRIP1 (2026-12-04) deleted the Calculate, Trigonometry, Geometry,
 * Statistics, Matrix, Vector, Table and Labs workspaces with their tests and browser specs; what is left here is old
 * Calculus's, the calculator shell's and the old engine's, for OLD-CODE-REMOVAL.
 *
 * Read by vitest.config.ts, vitest.ui.config.ts and playwright.config.ts; checked by
 * src/lib/workspaces/retired-workspace-tests.test.ts (every entry names files that exist, none in a kept area).
 */

/** Whole folders that belong to a retired workspace. */
export const RETIRED_WORKSPACE_TEST_FOLDERS = [
  'src/app/workspaces/**', // old Calculus's editors
];

/**
 * Tests of retired workspaces in shared folders: old Calculus and the calculator shell's routers and keypad. Every
 * open surface is now a page; the shell opens nothing until a workspace is rebuilt.
 */
export const RETIRED_WORKSPACE_TEST_FILES = [
  'src/app/logic/expressionRouting.test.ts',
  'src/app/logic/keypadRouter.test.ts',
  'src/app/logic/primaryActionRouter.test.ts',
  'src/app/logic/softActionRouter.test.ts',
  'src/app/runtime/calculus-derivative-source.test.ts',
  'src/app/runtime/useCalculusRuntime.ui.test.tsx',
  'src/lib/modes/calculus-worker-client.test.ts',
];

/** Old-engine tests that no kept workspace and no Integration code imports (checked by import graph). */
export const RETIRED_ENGINE_TEST_FILES = [
  'src/lib/algebra/branch-core.test.ts',
  'src/lib/algebra/capability-readiness.test.ts',
  'src/lib/algebra/domain-range/domain-range-core.test.ts',
  'src/lib/algebra/domain-range/readback.test.ts',
  'src/lib/algebra/inequality/inequality-core.test.ts',
  'src/lib/algebra/inequality/inequality-sign-analysis-core.test.ts',
  'src/lib/algebra/polynomial-domain-core.test.ts',
  'src/lib/algebra/polynomial-factor/polynomial-factor-solve.test.ts',
  'src/lib/algebra/radical/radical-core.test.ts',
  'src/lib/algebra/value-domain-core.test.ts',
  'src/lib/algebra/variable-hints.test.ts',
  'src/lib/engine/result-guard.test.ts',
  'src/lib/symbolic-engine/differentiation-normalization.test.ts',
  'src/lib/symbolic-engine/factoring.test.ts',
  'src/lib/symbolic-engine/limits.test.ts',
  'src/lib/symbolic-engine/limits/abs-side-behavior.test.ts',
  'src/lib/symbolic-engine/limits/asymptotic-terms.test.ts',
  'src/lib/symbolic-engine/limits/complex-domain.test.ts',
  'src/lib/symbolic-engine/limits/conditional-cases.test.ts',
  'src/lib/symbolic-engine/limits/detail-intent.test.ts',
  'src/lib/symbolic-engine/limits/detail-readback.test.ts',
  'src/lib/symbolic-engine/limits/finite-leading-terms.test.ts',
  'src/lib/symbolic-engine/limits/gruntz-finite-bridge.test.ts',
  'src/lib/symbolic-engine/limits/gruntz-foundation.test.ts',
  'src/lib/symbolic-engine/limits/gruntz-recursive-evaluator.test.ts',
  'src/lib/symbolic-engine/limits/gruntz-sign-extraction.test.ts',
  'src/lib/symbolic-engine/limits/infinity-scale-terms.test.ts',
  'src/lib/symbolic-engine/limits/lhospital.test.ts',
  'src/lib/symbolic-engine/limits/mrv-lite.test.ts',
  'src/lib/symbolic-engine/limits/piecewise-limits.test.ts',
  'src/lib/symbolic-engine/limits/symbolic-infinity-cases.test.ts',
  'src/lib/symbolic-engine/mixed-factor.test.ts',
  'src/lib/symbolic-engine/partials.test.ts',
  'src/lib/symbolic-engine/primitives/elimination/elimination.test.ts',
  'src/lib/symbolic-engine/primitives/factorization/factorization.test.ts',
  'src/lib/symbolic-engine/rational.test.ts',
];

/** Internal tests that exercise only a retired workspace. */
export const RETIRED_INTERNAL_TEST_FILES = [];

/** Browser specs that drive a retired workspace, which can no longer be opened. */
export const RETIRED_BROWSER_SPECS = [];

/** Every unit and UI test exclusion, as globs relative to the repository root. */
export const RETIRED_VITEST_EXCLUDES = [
  ...RETIRED_WORKSPACE_TEST_FOLDERS,
  ...RETIRED_WORKSPACE_TEST_FILES,
  ...RETIRED_ENGINE_TEST_FILES,
  ...RETIRED_INTERNAL_TEST_FILES,
];
