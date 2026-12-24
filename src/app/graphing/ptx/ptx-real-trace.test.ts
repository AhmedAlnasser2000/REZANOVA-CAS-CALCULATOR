// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphDocumentV4 } from '../../../lib/graphing';
import { ptxDotTracePoint, ptxEndpointDots, ptxNextDot, ptxRealRefiners, ptxRealTraceSentence, ptxRealTraceText, ptxRefineRealTrace, ptxTypedPoint } from './ptx-real-trace';
import { ptxDotNear } from './ptx-snap';
import type { PtxDot } from './usePtxPointsOfInterest';

const expression = (mathJson: unknown, freeSymbols: string[]) => ({ mathJson, freeSymbols });
const document = { items: [
  { kind: 'relation', itemId: 'sine', visible: true, relation: { kind: 'explicit-y', rhs: expression(['Sin', 'x'], ['x']) } },
  { kind: 'relation', itemId: 'circle', visible: true, relation: { kind: 'implicit-equality',
    left: expression(['Add', ['Power', 'x', 2], ['Power', 'y', 2]], ['x', 'y']), right: expression(9, []) } },
  { kind: 'relation', itemId: 'disc', visible: true, source: { sourceLatex: String.raw`x^2+y^2\le9` }, relation: { kind: 'inequality', operator: '<=',
    left: expression(['Add', ['Power', 'x', 2], ['Power', 'y', 2]], ['x', 'y']), right: expression(9, []) } },
] } as unknown as GraphDocumentV4;
const viewport = { coordinateSystem: 'cartesian' as const, xMin: -10, xMax: 10, yMin: -6, yMax: 6 };
const size = { width: 1000, height: 600 };
const dot: PtxDot = { key: 'd', plane: 'real', feature: 'extremum', itemIds: ['sine'], x: Math.PI / 2, y: 1, level: 'numeric-validated', errorBound: 1e-8, detail: { kind: 'maximum' } };

describe('PTX Real tracing', () => {
  const refiners = ptxRealRefiners(document, {});

  it('reads explicit curves exactly at the pointer, not from the sampled polyline', () => {
    const point = ptxRefineRealTrace(refiners.get('sine'), 'sine', { x: 0.7, y: 0.64 }, viewport, size, []);
    expect(point.y).toBe(Math.sin(0.7));
    // sin 0.7 = 0.64421768…: cut, not rounded, and proved.
    expect(ptxRealTraceText(point)).toBe('(0.7, 0.644217…)');
    expect(ptxRealTraceSentence(point)).toBe('Proved: every digit shown is right.');
    expect(ptxRealTraceText(point, 16)).toMatch(/^\(0\.7, 0\.6442176872376\d*…\)$/u);
  });

  it('projects implicit curves onto the true curve', () => {
    const point = ptxRefineRealTrace(refiners.get('circle'), 'circle', { x: 2.12, y: 2.13 }, viewport, size, []);
    expect(Math.abs(Math.hypot(point.x, point.y) - 3)).toBeLessThan(1e-10);
  });

  it('puts a region trace on its boundary curve', () => {
    const point = ptxRefineRealTrace(refiners.get('disc'), 'disc', { x: 3.004, y: 1e-15 }, viewport, size, [], undefined, undefined, 'disc:boundary:0');
    expect(Math.abs(Math.hypot(point.x, point.y) - 3)).toBeLessThan(1e-10);
    // The edge says which condition it belongs to and whether its points are in the region (PTX3).
    expect(ptxRealTraceText(point)).toBe('(3.00000, 0.00000) · edge of x² + y² ≤ 9, included');
  });

  it('snaps to a dot only on arrival and names it', () => {
    const on = ptxRefineRealTrace(refiners.get('sine'), 'sine', { x: Math.PI / 2 + 0.05, y: 1 }, viewport, size, [dot]);
    expect(ptxRealTraceText(on)).toBe('Maximum (≈ 1.5708, ≈ 1)');
    const off = ptxRefineRealTrace(refiners.get('sine'), 'sine', { x: Math.PI / 2 + 0.2, y: 1 }, viewport, size, [dot]);
    expect(off.dot).toBeNull();
  });

  it('keeps unrefined items honest and finds the next dot for Shift+Arrow', () => {
    const sampled = ptxRefineRealTrace(undefined, 'piecewise', { x: 4.00012, y: 2.00003 }, viewport, size, []);
    expect(ptxRealTraceText(sampled)).toBe('(≈ 4.00012, ≈ 2.00003)');
    expect(ptxRealTraceSentence(sampled)).toBe('Read from the drawn curve, not proved.');
    expect(ptxNextDot([dot], 'sine', 0, 1)?.key).toBe('d');
    expect(ptxNextDot([dot], 'sine', 2, 1)).toBeNull();
    expect(ptxNextDot([dot], 'sine', 2, -1)?.key).toBe('d');
  });

  it('reads a free point at the shortest decimal inside the pixel, exactly where the arithmetic is rational', () => {
    const plain = (mathJson: unknown) => ({ items: [{ kind: 'relation', itemId: 'f', visible: true, relation: { kind: 'explicit-y', rhs: expression(mathJson, ['x']) } }] }) as unknown as GraphDocumentV4;
    const at = (mathJson: unknown, world: { x: number; y: number }) => ptxRefineRealTrace(ptxRealRefiners(plain(mathJson), {}).get('f'), 'f', world, viewport, size, []);
    // One pixel is 0.02 wide: 0.3474 reads at 0.35, and 0.35² = 0.1225 exactly.
    const square = at(['Power', 'x', 2], { x: 0.3474, y: 0.1207 });
    expect(ptxRealTraceText(square)).toBe('(0.35, 0.1225)');
    expect(ptxRealTraceSentence(square)).toBe('Exact values.');
    // The pointer a hair off the axis is at 0, never at −5.99715e-9.
    expect(ptxRealTraceText(at(['Power', 'x', 2], { x: -5.99715e-9, y: 0 }))).toBe('(0, 0)');
    // 1/0.7 is not a decimal: its digits, never the fraction 10/7.
    expect(ptxRealTraceText(at(['Divide', 1, 'x'], { x: 0.7, y: 1.4286 }))).toBe('(0.7, 1.42857…)');
    // On a steep curve the point stays where it was picked: within a pixel of its height.
    const steep = at(['Exp', ['Multiply', 20, 'x']], { x: 0.087654321, y: Math.exp(20 * 0.087654321) });
    expect(Math.abs(steep.y - Math.exp(20 * 0.087654321)) / (12 / 600)).toBeLessThanOrEqual(1);
  });

  it('names a root by its number, and a proved point says so', () => {
    const found: PtxDot = { key: 'r', plane: 'real', feature: 'root', itemIds: ['sine'], x: 0.3472963553338607, y: 0, level: 'interval-proved', errorBound: 1e-15,
      shown: { x: { value: 0.3472963553338607, status: 'proved', errorBound: 1e-15 }, y: { value: 0, status: 'exact' } } };
    expect(ptxRealTraceText(ptxDotTracePoint(found))).toBe('Root x = 0.347296…');
    expect(ptxRealTraceSentence(ptxDotTracePoint(found))).toBe('Proved: a root is here, and every digit shown is right.');
    const exact: PtxDot = { ...found, level: 'exact-proved', shown: { x: { value: Math.SQRT2, status: 'exact', text: '√2', mathJson: ['Sqrt', 2] }, y: { value: 0, status: 'exact' } } };
    expect(ptxRealTraceText(ptxDotTracePoint(exact))).toBe('Root x = √2');
    expect(ptxRealTraceSentence(ptxDotTracePoint(exact))).toBe('Exact value.');
  });

  it('reads typed points as typed, with proved digits for what is not a fraction', () => {
    const points = { items: [{ kind: 'point-set', itemId: 'p', visible: true, points: [{ x: 1, y: ['Rational', 1, 3] }, { x: ['Sqrt', 2], y: 'a' }] }] } as unknown as GraphDocumentV4;
    const typed = ptxRealRefiners(points, { a: 1.3 }).get('p');
    expect(ptxRealTraceText(ptxTypedPoint(typed, { x: 1, y: 1 / 3 }))).toBe('(1, 1/3)');
    expect(ptxRealTraceText(ptxTypedPoint(typed, { x: Math.SQRT2, y: 1.3 }))).toBe('(1.41421…, 1.3)');
    expect(ptxRealTraceText(ptxTypedPoint(undefined, { x: 1, y: 2 }))).toBe('(≈ 1, ≈ 2)');
  });

  it('proves parametric and polar points at the parameter shown', () => {
    const curves = { items: [
      { kind: 'relation', itemId: 'p', visible: true, relation: { kind: 'parametric-curve', parameterSymbol: 't', x: expression(['Power', 't', 2], ['t']), y: expression(['Multiply', 2, 't'], ['t']) } },
      { kind: 'relation', itemId: 'r', visible: true, relation: { kind: 'polar-radius', angleSymbol: 'theta', radius: expression(['Add', 1, ['Cos', 'theta']], ['theta']) } },
    ] } as unknown as GraphDocumentV4;
    const own = ptxRealRefiners(curves, {});
    const parametric = ptxRefineRealTrace(own.get('p'), 'p', { x: 0.2502, y: 1.0004 }, viewport, size, [], { value: 0.5002, span: 0.05 });
    expect(ptxRealTraceText(parametric)).toBe('(0.25, 1) · t = 0.5');
    const polar = ptxRefineRealTrace(own.get('r'), 'r', { x: 1.648, y: 0.9 }, viewport, size, [], { value: 0.5, span: 0.05 });
    expect(ptxRealTraceText(polar)).toMatch(/^\([\d.]+…, [\d.]+…\) · r = [\d.]+… · θ = 0\.\d{1,3}$/u);
    expect(ptxRealTraceSentence(polar)).toBe('Proved: every digit shown is right.');
    // A coordinate proved to lie around 0 shows its zeros, not "≈ 0".
    const start = ptxRefineRealTrace(own.get('r'), 'r', { x: 2, y: 0 }, viewport, size, [], { value: 0, span: 0.05 });
    expect(ptxRealTraceText(start)).toBe('(2.00000, 0.00000) · r = 2.00000 · θ = 0');
    expect(ptxRealTraceSentence(start)).toBe('Proved: every digit shown is right.');
  });

  it('shows the few digits a wide range settles, and ≈ when it settles none', () => {
    // Adding and taking away a large number costs digits: about 4 decimals at 10¹¹, all of them at 10¹⁷.
    const lossy = (size: number) => ({ items: [{ kind: 'relation', itemId: 'l', visible: true, relation: { kind: 'explicit-y',
      rhs: expression(['Add', ['Add', ['Sin', 'x'], size], -size], ['x']) } }] }) as unknown as GraphDocumentV4;
    const read = (large: number) => ptxRefineRealTrace(ptxRealRefiners(lossy(large), {}).get('l'), 'l', { x: 0.7, y: 0.644 }, viewport, size, []);
    // sin 0.7 = 0.64421768…, whatever the computed value says.
    const few = ptxRealTraceText(read(1e11));
    expect(few).toMatch(/^\(0\.7, 0\.644\d?…\)$/u); expect('0.64421768').toContain(/0\.\d+/u.exec(few.split(', ')[1]!)![0]);
    expect(ptxRealTraceSentence(read(1e11))).toBe('Proved: every digit shown is right.');
    expect(ptxRealTraceText(read(1e17))).toMatch(/^\(0\.7, ≈ /u);
    expect(ptxRealTraceSentence(read(1e17))).toBe('Checked numerically, not proved.');
  });

  it('reads a sharp peak at the peak, not at a rounder number beside it', () => {
    const sharp = { items: [{ kind: 'relation', itemId: 's', visible: true, relation: { kind: 'explicit-y', rhs: expression(['Sin', ['Multiply', 200, 'x']], ['x']) } }] } as unknown as GraphDocumentV4;
    // The curve is flat at the peak, yet a third of a pixel to the side it has dropped by several.
    const point = ptxRefineRealTrace(ptxRealRefiners(sharp, {}).get('s'), 's', { x: Math.PI / 400, y: 1 }, viewport, size, []);
    expect(point.y).toBeGreaterThan(0.98);
  });

  it('takes the named point nearest the click', () => {
    const near = { ...dot, key: 'near', x: 1, y: 1 }; const far = { ...dot, key: 'far', x: 1.1, y: 1 };
    const toScreen = (x: number, y: number) => ({ x: x * 100, y: y * 100 });
    for (const dots of [[near, far], [far, near]]) expect(ptxDotNear({ x: 102, y: 100 }, dots, toScreen, 12)?.dot.key).toBe('near');
    expect(ptxDotNear({ x: 85, y: 100 }, [near, far], toScreen, 12)).toBeNull();
  });

  it('knows a hole at an exact zero of the denominator, and never calls its limit proved', () => {
    const hole = { items: [{ kind: 'relation', itemId: 'h', visible: true, relation: { kind: 'explicit-y',
      rhs: expression(['Divide', ['Add', ['Power', 'x', 2], -4], ['Add', 'x', -2]], ['x']) } }] } as unknown as GraphDocumentV4;
    const [dotAt] = ptxEndpointDots([{ pointBatchId: 'h:endpoint:open', itemId: 'h', marker: 'open', coordinates: new Float64Array([2, 4]) }], ptxRealRefiners(hole, {}));
    expect(ptxRealTraceText(ptxDotTracePoint(dotAt!))).toBe('Hole (2, undefined) · limit ≈ 4');
  });

  it('reads piecewise ends from the branch they belong to', () => {
    const pieces = { items: [{ kind: 'piecewise', itemId: 'w', visible: true, piecewise: { version: 1, branches: [
      { branchId: 'a', relation: { kind: 'explicit-y', rhs: expression(['Power', 'x', 2], ['x']) }, condition: { kind: 'comparison', left: expression('x', ['x']), operator: '<', right: expression(1, []) } },
    ], otherwise: { kind: 'explicit-y', rhs: expression(['Sin', 'x'], ['x']) } } }] } as unknown as GraphDocumentV4;
    const conditions = () => ({ unresolvedBoundaryCount: 0, exactValues: [{ value: 1, label: '1' }] }) as never;
    const own = ptxRealRefiners(pieces, {}, conditions);
    const [open] = ptxEndpointDots([{ pointBatchId: 'w:endpoint:a:open', itemId: 'w', marker: 'open', coordinates: new Float64Array([1, 1]) }], own, conditions);
    expect(ptxRealTraceText(ptxDotTracePoint(open!))).toBe('Hole (1, undefined) · limit 1');
    expect(ptxRealTraceText(ptxRefineRealTrace(own.get('w'), 'w', { x: 0.5, y: 0.25 }, viewport, size, []))).toBe('(0.5, 0.25)');
    // Without every boundary solved, which branch is drawn is not settled, so nothing is called proved.
    expect(ptxRealTraceText(ptxRefineRealTrace(ptxRealRefiners(pieces, {}).get('w'), 'w', { x: 0.5, y: 0.25 }, viewport, size, []))).toBe('(0.5, ≈ 0.25)');
  });
});
