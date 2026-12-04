# OLD-CODE-REMOVAL G0: the dependency map of `main` (`316bb728`)

Built on 2026-12-04, read-only, by a scratch tool in `.task_tmp/old-code-removal/` (not committed). The tool builds the import graph of `src/`, `e2e/` and `tools/` from:
- static and dynamic imports and re-exports;
- `new Worker(new URL(...))`;
- CSS imports and `@import`;

all resolved with TypeScript's own module resolution. It then classifies every file against the removal roots. The app's entry is `src/main.tsx`, which the workers and lazy imports follow.

## Summary

| What | Files | Lines |
| --- | ---: | ---: |
| **Removal roots:** old Calculus, the old Integration engine outside `core/`, the calculator shell, and Guide's articles of gone workspaces | 238 | 67,598 |
| **Dead once the roots go:** the app reaches them only through the roots | 135 | 27,627 |
| **Edit sites:** files that import the roots | 19 | — |

**Not old code:** 305 reconstruction-kernel files under `symbolic-engine/integration/core/` are unreachable from the app because only tests use them. They are the PORT3 and PORT4 parity referee, and they stay. The other 69 test-only files belong to other lanes (Equation, algebra elimination and inequalities, MathLive overlay, OOE pilots) and are not this milestone's.

## Decisions taken with the map (owner, 2026-12-04)

- **The dead files:** all 135, with their tests, are removed. That covers the old Calculus engine pieces, the old shared algebra, numeric and display helpers, and two old result-contract producers. Rust-first means TypeScript algebra is not revived.
- **The go:** given for the removal gates.
- **Formula Viewer** (current) keeps the two shell display components it uses (`display-panel/DetailLineContent.tsx`, `display-panel/CaseMathRenderControls.tsx`). They move to a neutral folder instead of being deleted (a technical call).

## The edit sites

- `src/App.css` → `src/styles/app/calculus.css`, `src/styles/app/keypad.css`
- `src/AppMain.tsx` → `src/app/shell/DisplayPanel.tsx`, `src/app/shell/KeypadPanel.tsx`, `src/app/shell/ModeStrip.tsx`, `src/app/runtime/dormant/useDormantCalculusRuntime.ts`, `src/lib/calculus/workspace/navigation.ts`, `src/lib/calculus/workspace/ui.ts`, `src/lib/calculus/calculus-strategy.ts`, `src/lib/calculus/calculus-identity.ts`, `src/app/logic/expressionRouting.ts`, `src/app/logic/primaryActionRouter.ts`, `src/app/logic/softActionRouter.ts`, `src/app/logic/keypadRouter.ts`, `src/app/workspaces/CalculusWorkspace.tsx`
- `src/app/logic/calculusPiecewiseTemplateLoader.ts` → `src/lib/calculus/limit-piecewise-row-editor.ts`
- `src/app/logic/guideExampleLaunchActions.ts` → `src/lib/calculus/calculus-identity.ts`
- `src/app/logic/windowKeyRouter.ts` → `src/lib/calculus/workspace/navigation.ts`, `src/lib/calculus/calculus-identity.ts`
- `src/app/runtime/useHistoryDisplayRuntime.ts` → `src/lib/calculus/calculus-identity.ts`
- `src/app/runtime/useShellFocusRuntime.ts` → `src/lib/calculus/calculus-identity.ts`, `src/lib/calculus/workspace/navigation.ts`
- `src/app/shell/DisplayOutcomeShell.ui.test.tsx` → `src/lib/calculus/workspace/navigation.ts`, `src/app/shell/DisplayPanel.tsx`
- `src/app/shell/formula-viewer/FormulaViewerVirtualizedContent.tsx` → `src/app/shell/display-panel/CaseMathRenderControls.tsx`, `src/app/shell/display-panel/DetailLineContent.tsx`
- `src/lib/__golden__/golden-cases.ts` → `src/lib/modes/calculus.ts`
- `src/lib/__golden__/golden-execution.ts` → `src/lib/modes/calculus.ts`
- `src/lib/algebra/simplify-policy.ts` → `src/lib/calculus/engine/verification.ts`
- `src/lib/app-state/schemas.ts` → `src/lib/calculus/derivative-target.ts`
- `src/lib/history-replay/native-execution.ts` → `src/lib/modes/calculus.ts`
- `src/lib/modes/runtime-probes/registry.ts` → `src/lib/modes/calculus.ts`
- `src/lib/result-contract/producer-math-values.test.ts` → `src/lib/calculus/workspace/result-document.ts`
- `src/lib/symbolic-engine/integration.ts` → `src/lib/symbolic-engine/integration/types.ts`, `src/lib/symbolic-engine/integration/metadata.ts`, `src/lib/symbolic-engine/integration/dispatch.ts`
- `src/lib/symbolic-engine/partials.ts` → `src/lib/calculus/derivative-target.ts`
- `src/types/calculator/execution-types.ts` → `src/lib/calculus/engine/shared.ts`

## References outside the import graph

- **Tools and ratchets naming Calculus:**
  - the printer, display-contract-inversion, detail-segment and MathJSON coverage baselines and registries;
  - seam-impact, startup-closure, OOE boundaries and compartment boundaries;
  - old Calculus's limits and integration corpus ledgers with their validators;
  - `update-history-replay-fixtures.ts`;
  - `retired-workspace-tests.mjs`.
- **The V1 guard:** `canonical-result-v2-enforcement*` with its package scripts (`test:canonical-result-v2-enforcement`, its `:ci` variant, `test:gate`).
- **Playwright:** 15 files name Calculus or the keypad, including the canary floor and registry.
- **CI:** `ci.yml` and `release-linux.yml`; `CODEOWNERS` and the feature-request template.
- **Data:** the 2,580-line Calculus History fixture and the two Calculus golden cases.
- **The desktop shell:** `src-tauri/src/lib.rs`'s placeholder commands `evaluate_math`, `solve_expression`, `matrix_command`, `vector_command`, `generate_table` and `AngleUnit`.

## Removal roots (238)

- `src/app/logic/` (8): expressionRouting.test.ts, expressionRouting.ts, keypadRouter.test.ts, keypadRouter.ts, primaryActionRouter.test.ts, primaryActionRouter.ts, softActionRouter.test.ts, softActionRouter.ts
- `src/app/runtime/` (8): calculus-angle-unit.ts, calculus-derivative-source.test.ts, calculus-derivative-source.ts, calculus-origin-request.ts, calculus-runtime-helpers.ts, calculus-runtime-state.ts, useCalculusRuntime.ts, useCalculusRuntime.ui.test.tsx
- `src/app/runtime/dormant/` (1): useDormantCalculusRuntime.ts
- `src/app/shell/` (6): DisplayPanel.tsx, DisplayPanel.ui.test.tsx, KeypadPanel.tsx, KeypadPanel.ui.test.tsx, ModeStrip.tsx, ModeStrip.ui.test.tsx
- `src/app/shell/display-panel/` (12): CalculusLimitPiecewiseSurface.tsx, CaseMathRenderControls.tsx, DetailLineContent.tsx, DetailLineContent.ui.test.tsx, DisplayDetailContract.ui.test.tsx, DisplayEditorSurface.tsx, DisplayOutcomeShell.tsx, DisplayPreviewSurface.tsx, DisplayResultBlocks.tsx, LimitPiecewiseRowEditor.tsx, useDisplayRenderQueue.ts, useProgressiveCaseRowCount.ts
- `src/app/workspaces/` (6): CalculusDerivativeEditorSource.ui.test.tsx, CalculusImplicitDerivative.ui.test.tsx, CalculusIntegralEditorSource.ui.test.tsx, CalculusLimitEditorSource.ui.test.tsx, CalculusPartialDerivativeEditorSource.ui.test.tsx, CalculusWorkspace.tsx
- `src/app/workspaces/calculus/` (2): DerivativeOperatorControl.tsx, DerivativeTargetControl.tsx
- `src/lib/calculus/` (13): calculus-identity.ts, calculus-strategy.ts, calculus-workbench-defaults.ts, calculus-workbench.ts, derivative-operator.ts, derivative-request.ts, derivative-target.ts, detail-readback.ts, limit-piecewise-row-editor.ts, limit-request.ts, limit-route-classifier.ts, limit-route-orchestrator.ts, limit-variable-analysis.ts
- `src/lib/calculus/engine/` (23): adaptive-simpson.ts, antiderivative-expression.ts, antiderivative-linear-helpers.ts, antiderivative-rules.ts, antiderivative-standard-math.ts, exact-rational-equivalence.ts, finite-limit-target.ts, indefinite-presentation.ts, integration-authority.ts, integration.ts, limit-domain-proofs.ts, limit-heuristics.ts, limit-side-details.ts, limits-gruntz-evaluation.ts, limits.ts, radical-equivalence.ts, shared.ts, transcendental-certificate.ts, trig-power-identities.ts, trig-power-normalization.ts, trig-product-equivalence.ts, trig-square-equivalence.ts, verification.ts
- `src/lib/calculus/workspace/` (17): defaults.ts, derivatives.ts, engine.ts, examples.ts, implicit-derivative.ts, integral-variable.ts, integrals.ts, integration-result-document.ts, laplace.ts, limits.ts, math-values.ts, navigation.ts, ode.ts, partials.ts, result-document.ts, series.ts, ui.ts
- `src/lib/guide/content/` (7): articles-algebra.ts, articles-basics.ts, articles-calculus.ts, articles-discrete.ts, articles-geometry.ts, articles-statistics.ts, articles-trigonometry.ts
- `src/lib/modes/` (2): calculus-worker-client.test.ts, calculus.ts
- `src/lib/modes/worker-clients/` (1): calculus-worker-client.ts
- `src/lib/modes/worker-entrypoints/` (1): calculus.worker.ts
- `src/lib/symbolic-engine/integration/` (54): affine-power.ts, algebraic-function-field-orchestrator.ts, binomial-substitution.ts, bounded-carrier-substitution.ts, by-parts-textbook.ts, classifier.ts, detail-readback.ts, dispatch-by-parts.ts, dispatch.ts, exact-parts.ts, expanded-direct.ts, expanded-parts.ts, generated-latex.ts, hyperbolic-table.ts, inverse-trig.ts, linear-combination.ts, log-power-substitution.ts, metadata.ts, node-helpers.ts, normal-form.ts, numeric-base-exponential-parts.ts, quadratic-completion.ts, rational-latex.ts, rational-positive-discriminant.ts, rational-quadratic-latex.ts, rational.ts, readback-hygiene.ts, retry-details.ts, rules.ts, scalar-multiple-retry.ts, scalar-multiple.ts, sqrt-substitution.ts, symbolic-coefficients.ts, symbolic-quadratic-readiness.ts, symbolic-rational.ts, target-free-polynomial-direct.ts, transcendental-constant-field.ts, transcendental-degeneracy-branch-solver.ts, transcendental-derivation-closure.ts, transcendental-exponential-extension-risch.ts, transcendental-field-tower.ts, transcendental-liouville-solver.ts, transcendental-liouville.ts, transcendental-lrt-log-part-lift.ts, transcendental-primitive-extension-risch.ts, transcendental-rde.ts, transcendental-reduced-equation.ts, transcendental-tower-normal-form.ts, trig-derivative-products.ts, trig-ibp-formal.ts, trig-power-boundary.ts, trig-rewrite.ts, trig-substitution-radicals.ts, types.ts
- `src/lib/symbolic-engine/integration/algebraic-genus0/` (9): facts.ts, genus1-boundary.ts, inverse-readback.ts, parametrization.ts, profile.ts, pullback.ts, rational-in-radical.ts, standard-radicals.ts, symbolic-standard-radicals.ts
- `src/lib/symbolic-engine/integration/algebraic-genus1/` (36): branch-casewise-coverage.ts, complex-pair-legendre-data.ts, complex-pair-root-chart.ts, cubic-hermite-preconditioner.ts, curve-profile.ts, degeneration-facts.ts, degeneration-fallback-live.ts, differential-basis.ts, elementarity-certificate.ts, elliptic-functions.ts, elliptic-kinds-live.ts, endpoint-readiness.ts, hyperelliptic-boundary.ts, legendre-change-of-variable-proof.ts, named-root-readback.ts, normal-form.ts, proof-backcheck.ts, rational-in-radical-hermite.ts, real-branch-facts.ts, root-basis-coefficient-obligations.ts, root-basis-coefficient-solver.ts, root-basis-coefficient-system.ts, root-legendre-data.ts, root-pullback-basis-profile.ts, root-pullback-node-form.ts, root-pullback-rational-form.ts, second-kind-basis-readiness.ts, second-kind-bounded-solve-attempt.ts, second-kind-coefficient-identity-system.ts, second-kind-coefficient-matrix.ts, second-kind-denominator-clearing-surface.ts, second-kind-live.ts, second-kind-matrix-node-surface.ts, second-kind-populated-matrix-surface.ts, second-kind-row-coefficient-extraction.ts, second-kind-solve-backcheck-surface.ts
- `src/lib/symbolic-engine/integration/presentation/` (1): antiderivative.ts
- `src/lib/symbolic-engine/integration/risch-norman/` (19): affine-rational-correction.ts, coefficient-field.ts, depth2-substitution.ts, dispatch-probe.ts, exp-sincos-ansatz.ts, exponential-ansatz.ts, hermite-reduction.ts, index.ts, linear-solver.ts, log-correction.ts, log-derivative.ts, log-rational-correction.ts, lrt-log-part.ts, orchestrator.ts, output-hygiene.ts, polynomial.ts, sincos-ansatz.ts, symbolic-trig-products.ts, tower-basis-generator.ts
- `src/lib/symbolic-engine/integration/transcendental-certificate/` (10): certificate-ux.ts, depth2-profile.ts, fresnel.ts, orchestrator.ts, profile.ts, proof-diff.ts, proof.ts, quotient-powers.ts, result-shape.ts, special-functions.ts
- `src/styles/app/` (2): calculus.css, keypad.css

## Dead once the roots go (135)

- `src/app/components/` (1): GeneratedPreviewCard.tsx
- `src/app/runtime/` (1): workspace-origin-input-revision.ts
- `src/app/runtime/dormant/` (1): dormant-shared.ts
- `src/components/` (2): SignedNumberDraftInput.tsx, VariableHintStrip.tsx
- `src/lib/algebra/` (14): assumption-adapters.ts, assumption-readback.ts, assumptions-core.ts, branch-core.ts, domain-range-core.ts, exact-supplements.ts, polynomial-factor-solve.ts, polynomial-roots.ts, radical-core.ts, rational-function-core.ts, simplify-policy.ts, sturm-real-roots.ts, variable-hints.ts, variable-memory.ts
- `src/lib/algebra/domain-range/` (8): constants.ts, constraints.ts, index.ts, intervals.ts, proof.ts, readback.ts, trig-forms.ts, types.ts
- `src/lib/algebra/exact-matrix/` (1): core.ts
- `src/lib/algebra/polynomial-factor/` (7): factorization.ts, index.ts, math-json.ts, quadratic.ts, rational-root.ts, solve.ts, types.ts
- `src/lib/algebra/radical/` (7): conjugates.ts, index.ts, matching.ts, math-json.ts, parsing.ts, perfect-square.ts, types.ts
- `src/lib/algebra/rational-function/` (5): arithmetic.ts, factorization.ts, index.ts, partial-fractions.ts, types.ts
- `src/lib/algebra/variable-memory/` (6): format.ts, index.ts, policy.ts, readback.ts, snapshots.ts, substitution.ts
- `src/lib/display/` (2): format.ts, result-detail-lines.ts
- `src/lib/display/notation/` (1): format.ts
- `src/lib/engine/` (1): result-guard.ts
- `src/lib/kernel/` (1): retired-engine.ts
- `src/lib/modes/worker-clients/` (1): runtime-config.ts
- `src/lib/numeric/` (3): decimal-precision.ts, real-numeric-eval.ts, signed-number.ts
- `src/lib/ooe/pilots/` (1): calculus-pilot.ts
- `src/lib/result-contract/current/` (2): producer-draft.ts, special-producer.ts
- `src/lib/symbolic-engine/` (11): differentiation-normalization.ts, differentiation-preflight.ts, differentiation.ts, factoring.ts, integration.ts, limits.ts, mixed-factor.ts, normalize.ts, partials.ts, precedence.ts, rational.ts
- `src/lib/symbolic-engine/limits/` (31): abs-side-behavior.ts, api.ts, asymptotic-terms.ts, complex-domain.ts, conditional-cases.ts, detail-readback.ts, evaluation.ts, exact-local-algebra.ts, finite-leading-terms.ts, finite-local-series.ts, gruntz-finite-bridge.ts, gruntz-foundation.ts, gruntz-recursive-evaluator.ts, gruntz-rewrite-evidence.ts, gruntz-series-w.ts, gruntz-sign-extraction.ts, indeterminate-transforms.ts, infinity-scale-terms.ts, known-rules.ts, lhospital.ts, local-equivalents.ts, mrv-lite.ts, mrv-log-residual.ts, piecewise-limits.ts, piecewise-parser.ts, poles.ts, rational-local.ts, rewrite-cancellation-spine.ts, squeeze-oscillation.ts, symbolic-infinity-cases.ts, types.ts
- `src/lib/symbolic-engine/mixed-factor/` (5): api.ts, carriers.ts, factorization.ts, polynomial.ts, types.ts
- `src/lib/symbolic-engine/primitives/` (2): algebraic-root-descriptor.ts, coefficient-domain.ts
- `src/lib/symbolic-engine/primitives/expansion/` (1): expansion.ts
- `src/lib/symbolic-engine/primitives/factorization/` (5): factorization.ts, node-helpers.ts, patterns.ts, product.ts, types.ts
- `src/lib/symbolic-engine/primitives/simplification/` (1): simplification.ts
- `src/lib/symbolic-engine/primitives/substitution/` (1): substitution.ts
- `src/lib/symbolic-engine/primitives/symbolic-polynomial/` (6): arithmetic.ts, division.ts, index.ts, parser.ts, resultant.ts, types.ts
- `src/lib/symbolic-engine/rational/` (7): api.ts, assembly.ts, factors.ts, latex.ts, parsing.ts, scalars.ts, types.ts
