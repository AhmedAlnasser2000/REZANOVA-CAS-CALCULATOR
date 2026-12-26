// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ComputeEngine } from '@cortex-js/compute-engine';
import { expect, it } from 'vitest';
import { compileGraphExpression, createGraphExpressionEvaluator } from '../evaluator';
import { graphComplexFunction } from '../sampling/complex-function';
import { exactCanonicalForm } from './exact-form';
import { adaptGraphExpressionMathJson, parseGraphLatexToStructuralMathJson } from './mathjson';

type C = readonly [re: number, im: number];
const POINTS: readonly C[] = [[0.7, 0.4], [-0.8, 0.9], [-1.3, -0.6], [0.5, -1.1], [-2.5, 1.7]];
const times = ([a, b]: C, [c, d]: C): C => [a * c - b * d, a * d + b * c];
const over = (a: C, [c, d]: C): C => times(a, [c / (c * c + d * d), -d / (c * c + d * d)]);
/** The principal power of a number that is not zero. */
const power = ([a, b]: C, n: number): C => { const size = Math.hypot(a, b) ** n; const turn = n * Math.atan2(b, a); return [size * Math.cos(turn), size * Math.sin(turn)]; };

function valueOf(latex: string, [re, im]: C): C {
  const parsed = parseGraphLatexToStructuralMathJson(latex); if (!parsed.ok) throw new Error(latex);
  const adapted = adaptGraphExpressionMathJson(parsed.mathJson); if (!adapted.ok) throw new Error(`${latex}: ${adapted.stopReason.detailCode}`);
  const value = graphComplexFunction(adapted.expression.mathJson, {})({ re, im }); if (!value) throw new Error(`${latex}: no value`);
  return [value.re, value.im];
}

/** Compute Engine 0.54.1 refused these, or gave another value (APP-FRAME1, after F5). */
const CASES: ReadonlyArray<readonly [latex: string, value: (z: C) => C]> = [
  ['\\frac{z-i}{z+i}', ([a, b]) => over([a, b - 1], [a, b + 1])],
  ['\\frac{z-i}{z}', ([a, b]) => over([a, b - 1], [a, b])],
  ['\\frac{z+i}{2}', ([a, b]) => [a / 2, (b + 1) / 2]],
  ['\\frac{z+1}{iz+1}', ([a, b]) => over([a + 1, b], [1 - b, a])],
  ['\\frac{1}{2i}', () => [0, -0.5]],
  ['z-\\frac{1}{2i}', ([a, b]) => [a, b + 0.5]],
  ['2(i-2)', () => [-4, 2]],
  ['0.5(1+i)z', (z) => times([0.5, 0.5], z)],
  ['i(z+1)', ([a, b]) => [-b, a + 1]],
  ['(z^3)^{\\frac{1}{2}}', (z) => power(times(z, times(z, z)), 0.5)],
  ['((-z)^3)^{0.5}', ([a, b]) => { const w: C = [-a, -b]; return power(times(w, times(w, w)), 0.5); }],
  ['\\frac{(z^{-3})^{\\frac{1}{2}}}{z+i}', (z) => over(power(over([1, 0], times(z, times(z, z))), 0.5), [z[0], z[1] + 1])],
  ['(e^{2z})^{\\frac{1}{2}}', ([a, b]) => power([Math.exp(2 * a) * Math.cos(2 * b), Math.exp(2 * a) * Math.sin(2 * b)], 0.5)],
];

it.each(CASES)('%s has the value that was typed', (latex, value) => {
  for (const z of POINTS) {
    const [re, im] = valueOf(latex, z); const [trueRe, trueIm] = value(z);
    expect(Math.hypot(re - trueRe, im - trueIm), `at ${z.join(' + ')}i`).toBeLessThan(1e-12 * (1 + Math.hypot(trueRe, trueIm)));
  }
});

it.each([
  ['\\frac{\\sqrt[3]{\\sqrt{3}}}{x}', (x: number) => 3 ** (1 / 6) / x],
  ['(\\frac{e^{x}}{\\sqrt[3]{x}})^{-2}', (x: number) => Math.cbrt(x) ** 2 / Math.exp(2 * x)],
  ['\\frac{x}{(-2)^{\\frac{1}{3}}}', (x: number) => x / Math.cbrt(-2)],
])('%s has the real graph that was typed', (latex, value) => {
  const parsed = parseGraphLatexToStructuralMathJson(latex); const adapted = parsed.ok ? adaptGraphExpressionMathJson(parsed.mathJson) : parsed; if (!adapted.ok) throw new Error('refused');
  const compiled = compileGraphExpression({ planId: 'p', sourceRevision: 0, expression: adapted.expression }); if (!compiled.ok) throw new Error('not compiled');
  for (const x of [-4.2, -0.6, 0.4, 3.3]) { const found = createGraphExpressionEvaluator(compiled.plan).evaluate({ x }); expect(found.status === 'finite' ? found.value / value(x) : null, `at ${x}`).toBeCloseTo(1, 12); }
});

it('still refuses a quotient by zero', () => {
  for (const latex of ['\\frac{1}{0}', '\\frac{i}{0}']) { const parsed = parseGraphLatexToStructuralMathJson(latex); expect(parsed.ok && adaptGraphExpressionMathJson(parsed.mathJson).ok, latex).toBe(false); }
});

it('leaves no name of its own in a formula', () => {
  const parsed = parseGraphLatexToStructuralMathJson('(\\frac{z-i}{z+i})^{\\frac{1}{3}}+a'); const adapted = parsed.ok ? adaptGraphExpressionMathJson(parsed.mathJson) : parsed;
  expect(adapted.ok && adapted.expression.freeSymbols).toEqual(['a', 'z']);
});

it('keeps a number with i that is already one', () => {
  const { valid, mathJson } = exactCanonicalForm(new ComputeEngine(), ['Multiply', 2, ['Add', ['Complex', 0, 1], -2]]);
  expect(valid).toBe(true); expect(JSON.stringify(mathJson)).toContain('["Complex",0,1]'); expect(JSON.stringify(mathJson)).toContain('-2');
});
