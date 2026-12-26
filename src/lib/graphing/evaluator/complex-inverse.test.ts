// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { createComplexNumericEvaluator } from '../../symbolic-engine/equation/numeric/complex-sampling';
import type { ComplexValue } from '../../numeric/complex';
import { complexArccos, complexArcosh, complexArcsin, complexArctan, complexArsinh, complexArtanh } from './complex-inverse';

const FUNCTIONS: Record<string, (z: ComplexValue) => ComplexValue | null> = {
  Arcsin: complexArcsin, Arccos: complexArccos, Arctan: complexArctan, Arsinh: complexArsinh, Arcosh: complexArcosh, Artanh: complexArtanh,
};

// Far out, near 0, near a branch point, and two ordinary points. The values were computed with 60 digits.
const POINTS: Array<[number, number]> = [[-3e8, 1e8], [2e-7, -1e-7], [1.0000001, 3e-8], [-40, -900], [0.6, -0.8]];
const VALUES: Record<string, Array<[number, number]>> = {
  Arcsin: [[-1.2490457723982544, 20.265120471009332], [2.0000000000000034e-07, -1.0000000000000184e-07], [1.5707299712008351, 0.0004521095685192903], [-0.04441518792015801, -7.496528930845694], [0.4636476090008061, -0.8047189562170503]],
  Arccos: [[2.819842099193151, -20.265120471009332], [1.5707961267948967, 1.0000000000000184e-07], [6.635559406153115e-05, -0.0004521095685192903], [1.6152115147150545, 7.496528930845694], [1.1071487177940906, 0.8047189562170503]],
  Arctan: [[-1.5707963237948965, 1e-09], [1.9999999999999933e-07, -9.999999999999633e-08], [0.7853982133974461, 1.499999850000007e-08], [-1.5707470413720825, -0.0011089211024219163], [0.7853981633974483, -0.5493061443340549]],
  Arsinh: [[-20.265120471009332, 0.3217505543966422], [1.9999999999999965e-07, -9.999999999999816e-08], [0.8813736577302196, 2.1213202374936276e-08], [-7.496528317207713, -1.5263810842211827], [0.7127084715353063, -0.684719203002283]],
  Arcosh: [[20.265120471009332, 2.819842099193151], [1.0000000000000184e-07, -1.5707961267948967], [0.0004521095685192903, 6.635559406153115e-05], [7.496528930845694, -1.6152115147150545], [0.8047189562170503, -1.1071487177940906]],
  Artanh: [[-3e-09, 1.5707963257948967], [2.0000000000000065e-07, -1.0000000000000366e-07], [8.38407701643104, 1.4250679371363113], [-4.92853016809354e-05, -1.5696874065961843], [0.34657359027997264, -0.7853981633974483]],
};

describe('the inverse functions of a complex number', () => {
  it.each(Object.keys(FUNCTIONS))('%s is right to the last digits, in each part', (name) => {
    POINTS.forEach(([re, im], index) => {
      const value = FUNCTIONS[name]!({ re, im })!; const [expectedRe, expectedIm] = VALUES[name]![index]!;
      expect(Math.abs(value.re / expectedRe - 1), `Re at ${re} + ${im}i`).toBeLessThan(1e-15);
      expect(Math.abs(value.im / expectedIm - 1), `Im at ${re} + ${im}i`).toBeLessThan(1e-15);
    });
  });

  it.each(Object.keys(FUNCTIONS))('%s keeps the side of every cut that the public evaluator has, whatever the sign of zero', (name) => {
    const reference = createComplexNumericEvaluator({ expressionMathJson: [name, 'z'], target: 'z', parameters: {} });
    for (const size of [2, -2, 0.5, -0.5, 1, -1]) for (const zero of [0, -0]) {
      for (const z of [{ re: size, im: zero }, { re: zero, im: size }]) {
        const value = FUNCTIONS[name]!(z); const expected = reference.evaluateAt(z);
        const place = `${z.re} + ${z.im}i, zero ${Object.is(zero, -0) ? '−0' : '0'}`;
        if (expected.status !== 'finite') { expect(value, place).toBeNull(); continue; }
        expect(value!.re, place).toBeCloseTo(expected.value!.re, 12); expect(value!.im, place).toBeCloseTo(expected.value!.im, 12);
      }
    }
  });

  it('has a value for every size a number can have', () => {
    for (const name of Object.keys(FUNCTIONS)) for (const size of [1e-300, 1e-160, 1e160, 1e300]) {
      const value = FUNCTIONS[name]!({ re: -size, im: size })!;
      expect(Number.isFinite(value.re) && Number.isFinite(value.im), `${name} at ${size}`).toBe(true);
    }
  });
});
