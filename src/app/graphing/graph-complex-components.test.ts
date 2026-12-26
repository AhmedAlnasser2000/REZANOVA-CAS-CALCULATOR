// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { complexComponentColor, complexComponentShare, complexTypicalSize } from './graph-complex-components';

/** (z³ − 1)/(z² + 1), which has poles at i and −i, sampled over a view as the complex sampler does. */
function samples(width: number, height: number) {
  const values = new Float32Array(width * height * 4);
  for (let row = 0; row < height; row += 1) for (let column = 0; column < width; column += 1) {
    const x = -10 + (column + 0.5) * 20 / width; const y = 6.3 * (1 - (row + 0.5) * 2 / height);
    const [a, b, c, d] = [x * x * x - 3 * x * y * y - 1, 3 * x * x * y - y * y * y, x * x - y * y + 1, 2 * x * y]; const n = c * c + d * d;
    const re = (a * c + b * d) / n; const im = (b * c - a * d) / n; values.set([re, im, Math.hypot(re, im), Math.atan2(im, re)], (row * width + column) * 4);
  }
  return values;
}

describe('the colours of the 2×2 component pictures', () => {
  it('do not depend on how near a sample falls to a pole', () => {
    const sizes = []; const largest = [];
    for (let width = 100; width <= 180; width += 1) { const values = samples(width, Math.round(width * 0.63)); sizes.push(complexTypicalSize(values)); largest.push(values.reduce((most, value, index) => (index % 4 === 2 ? Math.max(most, value) : most), 0)); }
    expect(Math.max(...sizes) / Math.min(...sizes)).toBeLessThan(1.01);
    // The largest sample, which set the colours before, does.
    expect(Math.max(...largest) / Math.min(...largest)).toBeGreaterThan(3);
  });
  it('give the typical size the middle of the range, and infinity its end', () => {
    expect(complexComponentShare(3, 3)).toBe(0.5); expect(complexComponentShare(-3, 3)).toBe(-0.5); expect(complexComponentShare(0, 3)).toBe(0);
    expect(complexComponentShare(Infinity, 3)).toBe(1); expect(complexComponentShare(-Infinity, 3)).toBe(-1);
    expect(complexComponentColor(Infinity, 3)).toEqual([255, 190, 40, 255]); expect(complexComponentColor(-Infinity, 3)).toEqual([90, 170, 255, 255]);
    expect(complexComponentColor(0, 3)).toEqual([40, 70, 110, 255]); expect(complexComponentColor(Number.NaN, 3)).toEqual([8, 17, 20, 255]);
  });
  it('look past undefined, infinite and zero samples', () => {
    const of = (...sizes: number[]) => complexTypicalSize(new Float32Array(sizes.flatMap((size) => [size, 0, size, 0])));
    expect(of(Number.NaN, 0, 0, 0, 2, 4, 8, Infinity)).toBe(4); expect(of(0, 0)).toBe(1); expect(of()).toBe(1); expect(of(1e-9, 1e-9)).toBeCloseTo(1e-9, 15);
  });
});
