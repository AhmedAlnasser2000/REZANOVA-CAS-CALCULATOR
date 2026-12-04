/**
 * The producers that prove answer MathJSON: New Integration (in the Calculus compartment) and Graphing's analysis. Old
 * Calculus's limits, series, partials and ODE routes left with it (OLD-CODE-REMOVAL, 2026-12-04).
 */
export type CanonicalMathJsonProducerOwner = 'calculus' | 'graphing';

export const CANONICAL_MATH_LEAF_PATHS = [
  'primaryMath',
  'primary.rationalPrimitive[*]',
  'primary.equationOutcome[*]',
  'primary.exponentialPrimitive[*]',
  'primary.nonElementary[*]',
  'integrationRestrictions[*]',
  'primary.value',
  'primary.normalizedEquation',
  'primary.period',
  'primary.phaseShift',
  'primary.magnitude',
  'primary.expression.standardMath[*]',
  'primary.expression.piecewiseConditions[*]',
  'primary.operand',
  'primary.operandVectors[*]',
  'request.value',
  'request.body',
  'request.appliedVariablePath[*]',
  'request.point',
  'request.knownQuantities[*].value',
  'answerRows.rows[*].math',
  'branchReadback.target',
  'branchReadback.branches[*]',
  'systemReadback.variables[*]',
  'systemReadback.rows[*].values[*]',
  'periodicFamily.carrier',
  'periodicFamily.parameter',
  'periodicFamily.parameterConstraints[*]',
  'periodicFamily.branches[*]',
  'periodicFamily.discoveredFamilies[*]',
  'periodicFamily.representatives[*].exact',
  'periodicFamily.suggestedIntervals[*].start',
  'periodicFamily.suggestedIntervals[*].end',
  'periodicFamily.piecewiseBranches[*].condition',
  'periodicFamily.piecewiseBranches[*].result',
  'periodicFamily.principalRange',
  'periodicFamily.reducedCarrier',
  'supplements[*]',
  'supplements[*].math',
  'details[*].lines[*][*].math',
  'details[*].lines[*][*].operation.factor',
  'details[*].lines[*][*].expression.standardMath[*]',
  'details[*].lines[*][*].expression.piecewiseConditions[*]',
  'summaries.solve[*][*].math',
  'summaries.solve[*][*].operation.factor',
  'summaries.solve[*][*].expression.standardMath[*]',
  'summaries.solve[*][*].expression.piecewiseConditions[*]',
  'summaries.transform.math',
  'metadata.resolvedInput',
  'metadata.variableSubstitutions[*].value',
  'table.rows[*].x',
  'table.rows[*].primary',
  'table.rows[*].primary.value',
  'table.rows[*].secondary',
  'table.rows[*].secondary.value',
] as const;

export type CanonicalMathLeafPath = typeof CANONICAL_MATH_LEAF_PATHS[number];

export type MathJsonRoutePolicy = {
  owner: CanonicalMathJsonProducerOwner;
  leafPolicy: 'required-when-present';
};

const route = (owner: CanonicalMathJsonProducerOwner): MathJsonRoutePolicy =>
  ({ owner, leafPolicy: 'required-when-present' });

export const MATHJSON_ROUTE_REGISTRY = {
  'calculus.integrals': route('calculus'),
  'graphing.analysis': route('graphing'),
} as const satisfies Record<string, MathJsonRoutePolicy>;

/**
 * Routes whose producers write typed schema-7 documents, checked by their own contracts: the generic consumer this
 * coverage reads refuses them by design, so they carry no golden evidence here.
 */
export const TYPED_PRODUCER_MATHJSON_ROUTES = ['calculus.integrals'] as const satisfies readonly MathJsonRouteId[];

export type MathJsonRouteId = keyof typeof MATHJSON_ROUTE_REGISTRY;

export const GOLDEN_CASE_ROUTE_REGISTRY = {
  'graphing-analysis-quadratic': 'graphing.analysis',
} as const satisfies Record<string, MathJsonRouteId>;

export function mathJsonRouteForGoldenCase(caseId: string): MathJsonRouteId | undefined {
  return (GOLDEN_CASE_ROUTE_REGISTRY as Record<string, MathJsonRouteId>)[caseId];
}

export const MATHJSON_COVERAGE_EXEMPTIONS: readonly never[] = [];
