// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphFeatureValueV1 } from '../../../lib/graphing';
import { ptxExactLatexText, ptxShortestDecimal, ptxShownComplex, ptxShownEquation, ptxShownFeature, ptxShownText, type PtxShown } from './ptx-number-text';

const proved = (value: number, errorBound: number): PtxShown => ({ value, errorBound, status: 'proved' });
const exact = (value: number, text?: string): PtxShown => ({ value, status: 'exact', ...(text ? { text } : {}) });

describe('how a number says how well it is known', () => {
  it('writes an exact value plainly, in its own form when it has one', () => {
    expect(ptxShownText(exact(-2))).toBe('−2');
    expect(ptxShownText(exact(0))).toBe('0');
    expect(ptxShownText(exact(1.5625))).toBe('1.5625');
    expect(ptxShownText(exact(-3.4641016151377544, '−2√3'))).toBe('−2√3');
    expect(ptxShownText(exact(1 / 3))).toBe('0.333333…');
    expect(ptxShownText(exact(1e-7))).toBe('1×10⁻⁷');
    expect(ptxShownText(exact(1200000))).toBe('1200000');
  });

  it('cuts a proved number and never rounds it', () => {
    expect(ptxShownText(proved(0.3472963553338606, 5.3e-16))).toBe('0.347296…');
    expect(ptxShownText(proved(-1.8793852415718169, 1.1e-15))).toBe('−1.87938…');
    // 6.2831853 rounds to 6.28319; the shown digits are the number's own.
    expect(ptxShownText(proved(6.283185307179586, 2e-15))).toBe('6.28318…');
    expect(ptxShownText(proved(0.3472963553338606, 5.3e-16), 16)).toMatch(/^0\.3472963553338\d{0,2}…$/u);
    // Its range holds 0.35: cut, since a bare 0.35 would read as exact.
    expect(ptxShownText(proved(0.35, 1e-3))).toBe('0.3…');
  });

  it('shows a number proved close to a round one with its zeros, and as exact never', () => {
    expect(ptxShownText(proved(-1, 2e-15))).toBe('−1.00000');
    expect(ptxShownText(proved(0.9999999999999998, 1.6e-15))).toBe('1.00000');
    expect(ptxShownText(proved(3, 3e-12))).toBe('3.00000');
    expect(ptxShownText(proved(0, 2.2e-16))).toBe('0.00000');
    expect(ptxShownText(proved(-1.8e-17, 8.9e-16))).toBe('0.00000');
    expect(ptxShownText(proved(-1, 2e-15), 16)).toBe('−1.00000000000000');
    expect(ptxShownText(proved(100, 1e-9))).toBe('100.000');
  });

  it('shows only the digits its range supports, down to ≈', () => {
    expect(ptxShownText(proved(0.3472963, 1e-4))).toBe('0.347…');
    expect(ptxShownText(proved(1, 1e-3))).toBe('1.00');
    expect(ptxShownText(proved(0, 0.03))).toBe('0.0');
    // 7 millionths is more than half of the fifth place, so only four zeros hold.
    expect(ptxShownText(proved(0, 7e-6))).toBe('0.0000');
    expect(ptxShownText(proved(0, 0.3))).toBe('≈ 0');
    expect(ptxShownText(proved(5, 40))).toMatch(/^≈ /u);
  });

  it('keeps every shown digit true to the ends of the range', () => {
    // Fixed cases on both sides of a carry, in several sizes.
    for (const centre of [1, 0.1, 9.99999, 0.347296, 12345.6, 1e-7, 2.5e8]) for (const offset of [-3, -1, 0, 1, 3]) for (const width of [1e-15, 1e-12, 1e-7, 1e-5, 1e-3]) {
      const value = centre * (1 + offset * width); const errorBound = Math.abs(centre) * width;
      const text = ptxShownText(proved(value, errorBound));
      if (text.startsWith('≈')) continue;
      const [mantissa, power] = text.replace('…', '').split('×10');
      const exponent = power ? Number([...power].map((c) => '⁻⁰¹²³⁴⁵⁶⁷⁸⁹'.indexOf(c)).map((i) => (i === 0 ? '-' : String(i - 1))).join('')) : 0;
      const shown = Number(`${mantissa}e${exponent}`); const unit = 10 ** (exponent - (mantissa!.split('.')[1]?.length ?? 0));
      const slack = 1e-9 * unit;
      const [low, high] = text.includes('…') ? [shown, shown + unit] : [shown - unit / 2, shown + unit / 2];
      expect(value - errorBound, `${text} for ${value} ± ${errorBound}`).toBeGreaterThanOrEqual(low - slack);
      expect(value + errorBound, `${text} for ${value} ± ${errorBound}`).toBeLessThanOrEqual(high + slack);
    }
  });

  it('writes long numbers in powers of ten', () => {
    expect(ptxShownText(proved(1234567.89, 1e-9))).toBe('1.23456…×10⁶');
    expect(ptxShownText(proved(1.5e-12, 1e-28))).toBe('1.50000×10⁻¹²');
  });

  it('marks what is not proved, once', () => {
    const half: PtxShown = { value: 0.5, status: 'unproved', errorBound: 1e-10 };
    expect(ptxShownText(half)).toBe('≈ 0.5');
    expect(ptxShownEquation('x', half)).toBe('x ≈ 0.5');
    expect(ptxShownEquation('x', exact(2))).toBe('x = 2');
    expect(ptxShownComplex('z', half, { value: -Math.sqrt(3) / 2, status: 'unproved', errorBound: 1e-10 })).toBe('z ≈ 0.5 − 0.866025i');
    expect(ptxShownComplex('z', proved(0.5, 1e-15), proved(Math.sqrt(3) / 2, 1e-15))).toBe('z = 0.500000 + 0.866025…i');
    expect(ptxShownComplex('z', exact(0), exact(-1))).toBe('z = −i');
    expect(ptxShownComplex('z', exact(3), exact(0))).toBe('z = 3');
    // A fraction before i stands in brackets: √3/2i would read as √3/(2i).
    expect(ptxShownComplex('z', { value: -0.5, status: 'exact' }, { value: -Math.sqrt(3) / 2, status: 'exact', text: '−√3/2' })).toBe('z = −0.5 − (√3/2)i');
  });

  it('reads a finding: exact form, proved bound, or neither', () => {
    expect(ptxExactLatexText(String.raw`-\frac{\sqrt{13}}{2}`)).toBe('−√13/2');
    expect(ptxExactLatexText(String.raw`-\frac{1}{2}+\frac{\sqrt{13}}{2}`)).toBe('−1/2 + √13/2');
    const exactOf = (canonicalLatex: string, mathJson: unknown) => ({ kind: 'exact', value: { canonicalLatex, mathJson } }) as GraphFeatureValueV1;
    const root = ptxShownFeature(exactOf(String.raw`2\sqrt{3}`, ['Multiply', 2, ['Sqrt', 3]]), 2 * Math.sqrt(3), 'exact-proved');
    expect(ptxShownText(root)).toBe('2√3');
    expect(ptxShownText(root, 16)).toMatch(/^2√3 = 3\.4641016151377\d*…$/u);
    // 7/20 is a decimal; 1/3 is not, and a traced point asks for digits.
    expect(ptxShownText(ptxShownFeature(exactOf(String.raw`\frac{7}{20}`, ['Rational', 7, 20]), 0.35, 'exact-proved'))).toBe('0.35');
    const third = exactOf(String.raw`\frac{1}{3}`, ['Rational', 1, 3]);
    expect(ptxShownText(ptxShownFeature(third, 1 / 3, 'exact-proved'))).toBe('1/3');
    expect(ptxShownText(ptxShownFeature(third, 1 / 3, 'exact-proved', false))).toBe('0.333333…');
    expect(ptxShownFeature({ kind: 'approximate', value: 1, errorBound: 1e-15 }, 1, 'interval-proved').status).toBe('proved');
    // 1/1000000001 = 9.99999999000000000999… × 10⁻¹⁰: its nearest double prints as 9.99999999e-10, yet it is not that decimal, so its zeros show.
    expect(ptxShownText(ptxShownFeature(exactOf(String.raw`\frac{1}{1000000001}`, ['Rational', 1, 1000000001]), 1 / 1000000001, 'exact-proved', false), 16)).toMatch(/^9\.999999990+×10⁻¹⁰$/u);
    // A coordinate without its own bound is not proved by its neighbour's proof.
    expect(ptxShownFeature({ kind: 'approximate', value: 1 }, 1, 'interval-proved').status).toBe('unproved');
    expect(ptxShownFeature({ kind: 'approximate', value: 1, errorBound: 1e-15 }, 1, 'numeric-validated').status).toBe('unproved');
  });

  it('takes the shortest decimal inside a pixel', () => {
    expect(ptxShortestDecimal(-5.99715e-9, 0.01)).toBe(0);
    expect(Object.is(ptxShortestDecimal(-5.99715e-9, 0.01), 0)).toBe(true);
    expect(ptxShortestDecimal(0.347443, 0.005)).toBe(0.35);
    expect(ptxShortestDecimal(0.347443, 0.0005)).toBe(0.347);
    expect(ptxShortestDecimal(1.2503, 0.0004)).toBe(1.25);
    expect(ptxShortestDecimal(1234.56, 3)).toBe(1235);
    expect(ptxShortestDecimal(1234.56, 40)).toBe(1200);
    expect(ptxShortestDecimal(3.0000001e-9, 1e-12)).toBe(3e-9);
    expect(ptxShortestDecimal(0.7, 0)).toBe(0.7);
  });
});
