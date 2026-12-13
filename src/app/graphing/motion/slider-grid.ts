// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The values a slider can hold. A slider without a typed step moves on the finest decimal grid that is
// no coarser than one pixel of its track, so its readout is exactly its value; a typed step replaces the grid.

export type SliderGrid = {
  minimum: number;
  maximum: number;
  /** Decimal places of the grid; negative for tens, hundreds and so on. */
  digits: number;
  /** A typed step, counted from the minimum. */
  step?: number;
};

const MAX_DIGITS = 15;
const MIN_DIGITS = -300;

const unitOf = (digits: number) => Number(`1e${-digits}`);

/** Decimal places of the finest grid 10^-d that is no coarser than one pixel of a track `trackPixels` wide. */
export function sliderGridDigits(minimum: number, maximum: number, trackPixels: number) {
  const perPixel = (maximum - minimum) / trackPixels;
  if (!(perPixel > 0) || !Number.isFinite(perPixel)) return 0;
  let digits = Math.ceil(-Math.log10(perPixel)) || 0;
  // The logarithm is rounded; settle the boundary with exact comparisons.
  while (unitOf(digits) > perPixel) digits += 1;
  while (unitOf(digits - 1) <= perPixel) digits -= 1;
  return Math.min(MAX_DIGITS, Math.max(MIN_DIGITS, digits));
}

/** The decimal places of a number as it is written (0.125 has three). */
export function decimalPlaces(value: number) {
  const [mantissa, exponent = '0'] = String(Math.abs(value)).split('e');
  return Math.max(0, (mantissa!.split('.')[1]?.length ?? 0) - Number(exponent));
}

/** The nearest grid value, as the same number that typing its decimal gives. */
function toDecimalGrid(value: number, digits: number) {
  const snapped = digits >= 0
    ? Number(value.toFixed(Math.min(digits, 100)))
    : Math.round(value / unitOf(digits)) * unitOf(digits);
  return snapped === 0 ? 0 : snapped;
}

/** The value a slider holds for a raw position: on its step or its grid, and never outside its range. */
export function snapSliderValue(raw: number, grid: SliderGrid) {
  const { minimum, maximum } = grid;
  let value: number;
  if (grid.step !== undefined && grid.step > 0) {
    const digits = Math.min(100, Math.max(decimalPlaces(grid.step), decimalPlaces(minimum)));
    const at = (index: number) => toDecimalGrid(minimum + index * grid.step!, digits);
    let last = Math.floor((maximum - minimum) / grid.step);
    if (at(last + 1) <= maximum) last += 1;
    while (last > 0 && at(last) > maximum) last -= 1;
    value = at(Math.min(last, Math.max(0, Math.round((raw - minimum) / grid.step))));
  } else {
    value = toDecimalGrid(raw, grid.digits);
  }
  return Math.min(maximum, Math.max(minimum, value));
}

/** The readout: the grid's digits when the value lies on the grid, otherwise the value in full. */
export function formatSliderValue(value: number, digits: number) {
  if (digits < 0) return String(value);
  const fixed = value.toFixed(Math.min(digits, 100));
  return Number(fixed) === value ? fixed : String(value);
}
