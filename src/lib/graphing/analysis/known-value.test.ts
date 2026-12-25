// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphExpressionIR } from '../contracts';
import { defaultPtxSolverPort } from '../ptx';
import { graphConstantValue, graphExactConstant, graphExactRootNear, graphExactVertex, graphRangeValue, graphValueAt, graphValueAtPlace } from './known-value';

const functionOf = (mathJson: unknown) => defaultPtxSolverPort().realFunction({ mathJson, freeSymbols: ['x'] } as GraphExpressionIR, 'x', {})!;
const cubic = ['Add', ['Power', 'x', 3], ['Multiply', -3, 'x'], 1];

describe('what is known of a value', () => {
  it('is exact in rational arithmetic, slider values included', () => {
    expect(graphExactConstant(['Divide', 1, ['Multiply', 3, 'a']], { a: 0.5 })).toMatchObject({ mathJson: ['Rational', 2, 3] });
    expect(graphConstantValue(['Add', 0.1, 0.2], {})).toMatchObject({ kind: 'exact', value: { mathJson: ['Rational', 3, 10] } });
    expect(graphExactConstant(['Sqrt', 2], {})).toBeNull();
  });

  it('is a bound that a guaranteed range proves otherwise', () => {
    const root = graphConstantValue(['Sqrt', 2], {});
    expect(root?.kind).toBe('approximate');
    if (root?.kind !== 'approximate') return;
    expect(root.errorBound).toBeGreaterThan(0);
    expect(root.errorBound).toBeLessThan(1e-14);
    expect(Math.abs(root.value - Math.SQRT2)).toBeLessThanOrEqual(root.errorBound!);
    // A slider elsewhere in the document changes nothing.
    expect(graphConstantValue(['Sqrt', 2], { a: 1.3 })).toEqual(root);
    expect(graphRangeValue({ lo: 0, hi: Infinity, defined: 2, continuous: true, smooth: true })).toBeNull();
    expect(graphRangeValue({ lo: 0, hi: 1, defined: 1, continuous: true, smooth: true })).toBeNull();
  });

  it('takes a decimal place for what it says, not for the double nearest to it, and gives no number at a pole', () => {
    const at = (mathJson: unknown, x: number) => graphValueAtPlace({ mathJson, freeSymbols: ['x'] } as GraphExpressionIR, { x, y: 0 }, {});
    // The double nearest to 700.1 lies 2.27…e−14 above it, which e^x shows in its fourteenth digit.
    expect((700.1).toFixed(20)).toBe('700.10000000000002273737'); const truth = Math.exp(700.1) * (1 - 2.273737e-14);
    const height = at(['Exp', 'x'], 700.1); expect(height?.kind).toBe('approximate'); if (height?.kind !== 'approximate') return;
    expect(Math.abs(height.value - truth)).toBeLessThanOrEqual(height.errorBound!); expect(height.errorBound! / truth).toBeLessThan(1e-12);
    expect(at(['Tan', 'x'], 1.5707963267948966)).toBeNull(); expect(at(['Tan', 'x'], 1.57)?.kind).toBe('approximate');
  });

  it('gives a height exactly, within the range over the whole place, or without a bound', () => {
    const at = (place: { value: number; errorBound?: number; mathJson?: unknown }, expression: unknown = cubic, f: ReturnType<typeof functionOf> | null = functionOf(expression)) => (
      graphValueAt({ f, expression, variable: 'x', parameters: {}, at: place, value: 7 }));
    // 0.35³ − 3·0.35 + 1 = −0.007125, which the double sum misses in its last digits.
    expect(at({ value: 0.35, mathJson: 0.35 })).toMatchObject({ kind: 'exact', value: { mathJson: ['Rational', -57, 8000] } });
    const wide = at({ value: 2, errorBound: 0.01 });
    // f(2 ± 0.01) spans 3 ± about 0.09: the bound covers the whole place.
    expect(wide.kind === 'approximate' && wide.errorBound).toBeGreaterThan(0.09);
    expect(at({ value: 2 })).toEqual({ kind: 'approximate', value: 7 });
    expect(at({ value: 2, errorBound: 0 }, cubic, null)).toEqual({ kind: 'approximate', value: 7 });
  });

  it('finds exact roots and the exact vertex of a quadratic', () => {
    expect(graphExactRootNear(['Add', ['Power', 'x', 2], -12], 'x', 3.4641016, {})?.latex).toBeUndefined();
    expect(graphExactRootNear(['Add', ['Power', 'x', 2], -12], 'x', 2 * Math.sqrt(3), {})?.latex).toContain('sqrt');
    expect(graphExactRootNear(['Sin', 'x'], 'x', 0, {})).toBeNull();
    // 3x² − 2x turns at 1/3.
    expect(graphExactVertex(['Add', ['Multiply', 3, ['Power', 'x', 2]], ['Multiply', -2, 'x']], 'x', 1 / 3, {})?.mathJson).toEqual(['Rational', 1, 3]);
  });
});
