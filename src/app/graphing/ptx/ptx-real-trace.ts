// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  defaultPtxSolverPort,
  graphConstantValue,
  graphExactRootNear,
  graphValueAt,
  ptxNumber,
  ptxProjectToCurve,
  ptxRefineExplicit,
  ptxRefineParametric,
  type GraphDocumentV4,
  type GraphExpressionIR,
  type GraphFeatureValueV1,
  type GraphPiecewiseConditionEvidenceV1,
  type GraphPiecewiseSpecV1,
  type PtxCurvePoint,
  type GraphViewportV1,
  type PtxLevel,
  type PtxPlaneFunction,
  type PtxRealFunction,
  graphExactMathJsonNumber,
} from '../../../lib/graphing';
import { ptxRegions, ptxRegionEdgeText, type PtxRegionEdge } from './ptx-region-trace';
import {
  PTX_LABEL_DIGITS, ptxShortestDecimal, ptxShownAt, ptxShownComplex, ptxShownEquation, ptxShownFeature, ptxShownText, type PtxShown,
} from './ptx-number-text';
import { ptxSnapOnArrival } from './ptx-snap';
import type { PtxDot } from './usePtxPointsOfInterest';

// Real-pane tracing through PTX: the hit test on the drawn path picks the item
// and a rough point; PTX evaluates explicit curves exactly at the pointer and
// projects onto implicit curves, then snaps to a point of interest on arrival.

/** What a coordinate is computed from, so that it can be known exactly or within a proved bound. */
type Formula = { f: PtxRealFunction; expression: unknown; variable: string; parameters: Readonly<Record<string, number>> };
type PiecewiseConditions = (itemId: string) => GraphPiecewiseConditionEvidenceV1 | undefined;

export type PtxRealRefiner =
  /** `formulaAt` is the expression drawn at an input, or of a named branch; null where that is not settled. */
  | { kind: 'explicit-y' | 'explicit-x'; f: PtxRealFunction; formulaAt: (value: number, branchId?: string) => Formula | null }
  | { kind: 'implicit'; F: PtxPlaneFunction }
  /** A parametric curve in `symbol`, a polar curve in θ, or a complex trajectory z(t). */
  | { kind: 'curve'; curve: PtxCurvePoint; symbol: string; polar: boolean; complex?: boolean;
      coordinates?: { x: Formula; y: Formula; radius?: Formula } }
  /** Typed points, each coordinate as well as it is known. */
  | { kind: 'points'; points: Array<{ x: PtxShown; y: PtxShown }> }
  /** A region: its edges, one boundary path each (`…:boundary:<index>`). */
  | { kind: 'region'; edges: PtxRegionEdge[] };

export type PtxRealTracePoint = {
  x: number; y: number; level: PtxLevel; errorBound: number; residual: number; dot: PtxDot | null;
  /** The coordinates (and r for polar) as well as they are known. */
  shown: { x: PtxShown; y: PtxShown; radius?: PtxShown };
  /** The parameter of a parametric or polar point (and r for polar). */
  parameter?: { symbol: string; value: number; radius?: number };
  /** A complex trajectory's point: read as z = x + iy. */
  complex?: boolean;
  /** On a region's edge: which condition it belongs to and whether it is included. */
  edge?: string;
};

function polarCurve(r: PtxRealFunction): PtxCurvePoint {
  return (theta) => {
    const radius = r(theta);
    return radius === undefined ? undefined : { x: radius * Math.cos(theta), y: radius * Math.sin(theta), radius };
  };
}

function formulaOf(expression: GraphExpressionIR, variable: string, parameters: Readonly<Record<string, number>>): Formula | null {
  const f = defaultPtxSolverPort().realFunction(expression, variable, parameters);
  return f ? { f, expression: expression.mathJson, variable, parameters } : null;
}

/** The expression of the branch drawn at an input: the first whose condition holds, once every boundary in view is solved. */
function piecewiseFormulas(piecewise: GraphPiecewiseSpecV1, variable: string, parameters: Readonly<Record<string, number>>,
  conditions: () => GraphPiecewiseConditionEvidenceV1 | undefined) {
  const port = defaultPtxSolverPort();
  const branches = piecewise.branches.map((branch) => ({
    id: branch.branchId, holds: port.piecewiseFunction({ version: 1, branches: [branch] }, variable, parameters),
    formula: 'rhs' in branch.relation ? formulaOf(branch.relation.rhs, variable, parameters) : null,
  }));
  const otherwise = piecewise.otherwise && 'rhs' in piecewise.otherwise ? formulaOf(piecewise.otherwise.rhs, variable, parameters) : null;
  return (value: number, branchId?: string) => {
    if (branchId !== undefined) return branches.find((branch) => branch.id === branchId)?.formula ?? otherwise;
    if (conditions()?.unresolvedBoundaryCount !== 0) return null;
    const drawn = branches.find((branch) => branch.holds?.(value) !== undefined);
    return drawn ? drawn.formula : otherwise;
  };
}

/** x = r(θ) cos θ and y = r(θ) sin θ as expressions, so that they have guaranteed ranges too. */
function polarCoordinates(radius: GraphExpressionIR, parameters: Readonly<Record<string, number>>) {
  const along = (operator: 'Cos' | 'Sin') => formulaOf({ ...radius, freeSymbols: [...new Set([...radius.freeSymbols, 'theta'])],
    mathJson: ['Multiply', radius.mathJson, [operator, 'theta']] } as GraphExpressionIR, 'theta', parameters);
  const x = along('Cos'); const y = along('Sin'); const r = formulaOf(radius, 'theta', parameters);
  return x && y && r ? { x, y, radius: r } : undefined;
}

/** Exact evaluators for the items PTX can refine; everything else keeps its sampled trace. */
export function ptxRealRefiners(document: GraphDocumentV4 | null, parameters: Readonly<Record<string, number>>, conditionsOf: PiecewiseConditions = () => undefined) {
  const port = defaultPtxSolverPort();
  const refiners = new Map<string, PtxRealRefiner>();
  for (const item of document?.items ?? []) {
    if (item.kind === 'note' || !item.visible) continue;
    if (item.kind === 'piecewise') {
      // The first-match function of all branches, so a sweep reads the branch drawn at each input.
      const kind = item.piecewise.branches[0]?.relation.kind;
      if (kind === 'explicit-y' || kind === 'explicit-x') {
        const variable = kind === 'explicit-y' ? 'x' : 'y';
        const f = port.piecewiseFunction(item.piecewise, variable, parameters);
        if (f) refiners.set(item.itemId, { kind, f, formulaAt: piecewiseFormulas(item.piecewise, variable, parameters, () => conditionsOf(item.itemId)) });
      } else if (kind === 'polar-radius') {
        const r = port.piecewiseFunction(item.piecewise, 'theta', parameters);
        if (r) refiners.set(item.itemId, { kind: 'curve', curve: polarCurve(r), symbol: 'θ', polar: true });
      }
      continue;
    }
    if (item.kind === 'point-set') {
      refiners.set(item.itemId, { kind: 'points', points: item.points.flatMap((point) => {
        const [x, y] = [point.x, point.y].map((coordinate) => {
          const known = graphConstantValue(coordinate, parameters);
          return known ? ptxShownKnown(known) : null;
        });
        return x && y ? [{ x, y }] : [];
      }) });
      continue;
    }
    if (item.kind !== 'relation') continue;
    const relation = item.relation;
    if (relation.kind === 'explicit-y' || relation.kind === 'explicit-x') {
      const formula = formulaOf(relation.rhs, relation.kind === 'explicit-y' ? 'x' : 'y', parameters);
      if (formula) refiners.set(item.itemId, { kind: relation.kind, f: formula.f, formulaAt: () => formula });
    } else if (relation.kind === 'implicit-equality') {
      const F = port.planeFunction(relation.left, relation.right, parameters);
      if (F) refiners.set(item.itemId, { kind: 'implicit', F });
    } else if (relation.kind === 'complex-trajectory') {
      const curve = port.curve({ relation }, parameters, { xMin: -10, xMax: 10, yMin: -10, yMax: 10 });
      if (curve?.kind === 'param') refiners.set(item.itemId, { kind: 'curve', curve: curve.point, symbol: curve.symbol, polar: false, complex: true });
    } else if (relation.kind === 'parametric-curve' || relation.kind === 'polar-radius') {
      const curve = port.curvePoint(relation, parameters);
      const symbol = relation.kind === 'polar-radius' ? 'θ' : relation.parameterSymbol;
      const [x, y] = relation.kind === 'polar-radius' ? [] : [relation.x, relation.y].map((side) => formulaOf(side, relation.parameterSymbol, parameters));
      const coordinates = relation.kind === 'polar-radius' ? polarCoordinates(relation.radius, parameters) : x && y ? { x, y } : undefined;
      if (curve) refiners.set(item.itemId, { kind: 'curve', curve, polar: relation.kind === 'polar-radius', symbol, ...(coordinates ? { coordinates } : {}) });
    }
  }
  // Regions (inequalities and chains): each boundary path is refined on its own edge.
  for (const region of ptxRegions(document, parameters)) refiners.set(region.itemId, { kind: 'region', edges: region.edges });
  return refiners;
}

/** A known value as shown; without its bound it is not proved. */
export function ptxShownKnown(value: GraphFeatureValueV1, form = true): PtxShown {
  const number = value.kind === 'approximate' ? value.value : Number(graphExactMathJsonNumber(value.value.mathJson) ?? value.value.canonicalLatex);
  return ptxShownFeature(value, number, 'interval-proved', form);
}

/** A formula at a place given by a decimal: exact or proved, or as `computed` when it has no guaranteed range there. */
function shownAt(formula: Formula | null | undefined, at: { value: number; mathJson?: unknown }, computed: { value: number; level: PtxLevel; errorBound: number }) {
  const known = formula ? graphValueAt({ ...formula, at, value: computed.value }) : null;
  return known && (known.kind === 'exact' || known.errorBound !== undefined) ? ptxShownKnown(known, false)
    : ptxShownAt(computed.value, computed.level === 'interval-proved' ? 'numeric-validated' : computed.level, computed.errorBound);
}

/**
 * The input a traced point is read at: the shortest decimal within half a pixel, or less where the curve is steep,
 * so that the point stays where it was picked.
 */
function decimalInput(value: number, pixelsPerUnit: number, movedPixels: (at: number) => number) {
  const reach = 0.5 / pixelsPerUnit;
  const at = Number.isFinite(reach) ? ptxShortestDecimal(value, reach) : value;
  return movedPixels(at) <= 1 ? at : value;
}

function frame(viewport: GraphViewportV1, size: { width: number; height: number }) {
  const units = { x: (viewport.xMax - viewport.xMin) / Math.max(1, size.width), y: (viewport.yMax - viewport.yMin) / Math.max(1, size.height) };
  return { units, toScreen: (x: number, y: number) => ({ x: (x - viewport.xMin) / units.x, y: (viewport.yMax - y) / units.y }) };
}

/** How far around a sampled parameter to search: a few sample steps of the path. */
export function ptxParameterSpan(values: Float64Array | undefined) {
  if (!values || values.length < 2) return 0.05;
  let low = Infinity; let high = -Infinity;
  for (const value of values) { if (value < low) low = value; if (value > high) high = value; }
  return Math.max(1e-9, 4 * (high - low) / (values.length - 1));
}

/**
 * The certified point for a sampled trace point: exact for explicit curves,
 * projected for implicit ones, sampled (numeric) otherwise; then the dot it has
 * arrived at, if any.
 */
export function ptxRefineRealTrace(refiner: PtxRealRefiner | undefined, itemId: string, world: { x: number; y: number },
  viewport: GraphViewportV1, size: { width: number; height: number }, dots: readonly PtxDot[],
  /** For parametric and polar curves: the sampled parameter and how far around it to search. */
  sampledParameter?: { value: number; span: number }, pointer?: { x: number; y: number },
  /** The traced path, which says which edge of a region it is. */
  pathId?: string): PtxRealTracePoint {
  const { units, toScreen } = frame(viewport, size);
  const onDot = (point: { x: number; y: number }) => {
    const dot = ptxSnapOnArrival(point, dots, toScreen, itemId);
    return dot ? ptxDotTracePoint(dot) : null;
  };
  const plain = (point: { x: number; y: number; level: PtxLevel; errorBound: number }) => ({
    x: ptxShownAt(point.x, point.level, point.errorBound), y: ptxShownAt(point.y, point.level, point.errorBound) });
  if (refiner?.kind === 'region') {
    const edge = refiner.edges[Number(/:boundary:(\d+)$/u.exec(pathId ?? '')?.[1] ?? 0)];
    const projected = edge ? ptxProjectToCurve(edge.F, world, units, 6) : null;
    if (edge && projected) return onDot(projected) ?? { ...projected, dot: null, edge: ptxRegionEdgeText(edge), shown: plain(projected) };
  }
  if (refiner?.kind === 'curve' && sampledParameter) {
    const found = ptxRefineParametric(refiner.curve, sampledParameter.value, sampledParameter.span, pointer ?? world, units);
    if (found) {
      const pixels = (a: { x: number; y: number }, b: { x: number; y: number }) => Math.hypot((a.x - b.x) / units.x, (a.y - b.y) / units.y);
      const velocity = refiner.curve.velocity?.(found.t);
      // How many pixels the point moves for each unit of t: from its velocity, or from a small step beside it.
      const step = sampledParameter.span * 1e-4; const beside = velocity ? undefined : refiner.curve(found.t + step);
      const speed = velocity ? Math.hypot(velocity.dx / units.x, velocity.dy / units.y) : beside ? pixels(beside, found) / step : Infinity;
      const t = decimalInput(found.t, speed, (at) => { const there = refiner.curve(at); return there ? pixels(there, found) : Infinity; });
      const point = refiner.curve(t) ?? found;
      const at = { value: t, mathJson: t }; const { coordinates } = refiner;
      const known = (formula: Formula | undefined, value: number) => shownAt(formula, at, { value, level: 'numeric-validated', errorBound: found.errorBound });
      const parameter = { symbol: refiner.symbol, value: t, ...(point.radius !== undefined ? { radius: point.radius } : {}) };
      return onDot(point) ?? { x: point.x, y: point.y, level: found.level, errorBound: found.errorBound, residual: 0, dot: null, parameter,
        shown: { x: known(coordinates?.x, point.x), y: known(coordinates?.y, point.y),
          ...(point.radius !== undefined ? { radius: known(coordinates?.radius, point.radius) } : {}) },
        ...(refiner.complex ? { complex: true } : {}) };
    }
  }
  if (refiner?.kind === 'explicit-y' || refiner?.kind === 'explicit-x') {
    const alongX = refiner.kind === 'explicit-y'; const { f } = refiner;
    const [unit, across] = alongX ? [units.x, units.y] : [units.y, units.x];
    const picked = alongX ? world.x : world.y; const height = f(picked);
    const speed = Math.max(1 / unit, Math.abs(f.derivative?.(picked) ?? 0) / across);
    const at = height === undefined ? picked : decimalInput(picked, speed, (input) => { const there = f(input); return there === undefined ? Infinity : Math.abs(there - height) / across; });
    const refined = ptxRefineExplicit(f, at, alongX ? 'y-of-x' : 'x-of-y');
    if (refined) {
      const computed = { value: alongX ? refined.y : refined.x, level: refined.level, errorBound: refined.errorBound };
      const input: PtxShown = { value: at, status: 'exact' }; const output = shownAt(refiner.formulaAt(at), { value: at, mathJson: at }, computed);
      return onDot(refined) ?? { ...refined, dot: null, shown: alongX ? { x: input, y: output } : { x: output, y: input } };
    }
  }
  const refined = refiner?.kind === 'implicit' ? ptxProjectToCurve(refiner.F, world, units, 6) : null;
  // Items PTX cannot refine keep their sampled point; NaN marks "not refined".
  const point = refined ?? { x: world.x, y: world.y, level: 'sampled-estimate' as const, errorBound: Number.NaN, residual: 0 };
  return onDot(point) ?? { ...point, dot: null, shown: plain(point) };
}

/** A point of interest as a traced point. */
export function ptxDotTracePoint(dot: PtxDot): PtxRealTracePoint {
  return { x: dot.x, y: dot.y, level: dot.level, errorBound: dot.errorBound, residual: 0, dot,
    shown: dot.shown ?? { x: ptxShownAt(dot.x, dot.level, dot.errorBound), y: ptxShownAt(dot.y, dot.level, dot.errorBound) } };
}

/** A typed point, as well as its coordinates are known; computed numbers when the item is not in the document. */
export function ptxTypedPoint(refiner: PtxRealRefiner | undefined, world: { x: number; y: number }): PtxRealTracePoint {
  const near = (shown: PtxShown, value: number) => Math.abs(shown.value - value) <= 1e-9 * Math.max(1, Math.abs(value));
  const typed = refiner?.kind === 'points' ? refiner.points.find((point) => near(point.x, world.x) && near(point.y, world.y)) : undefined;
  return { ...world, level: 'numeric-validated', errorBound: 0, residual: 0, dot: null,
    shown: typed ?? { x: ptxShownAt(world.x, 'numeric-validated'), y: ptxShownAt(world.y, 'numeric-validated') } };
}

const DOT_NAMES: Record<PtxDot['feature'], string> = {
  root: 'Root', extremum: 'Turning point', intersection: 'Intersection', 'y-intercept': 'y-intercept', 'x-intercept': 'x-intercept',
  endpoint: 'Endpoint', hole: 'Hole', 'complex-zero': 'Zero', 'complex-pole': 'Pole',
  'turning-point': 'Turning point', 'curve-endpoint': 'End', 'origin-crossing': 'Origin', 'region-corner': 'Corner',
  'isolated-point': 'Point',
};
const KIND_NAMES = { highest: 'Highest', lowest: 'Lowest', leftmost: 'Leftmost', rightmost: 'Rightmost', start: 'Start', end: 'End',
  maximum: 'Maximum', minimum: 'Minimum' } as const;

/** A dot's name: its kind when it has one (Maximum, Highest, Start), else its feature. */
export function ptxDotName(dot: Pick<PtxDot, 'feature' | 'detail'>) {
  return dot.detail?.kind ? KIND_NAMES[dot.detail.kind] : DOT_NAMES[dot.feature];
}

/** What follows a dot's coordinates: whether an end or corner is included, and the parameter there. */
function dotSuffix(dot: Pick<PtxDot, 'detail'>) {
  const parts: string[] = [];
  if (dot.detail?.included !== undefined) parts.push(dot.detail.included ? 'included' : 'not included');
  if (dot.detail?.parameter) parts.push(`${dot.detail.parameter.symbol === 'theta' ? 'θ' : dot.detail.parameter.symbol} ≈ ${ptxNumber(dot.detail.parameter.value).replace('-', '−')}`);
  return parts.map((part) => ` · ${part}`).join('');
}

/** A boundary's exact label (`2`, `−3/2`, `√2`) as a number, and as MathJSON when it is a fraction. */
function boundaryLabel(label: string, value: number): { shown: PtxShown; mathJson?: unknown } {
  const match = /^(−?)(\d+)(?:\/(\d+))?$/u.exec(label);
  if (!match) return { shown: { value, status: 'exact', text: label } };
  const top = Number(`${match[1] ? '-' : ''}${match[2]}`);
  const mathJson = match[3] ? ['Rational', top, Number(match[3])] : top;
  return { shown: ptxShownFeature({ kind: 'exact', value: { canonicalLatex: match[3] ? `${top}/${match[3]}` : String(top), mathJson } } as GraphFeatureValueV1, value, 'exact-proved'), mathJson };
}

/** Where an end circle's input is known exactly: a solved boundary, or a zero of the denominator (a hole). */
function endInput(value: number, formula: Formula | null, conditions: GraphPiecewiseConditionEvidenceV1 | undefined): { shown: PtxShown; mathJson?: unknown } | null {
  const boundary = conditions?.exactValues?.find((entry) => entry.value === value);
  if (boundary) return boundaryLabel(boundary.label, value);
  const denominator = Array.isArray(formula?.expression) && formula.expression[0] === 'Divide' ? formula.expression[2] : undefined;
  const root = denominator !== undefined && formula ? graphExactRootNear(denominator, formula.variable, value, formula.parameters) : null;
  return root ? { shown: ptxShownFeature({ kind: 'exact', value: { canonicalLatex: root.latex, mathJson: root.mathJson } } as GraphFeatureValueV1, root.value, 'exact-proved'), mathJson: root.mathJson } : null;
}

/** A piecewise item's end circles from the scene, as snap targets: filled ends and open ones (holes). */
export function ptxEndpointDots(pointBatches: ReadonlyArray<{ pointBatchId: string; itemId: string; coordinates: Float64Array; marker?: 'filled' | 'open' }>,
  refiners: ReadonlyMap<string, PtxRealRefiner> = new Map(), conditionsOf: PiecewiseConditions = () => undefined): PtxDot[] {
  return pointBatches.flatMap((batch) => {
    const isolated = batch.pointBatchId.includes(':isolated:');
    if (!batch.marker || (!batch.pointBatchId.includes(':endpoint:') && !isolated)) return [];
    const refiner = refiners.get(batch.itemId); const branchId = /:endpoint:(.+):(?:open|filled)$/u.exec(batch.pointBatchId)?.[1];
    const dots: PtxDot[] = [];
    for (let index = 0; index + 1 < batch.coordinates.length; index += 2) {
      const x = batch.coordinates[index]!; const y = batch.coordinates[index + 1]!;
      const dot: PtxDot = { key: `${batch.pointBatchId}:${index}`, plane: 'real', feature: isolated ? 'isolated-point' : batch.marker === 'open' ? 'hole' : 'endpoint', itemIds: [batch.itemId],
        x, y, level: batch.marker === 'open' ? 'sampled-estimate' : 'numeric-validated', errorBound: 1e-9 };
      if (!isolated && (refiner?.kind === 'explicit-y' || refiner?.kind === 'explicit-x')) {
        const alongX = refiner.kind === 'explicit-y'; const [input, output] = alongX ? [x, y] : [y, x];
        const formula = refiner.formulaAt(input, branchId);
        const place = endInput(input, formula, conditionsOf(batch.itemId));
        const known = place && formula ? shownAt(formula, { value: input, ...(place.mathJson === undefined ? {} : { mathJson: place.mathJson }) }, { value: output, level: 'numeric-validated', errorBound: 1e-9 }) : null;
        // The branch's own height there, unless its limit is another number (a jump inside the branch).
        const height = known && Math.abs(known.value - output) <= 1e-7 * Math.max(1, Math.abs(output)) ? known : ptxShownAt(output, 'numeric-validated', 1e-9);
        const at = place?.shown ?? ptxShownAt(input, 'numeric-validated', 1e-9);
        dot.shown = alongX ? { x: at, y: height } : { x: height, y: at };
      }
      dots.push(dot);
    }
    return dots;
  });
}

type Readable = Pick<PtxRealTracePoint, 'shown' | 'dot' | 'parameter' | 'complex' | 'edge'> & { errorBound?: number };

/** "(x, y)" as well as it is known, named when it is a point of interest. */
export function ptxRealTraceText(point: Readable, digits = PTX_LABEL_DIGITS) {
  const { x, y, radius } = point.shown; const { dot, parameter } = point;
  const [xText, yText] = [ptxShownText(x, digits), ptxShownText(y, digits)];
  // An open circle is not on the graph: its x has no value, only a limit.
  if (dot?.feature === 'hole') return `Hole (${xText}, undefined) · limit ${yText}`;
  // A root is a number; every other point is a pair.
  if (dot?.feature === 'root') return `Root ${ptxShownEquation('x', x, digits)}${dotSuffix(dot)}`;
  const text = point.complex ? ptxShownComplex('z', x, y, digits) : `(${xText}, ${yText})`;
  if (dot) return `${ptxDotName(dot)} ${text}${dotSuffix(dot)}`;
  if (point.edge) return `${text} · ${point.edge}`;
  if (!parameter) return text;
  // The parameter is chosen to match the pointer: the shortest decimal there, so it is exact.
  const at = ptxShownEquation(parameter.symbol, { value: parameter.value, status: 'exact' }, digits);
  return radius ? `${text} · ${ptxShownEquation('r', radius, digits)} · ${at}` : `${text} · ${at}`;
}

/** Whether a value is known well enough to show a digit of it: a wide range settles none. */
const settles = (shown: PtxShown) => shown.status !== 'unproved' && !ptxShownText(shown).startsWith('≈');

/** One sentence that says how well an opened label's numbers are known. */
export function ptxRealTraceSentence(point: Readable) {
  const { dot } = point; const values = dot?.feature === 'root' ? [point.shown.x] : Object.values(point.shown);
  if (Number.isNaN(point.errorBound)) return 'Read from the drawn curve, not proved.';
  if (!values.every(settles)) return 'Checked numerically, not proved.';
  if (values.every((value) => value.status === 'exact')) return values.length > 1 ? 'Exact values.' : 'Exact value.';
  const name = dot ? ptxDotName(dot).replace(/^[A-Z]/u, (letter) => letter.toLowerCase()) : null;
  return name ? `Proved: ${/^[aeiou]/u.test(name) ? 'an' : 'a'} ${name} is here, and every digit shown is right.` : 'Proved: every digit shown is right.';
}

/** The next point of interest of `itemId` beyond `x` in `direction`, for Shift+Arrow. */
export function ptxNextDot(dots: readonly PtxDot[], itemId: string, x: number, direction: 1 | -1) {
  const own = dots.filter((dot) => dot.itemIds.includes(itemId)).sort((first, second) => first.x - second.x);
  const tolerance = 1e-9 * (1 + Math.abs(x));
  return direction > 0 ? own.find((dot) => dot.x > x + tolerance) ?? null
    : [...own].reverse().find((dot) => dot.x < x - tolerance) ?? null;
}
