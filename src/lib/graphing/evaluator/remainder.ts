// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Graphing's mod and round (GRAPH-MODROUND1, user decisions 2026-12-05).
// mod is the floored remainder a − b·⌊a/b⌋, which takes the sign of b, as in
// Desmos and Graphest; round takes halves to the even whole number, the IEEE
// 754 default. JavaScript's own % (the sign of a) and Math.round (halves
// upward) are different functions.

/** a − b·⌊a/b⌋ for b ≠ 0, rounded to the nearest double. */
export function flooredRemainder(a: number, b: number) {
  // a % b is exact and has the sign of a; one step of b moves it to the side of b.
  const remainder = a % b;
  return remainder !== 0 && (remainder < 0) !== (b < 0) ? remainder + b : remainder;
}

/** The nearest whole number, with halves going to the even one. */
export function roundHalfEven(x: number) {
  const up = Math.round(x);
  return up - x === 0.5 && up % 2 !== 0 ? up - 1 : up;
}

/**
 * ⌊x / y⌋, exactly, for quotients below 2^52 in size; NaN otherwise.
 * A quotient that is not whole can still round to a whole number (0.5/0.1 is just below 5 and rounds to 5). Below
 * 2^52 it is then within a quarter of that number, so the exact remainder x % y says on which side it lies.
 */
export function floorQuotient(x: number, y: number) {
  const quotient = x / y;
  if (!(Math.abs(quotient) < 2 ** 52)) return Number.NaN;
  if (!Number.isInteger(quotient)) return Math.floor(quotient);
  const remainder = x % y;
  if (remainder === 0) return quotient;
  // The true quotient is its whole part toward zero plus remainder/y; the rounded one is whichever whole number is near.
  const nearWholePartTowardZero = Math.abs(remainder) / Math.abs(y) < 0.5;
  if ((x > 0) === (y > 0)) return nearWholePartTowardZero ? quotient : quotient - 1;
  return nearWholePartTowardZero ? quotient - 1 : quotient;
}
