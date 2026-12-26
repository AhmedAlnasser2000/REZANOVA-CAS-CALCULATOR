// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphExpressionIR } from '../contracts';
import { graphRationalPoints } from './complex-rational';
import { solveGraphComplexRoots } from './complex-roots';

const power = (base: unknown, exponent: number) => ['Power', base, exponent];
const minus = (value: number) => ['Add', 'z', -value];
/** z³ − z − 1, whose roots have no short form. */
const CUBIC = ['Add', power('z', 3), ['Negate', 'z'], -1];
const REAL_ROOT = 1.324717957244746;

const summary = (mathJson: unknown, parameters = {}) => graphRationalPoints(mathJson, parameters)?.map(({ root, order }) => `${root.label ?? root.re.toFixed(6)} ${order}`).sort();

describe('zeros and poles of a quotient of polynomials', () => {
  it('gives each once, with how often it counts, and cancels what the two sides share', () => {
    expect(summary(['Multiply', power(minus(1), 3), power(minus(-2), 2)])).toEqual(['1 3', '−2 2']);
    expect(summary(['Divide', ['Add', power('z', 2), -1], minus(1)])).toEqual(['−1 1']);
    // Written apart, the same root of two factors is one root.
    expect(summary(['Multiply', ['Add', power('z', 2), -1], minus(1)])).toEqual(['1 2', '−1 1']);
    expect(summary(['Add', ['Divide', 1, 'z'], ['Divide', 1, minus(1)]])).toEqual(['0 -1', '1 -1', '1/2 1']);
    expect(summary(['Subtract', ['Divide', 1, 'z'], ['Multiply', 'a', 'z']], { a: 4 })).toEqual(['0 -1', '1/2 1', '−1/2 1']);
    expect(summary(power(CUBIC, -2))).toHaveLength(3);
  });

  it('keeps two roots apart however close they are', () => {
    expect(summary(['Multiply', minus(1), minus(1.000001)])).toEqual(['1 1', '1000001/1000000 1']);
  });

  it('proves a disc round each root without a closed form', () => {
    const points = graphRationalPoints(power(CUBIC, 2), {})!;
    expect(points.map(({ order }) => order)).toEqual([2, 2, 2]);
    for (const { radius } of points) { expect(radius).toBeGreaterThan(0); expect(radius).toBeLessThan(1e-15); }
    expect(points.filter(({ real }) => real)).toHaveLength(1);
    const real = points.find((point) => point.real)!;
    expect(Math.abs(real.root.re - REAL_ROOT)).toBeLessThanOrEqual(real.radius! + 2.3e-16);
    // (z − 1)(z − 2)…(z − 20) + 0.001: coefficients up to 10¹⁹, roots that a rounding of them would move by more than 0.01.
    const hard = graphRationalPoints(['Add', ['Multiply', ...Array.from({ length: 20 }, (_, k) => minus(k + 1))], 0.001], {})!;
    expect(hard.map(({ root }) => root.re).sort((a, b) => a - b)).toEqual(Array.from({ length: 20 }, (_, k) => k + 1));
    expect(hard.every(({ root, radius }) => root.im === 0 && radius !== null && radius < 1e-13)).toBe(true);
  });

  it('has exact parts for the roots of zⁿ = c on the axes', () => {
    const parts = (n: number, c: number) => graphRationalPoints(['Add', power('z', n), -c], {})!.filter(({ root }) => root.parts).map(({ root }) => `${root.re} ${root.im}`).sort();
    expect(parts(20, 1)).toEqual(['-1 0', '0 -1', '0 1', '1 0']);
    expect(parts(3, -8)).toEqual(['-2 0']); expect(parts(4, 2)).toEqual([]);
  });

  it('leaves everything else to the search', () => {
    for (const other of [['Sin', 'z'], ['Multiply', 'Pi', 'z'], ['Divide', 1, ['Add', 'z', ['Conjugate', 'z']]], ['Add', 'z', ['Negate', 'z']], ['Divide', 1, 0]]) {
      expect(graphRationalPoints(other, {}), JSON.stringify(other)).toBeNull();
    }
  });
});

describe('an equation with a repeated factor', () => {
  it('has each root once, also when the root has no short form', () => {
    const solve = (left: unknown) => solveGraphComplexRoots({ left: { mathJson: left } as GraphExpressionIR, right: { mathJson: 0 } as GraphExpressionIR, parameters: {},
      viewport: { coordinateSystem: 'cartesian', xMin: -10, xMax: 10, yMin: -6, yMax: 6 } });
    const squared = solve(power(CUBIC, 2));
    expect(squared.roots.map(({ multiplicity }) => multiplicity)).toEqual([2, 2, 2]); expect(squared.degree).toBe(6);
    expect(squared.roots.some(({ re, im }) => im === 0 && Math.abs(re - REAL_ROOT) < 1e-14)).toBe(true);
    expect(solve(['Multiply', power(minus(1), 3), ['Add', power('z', 2), -1]]).roots.map(({ label, multiplicity }) => `${label} ${multiplicity}`).sort()).toEqual(['1 4', '−1 1']);
  });
});
