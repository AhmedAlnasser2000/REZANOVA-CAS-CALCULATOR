// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Honest readouts: a number shows only the significant digits its error bound
// supports, never more than the usual six.

const MAX_SIGNIFICANT = 6;

/** Significant digits that `errorBound` leaves reliable in `value`, between 1 and `maximum`. */
export function ptxSignificantDigits(value: number, errorBound: number, maximum = MAX_SIGNIFICANT) {
  if (!(errorBound > 0) || !Number.isFinite(errorBound) || value === 0) return maximum;
  const reliable = Math.floor(Math.log10(Math.abs(value))) - Math.floor(Math.log10(errorBound));
  return Math.max(1, Math.min(maximum, reliable));
}

/** A coordinate as text: "0" inside its error bound, otherwise the reliable digits. */
export function ptxNumber(value: number, errorBound = 0, maximum = MAX_SIGNIFICANT) {
  if (!Number.isFinite(value)) return 'undefined';
  if (Math.abs(value) < Math.max(1e-10, errorBound)) return '0';
  return String(Number(value.toPrecision(ptxSignificantDigits(value, errorBound, maximum))));
}
