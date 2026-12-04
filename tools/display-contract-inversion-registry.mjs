const exact = (...values) => values.map((value) => ({ kind: 'exact', value }));
const prefix = (...values) => values.map((value) => ({ kind: 'prefix', value }));

export const DISPLAY_CONTRACT_LANES = [
  {
    id: 'history',
    matchers: exact(
      'src/app/runtime/historyDisplayEntry.ts',
      'src/app/runtime/useHistoryDisplayRuntime.ts',
      'src/app/shell/HistoryPage.tsx',
    ),
  },
  {
    id: 'app-runtime',
    matchers: prefix('src/app/logic/', 'src/app/runtime/'),
  },
  {
    id: 'app-display',
    matchers: [
      ...prefix('src/app/shell/display-panel/'),
      ...exact(
        'src/AppMain.tsx',
        'src/app/shell/DisplayPanel.tsx',
        'src/app/shell/FormulaViewerPage.tsx',
      ),
    ],
  },
  {
    id: 'app-shell',
    matchers: [...prefix('src/app/shell/', 'src/app/workspaces/', 'src/components/'), ...exact('src/app/new-integration/NewIntegrationPage.tsx')],
  },
  {
    id: 'result-contract',
    matchers: prefix('src/lib/result-contract/'),
  },
  {
    id: 'display-read-model',
    matchers: prefix('src/lib/display/'),
  },
  {
    id: 'surface-protocol',
    matchers: prefix('src/lib/surface-protocol/'),
  },
  {
    id: 'app-state',
    matchers: prefix('src/lib/app-state/'),
  },
  {
    id: 'history-replay',
    matchers: prefix('src/lib/history-replay/'),
  },
  {
    id: 'golden-evidence',
    matchers: prefix('src/lib/__golden__/'),
  },
  {
    id: 'anti-regression-evidence',
    matchers: prefix('src/lib/anti-regression/', 'src/lib/modes/runtime-probes/'),
  },
  {
    id: 'equation',
    matchers: [
      ...prefix('src/lib/equation/', 'src/lib/new-equation/', 'src/lib/modes/equation'),
      ...exact(
        'src/lib/modes/worker-clients/equation-worker-client.ts',
        'src/lib/modes/worker-entrypoints/equation.worker.ts',
      ),
    ],
  },
  {
    id: 'calculate',
    matchers: [
      ...prefix('src/lib/modes/calculate/'),
      ...exact(
        'src/lib/modes/worker-clients/calculate-worker-client.ts',
        'src/lib/modes/worker-entrypoints/calculate.worker.ts',
      ),
    ],
  },
  {
    id: 'calculus',
    matchers: [
      ...prefix('src/lib/calculus/', 'src/lib/modes/calculus'),
      ...exact(
        'src/lib/modes/worker-clients/calculus-worker-client.ts',
        'src/lib/modes/worker-entrypoints/calculus.worker.ts',
      ),
    ],
  },
  {
    id: 'symbolic-limits',
    matchers: prefix('src/lib/symbolic-engine/limits/'),
  },
  {
    id: 'symbolic-integration',
    matchers: prefix('src/lib/symbolic-engine/integration/'),
  },
  {
    id: 'symbolic-core',
    matchers: prefix('src/lib/symbolic-engine/'),
  },
  {
    id: 'trigonometry',
    matchers: [
      ...prefix('src/lib/trigonometry/', 'src/lib/modes/trigonometry'),
      ...exact(
        'src/lib/modes/worker-clients/trigonometry-worker-client.ts',
        'src/lib/modes/worker-entrypoints/trigonometry.worker.ts',
      ),
    ],
  },
  {
    id: 'geometry',
    matchers: [
      ...prefix('src/lib/geometry/', 'src/lib/modes/geometry'),
      ...exact(
        'src/lib/modes/worker-clients/geometry-worker-client.ts',
        'src/lib/modes/worker-entrypoints/geometry.worker.ts',
      ),
    ],
  },
  {
    id: 'statistics',
    matchers: [
      ...prefix('src/lib/statistics/', 'src/lib/modes/statistics'),
      ...exact(
        'src/lib/modes/worker-clients/statistics-worker-client.ts',
        'src/lib/modes/worker-entrypoints/statistics.worker.ts',
      ),
    ],
  },
  {
    id: 'matrix',
    matchers: [
      ...prefix(
        'src/lib/modes/matrix',
        'src/lib/modes/worker-clients/matrix-worker-client',
        'src/lib/modes/worker-entrypoints/matrix.worker',
      ),
      ...exact('src/app/workspaces/MatrixWorkspace.tsx'),
    ],
  },
  {
    id: 'vector',
    matchers: [
      ...prefix(
        'src/lib/modes/vector',
        'src/lib/modes/worker-clients/vector-worker-client',
        'src/lib/modes/worker-entrypoints/vector.worker',
      ),
      ...exact('src/app/workspaces/VectorWorkspace.tsx'),
    ],
  },
  {
    id: 'linear-algebra-shared',
    matchers: prefix(
      'src/lib/linear-algebra/',
      'src/lib/modes/linear-algebra',
      'src/lib/modes/worker-clients/linear-algebra-worker-client-core',
      'src/lib/modes/worker-entrypoints/linear-algebra-worker-contract',
    ),
  },
  {
    id: 'table',
    matchers: [
      ...prefix('src/lib/modes/table'),
      ...exact(
        'src/lib/engine/math-engine/table.ts',
        'src/lib/modes/worker-clients/table-worker-client.ts',
        'src/lib/modes/worker-entrypoints/table.worker.ts',
      ),
    ],
  },
  {
    id: 'shared-algebra',
    matchers: prefix('src/lib/algebra/'),
  },
  {
    id: 'engine-core',
    matchers: prefix('src/lib/engine/', 'src/lib/numeric/'),
  },
  {
    id: 'kernel-runtime',
    matchers: prefix('src/lib/kernel/'),
  },
  {
    id: 'ooe-observability',
    matchers: prefix('src/lib/ooe/'),
  },
  {
    id: 'shared-types',
    matchers: prefix('src/types/'),
  },
];

export const CANONICAL_PROJECTION_REGISTRATIONS = [];

export const CONTROL_OUTCOME_REGISTRATIONS = [
  {
    id: 'equation-cancellation-display-control-v1',
    owner: 'equation-runtime-control',
    rationale: 'The Equation boundary projects an OOE hard-stop cancellation into the existing Display error card without treating runtime cancellation as mathematical result truth.',
    matchers: exact('src/lib/equation/solve-result/boundary.ts'),
    functions: ['readEquationOutcomeBoundary'],
  },
  {
    id: 'workspace-worker-cancellation-display-control-v1',
    owner: 'workspace-runtime-control',
    rationale: 'Calculate, Geometry, Statistics, Trigonometry, Matrix, and Vector worker hard stops are OOE control outcomes rather than mathematical result producers.',
    matchers: exact(
      'src/lib/modes/worker-clients/calculate-worker-client.ts',
      'src/lib/modes/worker-clients/geometry-worker-client.ts',
      'src/lib/modes/worker-clients/linear-algebra-worker-client-core.ts',
      'src/lib/modes/worker-clients/statistics-worker-client.ts',
      'src/lib/modes/worker-clients/trigonometry-worker-client.ts',
    ),
    functions: ['buildCancelledPayload'],
  },
  {
    id: 'calculus-worker-cancellation-display-control-v1',
    owner: 'calculus-runtime-control',
    rationale: 'Calculus worker hard stops are OOE control outcomes rather than mathematical result producers.',
    matchers: exact('src/lib/modes/worker-clients/calculus-worker-client.ts'),
    functions: ['buildCancelledOutcome'],
  },
  {
    id: 'table-cancellation-display-control-v1',
    owner: 'table-runtime-control',
    rationale: 'A stopped Table build carries no completed rows and remains an OOE control outcome.',
    matchers: exact('src/lib/modes/table-core.ts'),
    functions: ['buildCancelledTableModeResult'],
  },
];

export const OWNER_ASSEMBLY_REGISTRATIONS = [
  {
    id: 'app-runtime-result-retitle-assembly-v1',
    owner: 'app-runtime-result-routing',
    rationale: 'Legacy Calculate workbench routing retitles an already-owned outcome before commit; it does not author mathematical truth.',
    matchers: exact('src/app/runtime/useCalculateRuntime.ts'),
    functions: ['retitleOutcome'],
  },
  {
    id: 'calculus-result-owner-assembly-v1',
    owner: 'calculus-result-contract',
    rationale: 'Calculus assembles and enriches compatibility fields internally before its unconditional final result-document adapter.',
    matchers: exact('src/lib/calculus/workspace/engine.ts'),
    functions: ['toOutcome', 'withStoredValueDetails', 'withDerivativeSteps', 'runCalculusWorkspaceMode'],
  },
  {
    id: 'equation-direct-trig-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'The direct Trigonometry stage assembles typed Equation evidence before choosing the proven finite-root or canonical fallback adapter.',
    matchers: exact('src/lib/equation/guarded/direct-trig-stage.ts'),
    functions: ['directTrigSolve'],
  },
  {
    id: 'equation-guarded-merge-carrier-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Guarded Equation merge authors one validated Equation stage carrier from branch-owned canonical documents.',
    matchers: exact('src/lib/equation/guarded/merge.ts'),
    functions: ['mergeEquationStageCarriers'],
  },
  {
    id: 'equation-stage-carrier-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'The guarded-stage adapter captures an already validated Equation canonical document and solver evidence without reparsing display strings.',
    matchers: exact('src/lib/equation/solve-result/stage-carrier.ts'),
    functions: ['buildEquationStageResultCarrier'],
  },
  {
    id: 'equation-guided-linear-system-owner-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'The guided Equation linear-system helpers assemble exact rows, rank evidence, and determinant conditions immediately before the Equation canonical adapter.',
    matchers: exact('src/lib/modes/equation/guided-linear-system.ts'),
    functions: ['systemOutcome', 'solveNumericSystem', 'solveSymbolicSystem'],
  },
  {
    id: 'equation-direct-locus-owner-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Direct Equation locus helpers assemble bounded locus rows and parameter evidence immediately before the Equation canonical adapter.',
    matchers: exact('src/lib/modes/equation/complex-direct-locus.ts'),
    functions: ['directLocusOutcome', 'lineOutcome', 'pointOutcome', 'circleOutcome', 'emptyLocusOutcome', 'rayOutcome'],
  },
  {
    id: 'equation-direct-polynomial-system-owner-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Direct Polynomial 2x2 substitution helpers assemble exact solution rows and no-real evidence immediately before the Equation canonical adapter.',
    matchers: exact('src/lib/equation/polynomial/direct-square-substitution.ts'),
    functions: ['directPolynomialOutcome', 'outcomeForNoReal', 'tryDirectSquareSubstitution'],
  },
  {
    id: 'equation-polynomial-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'The bounded polynomial stage assembles accepted or rejected candidate evidence before its unconditional final canonical adapter.',
    matchers: exact('src/lib/equation/guarded/polynomial-stage.ts'),
    functions: ['runBoundedPolynomialSolve'],
  },
  {
    id: 'equation-request-prep-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Equation request preparation rebuilds typed algebra and candidate-validation evidence before its unconditional final canonical adapter.',
    matchers: exact('src/lib/equation/guarded/request-prep.ts'),
    functions: ['attachAlgebraMetadata', 'validateDirectSymbolicOutcome'],
  },
  {
    id: 'equation-substitution-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Synchronous and asynchronous substitution stages assemble accepted and rejected candidate evidence before the shared canonical rebuild wrapper.',
    matchers: exact('src/lib/equation/guarded/substitution-stage.ts'),
    functions: ['substitutionSolve', 'substitutionSolveAsync'],
  },
  {
    id: 'equation-scoped-condition-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Scoped target finalization removes compatibility-only condition supplements and rebuilds typed canonical detail evidence in one final adapter.',
    matchers: exact('src/lib/modes/equation/outcomes.ts'),
    functions: ['withScopedTargetDependentConditions'],
  },
  {
    id: 'equation-parameterized-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Parameterized exponential, logarithmic, and Trigonometry routes assemble proven branch and supplement evidence before their final canonical adapter.',
    matchers: exact('src/lib/modes/equation/parameterized-result-outcomes.ts'),
    functions: ['createExpLogOrTrigOutcome'],
  },
  {
    id: 'equation-selected-target-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'Selected-target parameterized routes assemble proven result evidence before the finite-root or canonical fallback adapter.',
    matchers: exact('src/lib/modes/equation/symbolic-parameterized-exact.ts'),
    functions: ['attachParameterizedSelectedTargetOutcome'],
  },
  {
    id: 'equation-symbolic-mathjson-assembly-v1',
    owner: 'equation-result-contract',
    rationale: 'The extracted symbolic helper assembles selected-target evidence before its unconditional final canonical adapter.',
    matchers: exact('src/lib/modes/equation/symbolic-result-outcomes.ts'),
    functions: ['createSelectedTargetIsolationOutcome'],
  },
  {
    id: 'geometry-result-owner-assembly-v1',
    owner: 'geometry-result-contract',
    rationale: 'Geometry converts typed domain evaluations before the runtime owner attaches the final canonical document.',
    matchers: exact('src/lib/geometry/core.ts'),
    functions: ['evaluationToOutcome'],
  },
  {
    id: 'kernel-runtime-result-assembly-v1',
    owner: 'workspace-runtime-envelope',
    rationale: 'The shared runtime envelope assembles or enriches compatibility fields before workspace-owned finalization and never owns mathematical truth.',
    matchers: exact('src/lib/kernel/runtime-envelope.ts'),
    functions: ['buildRuntimeOutcome', 'attachRuntimeEnvelope'],
  },
  {
    id: 'matrix-system-result-owner-assembly-v1',
    owner: 'matrix-result-contract',
    rationale: 'The shared exact Matrix-system path assembles Matrix fields before the exported Matrix owner attaches the final canonical document.',
    matchers: exact('src/lib/linear-algebra/matrix-system.ts'),
    functions: ['matrixSystemStop', 'runMatrixLinearSystem'],
  },
  {
    id: 'matrix-mode-result-owner-assembly-v1',
    owner: 'matrix-result-contract',
    rationale: 'Matrix mode assembly is finalized by createMatrixResultOutcome at the exported worker and fallback boundary.',
    matchers: exact('src/lib/modes/matrix.ts'),
    functions: ['runMatrixModeOutcome'],
  },
  {
    id: 'statistics-result-owner-assembly-v1',
    owner: 'statistics-result-contract',
    rationale: 'Statistics converts typed domain evaluations before the runtime owner attaches the final canonical document.',
    matchers: exact('src/lib/statistics/core.ts'),
    functions: ['toOutcome'],
  },
  {
    id: 'table-result-owner-assembly-v1',
    owner: 'table-result-contract',
    rationale: 'Table profiles completed row evidence immediately before createTableResultOutcome attaches the final document.',
    matchers: exact('src/lib/modes/table-core.ts'),
    functions: ['buildTableModeResult'],
  },
  {
    id: 'trigonometry-result-owner-assembly-v1',
    owner: 'trigonometry-result-contract',
    rationale: 'Trigonometry assembles typed domain and cross-workspace presentation fields before its runtime owner attaches final truth.',
    matchers: exact('src/lib/trigonometry/core.ts'),
    functions: ['toOutcome', 'withCanonicalMetadata', 'runTrigRequest'],
  },
  {
    id: 'vector-mode-result-owner-assembly-v1',
    owner: 'vector-result-contract',
    rationale: 'Vector mode assembly is finalized by createVectorResultOutcome at the exported worker and fallback boundary.',
    matchers: exact('src/lib/modes/vector.ts'),
    functions: ['runVectorModeOutcome'],
  },
];

export const REFERENCE_OUTCOME_MATCHERS = exact(
  'src/lib/__golden__/golden-cases.ts',
);

export const NATIVE_DOCUMENT_CALL_NAMES = new Set();

export const CANONICAL_CONSUMER_CALL_NAMES = new Set([
  'resolveCanonicalResultForConsumer',
]);

export const FORBIDDEN_RESULT_COMPATIBILITY_SYMBOLS = new Set([
  'DisplayMathPayloadV1',
  'DisplayOutcome',
  'buildCanonicalResultFromProducerDraft',
  'deriveProducerDraftFromCanonicalRuntimeOutcome',
  'legacyHistoryOutcome',
  'projectCanonicalResultToProducerDraft',
  'resolveCanonicalResultForStorage',
  'resolveLegacyCanonicalResultForConsumer',
]);

export const NATIVE_RESULT_CARRIER_CALL_NAMES = new Set([
  'mergeEquationStageCarriers',
  'rebuildSubstitutionOutcome',
]);

export const NATIVE_DOCUMENT_WRAPPER_CALL_NAMES = new Set([
  'attachCurrentResultToDraft',
  'attachCanonicalResultToProducerDraft',
  'attachCanonicalResultV2ToProducerDraft',
  'attachCanonicalResultV3ToProducerDraft',
  'attachParameterizedSelectedTargetOutcome',
  'createCalculusResultOutcome',
  'createCalculateResultOutcome',
  'createCalculateErrorResultOutcome',
  'createBoundedComplexEquationOutcome',
  'createEquationResultOutcome',
  'createParameterizedCarrierOutcome',
  'createParameterizedExpLogOutcome',
  'createParameterizedTrigOutcome',
  'createSelectedTargetIsolationOutcome',
  'createSymbolicPolynomialCarrierOutcome',
  'createGeometryResultOutcome',
  'createMatrixResultOutcome',
  'createStatisticsResultOutcome',
  'createTableResultOutcome',
  'createTrigonometryResultOutcome',
  'createVectorResultOutcome',
  'rebuildEquationOutcome',
  'rebuildSubstitutionOutcome',
  'requireCanonicalResultAuthority',
]);

export const PRODUCER_INPUT_REGISTRATIONS = [
  {
    id: 'canonical-result-live-authority-input-v1',
    owner: 'canonical-result-contract',
    rationale: 'The final live-authority guard classifies math-bearing controlled errors and verifies native projection parity; these reads enforce authority rather than consume presentation fields.',
    matchers: exact('src/lib/result-contract/native-result.ts'),
    functions: [
      'isMathBearingControlledError',
      'requireCanonicalResultAuthority',
    ],
  },
  {
    id: 'calculate-error-result-producer-input-v1',
    owner: 'calculate-result-contract',
    rationale: 'The Calculate error adapter reads typed controlled-stop evidence before deriving canonical truth and its compatibility projection.',
    matchers: exact('src/lib/modes/calculate/result-document.ts'),
    functions: ['createCalculateErrorResultOutcome'],
  },
  {
    id: 'calculus-result-producer-input-v1',
    owner: 'calculus-result-contract',
    rationale: 'The Calculus producer adapter reads typed result evidence before emitting canonical and compatibility projections; these are producer assembly reads, not downstream Display consumers.',
    matchers: exact('src/lib/calculus/workspace/result-document.ts'),
    functions: ['createCalculusResultOutcome'],
  },
  {
    id: 'calculus-math-value-producer-input-v1',
    owner: 'calculus-result-contract',
    rationale: 'The Calculus final adapter overlays producer-owned MathJSON leaves onto typed result evidence before canonical document validation; these reads do not consume rendered presentation as semantic truth.',
    matchers: exact('src/lib/calculus/workspace/math-values.ts'),
    functions: ['calculusMathValuesFromOwnedLeaves'],
  },
  {
    id: 'equation-result-producer-input-v1',
    owner: 'equation-result-contract',
    rationale: 'The Equation producer adapter reads its authored dual-write input before emitting both canonical and compatibility projections; these are producer assembly reads, not downstream Display consumers.',
    matchers: exact('src/lib/equation/solve-result/producer.ts'),
    functions: ['createEquationResultOutcome'],
  },
  {
    id: 'geometry-result-producer-input-v1',
    owner: 'geometry-result-contract',
    rationale: 'The Geometry owner adapter reads typed result evidence before attaching native canonical truth.',
    matchers: exact('src/lib/geometry/result-document.ts'),
    functions: ['createGeometryResultOutcome'],
  },
  {
    id: 'geometry-math-value-producer-input-v1',
    owner: 'geometry-result-contract',
    rationale: 'The Geometry final adapter overlays workspace-owned native values onto the typed producer result before canonical validation; these reads are producer assembly, not downstream presentation consumption.',
    matchers: exact('src/lib/geometry/math-values.ts'),
    functions: ['geometryMathValuesFromOwnedLeaves'],
  },
  {
    id: 'matrix-result-producer-input-v1',
    owner: 'matrix-result-contract',
    rationale: 'The Matrix owner adapter reads typed result evidence before attaching native canonical truth without changing its independent runtime shell.',
    matchers: exact('src/lib/modes/matrix-result-document.ts'),
    functions: ['createMatrixResultOutcome'],
  },
  {
    id: 'matrix-math-value-producer-input-v1',
    owner: 'matrix-result-contract',
    rationale: 'The Matrix final adapter overlays exact Matrix and linear-system evidence onto typed producer results before canonical validation; these reads are producer assembly, not downstream presentation consumption.',
    matchers: exact('src/lib/modes/matrix-math-values.ts'),
    functions: ['matrixMathValuesFromOwnedLeaves'],
  },
  {
    id: 'statistics-result-producer-input-v1',
    owner: 'statistics-result-contract',
    rationale: 'The Statistics owner adapter reads typed result evidence before attaching native canonical truth.',
    matchers: exact('src/lib/statistics/result-document.ts'),
    functions: ['createStatisticsResultOutcome'],
  },
  {
    id: 'statistics-math-value-producer-input-v1',
    owner: 'statistics-result-contract',
    rationale: 'The Statistics final adapter overlays native summary and diagnostic values onto typed result evidence before canonical validation.',
    matchers: exact('src/lib/statistics/math-values.ts'),
    functions: ['statisticsMathValuesFromOwnedLeaves'],
  },
  {
    id: 'table-result-producer-input-v1',
    owner: 'table-result-contract',
    rationale: 'The Table owner adapter reads typed result evidence and the completed structured response before attaching native canonical truth.',
    matchers: exact('src/lib/modes/table-result-document.ts'),
    functions: ['createTableResultOutcome'],
  },
  {
    id: 'table-math-value-producer-input-v1',
    owner: 'table-result-contract',
    rationale: 'The Table final adapter combines internal CE and numeric row evidence with the typed Table response before canonical validation.',
    matchers: exact('src/lib/modes/table-math-values.ts'),
    functions: ['tableMathValuesFromEvidence'],
  },
  {
    id: 'trigonometry-result-producer-input-v1',
    owner: 'trigonometry-result-contract',
    rationale: 'The Trigonometry owner adapter reads typed result evidence after cross-workspace presentation changes.',
    matchers: exact('src/lib/trigonometry/result-document.ts'),
    functions: ['createTrigonometryResultOutcome'],
  },
  {
    id: 'trigonometry-math-value-producer-input-v1',
    owner: 'trigonometry-result-contract',
    rationale: 'The Trigonometry final adapter retains producer-owned native leaves and shared Equation proof trees before emitting the workspace-owned canonical result.',
    matchers: exact('src/lib/trigonometry/math-values.ts'),
    functions: ['trigonometryMathValuesFromOwnedLeaves'],
  },
  {
    id: 'trigonometry-shared-equation-proof-forwarder-v1',
    owner: 'trigonometry-result-contract',
    rationale: 'The Trigonometry Equation boundary forwards already-proven shared Equation trees into its own final adapter before dropping the foreign canonical wrapper.',
    matchers: exact('src/lib/trigonometry/core.ts'),
    functions: ['canonicalLeavesFromSharedEquation'],
  },
  {
    id: 'vector-result-producer-input-v1',
    owner: 'vector-result-contract',
    rationale: 'The Vector owner adapter reads typed result evidence before attaching native canonical truth without changing its independent runtime shell.',
    matchers: exact('src/lib/modes/vector-result-document.ts'),
    functions: ['createVectorResultOutcome'],
  },
  {
    id: 'vector-math-value-producer-input-v1',
    owner: 'vector-result-contract',
    rationale: 'The Vector final adapter overlays exact vector, angle, and Gram-Schmidt evidence onto typed producer results before canonical validation; these reads are producer assembly, not downstream presentation consumption.',
    matchers: exact('src/lib/modes/vector-math-values.ts'),
    functions: ['vectorMathValuesFromOwnedLeaves'],
  },
];

export const DISPLAY_OUTCOME_CONTROL_PROPERTIES = new Set([
  'carryLatex',
  'kind',
  'message',
  'targetMode',
]);

export const DISPLAY_OUTCOME_TRANSIENT_PROPERTIES = new Set([
  'actions',
  'runtimeAdvisories',
]);

export const DISPLAY_OUTCOME_CANONICAL_PROPERTIES = new Set([
  'canonicalResult',
]);

export const DISPLAY_OUTCOME_LEGACY_PROPERTIES = new Set([
  'answerDomain',
  'answerMode',
  'answerRows',
  'approxText',
  'branchReadback',
  'calculusDerivativeStrategies',
  'calculusStrategy',
  'candidateValues',
  'primaryMath',
  'detailSections',
  'error',
  'exactLatex',
  'exactSupplementLatex',
  'numericMethod',
  'periodicFamily',
  'plannerBadges',
  'rejectedCandidateCount',
  'resolvedInputLatex',
  'resultOrigin',
  'solutionKind',
  'solveBadges',
  'solveSummaryParts',
  'sourceMode',
  'substitutionDiagnostics',
  'systemReadback',
  'title',
  'transformBadges',
  'transformSummaryLatex',
  'transformSummaryText',
  'variableSubstitutions',
  'warnings',
]);

export const PRODUCER_DRAFT_OWNER_MATCHERS = prefix(
  'src/lib/algebra/',
  'src/lib/calculus/',
  'src/lib/equation/',
  'src/lib/new-equation/',
  'src/lib/geometry/',
  'src/lib/kernel/',
  'src/lib/linear-algebra/',
  'src/lib/modes/',
  'src/lib/result-contract/',
  'src/lib/statistics/',
  'src/lib/trigonometry/',
);

export const CONTROL_ONLY_ERROR_PROPERTIES = new Set([
  'actions',
  'error',
  'kind',
  'runtimeAdvisories',
  'title',
  'warnings',
]);

/**
 * Lanes whose native-document floor may fall because their producers were deleted with a retired engine
 * (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B, user-approved 2026-10-15; G1 STRIP1, user-approved 2026-12-04). Debt floors
 * in these lanes stay ratcheted.
 */
export const RETIRED_NATIVE_DOCUMENT_LANES = {
  equation: 'The old Equation engine and workspace are retired; their native-document producers left with them. New Equation documents are schema 7 and checked by its own read model.',
  calculate: 'G1 STRIP1 (user-approved 2026-12-04) removed the Calculate workspace and its engine; its native-document producers were deleted with them.',
  trigonometry: 'G1 STRIP1 (user-approved 2026-12-04) removed the Trigonometry workspace and its engine; its native-document producers were deleted with them.',
  geometry: 'G1 STRIP1 (user-approved 2026-12-04) removed the Geometry workspace and its engine; its native-document producers were deleted with them.',
  statistics: 'G1 STRIP1 (user-approved 2026-12-04) removed the Statistics workspace and its engine; its native-document producers were deleted with them.',
  matrix: 'G1 STRIP1 (user-approved 2026-12-04) removed the Matrix workspace and its engine; its native-document producers were deleted with them.',
  vector: 'G1 STRIP1 (user-approved 2026-12-04) removed the Vector workspace and its engine; its native-document producers were deleted with them.',
  table: 'G1 STRIP1 (user-approved 2026-12-04) removed the Table workspace and its engine; its native-document producers were deleted with them.',
};
