// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { decimalPlaces, formatSliderValue, sliderGridDigits, snapSliderValue } from './slider-grid';

describe('slider value grid', () => {
  it('picks the finest decimal grid that is no coarser than one pixel of the track', () => {
    // -3 to 3 on 300 pixels is 0.02 a pixel: hundredths, not tenths.
    expect(sliderGridDigits(-3, 3, 300)).toBe(2);
    // 0.06 a pixel still needs hundredths; 0.1 a pixel is exactly tenths.
    expect(sliderGridDigits(-3, 3, 100)).toBe(2);
    expect(sliderGridDigits(0, 10, 100)).toBe(1);
    expect(sliderGridDigits(0, 10, 101)).toBe(2);
    // One unit a pixel is whole numbers; ten units a pixel is tens.
    expect(sliderGridDigits(0, 300, 300)).toBe(0);
    expect(sliderGridDigits(0, 3000, 300)).toBe(-1);
    expect(sliderGridDigits(0, 0.003, 300)).toBe(5);
    // Just under a tenth a pixel needs hundredths, although the rounded logarithm says tenths.
    expect(sliderGridDigits(0, 0.09999999999999999, 1)).toBe(2);
  });

  it('has no grid for an empty range or an unmeasured track', () => {
    expect(sliderGridDigits(2, 2, 300)).toBe(0);
    expect(sliderGridDigits(0, 1, 0)).toBe(0);
  });

  it('snaps to a value that is the same number as the typed decimal', () => {
    const grid = { minimum: -3, maximum: 3, digits: 2 };
    expect(snapSliderValue(1.1372, grid)).toBe(1.14);
    expect(snapSliderValue(0.1 + 0.2, grid)).toBe(0.3);
    expect(snapSliderValue(-0.004, grid)).toBe(0);
    expect(Object.is(snapSliderValue(-0.004, grid), 0)).toBe(true);
    expect(snapSliderValue(1234.5, { minimum: 0, maximum: 3000, digits: -1 })).toBe(1230);
  });

  it('keeps the ends of the range reachable even when they are off the grid', () => {
    const grid = { minimum: 0.333, maximum: 2.667, digits: 1 };
    expect(snapSliderValue(0.334, grid)).toBe(0.333);
    expect(snapSliderValue(2.666, grid)).toBe(2.667);
    expect(snapSliderValue(99, grid)).toBe(2.667);
    expect(snapSliderValue(-99, grid)).toBe(0.333);
  });

  it('snaps to a typed step counted from the minimum', () => {
    const stepped = { minimum: -3, maximum: 3, digits: 2, step: 0.5 };
    expect(snapSliderValue(1.26, stepped)).toBe(1.5);
    expect(snapSliderValue(1.24, stepped)).toBe(1);
    // Tenths from -3: the result is the decimal, not -3 + 43 * 0.1 in binary.
    expect(snapSliderValue(1.31, { ...stepped, step: 0.1 })).toBe(1.3);
    // A step that does not divide the range stops at the last whole step.
    expect(snapSliderValue(3, { minimum: 0, maximum: 3, digits: 2, step: 0.7 })).toBe(2.8);
    expect(snapSliderValue(1.2, { minimum: 0, maximum: 1, digits: 2, step: 0.3 })).toBe(0.9);
    // The last step is found exactly, where the division is off by a rounding: 0.7 / 0.1 is 6.999…,
    // and a maximum a hair under 0.9 has room for two steps of 0.3, not three.
    expect(snapSliderValue(0.7, { minimum: 0, maximum: 0.7, digits: 2, step: 0.1 })).toBe(0.7);
    expect(snapSliderValue(0.9, { minimum: 0, maximum: 0.8999999999999999, digits: 2, step: 0.3 })).toBe(0.6);
    expect(snapSliderValue(0.3, { minimum: 0.25, maximum: 1, digits: 2, step: 0.125 })).toBe(0.25);
    expect(snapSliderValue(0.32, { minimum: 0.25, maximum: 1, digits: 2, step: 0.125 })).toBe(0.375);
  });

  it('counts the decimal places of a number as it is written', () => {
    expect(decimalPlaces(0.125)).toBe(3);
    expect(decimalPlaces(-3)).toBe(0);
    expect(decimalPlaces(1e-7)).toBe(7);
    expect(decimalPlaces(1.5e-7)).toBe(8);
    expect(decimalPlaces(1e21)).toBe(0);
  });

  it('shows exactly the value it holds', () => {
    expect(formatSliderValue(1.14, 2)).toBe('1.14');
    expect(formatSliderValue(1, 2)).toBe('1.00');
    // A value finer than the grid (typed by hand) is shown in full, never rounded.
    expect(formatSliderValue(1.137, 2)).toBe('1.137');
    expect(formatSliderValue(1230, -1)).toBe('1230');
    expect(formatSliderValue(0.333, 1)).toBe('0.333');
  });
});
