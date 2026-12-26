// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  createGraphExpressionEvaluator,
  GraphExpressionPlanCache,
} from '../evaluator';
import { findComplexNewtonCandidates } from '../../symbolic-engine/equation/numeric/complex-sampling';
import type {
  GraphAnalysisEvidenceV1,
  GraphAnalysisFeature,
  GraphAnalysisRequestV1,
  GraphAnalysisResultV1,
  GraphClassifiedItemSnapshotV2,
  GraphExpressionIR,
  GraphFeatureValueV1,
  GraphRelationIR,
  GraphStopReason,
  GraphViewportV1,
} from '../contracts';
import { graphComplexBranchGeometry } from '../sampling/complex-branch-geometry';
import { graphComplexEvaluator } from '../sampling/complex-function';
import { graphRationalPoints, type GraphRationalPoint } from '../sampling/complex-rational';
import { solveGraphComplexRoots } from '../sampling/complex-roots';
import { graphExactRootNear, graphExactVertex, graphValueAt } from './known-value';
import { buildGraphAnalysisCanonicalResult, graphAnalysisExactForm, graphAnalysisExactValue, graphStretchEvidence } from './result-document';
import { defaultPtxSolverPort, ptxCountZerosAndPoles, ptxProveComplexZero, ptxReciprocalExpression, ptxAsymptotes, ptxCurveCoincidence, ptxCurveIntersections, ptxDifference, ptxOnSharedStretch, ptxPlaneIntersections, ptxProveRealExtremum, ptxProveRealZero, ptxRealDiscontinuities, ptxRealCoincidences, ptxRealExtrema, ptxRealIntersections, ptxRealRoots, ptxRealZeroStretches, type PtxCurve } from '../ptx';
import { analyzeGraphCurve } from './curve-analysis';
import type { PtxPlaneFunction, PtxRealFunction } from '../ptx';
import { analyzeGraphPiecewise } from './piecewise-analysis';

export type GraphAnalysisControl = {
  isCancelled?: () => boolean;
  now?: () => number;
  yieldBetweenItems?: () => Promise<void>;
};

type Polynomial = [number, number, number];
type Evaluator = (x: number) => number | undefined;
type SurfaceEvaluator = (x: number, y: number) => number | undefined;

function complexPoint(value: { re: number; im: number }, error?: number) {
  return {
    x: error === undefined ? exact(value.re) : approximate(value.re, error),
    y: error === undefined ? exact(value.im) : approximate(value.im, error),
  };
}

function complexPoleExpression(node: unknown) {
  if (!Array.isArray(node) || typeof node[0] !== 'string') return undefined;
  if (node[0] === 'Divide' && node.length === 3) return node[2];
  if (node[0] === 'Power' && typeof node[2] === 'number' && node[2] < 0) return node[1];
  return undefined;
}

/**
 * Solutions of an equation in z, from the same solver that draws the root
 * points. Exact roots are proved (their exact form is in the method), numeric
 * ones validated by residual; only polynomials claim a complete list.
 */
function analyzeComplexRoots(
  request: GraphAnalysisRequestV1,
  itemId: string,
  relation: Extract<GraphRelationIR, { kind: 'complex-roots' }>,
  serial: () => number,
) {
  const viewport = request.numericWindow ?? { coordinateSystem: 'cartesian' as const, xMin: -10, xMax: 10, yMin: -10, yMax: 10 };
  const solution = solveGraphComplexRoots({ left: relation.left, right: relation.right,
    parameters: request.parameterEnvironment, viewport });
  const findings = solution.roots.map((root) => evidence(request, 'complex-zero', [itemId],
    root.exact ? 'exact-proved' : 'numeric-validated', serial(), {
      coordinates: complexPoint(root, root.exact ? 1e-12 : 1e-9),
      basis: root.exact
        ? { source: 'graph-symbolic', validator: `exact root ${root.label ?? ''}${root.multiplicity > 1 ? ` (multiplicity ${root.multiplicity})` : ''}`.trim() }
        : { source: 'numeric-validator', validator: solution.complete ? 'polynomial root, Aberth iteration' : 'complex Newton search in view' },
    }));
  if (!solution.complete) {
    findings.push(evidence(request, 'complex-zero', [itemId], 'inconclusive', serial(), {
      basis: { source: 'numeric-validator', validator: 'roots found in the visible region only' },
      stopReason: { code: 'analysis-inconclusive', detailCode: 'bounded-complex-search-does-not-prove-global-completeness' },
    }));
  }
  return findings;
}

function exactZeroAtOrigin(node: unknown): boolean {
  if (node === 'z') return true;
  if (!Array.isArray(node) || typeof node[0] !== 'string') return false;
  if (node[0] === 'Power' && node[1] === 'z' && typeof node[2] === 'number' && node[2] > 0) return true;
  return node[0] === 'Multiply' && node.slice(1).some(exactZeroAtOrigin);
}


/** The features an unfocused item contributes: none of its own (it is still intersected with focused items). */
const NO_FEATURES = new Set<GraphAnalysisFeature>();

/** The zeros and poles of a quotient of polynomials that lie in the region: each once, with how often it counts, and all of them. */
function analyzeRationalMapping(request: GraphAnalysisRequestV1, itemId: string, points: GraphRationalPoint[],
  region: { reMin: number; reMax: number; imMin: number; imMax: number }, requested: Set<GraphAnalysisFeature>, serial: () => number) {
  const inside = points.filter(({ root }) => root.re >= region.reMin && root.re <= region.reMax && root.im >= region.imMin && root.im <= region.imMax);
  const findings = inside.flatMap(({ root, order, radius, real }) => {
    const feature = order > 0 ? 'complex-zero' as const : 'complex-pole' as const; const multiplicity = Math.abs(order);
    if (!requested.has(feature)) return [];
    const exactly = root.parts !== undefined;
    return [evidence(request, feature, [itemId], exactly ? 'exact-proved' : radius === null ? 'numeric-validated' : 'interval-proved', serial(), {
      coordinates: exactly ? { x: exact(root.re, root.parts!.re), y: exact(root.im, root.parts!.im) }
        : { ...complexPoint(root, radius ?? 1e-9), ...(real ? { y: exact(0) } : {}) },
      ...(multiplicity > 1 ? { detail: { multiplicity } } : {}),
      basis: { source: exactly ? 'graph-symbolic' : 'numeric-validator',
        validator: `${exactly ? 'exact root' : radius === null ? 'root found by Aberth iteration' : 'the only root in a disc round this point'} of a factor without repeated roots${multiplicity > 1 ? `, which counts ${multiplicity} times` : ''}` },
    })];
  });
  // Proved when no disc crosses the region's edge.
  const clear = points.every(({ root, radius }) => radius !== null && (radius === 0 || [root.re - region.reMin, region.reMax - root.re, root.im - region.imMin, region.imMax - root.im]
    .every((distance) => Math.abs(distance) > radius)));
  if (requested.has('complex-zero') && clear) {
    const total = (sign: 1 | -1) => inside.reduce((sum, { order }) => sum + Math.max(0, sign * order), 0);
    findings.push(countEvidence(request, itemId, { zeros: total(1), poles: total(-1) }, region, 'exact factors', '', serial));
  }
  return findings;
}

function countEvidence(request: GraphAnalysisRequestV1, itemId: string, counted: { zeros: number; poles: number },
  region: { reMin: number; reMax: number; imMin: number; imMax: number }, method: string, note: string, serial: () => number) {
  return evidence(request, 'complex-zero', [itemId], 'interval-proved', serial(), {
    relationValue: exact(counted.zeros), detail: { counted: { zeros: counted.zeros, poles: counted.poles } },
    basis: { source: 'numeric-validator', validator: `${method}: exactly ${counted.zeros} zero${counted.zeros === 1 ? '' : 's'} and ${counted.poles} pole${counted.poles === 1 ? '' : 's'} in [${region.reMin}, ${region.reMax}] × [${region.imMin}, ${region.imMax}], counted with multiplicity${note}` },
  });
}

function analyzeComplexMapping(input: {
  request: GraphAnalysisRequestV1;
  item: Extract<GraphClassifiedItemSnapshotV2, { kind: 'relation' }>;
  relation: Extract<GraphRelationIR, { kind: 'complex-mapping' }>;
  requested: Set<GraphAnalysisFeature>;
  serial: () => number;
  onEvaluations: (count: number) => void;
}) {
  const findings: GraphAnalysisEvidenceV1[] = [];
  const region = input.request.complexSearchRegion ?? {
    reMin: input.request.numericWindow?.xMin ?? -10, reMax: input.request.numericWindow?.xMax ?? 10,
    imMin: input.request.numericWindow?.yMin ?? -10, imMax: input.request.numericWindow?.yMax ?? 10,
  };
  const expression = input.relation.expression.mathJson;
  const rational = input.requested.has('complex-zero') || input.requested.has('complex-pole')
    ? graphRationalPoints(expression, input.request.parameterEnvironment) : null;
  if (rational) findings.push(...analyzeRationalMapping(input.request, input.item.itemId, rational, region, input.requested, input.serial));
  if (!rational && input.requested.has('complex-zero')) {
    const evaluator = graphComplexEvaluator(expression, input.request.parameterEnvironment);
    const originIsExact = exactZeroAtOrigin(expression) && region.reMin <= 0 && region.reMax >= 0
      && region.imMin <= 0 && region.imMax >= 0;
    if (originIsExact) findings.push(evidence(input.request, 'complex-zero', [input.item.itemId], 'exact-proved', input.serial(), {
      coordinates: complexPoint({ re: 0, im: 0 }), relationValue: exact(0),
      basis: { source: 'graph-symbolic', validator: 'structured zero factor identity' },
    }));
    const roots = findComplexNewtonCandidates({ evaluator, region, gridSize: 7, lowDiscrepancySeedCount: 8 });
    input.onEvaluations(roots.diagnostics.totalEvaluations);
    // PTX-ENGINE1 (E8): for meromorphic maps, guaranteed enclosures prove each zero (f winds round 0 in a tiny box
    // where it is bounded) and the argument principle counts every zero and pole in the region exactly.
    const port = defaultPtxSolverPort();
    const f = port.complexFunction(expression, input.request.parameterEnvironment);
    const enclose = port.complexEnclosure?.(expression, input.request.parameterEnvironment) ?? null;
    const encloseInverse = port.complexEnclosure?.(ptxReciprocalExpression(expression), input.request.parameterEnvironment) ?? null;
    let multiplicityFound = originIsExact ? 1 : 0;
    for (const candidate of roots.candidates) {
      if (originIsExact && Math.hypot(candidate.value.re, candidate.value.im) < 1e-7) continue;
      const proof = f && enclose ? ptxProveComplexZero(f, enclose, candidate.value, Math.max(1e-9 * (1 + Math.hypot(candidate.value.re, candidate.value.im)), 100 * candidate.residualNorm)) : null;
      multiplicityFound += proof?.multiplicity ?? 1;
      findings.push(evidence(input.request, 'complex-zero', [input.item.itemId], proof ? 'interval-proved' : 'numeric-validated', input.serial(), {
        coordinates: complexPoint(candidate.value, proof ? proof.radius : Math.max(1e-10, candidate.residualNorm)),
        relationValue: approximate(0, candidate.residualNorm),
        basis: proof ? { source: 'numeric-validator', validator: `f winds round 0 ${proof.multiplicity === 1 ? 'once' : `${proof.multiplicity} times`} in a box of half-width ${proof.radius.toPrecision(2)} where it is bounded` }
          : { source: 'numeric-validator', validator: `bounded complex Newton search in [${region.reMin}, ${region.reMax}] × [${region.imMin}, ${region.imMax}]`, residualBound: candidate.residualNorm },
      }));
    }
    const counted = f && enclose && encloseInverse ? ptxCountZerosAndPoles(f, enclose, encloseInverse, region) : null;
    if (counted) {
      findings.push(countEvidence(input.request, input.item.itemId, counted, region, 'argument principle',
        multiplicityFound < counted.zeros ? ` (${multiplicityFound} located)` : '', input.serial));
    } else {
      findings.push(evidence(input.request, 'complex-zero', [input.item.itemId], 'inconclusive', input.serial(), {
        basis: { source: 'numeric-validator', validator: `bounded search region [${region.reMin}, ${region.reMax}] × [${region.imMin}, ${region.imMax}]` },
        stopReason: { code: 'analysis-inconclusive', detailCode: 'bounded-complex-search-does-not-prove-global-completeness' },
      }));
    }
  }
  const poleExpression = complexPoleExpression(expression);
  if (!rational && input.requested.has('complex-pole')) {
    if (poleExpression === 'z' && region.reMin <= 0 && region.reMax >= 0 && region.imMin <= 0 && region.imMax >= 0) {
      findings.push(evidence(input.request, 'complex-pole', [input.item.itemId], 'exact-proved', input.serial(), {
        coordinates: complexPoint({ re: 0, im: 0 }),
        basis: { source: 'graph-symbolic', validator: 'structured denominator or negative-power exclusion' },
      }));
    } else if (poleExpression !== undefined) {
      const poleEvaluator = graphComplexEvaluator(poleExpression, input.request.parameterEnvironment);
      const poles = findComplexNewtonCandidates({ evaluator: poleEvaluator, region, gridSize: 7, lowDiscrepancySeedCount: 8 });
      input.onEvaluations(poles.diagnostics.totalEvaluations);
      for (const candidate of poles.candidates) findings.push(evidence(
        input.request, 'complex-pole', [input.item.itemId], 'numeric-validated', input.serial(), {
          coordinates: complexPoint(candidate.value, Math.max(1e-10, candidate.residualNorm)),
          basis: { source: 'numeric-validator', validator: 'bounded denominator-zero search', residualBound: candidate.residualNorm },
        },
      ));
    }
  }
  if (input.requested.has('branch-point')) {
    // Points are proved only when the multivalued operator's argument is
    // affine in z; other arguments stay explicitly inconclusive.
    const branches = graphComplexBranchGeometry(expression, 'z', input.request.parameterEnvironment);
    for (const { family, z: point } of branches.points) {
      if (point.re < region.reMin || point.re > region.reMax || point.im < region.imMin || point.im > region.imMax) continue;
      findings.push(evidence(input.request, 'branch-point', [input.item.itemId], 'exact-proved', input.serial(), {
        coordinates: complexPoint(point),
        basis: { source: 'reviewed-public-fact', validator: `${family} of an affine argument` },
      }));
    }
    if (branches.unresolvedOperators.length > 0) {
      findings.push(evidence(input.request, 'branch-point', [input.item.itemId], 'inconclusive', input.serial(), {
        basis: { source: 'graph-symbolic', validator: `branch geometry of ${[...new Set(branches.unresolvedOperators)].join(', ')} with a non-affine argument` },
        stopReason: { code: 'analysis-inconclusive', detailCode: 'branch-geometry-non-affine-argument' },
      }));
    }
  }
  return findings;
}

function add(a: Polynomial, b: Polynomial): Polynomial {
  return [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
}
function scale(a: Polynomial, factor: number): Polynomial {
  return [a[0] * factor, a[1] * factor, a[2] * factor];
}
function multiply(a: Polynomial, b: Polynomial): Polynomial | undefined {
  if ((a[2] !== 0 && (b[1] !== 0 || b[2] !== 0)) || (b[2] !== 0 && a[1] !== 0)) return undefined;
  return [a[0] * b[0], a[0] * b[1] + a[1] * b[0], a[0] * b[2] + a[1] * b[1] + a[2] * b[0]];
}
function polynomial(node: unknown): Polynomial | undefined {
  if (typeof node === 'number' && Number.isFinite(node)) return [node, 0, 0];
  if (node === 'x') return [0, 1, 0];
  if (!Array.isArray(node) || typeof node[0] !== 'string') return undefined;
  const operands = node.slice(1);
  if (node[0] === 'Negate' && operands.length === 1) {
    const value = polynomial(operands[0]);
    return value && scale(value, -1);
  }
  if (node[0] === 'Add') {
    let value: Polynomial = [0, 0, 0];
    for (const operand of operands) {
      const term = polynomial(operand);
      if (!term) return undefined;
      value = add(value, term);
    }
    return value;
  }
  if (node[0] === 'Multiply') {
    let value: Polynomial = [1, 0, 0];
    for (const operand of operands) {
      const factor = polynomial(operand);
      if (!factor) return undefined;
      const next = multiply(value, factor);
      if (!next) return undefined;
      value = next;
    }
    return value;
  }
  if (node[0] === 'Power' && operands[0] === 'x' && operands[1] === 2) return [0, 0, 1];
  return undefined;
}

function polynomialRoots([c, b, a]: Polynomial) {
  if (a === 0) return b === 0 ? [] : [-c / b];
  const discriminant = b * b - 4 * a * c;
  if (discriminant < 0) return [];
  if (discriminant === 0) return [-b / (2 * a)];
  const root = Math.sqrt(discriminant);
  return [(-b - root) / (2 * a), (-b + root) / (2 * a)];
}

/** A shared part of two curves: its points (rounded, at most 160), no coordinates, so never a dot or a trace snap. */
function sharedEvidence(coincidence: { points: Array<{ x: number; y: number }> }): Partial<GraphAnalysisEvidenceV1> {
  const stride = Math.max(1, Math.ceil(coincidence.points.length / 160));
  const round = (value: number) => Number(value.toPrecision(10));
  return {
    detail: { shared: coincidence.points.filter((_, index) => index % stride === 0).map((point) => ({ x: round(point.x), y: round(point.y) })) },
    basis: { source: 'numeric-validator', validator: 'the curves agree at every sampled point of the shared part' },
  };
}

function approximate(value: number, errorBound?: number): GraphFeatureValueV1 {
  return { kind: 'approximate', value, ...(errorBound === undefined ? {} : { errorBound }) };
}
function exact(value: number, form?: { latex: string; mathJson: unknown }): GraphFeatureValueV1 {
  return { kind: 'exact', value: form ? graphAnalysisExactForm(value, form) : graphAnalysisExactValue(value) };
}

function evidence(
  request: GraphAnalysisRequestV1,
  feature: GraphAnalysisFeature,
  itemIds: string[],
  level: GraphAnalysisEvidenceV1['level'],
  serial: number,
  extra: Partial<GraphAnalysisEvidenceV1> = {},
): GraphAnalysisEvidenceV1 {
  return {
    version: 1,
    evidenceId: `${request.requestId}.${feature}.${serial}`,
    documentId: request.documentId,
    revisions: { ...request.revisions },
    itemIds,
    feature,
    level,
    conditions: [],
    basis: { source: level === 'exact-proved' ? 'graph-symbolic' : 'numeric-validator' },
    ...extra,
  };
}

function evaluatorFor(
  expression: GraphExpressionIR,
  item: GraphClassifiedItemSnapshotV2,
  environment: Record<string, number>,
  cache: GraphExpressionPlanCache,
): Evaluator | undefined {
  const compiled = cache.getOrCompile({
    planId: `graph-analysis.${item.itemId}`,
    sourceRevision: item.kind === 'relation' || item.kind === 'piecewise' || item.kind === 'point-set'
      ? item.source.sourceRevision : 0,
    expression,
  });
  if (!compiled.ok) return undefined;
  const runner = createGraphExpressionEvaluator(compiled.plan);
  return (x) => {
    const result = runner.evaluate({ ...environment, x });
    return result.status === 'finite' ? result.value : undefined;
  };
}

/** A one-equation locus as a real function of (Re z, Im z); inequalities and chains have no single curve. */
function locusCurve(relation: Extract<GraphRelationIR, { kind: 'complex-locus' }>, parameters: Record<string, number>): PtxPlaneFunction | null {
  const [clause] = relation.clauses;
  if (relation.clauses.length !== 1 || clause!.operator !== '=') return null;
  const f = defaultPtxSolverPort().complexFunction(['Add', clause!.left.mathJson, ['Negate', clause!.right.mathJson]], parameters);
  if (!f) return null;
  return (x, y) => {
    const value = f({ re: x, im: y });
    return value && Math.abs(value.im) <= 1e-9 * Math.max(1, Math.abs(value.re)) ? value.re : undefined;
  };
}

function relationExpression(relation: GraphRelationIR) {
  return relation.kind === 'explicit-y' ? relation.rhs : undefined;
}

function surfaceEvaluatorFor(
  relation: Extract<GraphRelationIR, { kind: 'real-surface' }>,
  item: Extract<GraphClassifiedItemSnapshotV2, { kind: 'relation' }>,
  environment: Record<string, number>,
  cache: GraphExpressionPlanCache,
): SurfaceEvaluator | undefined {
  const compiled = cache.getOrCompile({
    planId: `graph-analysis.${item.itemId}.surface`, sourceRevision: item.source.sourceRevision,
    expression: relation.z,
  });
  if (!compiled.ok) return undefined;
  const runner = createGraphExpressionEvaluator(compiled.plan);
  return (x, y) => {
    const result = runner.evaluate({ ...environment, x, y });
    return result.status === 'finite' ? result.value : undefined;
  };
}

function analyzeSurface(input: {
  request: GraphAnalysisRequestV1;
  item: Extract<GraphClassifiedItemSnapshotV2, { kind: 'relation' }>;
  run: SurfaceEvaluator;
  window: GraphViewportV1;
  requested: Set<GraphAnalysisFeature>;
  serial: () => number;
  onEvaluation: () => void;
}) {
  const findings: GraphAnalysisEvidenceV1[] = [];
  const bounds = input.item.relation.kind === 'real-surface' && input.item.relation.bounds
    ? input.item.relation.bounds : input.window;
  const steps = 28;
  const dx = (bounds.xMax - bounds.xMin) / steps;
  const dy = (bounds.yMax - bounds.yMin) / steps;
  const values: Array<Array<number | undefined>> = [];
  for (let row = 0; row <= steps; row += 1) {
    const line: Array<number | undefined> = [];
    for (let column = 0; column <= steps; column += 1) {
      line.push(input.run(bounds.xMin + column * dx, bounds.yMin + row * dy)); input.onEvaluation();
    }
    values.push(line);
  }
  let boundaryCount = 0; let contourCount = 0; let stationaryCount = 0;
  for (let row = 1; row < steps; row += 1) for (let column = 1; column < steps; column += 1) {
    const z = values[row]![column];
    const neighbors = [values[row]![column - 1], values[row]![column + 1], values[row - 1]![column], values[row + 1]![column]];
    const x = bounds.xMin + column * dx; const y = bounds.yMin + row * dy;
    if (z === undefined) {
      if (input.requested.has('domain-boundary') && boundaryCount < 12 && neighbors.some((value) => value !== undefined)) {
        findings.push(evidence(input.request, 'domain-boundary', [input.item.itemId], 'sampled-estimate', input.serial(), {
          coordinates: { x: approximate(x, dx), y: approximate(y, dy) },
          basis: { source: 'sampler', validator: 'finite/non-finite surface cell boundary' },
        })); boundaryCount += 1;
      }
      continue;
    }
    if (input.requested.has('level-contour') && contourCount < 16
      && neighbors.some((value) => value !== undefined && (value < 0) !== (z < 0))) {
      findings.push(evidence(input.request, 'level-contour', [input.item.itemId], 'numeric-validated', input.serial(), {
        coordinates: { x: approximate(x, dx), y: approximate(y, dy), z: approximate(0, Math.abs(z)) },
        relationValue: approximate(0, Math.abs(z)),
        basis: { source: 'numeric-validator', validator: 'z=0 sign-change cell', residualBound: Math.abs(z) },
      })); contourCount += 1;
    }
    if ((!input.requested.has('stationary-point') && !input.requested.has('local-extremum')) || stationaryCount >= 10
      || neighbors.some((value) => value === undefined)) continue;
    const numericNeighbors = neighbors as [number, number, number, number];
    const [left, right, down, up] = numericNeighbors;
    const gx = (right - left) / (2 * dx); const gy = (up - down) / (2 * dy);
    const gradientBound = Math.hypot(gx, gy);
    const scale = Math.max(1, Math.abs(z));
    if (gradientBound > 0.04 * scale / Math.max(dx, dy)) continue;
    const localMinimum = numericNeighbors.every((value) => value >= z);
    const localMaximum = numericNeighbors.every((value) => value <= z);
    if (input.requested.has('stationary-point')) findings.push(evidence(
      input.request, 'stationary-point', [input.item.itemId], 'numeric-validated', input.serial(), {
        coordinates: { x: approximate(x, dx / 2), y: approximate(y, dy / 2), z: approximate(z, gradientBound * Math.max(dx, dy)) },
        basis: { source: 'numeric-validator', validator: 'central-difference gradient', residualBound: gradientBound },
      },
    ));
    if (input.requested.has('local-extremum') && (localMinimum || localMaximum)) findings.push(evidence(
      input.request, 'local-extremum', [input.item.itemId], 'numeric-validated', input.serial(), {
        coordinates: { x: approximate(x, dx / 2), y: approximate(y, dy / 2), z: approximate(z, gradientBound * Math.max(dx, dy)) },
        basis: { source: 'numeric-validator', validator: localMinimum ? 'local grid minimum' : 'local grid maximum', residualBound: gradientBound },
      },
    ));
    stationaryCount += 1;
  }
  return findings;
}

export async function runGraphAnalysisRequest(
  request: GraphAnalysisRequestV1,
  cache = new GraphExpressionPlanCache(100),
  control: GraphAnalysisControl = {},
): Promise<GraphAnalysisResultV1> {
  const now = control.now ?? (() => performance.now());
  const started = now();
  let evaluatedPointCount = 0;
  let serial = 0;
  const findings: GraphAnalysisEvidenceV1[] = [];
  const stopReasons: GraphStopReason[] = [];
  /** Items whose search was cut off by their share of the time limit: what was found for them may be incomplete. */
  const outOfTime = new Set<string>();
  const window = request.numericWindow ?? { coordinateSystem: 'cartesian' as const, xMin: -10, xMax: 10, yMin: -10, yMax: 10 };
  const requested = new Set(request.features);
  // Points of interest only need the selected item's features (and its crossings with others); Analyze asks for all.
  const focus = request.focusItemIds ? new Set(request.focusItemIds) : null;
  const unfocusedPair = (a: string, b: string) => focus !== null && !focus.has(a) && !focus.has(b);
  // y = f(x) curves (piecewise ones too, with no single expression) that can meet each other.
  // `provable` is the same function with exact slopes and guaranteed ranges, where it has them.
  const explicitItems: Array<{ item: GraphClassifiedItemSnapshotV2; run: Evaluator; expression: GraphExpressionIR | null; provable: PtxRealFunction | null }> = [];
  const locusItems: Array<{ itemId: string; curve: PtxPlaneFunction }> = [];
  // Real curves of every other kind (x = f(y), parametric, polar, implicit, region edges, trajectories).
  const curveItems: Array<{ itemId: string; curve: PtxCurve }> = [];
  const ptx = defaultPtxSolverPort();
  const curveEvidence = (feature: GraphAnalysisFeature, itemIds: string[], level: GraphAnalysisEvidenceV1['level'], extra?: Partial<GraphAnalysisEvidenceV1>) => (
    evidence(request, feature, itemIds, level, serial++, extra));

  for (const [itemIndex, snapshot] of request.items.entries()) {
    // Unfocused items only supply curves to intersect with focused ones: no features of their own are worked out.
    const requestedHere = !focus || focus.has(snapshot.itemId) ? requested : NO_FEATURES;
    if (control.isCancelled?.()) break;
    if (now() - started > request.maximumTimeMs) {
      stopReasons.push({ code: 'analysis-inconclusive', detailCode: 'time-budget-exceeded' });
      break;
    }
    // Each item gets a fair share of the time left, so one heavy curve cannot starve the ones after it.
    const itemStarted = now();
    const itemShare = Math.max(40, (request.maximumTimeMs - (itemStarted - started)) / (request.items.length - itemIndex));
    const itemFinder = {
      isCancelled: () => {
        if (control.isCancelled?.()) return true;
        if (now() - itemStarted <= itemShare) return false;
        outOfTime.add(snapshot.itemId);
        return true;
      },
      onEvaluation: () => { evaluatedPointCount += 1; },
    };
    if (snapshot.kind !== 'relation') {
      if (snapshot.kind === 'piecewise') {
        const piecewise = analyzeGraphPiecewise({
          snapshot, window, parameters: request.parameterEnvironment, requested: requestedHere,
          evidence: curveEvidence, approximate, exact, finder: itemFinder,
        });
        findings.push(...piecewise.findings);
        if (piecewise.run) explicitItems.push({ item: snapshot, run: piecewise.run, expression: null, provable: piecewise.run });
        else {
          // x = f(y) and polar piecewise curves: the same points as their plain forms.
          const curve = analyzeGraphCurve({ snapshot, window, parameters: request.parameterEnvironment, requested: requestedHere, evidence: curveEvidence, approximate, finder: itemFinder });
          findings.push(...curve.findings);
          for (const each of curve.curves) curveItems.push({ itemId: snapshot.itemId, curve: each });
        }
      }
      await control.yieldBetweenItems?.();
      continue;
    }
    if (snapshot.relation.kind === 'real-surface') {
      const run = surfaceEvaluatorFor(snapshot.relation, snapshot, request.parameterEnvironment, cache);
      if (run) findings.push(...analyzeSurface({
        request, item: snapshot, run, window, requested: requestedHere, serial: () => serial++,
        onEvaluation: () => { evaluatedPointCount += 1; },
      }));
      await control.yieldBetweenItems?.();
      continue;
    }
    if (snapshot.relation.kind === 'complex-roots') {
      if (requestedHere.has('complex-zero')) findings.push(...analyzeComplexRoots(request, snapshot.itemId, snapshot.relation, () => serial++));
      await control.yieldBetweenItems?.();
      continue;
    }
    if (snapshot.relation.kind === 'complex-mapping') {
      findings.push(...analyzeComplexMapping({
        request, item: snapshot, relation: snapshot.relation, requested: requestedHere,
        serial: () => serial++, onEvaluations: (count) => { evaluatedPointCount += count; },
      }));
      await control.yieldBetweenItems?.();
      continue;
    }
    if (snapshot.relation.kind === 'complex-locus') {
      const curve = locusCurve(snapshot.relation, request.parameterEnvironment);
      if (curve) locusItems.push({ itemId: snapshot.itemId, curve });
    }
    if (snapshot.relation.kind !== 'explicit-y' && snapshot.relation.kind !== 'complex-locus') {
      const curve = analyzeGraphCurve({ snapshot, window, parameters: request.parameterEnvironment, requested: requestedHere, evidence: curveEvidence, approximate, finder: itemFinder });
      if (curve.handled) {
        findings.push(...curve.findings);
        for (const each of curve.curves) curveItems.push({ itemId: snapshot.itemId, curve: each });
        await control.yieldBetweenItems?.();
        continue;
      }
    }
    const expression = relationExpression(snapshot.relation);
    if (!expression) {
      for (const feature of request.features) {
        findings.push(evidence(request, feature, [snapshot.itemId], 'unsupported', serial++, {
          stopReason: { code: 'analysis-unsupported', detailCode: snapshot.relation.kind },
        }));
      }
      continue;
    }
    const run = evaluatorFor(expression, snapshot, request.parameterEnvironment, cache);
    if (!run) continue;
    const coefficients = polynomial(expression.mathJson);
    // The same function through the PTX port, with exact slopes and guaranteed ranges, for interval proofs (PTX-ENGINE1).
    const provable = ptx.realFunction(expression, 'x', request.parameterEnvironment);
    explicitItems.push({ item: snapshot, run, expression, provable });
    const finder = itemFinder;
    if (requestedHere.has('root') || requestedHere.has('x-intercept')) {
      // PTX finders: exact polynomial roots of any degree the exact path splits; otherwise bracketed and touching roots.
      const roots = ptxRealRoots(run, window.xMin, window.xMax, finder,
        ptx.realPolynomialRoots(expression.mathJson, 'x', request.parameterEnvironment));
      for (const found of roots) {
        const proof = found.level !== 'exact-proved' && provable ? ptxProveRealZero(provable, found.x, found.errorBound) : null;
        const root = proof ? { ...found, x: (proof.lo + proof.hi) / 2, errorBound: (proof.hi - proof.lo) / 2 + Number.EPSILON, level: 'interval-proved' as const } : found;
        const proved = root.level === 'exact-proved';
        const x = proved ? exact(root.x, root.form) : approximate(root.x, root.errorBound);
        for (const feature of ['root', 'x-intercept'] as const) if (requestedHere.has(feature)) {
          findings.push(evidence(request, feature, [snapshot.itemId], root.level, serial++, {
            // Where a root is proved, y is 0 there by definition.
            coordinates: { x, y: proved || proof ? exact(0) : approximate(0, root.residual || 1e-9) },
            relationValue: proved || proof ? exact(0) : approximate(0, root.residual || 1e-9),
            basis: proved
              ? { source: 'graph-symbolic', validator: 'exact polynomial factorisation' }
              : { source: 'numeric-validator', validator: root.level === 'interval-proved' ? (proof?.unique ? 'Krawczyk test: exactly one root in the bound' : 'guaranteed sign change on a continuous interval')
                : root.level === 'numeric-validated' ? 'bracketed bisection' : 'touching root: minimum of |f| at zero', residualBound: Math.max(root.residual, 1e-12) },
          }));
        }
      }
      // Where the curve lies on the axis: one finding per stretch, not one root per sample.
      if (requestedHere.has('root')) {
        for (const stretch of ptxRealZeroStretches(run, window.xMin, window.xMax, finder)) {
          findings.push(evidence(request, 'root', [snapshot.itemId], 'numeric-validated', serial++,
            graphStretchEvidence(stretch, window, 'zero at every sample of the stretch; its ends located by bisection')));
        }
      }
    }
    if (requestedHere.has('y-intercept')) {
      const y = run(0); evaluatedPointCount += 1;
      if (y !== undefined) {
        const known = graphValueAt({ f: provable, expression: expression.mathJson, variable: 'x', parameters: request.parameterEnvironment, at: { value: 0, mathJson: 0 }, value: y });
        findings.push(evidence(request, 'y-intercept', [snapshot.itemId], known.kind === 'exact' ? 'exact-proved' : known.errorBound !== undefined ? 'interval-proved' : 'numeric-validated', serial++, {
          coordinates: { x: exact(0), y: known },
        }));
      }
    }
    const vertex = requestedHere.has('extremum') && coefficients?.[2]
      ? graphExactVertex(expression.mathJson, 'x', -coefficients[1] / (2 * coefficients[2]), request.parameterEnvironment) : null;
    if (vertex && coefficients) {
      const y = run(vertex.value); evaluatedPointCount += 1;
      if (y !== undefined) findings.push(evidence(request, 'extremum', [snapshot.itemId], 'exact-proved', serial++, {
        coordinates: { x: exact(vertex.value, vertex), y: graphValueAt({ f: provable, expression: expression.mathJson, variable: 'x',
          parameters: request.parameterEnvironment, at: vertex, value: y }) },
        detail: { kind: coefficients[2] > 0 ? 'minimum' : 'maximum' },
        basis: { source: 'graph-symbolic', validator: coefficients[2] > 0 ? 'quadratic local minimum' : 'quadratic local maximum' },
      }));
    } else if (requestedHere.has('extremum')) {
      for (const extremum of ptxRealExtrema(provable ?? run, window.xMin, window.xMax, finder)) {
        const proof = provable ? ptxProveRealExtremum(provable, extremum.x, extremum.errorBound, extremum.kind) : null;
        const errorBound = proof ? Math.max(extremum.x - proof.lo, proof.hi - extremum.x) : extremum.errorBound;
        findings.push(evidence(request, 'extremum', [snapshot.itemId], proof ? 'interval-proved' : extremum.level, serial++, {
          // The height is bounded by the curve's range over every x the extremum can be at.
          coordinates: { x: approximate(extremum.x, errorBound), y: proof ? graphValueAt({ f: provable, expression: expression.mathJson, variable: 'x',
            parameters: request.parameterEnvironment, at: { value: extremum.x, errorBound }, value: extremum.y }) : approximate(extremum.y) },
          detail: { kind: extremum.kind },
          basis: { source: 'numeric-validator', validator: proof ? `local ${extremum.kind}: guaranteed slope sign change` : `local ${extremum.kind}: slope sign change refined by golden-section search` },
        }));
      }
    }
    const node = expression.mathJson;
    // Holes, poles and asymptotes from the PTX finders: exact lines for rational functions, numeric otherwise.
    if (['hole', 'pole', 'vertical-asymptote', 'horizontal-asymptote', 'oblique-asymptote', 'domain-boundary'].some((feature) => requestedHere.has(feature as GraphAnalysisFeature))) {
      const itemIds = [snapshot.itemId];
      // In a ratio of polynomials a hole sits at an exact root of the denominator.
      const rational = ptx.rationalEndBehaviour(node, 'x', request.parameterEnvironment) !== null;
      for (const hole of ptxRealDiscontinuities(run, node, 'x', window.xMin, window.xMax, ptx, request.parameterEnvironment, finder)) {
        if (hole.kind === 'hole' && requestedHere.has('hole')) findings.push(evidence(request, 'hole', itemIds, rational ? 'exact-proved' : 'numeric-validated', serial++, {
          coordinates: { x: rational ? exact(hole.x) : approximate(hole.x, 1e-12 * Math.max(1, Math.abs(hole.x))), y: approximate(hole.limit, 1e-8 * Math.max(1, Math.abs(hole.limit))) },
          basis: rational ? { source: 'graph-symbolic', validator: 'common root of numerator and denominator' }
            : { source: 'numeric-validator', validator: 'both one-sided limits agree where the curve has no value' },
        }));
      }
      for (const line of ptxAsymptotes(run, node, 'x', window.xMin, window.xMax, ptx, request.parameterEnvironment, finder)) {
        const sides = line.sides.length === 2 ? 'both sides' : line.sides[0] === 1 ? (line.kind === 'vertical' ? 'the right' : 'x → +∞') : (line.kind === 'vertical' ? 'the left' : 'x → −∞');
        const basis = line.level === 'exact-proved'
          ? { source: 'graph-symbolic' as const, validator: `exact rational function (${sides})` }
          : { source: 'numeric-validator' as const, validator: `values settle or grow without bound (${sides})` };
        const value = (number: number) => (line.level === 'exact-proved' ? exact(number) : approximate(number, 1e-6 * Math.max(1, Math.abs(number))));
        if (line.kind === 'vertical') {
          // One-sided edges (ln x at 0) are domain boundaries already reported by the log and root rule below.
          for (const feature of ['vertical-asymptote', 'pole', ...(line.sides.length === 2 ? ['domain-boundary' as const] : [])] as const) if (requestedHere.has(feature)) {
            findings.push(evidence(request, feature, itemIds, line.level, serial++, { coordinates: { x: value(line.x) }, basis }));
          }
        } else if (line.kind === 'horizontal' && requestedHere.has('horizontal-asymptote')) {
          findings.push(evidence(request, 'horizontal-asymptote', itemIds, line.level, serial++, { coordinates: { y: value(line.y) }, basis }));
        } else if (line.kind === 'oblique' && requestedHere.has('oblique-asymptote')) {
          // The line y = mx + b: its y-intercept (0, b) as coordinates and its slope m as the relation value.
          findings.push(evidence(request, 'oblique-asymptote', itemIds, line.level, serial++, {
            coordinates: { x: exact(0), y: value(line.intercept) }, relationValue: value(line.slope), basis,
          }));
        }
      }
    }
    if (Array.isArray(node) && (node[0] === 'Ln' || node[0] === 'Sqrt') && requestedHere.has('domain-boundary')) {
      const argument = polynomial(node[1]);
      if (argument) for (const x of polynomialRoots(argument)) findings.push(evidence(request, 'domain-boundary', [snapshot.itemId], 'exact-proved', serial++, { coordinates: { x: exact(x) } }));
    }
    await control.yieldBetweenItems?.();
  }

  if (!control.isCancelled?.() && requested.has('intersection')) {
    const finder = { isCancelled: control.isCancelled, onEvaluation: () => { evaluatedPointCount += 2; } };
    for (let first = 0; first < explicitItems.length; first += 1) for (let second = first + 1; second < explicitItems.length; second += 1) {
      const a = explicitItems[first]; const b = explicitItems[second];
      if (unfocusedPair(a!.item.itemId, b!.item.itemId)) continue;
      const exactDifference = a.expression && b.expression
        ? ptx.realPolynomialRoots(['Add', a.expression.mathJson, ['Negate', b.expression.mathJson]], 'x', request.parameterEnvironment) : null;
      // Guaranteed ranges of f − g, when both have them, prove the crossings found.
      const difference = a.provable && b.provable ? ptxDifference(a.provable, b.provable) : null;
      for (const found of ptxRealIntersections(a.run, b.run, window.xMin, window.xMax, finder, exactDifference)) {
        const proof = found.level !== 'exact-proved' && difference ? ptxProveRealZero(difference, found.x, found.errorBound) : null;
        const point = proof ? { ...found, level: 'interval-proved' as const, x: (proof.lo + proof.hi) / 2, errorBound: (proof.hi - proof.lo) / 2 + Number.EPSILON } : found;
        const proved = point.level === 'exact-proved';
        // Both curves pass through the point, so either one's exact height is the height.
        const root = proved && a.expression && b.expression ? graphExactRootNear(['Add', a.expression.mathJson, ['Negate', b.expression.mathJson]], 'x', point.x, request.parameterEnvironment) : null;
        const heights = proved || proof ? [a, b].flatMap(({ provable: f, expression }) => (f ? [graphValueAt({
          f, expression: expression?.mathJson, variable: 'x', parameters: request.parameterEnvironment,
          at: root ?? { value: point.x, ...(proof ? { errorBound: point.errorBound } : {}) }, value: point.y })] : [])) : [];
        const height = heights.find((value) => value.kind === 'exact') ?? heights[0] ?? approximate(point.y);
        findings.push(evidence(request, 'intersection', [a.item.itemId, b.item.itemId], point.level, serial++, {
          coordinates: { x: proved ? exact(point.x, root ?? undefined) : approximate(point.x, point.errorBound), y: height },
          basis: proved ? { source: 'graph-symbolic', validator: 'exact polynomial factorisation of the difference' }
            : { source: 'numeric-validator', validator: 'bracketed or touching root of the difference', residualBound: Math.max(point.residual, 1e-12) },
        }));
      }
      // Where the two curves lie on top of each other: one finding per stretch.
      for (const stretch of ptxRealCoincidences(a.run, b.run, window.xMin, window.xMax, finder)) {
        findings.push(evidence(request, 'intersection', [a.item.itemId, b.item.itemId], 'numeric-validated', serial++,
          graphStretchEvidence(stretch, window, 'the curves agree at every sample of the stretch; its ends located by bisection')));
      }
    }
    // Any other pair of real curves: each reduced to the smallest problem (PTX3).
    const everyCurve = [
      ...explicitItems.map((entry) => ({ itemId: entry.item.itemId, curve: { kind: 'graph' as const, f: entry.provable ?? entry.run }, graph: true })),
      ...curveItems.map((entry) => ({ ...entry, graph: false })),
    ];
    for (let first = 0; first < everyCurve.length; first += 1) for (let second = first + 1; second < everyCurve.length; second += 1) {
      const a = everyCurve[first]!; const b = everyCurve[second]!;
      if ((a.graph && b.graph) || a.itemId === b.itemId || unfocusedPair(a.itemId, b.itemId) || control.isCancelled?.()) continue;
      // Where the two lie on top of each other: one finding for the shared part, and no crossings inside it.
      const coincidence = ptxCurveCoincidence(a.curve, b.curve, window, finder);
      if (coincidence) findings.push(evidence(request, 'intersection', [a.itemId, b.itemId], 'numeric-validated', serial++, sharedEvidence(coincidence)));
      for (const point of ptxCurveIntersections(a.curve, b.curve, window, finder, coincidence)) {
        findings.push(evidence(request, 'intersection', [a.itemId, b.itemId], point.level, serial++, {
          coordinates: { x: approximate(point.x, point.errorBound), y: approximate(point.y, point.errorBound) },
          basis: { source: 'numeric-validator', validator: 'where the two curves meet: root along one curve of the other\'s equation, or Newton in the plane' },
        }));
      }
    }
    // Complex loci meet where both clause functions vanish (two curves in the (Re z, Im z) plane).
    for (let first = 0; first < locusItems.length; first += 1) for (let second = first + 1; second < locusItems.length; second += 1) {
      const a = locusItems[first]!; const b = locusItems[second]!;
      if (unfocusedPair(a.itemId, b.itemId)) continue;
      const coincidence = ptxCurveCoincidence({ kind: 'implicit', F: a.curve }, { kind: 'implicit', F: b.curve }, window, finder);
      if (coincidence) findings.push(evidence(request, 'intersection', [a.itemId, b.itemId], 'numeric-validated', serial++, sharedEvidence(coincidence)));
      for (const point of ptxPlaneIntersections(a.curve, b.curve, window, ptx)) {
        if (ptxOnSharedStretch(point, coincidence, window)) continue;
        findings.push(evidence(request, 'intersection', [a.itemId, b.itemId], point.level, serial++, {
          coordinates: { x: approximate(point.x, point.errorBound), y: approximate(point.y, point.errorBound) },
          basis: { source: 'numeric-validator', validator: 'common zero of both loci, seeded Newton in the plane', residualBound: 1e-9 },
        }));
      }
    }
  }

  const cancelled = control.isCancelled?.() ?? false;
  if (!cancelled) {
    for (const itemId of outOfTime) stopReasons.push({ code: 'analysis-inconclusive', detailCode: 'time-budget-exceeded', path: itemId });
  }
  const elapsedMs = Math.max(0, now() - started);
  const status = cancelled ? 'cancelled' : stopReasons.length ? 'partial' : 'complete';
  if (cancelled) stopReasons.push({ code: 'analysis-inconclusive', detailCode: 'cancelled' });
  return {
    version: 1,
    requestId: request.requestId,
    workspaceInstanceId: request.workspaceInstanceId,
    documentId: request.documentId,
    revisions: { ...request.revisions },
    status,
    evidence: findings,
    canonicalResult: buildGraphAnalysisCanonicalResult(request, findings),
    stopReasons,
    diagnostics: {
      elapsedMs,
      evaluatedPointCount,
      exactFindingCount: findings.filter((entry) => entry.level === 'exact-proved').length,
      validatedFindingCount: findings.filter((entry) => entry.level === 'numeric-validated').length,
      analysisRevision: request.revisions.mathematics,
    },
  };
}
