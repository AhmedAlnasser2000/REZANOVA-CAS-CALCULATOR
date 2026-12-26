// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ComplexValue } from '../../numeric/complex';

// The six inverse functions by the formulas of W. Kahan, "Branch cuts for complex elementary functions, or much ado
// about nothing's sign bit" (1987), procedures CASIN, CACOS, CACOSH and CATANH. The textbook forms (-i ln(iz + √(1 - z²))
// and the like) subtract two nearly equal numbers when |z| is large or small, and lose every digit from |z| of about 1e8.
//
// On a branch cut the value is the one the principal expressions give when zero has no sign (his section 5): each cut
// belongs to the side reached by going counter-clockwise round its branch point. `onCut` chooses that side, so a zero
// that rounding left as −0 changes nothing.

const HUGE = 1e150;

/** √(re + i·im) that keeps the sign of a zero imaginary part and rounds nothing to zero. */
function root(re: number, im: number): ComplexValue {
  const half = Math.sqrt((Math.hypot(re, im) + Math.abs(re)) / 2);
  if (half === 0) return { re: 0, im };
  return re >= 0 ? { re: half, im: im / (2 * half) } : { re: Math.abs(im) / (2 * half), im: im < 0 || Object.is(im, -0) ? -half : half };
}

/** The imaginary part of z, with the sign of zero that puts a point of the cuts |x| > 1 on the side they belong to. */
const onCut = ({ re, im }: ComplexValue) => (im === 0 ? (re > 0 ? -0 : 0) : im);

export function complexArcsin(z: ComplexValue): ComplexValue {
  const y = onCut(z);
  const minus = root(1 - z.re, -y); const plus = root(1 + z.re, y);
  return {
    re: Math.atan2(z.re, minus.re * plus.re - minus.im * plus.im),
    im: Math.asinh(minus.re * plus.im - minus.im * plus.re),
  };
}

export function complexArccos(z: ComplexValue): ComplexValue {
  const y = onCut(z);
  const minus = root(1 - z.re, -y); const plus = root(1 + z.re, y);
  return {
    re: 2 * Math.atan2(minus.re, plus.re),
    im: Math.asinh(plus.re * minus.im - plus.im * minus.re),
  };
}

export function complexArcosh(z: ComplexValue): ComplexValue {
  const y = z.im + 0;
  const minus = root(z.re - 1, y); const plus = root(z.re + 1, y);
  return {
    re: Math.asinh(minus.re * plus.re + minus.im * plus.im),
    im: 2 * Math.atan2(minus.im, plus.re),
  };
}

/** Null at the poles ±1. */
export function complexArtanh(z: ComplexValue): ComplexValue | null {
  const x = Math.abs(z.re); const y = onCut(z);
  if (x === 1 && y === 0) return null;
  const quarterTurn = y < 0 || Object.is(y, -0) ? -Math.PI / 2 : Math.PI / 2;
  if (x > HUGE || Math.abs(y) > HUGE) {
    // 1/z, whose squares would overflow.
    const size = Math.hypot(x, y);
    return { re: (z.re / size) / size, im: quarterTurn };
  }
  const size = Math.log1p((4 * x) / ((1 - x) * (1 - x) + y * y)) / 4;
  return { re: z.re < 0 ? -size : size, im: Math.atan2(2 * y, (1 - x) * (1 + x) - y * y) / 2 };
}

/** arsinh z = arcsin(iz)/i. */
export function complexArsinh(z: ComplexValue): ComplexValue {
  const value = complexArcsin({ re: -z.im, im: z.re });
  return { re: value.im, im: -value.re };
}

/** arctan z = artanh(iz)/i; null at the poles ±i. */
export function complexArctan(z: ComplexValue): ComplexValue | null {
  const value = complexArtanh({ re: -z.im, im: z.re });
  return value && { re: value.im, im: -value.re };
}
