// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it, vi } from 'vitest';
import * as publicEvaluator from '../../symbolic-engine/equation/numeric/complex-sampling';
import { complex } from '../../numeric/complex';
import { graphComplexFunction } from './complex-function';
import { sampleComplexMapping } from './complex';

vi.mock('../../symbolic-engine/equation/numeric/complex-sampling', async (original) => {
  const module = await original<typeof publicEvaluator>(); return { ...module, createComplexNumericEvaluator: vi.fn(module.createComplexNumericEvaluator) };
});

const RATIONAL = ['Divide', ['Add', ['Power', 'z', 3], -1], ['Add', ['Power', 'z', 2], 1]];

describe('the function that maps, loci and traces share', () => {
  it('computes a map without asking the public evaluator at every point', () => {
    const { tile, invalidCount } = sampleComplexMapping({ itemId: 'a', relation: { expression: { mathJson: RATIONAL } } as never, viewport: { xMin: -10, xMax: 10, yMin: -6, yMax: 6 } as never,
      cssSize: { width: 1100, height: 700 }, quality: 'settled', parameters: {}, isCancelled: () => false });
    expect(vi.mocked(publicEvaluator.createComplexNumericEvaluator)).not.toHaveBeenCalled();
    expect(invalidCount).toBe(0); expect(tile.width * tile.height).toBeGreaterThan(10_000);
  });
  it('knows decimals, which the public evaluator does not', () => {
    expect(graphComplexFunction(['Add', ['Multiply', 0.5, 'z'], 0.25], {})(complex(1, 2))).toEqual({ re: 0.75, im: 1 });
  });
  it('gives the principal value on a branch cut, also from a negative zero, and beside a pole no error', () => {
    expect(graphComplexFunction(['Ln', 'z'], {})({ re: -2, im: -0 })!.im).toBe(Math.PI);
    expect(graphComplexFunction(['Ln', ['Conjugate', 'z']], {})({ re: -2, im: 0 })!.im).toBe(Math.PI);
    expect(graphComplexFunction(['Power', 'z', ['Rational', 1, 2]], {})(complex(0))).toEqual({ re: 0, im: 0 });
    const inverse = graphComplexFunction(['Power', 'z', -1], {});
    expect(inverse(complex(1e-9))!.re).toBeCloseTo(1e9, -1); expect(inverse(complex(0))).toBeNull(); expect(inverse(complex(1e-13))).toBeNull();
  });
  it('leaves an operator it does not cover to the public evaluator', () => {
    expect(graphComplexFunction(['Arcsin', 'z'], {})(complex(1))!.re).toBeCloseTo(Math.PI / 2, 12);
    expect(vi.mocked(publicEvaluator.createComplexNumericEvaluator)).toHaveBeenCalledTimes(1);
  });
});
