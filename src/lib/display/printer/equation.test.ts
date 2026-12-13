// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { SerializableMathJson } from '../../../types/calculator';
import { equationPrinter, printEquationMath, printRelation } from './equation';

const p = (v: unknown, descendingIn?: string) => printEquationMath(v as SerializableMathJson, descendingIn ? { descendingIn } : {});

describe('Equation printer', () => {
  it.each([
    ['e − 1 from −1 + e', ['Add', -1, ['Exp', 1]], 'e - 1', 'e - 1'],
    ['−(1 − e) distributed', ['Multiply', -1, ['Add', 1, ['Multiply', -1, ['Exp', 1]]]], 'e - 1', 'e - 1'],
    ['2√3', ['Multiply', 2, ['Power', 3, ['Rational', 1, 2]]], '2\\sqrt{3}', '2√3'],
    ['√3/2', ['Multiply', ['Rational', 1, 2], ['Power', 3, ['Rational', 1, 2]]], '\\frac{\\sqrt{3}}{2}', '√3/2'],
    ['π/6 + 2πk', ['Add', ['Multiply', ['Rational', 1, 6], 'Pi'], ['Multiply', 2, 'Pi', 'k']], '\\frac{\\pi}{6} + 2\\pi k', 'π/6 + 2πk'],
    ['1/x', ['Power', 'x', -1], '\\frac{1}{x}', '1/x'],
    // x^(−1/2) is 1/√x, never 1/x (W0C-1 PORT2b, user 2026-12-08).
    ['1/√x', ['Power', 'x', ['Rational', -1, 2]], '\\frac{1}{\\sqrt{x}}', '1/√x'],
    ['1/∛2', ['Power', 2, ['Rational', -1, 3]], '\\frac{1}{\\sqrt[3]{2}}', '1/∛2'],
    ['1/x^(3/2)', ['Power', 'x', ['Rational', -3, 2]], '\\frac{1}{x^{\\frac{3}{2}}}', '1/x^(3/2)'],
    ['−1/a', ['Multiply', -1, ['Power', 'a', -1]], '-\\frac{1}{a}', '-1/a'],
    ['√(x + 1)', ['Power', ['Add', 'x', 1], ['Rational', 1, 2]], '\\sqrt{x + 1}', '√(x + 1)'],
    ['∛2', ['Power', 2, ['Rational', 1, 3]], '\\sqrt[3]{2}', '∛2'],
    ['ln 2', ['Ln', 2], '\\ln\\left(2\\right)', 'ln(2)'],
    ['e^x', ['Exp', 'x'], 'e^{x}', 'e^x'],
    ['W₋₁', ['LambertW', ['Multiply', -1, ['Power', ['Exp', 1], -1]], -1], 'W_{-1}\\left(-\\frac{1}{e}\\right)', 'W₋₁(-1/e)'],
    ['binder', 'r_12', 'r_{12}', 'r₁₂'],
    ['|x − 1|', ['Abs', ['Add', 'x', -1]], '\\left|x - 1\\right|', '|x - 1|'],
    ['2·3^x needs a dot', ['Multiply', 2, ['Power', 3, 'x']], '2\\cdot 3^{x}', '2·3^x'],
    ['(x + 1)²', ['Power', ['Add', 'x', 1], 2], '\\left(x + 1\\right)^{2}', '(x + 1)^2'],
    ['huge integer', { num: '-123456789012345678901234567890' }, '-123456789012345678901234567890', '-123456789012345678901234567890'],
    ['(1 − √5)/2', ['Add', ['Rational', 1, 2], ['Multiply', ['Rational', -1, 2], ['Power', 5, ['Rational', 1, 2]]]], '\\frac{1}{2} - \\frac{\\sqrt{5}}{2}', '1/2 - √5/2'],
    // TIDY1 step 1b: a −1 goes into a fraction's lone sum numerator; not into a numerator with other factors.
    ['−(z − 1)/2 reads (1 − z)/2', ['Multiply', ['Rational', -1, 2], ['Add', 'z', -1]], '\\frac{1 - z}{2}', '(1 - z)/2'],
    ['−(b − c)/a reads (c − b)/a', ['Multiply', -1, ['Add', 'b', ['Multiply', -1, 'c']], ['Power', 'a', -1]], '\\frac{c - b}{a}', '(c - b)/a'],
    ['−x(z − 1)/2 keeps its sign', ['Multiply', ['Rational', -1, 2], 'x', ['Add', 'z', -1]], '-\\frac{x\\left(z - 1\\right)}{2}', '-x(z - 1)/2'],
    // Only when that leaves fewer minus signs: −(c + a)/2 keeps its sign, and −½(2c + 2a) still reads −(c + a).
    ['−(c + a)/2 keeps its sign', ['Multiply', ['Rational', -1, 2], ['Add', 'c', 'a']], '-\\frac{c + a}{2}', '-(c + a)/2'],
    ['−½(2c + 2a) reads −(c + a)', ['Multiply', ['Rational', -1, 2], ['Add', ['Multiply', 2, 'c'], ['Multiply', 2, 'a']]], '-\\left(c + a\\right)', '-(c + a)'],
  ])('%s', (_, v, latex, text) => {
    expect(p(v)).toEqual({ latex, text });
  });

  it('orders polynomial terms by descending degree on request', () => {
    expect(p(['Add', -1, ['Power', 'x', 5], ['Multiply', -1, 'x']], 'x')).toEqual({ latex: 'x^{5} - x - 1', text: 'x^5 - x - 1' });
  });

  it('refuses unknown heads (the caller falls back) and serves the adapter contract', () => {
    expect(p(['RootOf', ['List', 1, 2], 1])).toBeUndefined();
    const ok = equationPrinter.print(['Sqrt', 2], { profile: 'pedagogical-v1', target: 'plain-text' }, {});
    expect(ok).toMatchObject({ ok: true, text: '√2', canonicalLatex: '\\sqrt{2}' });
    expect(equationPrinter.print(['Foo', 1], { profile: 'pedagogical-v1', target: 'canonical-latex' }, {}).ok).toBe(false);
  });

  it('flips a relation whose terms are all negative, and only then (TIDY1 step 1c)', () => {
    const r = (v: unknown, op: 'gt' | 'ge') => printRelation(v as SerializableMathJson, op)?.text;
    expect(r(['Add', ['Multiply', -1, ['Power', 'c', 2]], ['Multiply', -1, 'c', 'I']], 'ge')).toBe('c^2 + cI ≤ 0');
    expect(r(['Add', ['Multiply', -1, ['Power', 'c', 2]], ['Multiply', 'c', 'I']], 'ge')).toBe('cI - c^2 ≥ 0');
    expect(r(['Add', ['Multiply', -1, 'a'], -1], 'ge')).toBe('a ≤ -1');
  });

  it('reads a linear condition for one name, dividing by its coefficient (TIDY1 step 3)', () => {
    const r = (v: unknown, op: 'gt' | 'ge', isolate: string[]) => printRelation(v as SerializableMathJson, op, 0, { isolate })?.text;
    expect(r(['Add', 'I', 'c'], 'gt', ['c', 'I'])).toBe('I > -c');
    expect(r(['Add', ['Multiply', 2, 'b'], 'a'], 'gt', ['b'])).toBe('b > -a/2');
    // A negative coefficient flips the relation.
    expect(r(['Add', ['Multiply', -2, 'b'], 'a'], 'gt', ['b'])).toBe('b < a/2');
    expect(r(['Add', ['Multiply', ['Rational', -1, 3], 'b'], 'a'], 'ge', ['b'])).toBe('b ≤ 3a');
    // The rest is divided term by term: 2d − 2c = 0 reads d = c, 4a + 4b > 0 reads b > −a, 400n + 99 = 0 reads n = −99/400.
    expect(printRelation(['Add', ['Multiply', 2, 'd'], ['Multiply', -2, 'c']] as SerializableMathJson, 'eq', 0, { isolate: ['d'] })?.text).toBe('d = c');
    expect(r(['Add', ['Multiply', 4, 'a'], ['Multiply', 4, 'b']], 'gt', ['a', 'b'])).toBe('b > -a');
    expect(printRelation(['Add', ['Multiply', 400, 'n'], 99] as SerializableMathJson, 'eq', 0, { isolate: ['n'] })?.text).toBe('n = -99/400');
    // A name inside a product with another name is not alone: never divided out (only the constant moves across).
    expect(r(['Add', ['Multiply', 'a', 'b'], 1], 'gt', ['b'])).toBe('ab > -1');
  });
});

