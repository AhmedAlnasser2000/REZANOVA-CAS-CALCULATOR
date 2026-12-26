// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { validateCanonicalResultDocument } from '../../result-contract/current';
import type { GraphAnalysisRequestV1, GraphExpressionIR } from '../contracts';
import { runGraphAnalysisRequest } from './analyze';
import { validateGraphAnalysisRequest, validateGraphAnalysisResult } from './validation';

const expression = (mathJson: GraphExpressionIR['mathJson']): GraphExpressionIR => ({ mathJson, freeSymbols: ['x'] });
const item = (itemId: string, mathJson: GraphExpressionIR['mathJson']) => ({
  version: 1 as const, kind: 'relation' as const, itemId,
  source: { sourceKind: 'mathlive-latex' as const, sourceLatex: itemId, sourceRevision: 1 },
  relation: { kind: 'explicit-y' as const, rhs: expression(mathJson), origin: 'bare-expression' as const },
  visible: true,
});
const surface = (itemId: string, mathJson: GraphExpressionIR['mathJson']) => ({
  version: 1 as const, kind: 'relation' as const, itemId,
  source: { sourceKind: 'mathlive-latex' as const, sourceLatex: itemId, sourceRevision: 1 },
  relation: { kind: 'real-surface' as const, z: { mathJson, freeSymbols: ['x', 'y'] } },
  visible: true,
});
const complexMapping = (itemId: string, mathJson: GraphExpressionIR['mathJson']) => ({
  version: 1 as const, kind: 'relation' as const, itemId,
  source: { sourceKind: 'mathlive-latex' as const, sourceLatex: itemId, sourceRevision: 1 },
  relation: { kind: 'complex-mapping' as const, inputSymbol: 'z' as const, outputSymbol: 'f' as const,
    authoredForm: 'function' as const, expression: { mathJson, freeSymbols: ['z'] } },
  visible: true,
});
const request = (items: GraphAnalysisRequestV1['items'], features: GraphAnalysisRequestV1['features']): GraphAnalysisRequestV1 => ({
  version: 1, requestId: 'analysis.1', workspaceInstanceId: 'workspace.1', documentId: 'document.1',
  revisions: { mathematics: 2, viewport: 3, parameter: 1 }, items,
  parameterEnvironment: {}, features,
  numericWindow: { coordinateSystem: 'cartesian', xMin: -5, xMax: 5, yMin: -5, yMax: 5 }, maximumTimeMs: 500,
});

describe('Graph analysis authority', () => {
  it('lists every zero and pole of a quotient of polynomials once, with how often it counts', async () => {
    const analyzed = async (mathJson: GraphExpressionIR['mathJson'], parameterEnvironment = {}) => {
      const result = await runGraphAnalysisRequest({ ...request([complexMapping('map', mathJson)], ['complex-zero', 'complex-pole']), parameterEnvironment }, undefined, { now: () => 0 });
      expect(validateGraphAnalysisResult(structuredClone(result)).ok).toBe(true);
      return result.evidence;
    };
    const at = (x: number, y: number) => ({ x: expect.objectContaining({ value: expect.objectContaining({ mathJson: x }) }), y: expect.objectContaining({ value: expect.objectContaining({ mathJson: y }) }) });
    // (z − 1)³(z + 2)²/(z − 1): one of the three cancels.
    const written = ['Divide', ['Multiply', ['Power', ['Add', 'z', -1], 3], ['Power', ['Add', 'z', 2], 2]], ['Multiply', ['Add', 'z', -1], ['Power', 'z', 3]]] as unknown as GraphExpressionIR['mathJson'];
    const found = await analyzed(written);
    expect(found).toHaveLength(4);
    expect(found).toEqual(expect.arrayContaining([
      expect.objectContaining({ feature: 'complex-zero', level: 'exact-proved', coordinates: at(1, 0), detail: { multiplicity: 2 } }),
      expect.objectContaining({ feature: 'complex-zero', level: 'exact-proved', coordinates: at(-2, 0), detail: { multiplicity: 2 } }),
      expect.objectContaining({ feature: 'complex-pole', level: 'exact-proved', coordinates: at(0, 0), detail: { multiplicity: 3 } }),
      expect.objectContaining({ level: 'interval-proved', detail: { counted: { zeros: 4, poles: 3 } } }),
    ]));
    const twenty = (await analyzed(['Add', ['Power', 'z', 20], ['Negate', 'a']], { a: 1 })).filter((entry) => entry.coordinates);
    expect(twenty).toHaveLength(20);
    expect(twenty.every((entry) => entry.level === 'exact-proved' || entry.level === 'interval-proved')).toBe(true);
  });

  it('finds the zeros and poles of a complex map with decimals and with inverse functions', async () => {
    const found = async (mathJson: GraphExpressionIR['mathJson'], feature: 'complex-zero' | 'complex-pole') => {
      const result = await runGraphAnalysisRequest(request([complexMapping('map', mathJson)], [feature]), undefined, { now: () => 0 });
      return result.evidence.filter((entry) => entry.feature === feature && entry.coordinates)
        .map(({ coordinates }) => [coordinates!.x, coordinates!.y].map((value) => (value?.kind === 'approximate' ? Number(value.value.toFixed(9)) : value?.value.canonicalLatex)));
    };
    // 0.5z² + 2 is 0 at ±2i; z² − 0.25 is 0 at ±0.5; arcsin z = 0.5 at sin 0.5.
    const halfSquare: GraphExpressionIR['mathJson'] = ['Add', ['Multiply', 0.5, ['Power', 'z', 2]], 2];
    expect((await found(halfSquare, 'complex-zero')).sort()).toEqual([['0', '-2'], ['0', '2']]);
    expect((await found(['Divide', 'z', ['Add', ['Power', 'z', 2], -0.25]], 'complex-pole')).sort()).toEqual([['-\\frac{1}{2}', '0'], ['\\frac{1}{2}', '0']]);
    // Not a quotient of polynomials, so the search finds them: e^{0.5z} = 1.5 at 2 ln 1.5.
    expect(await found(['Add', ['Exp', ['Multiply', 0.5, 'z']], -1.5], 'complex-zero')).toEqual([[Number((2 * Math.log(1.5)).toFixed(9)), expect.closeTo(0, 9)]]);
    expect(await found(['Add', ['Arcsin', 'z'], -0.5], 'complex-zero')).toEqual([[Number(Math.sin(0.5).toFixed(9)), expect.closeTo(0, 9)]]);
  });

  it('proves polynomial roots, intercepts, and extrema with producer-owned MathJSON', async () => {
    const result = await runGraphAnalysisRequest(request([
      item('quadratic', ['Add', ['Power', 'x', 2], -4]),
    ], ['root', 'x-intercept', 'y-intercept', 'extremum']), undefined, { now: () => 0 });
    expect(result.status).toBe('complete');
    expect(result.evidence.filter((entry) => entry.feature === 'root').map((entry) => entry.coordinates?.x)).toEqual([
      { kind: 'exact', value: { canonicalLatex: '-2', mathJson: -2 } },
      { kind: 'exact', value: { canonicalLatex: '2', mathJson: 2 } },
    ]);
    expect(result.evidence.find((entry) => entry.feature === 'extremum')).toMatchObject({
      level: 'exact-proved', coordinates: { x: { value: { canonicalLatex: '0' } }, y: { value: { canonicalLatex: '-4' } } },
    });
    expect(validateCanonicalResultDocument(result.canonicalResult).ok).toBe(true);
    expect(validateGraphAnalysisResult(structuredClone(result)).ok).toBe(true);
  });

  it('keeps denominator exclusions distinct from validated poles and holes', async () => {
    const result = await runGraphAnalysisRequest(request([
      item('pole', ['Divide', 1, ['Add', 'x', -1]]),
      item('hole', ['Divide', ['Add', 'x', -2], ['Add', 'x', -2]]),
    ], ['hole', 'pole', 'vertical-asymptote', 'domain-boundary', 'horizontal-asymptote']), undefined, { now: () => 0 });
    expect(result.evidence).toEqual(expect.arrayContaining([
      expect.objectContaining({ itemIds: ['pole'], feature: 'domain-boundary', level: 'exact-proved' }),
      // A rational function's pole is an exact root of its denominator (PTX2).
      expect.objectContaining({ itemIds: ['pole'], feature: 'pole', level: 'exact-proved' }),
      expect.objectContaining({ itemIds: ['hole'], feature: 'hole', level: 'exact-proved' }),
    ]));
    expect(result.evidence.some((entry) => entry.itemIds[0] === 'hole' && entry.feature === 'pole')).toBe(false);
  });

  it('proves numeric roots and intersections by interval arithmetic without upgrading them to exact proof', async () => {
    const result = await runGraphAnalysisRequest(request([
      item('sine', ['Sin', 'x']), item('line', 'x'), item('half', ['Multiply', 0.5, 'x']),
    ], ['root', 'intersection']), undefined, { now: () => 0 });
    // PTX-ENGINE1: the roots of sin x and its simple crossings with y = x/2 carry interval proofs, never exact;
    // sin x = x at 0 (a triple root, no proof at that size) stays numeric.
    expect(result.evidence.some((entry) => entry.feature === 'root' && entry.level === 'interval-proved')).toBe(true);
    expect(result.evidence.some((entry) => entry.feature === 'intersection' && entry.level === 'interval-proved')).toBe(true);
    expect(result.evidence.filter((entry) => entry.itemIds.includes('sine') && entry.feature === 'root').every((entry) => entry.level !== 'exact-proved')).toBe(true);
    expect(validateGraphAnalysisResult(structuredClone(result)).ok).toBe(true);
  });

  it('bounds the height of what it proves, and says which kind of turning point it is (GRAPH-TRUTH1)', async () => {
    const result = await runGraphAnalysisRequest(request([
      item('sine', ['Sin', 'x']), item('wave', ['Add', ['Cos', 'x'], 1]), item('half', ['Divide', 'x', 2]), item('bowl', ['Add', ['Multiply', 3, ['Power', 'x', 2]], ['Multiply', -2, 'x']]),
    ], ['root', 'y-intercept', 'extremum', 'intersection']), undefined, { now: () => 0 });
    const of = (feature: string, id: string) => result.evidence.filter((entry) => entry.feature === feature && entry.itemIds.includes(id));
    const holds = (value: unknown, truth: number) => {
      const { errorBound, value: shown } = value as { errorBound: number; value: number };
      expect(errorBound).toBeLessThan(1e-9); expect(Math.abs(shown - truth)).toBeLessThanOrEqual(errorBound);
    };
    for (const turn of of('extremum', 'sine')) {
      const x = turn.coordinates!.x as { errorBound: number; value: number };
      const peak = turn.detail!.kind === 'maximum';
      expect(Math.abs(x.value - (Math.round((x.value / Math.PI) - (peak ? 0.5 : -0.5)) + (peak ? 0.5 : -0.5)) * Math.PI)).toBeLessThanOrEqual(x.errorBound * (1 + 1e-9) + 1e-15);
      holds(turn.coordinates!.y, peak ? 1 : -1);
      // No double is nearer to these places than 6 × 10⁻¹⁷, so neither is a bound that holds them.
      expect(x.errorBound).toBeGreaterThan(6e-17);
    }
    expect(of('extremum', 'sine').map((entry) => entry.detail?.kind).sort()).toEqual(['maximum', 'maximum', 'minimum', 'minimum']);
    expect(of('extremum', 'bowl')[0]).toMatchObject({ level: 'exact-proved', detail: { kind: 'minimum' },
      coordinates: { x: { value: { mathJson: ['Rational', 1, 3] } }, y: { value: { mathJson: ['Rational', -1, 3] } } } });
    expect(of('y-intercept', 'wave')[0]).toMatchObject({ level: 'interval-proved', coordinates: { x: { value: { mathJson: 0 } } } });
    holds(of('y-intercept', 'wave')[0]!.coordinates!.y, 2);
    expect(of('root', 'sine').filter((entry) => entry.level === 'interval-proved').every((entry) => entry.coordinates?.y?.kind === 'exact')).toBe(true);
    // half and bowl meet at 0 and 5/6, exactly, with the line's own height there.
    const met = result.evidence.filter((entry) => entry.feature === 'intersection' && entry.itemIds.includes('half') && entry.itemIds.includes('bowl'));
    expect(met.map((entry) => entry.coordinates)).toEqual(expect.arrayContaining([
      expect.objectContaining({ x: { kind: 'exact', value: expect.objectContaining({ mathJson: ['Rational', 5, 6] }) }, y: { kind: 'exact', value: expect.objectContaining({ mathJson: ['Rational', 5, 12] }) } }),
    ]));
  });

  it('reports exact real-domain boundaries for logarithms and radicals', async () => {
    const result = await runGraphAnalysisRequest(request([
      item('log', ['Ln', ['Add', 'x', 2]]), item('root', ['Sqrt', ['Add', 'x', -3]]),
    ], ['domain-boundary']), undefined, { now: () => 0 });
    expect(result.evidence.map((entry) => entry.coordinates?.x)).toEqual([
      { kind: 'exact', value: { canonicalLatex: '-2', mathJson: -2 } },
      { kind: 'exact', value: { canonicalLatex: '3', mathJson: 3 } },
    ]);
  });

  it('validates surface stationary points, extrema, and z=0 contour cells in the bounded window', async () => {
    const result = await runGraphAnalysisRequest(request([
      surface('paraboloid', ['Add', ['Power', 'x', 2], ['Power', 'y', 2]]),
      surface('saddle', ['Multiply', 'x', 'y']),
    ], ['stationary-point', 'local-extremum', 'level-contour']), undefined, { now: () => 0 });
    expect(result.evidence).toEqual(expect.arrayContaining([
      expect.objectContaining({ itemIds: ['paraboloid'], feature: 'stationary-point', level: 'numeric-validated' }),
      expect.objectContaining({ itemIds: ['paraboloid'], feature: 'local-extremum', level: 'numeric-validated' }),
      expect.objectContaining({ itemIds: ['saddle'], feature: 'level-contour', level: 'numeric-validated' }),
    ]));
    expect(result.evidence.find((entry) => entry.feature === 'local-extremum')?.coordinates?.z).toBeDefined();
  });

  it('separates exact complex facts from bounded validated candidates and completeness limits', async () => {
    const result = await runGraphAnalysisRequest({
      ...request([
        complexMapping('quadratic-complex', ['Add', ['Power', 'z', 2], 1]),
        complexMapping('reciprocal-complex', ['Divide', 1, 'z']),
        complexMapping('log-complex', ['Ln', 'z']),
      ], ['complex-zero', 'complex-pole', 'branch-point']),
      complexSearchRegion: { reMin: -2, reMax: 2, imMin: -2, imMax: 2 },
    }, undefined, { now: () => 0 });
    expect(result.evidence).toEqual(expect.arrayContaining([
      // z² + 1 is a polynomial: its zeros are exact, and they are all of them.
      expect.objectContaining({ itemIds: ['quadratic-complex'], feature: 'complex-zero', level: 'exact-proved', coordinates: expect.anything() }),
      expect.objectContaining({ itemIds: ['quadratic-complex'], feature: 'complex-zero', level: 'interval-proved',
        basis: expect.objectContaining({ validator: expect.stringContaining('exactly 2 zeros and 0 poles') }) }),
      // ln z is not meromorphic: completeness stays unproved.
      expect.objectContaining({ itemIds: ['log-complex'], feature: 'complex-zero', level: 'inconclusive',
        stopReason: expect.objectContaining({ detailCode: 'bounded-complex-search-does-not-prove-global-completeness' }) }),
      expect.objectContaining({ itemIds: ['reciprocal-complex'], feature: 'complex-pole', level: 'exact-proved' }),
      expect.objectContaining({ itemIds: ['log-complex'], feature: 'branch-point', level: 'exact-proved' }),
    ]));
    const exactPole = result.evidence.find((entry) => entry.itemIds[0] === 'reciprocal-complex'
      && entry.feature === 'complex-pole');
    expect(exactPole?.coordinates?.x).toMatchObject({ value: { mathJson: 0 } });
    expect(exactPole?.coordinates?.y).toMatchObject({ value: { mathJson: 0 } });
    expect(validateGraphAnalysisResult(structuredClone(result)).ok).toBe(true);
  });

  it('locates branch points from the actual argument and never proves a guessed location', async () => {
    const result = await runGraphAnalysisRequest({
      ...request([
        complexMapping('shifted-log', ['Log', ['Add', 'z', -1]]),
        complexMapping('nonaffine-log', ['Ln', ['Add', ['Power', 'z', 2], 1]]),
      ], ['branch-point']),
      complexSearchRegion: { reMin: -2, reMax: 2, imMin: -2, imMax: 2 },
    }, undefined, { now: () => 0 });
    const shifted = result.evidence.filter((entry) => entry.itemIds[0] === 'shifted-log');
    expect(shifted).toHaveLength(1);
    expect(shifted[0]).toMatchObject({ feature: 'branch-point', level: 'exact-proved' });
    expect(shifted[0]?.coordinates?.x).toMatchObject({ value: { mathJson: 1 } });
    expect(shifted[0]?.coordinates?.y).toMatchObject({ value: { mathJson: 0 } });
    const nonAffine = result.evidence.filter((entry) => entry.itemIds[0] === 'nonaffine-log');
    expect(nonAffine).toEqual([expect.objectContaining({ feature: 'branch-point', level: 'inconclusive',
      stopReason: expect.objectContaining({ detailCode: 'branch-geometry-non-affine-argument' }) })]);
    expect(validateGraphAnalysisResult(structuredClone(result)).ok).toBe(true);
  });

  it('reports partial evidence when a controlled analysis clock exhausts the time budget', async () => {
    let tick = 0;
    const result = await runGraphAnalysisRequest(
      request([
        item('first', ['Add', 'x', -1]),
        item('second', ['Add', 'x', -2]),
      ], ['root']),
      undefined,
      { now: () => tick++ === 0 ? 0 : tick === 2 ? 0 : 501 },
    );

    expect(result.status).toBe('partial');
    expect(result.evidence).toEqual(expect.arrayContaining([
      expect.objectContaining({ itemIds: ['first'], feature: 'root' }),
    ]));
    expect(result.evidence.some((entry) => entry.itemIds[0] === 'second')).toBe(false);
    expect(result.stopReasons).toContainEqual(expect.objectContaining({
      detailCode: 'time-budget-exceeded',
    }));
  });

  it('reports an item whose own search was cut off by its share of the time limit', async () => {
    // The clock stands still while the request is set up and jumps past the limit once the item's search runs.
    let calls = 0;
    const result = await runGraphAnalysisRequest(
      request([item('only', ['Sin', ['Multiply', 40, 'x']])], ['root', 'extremum']),
      undefined,
      { now: () => (calls++ < 3 ? 0 : 10_000) },
    );
    expect(result.status).toBe('partial');
    expect(result.stopReasons).toContainEqual({ code: 'analysis-inconclusive', detailCode: 'time-budget-exceeded', path: 'only' });
    // An untroubled search of the same item reports no such thing.
    const whole = await runGraphAnalysisRequest(request([item('only', ['Sin', ['Multiply', 40, 'x']])], ['root', 'extremum']), undefined, { now: () => 0 });
    expect(whole.stopReasons).toEqual([]);
    expect(whole.status).toBe('complete');
  });

  it('fails closed on malformed requests and cooperatively cancels', async () => {
    const valid = request([item('line', 'x')], ['root']);
    expect(validateGraphAnalysisRequest(valid).ok).toBe(true);
    expect(validateGraphAnalysisRequest({ ...valid, maximumTimeMs: Infinity }).ok).toBe(false);
    const cancelled = await runGraphAnalysisRequest(valid, undefined, { isCancelled: () => true });
    expect(cancelled.status).toBe('cancelled');
    expect(cancelled.stopReasons).toContainEqual(expect.objectContaining({ detailCode: 'cancelled' }));
  });
});
