// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {Polynomial, PolynomialRing} from './polynomial';
import {arithmeticRequest as request, type ArithmeticContinuation} from './owned-arithmetic-frames';

type P = Polynomial<unknown>;
type R = PolynomialRing<unknown>;
export function* polynomialAddFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<P> {
  r.assert(ctx, a); r.assert(ctx, b); const n = Math.max(a.coefficients.length, b.coefficients.length); ctx.allocate(n);
  const zero = r.domain.fromInteger(ctx, 0n), out: unknown[] = [];
  for (let i = 0; i < n; i++) out.push(yield request(r.domain, 'add', a.coefficients[i] ?? zero, b.coefficients[i] ?? zero));
  return r.make(ctx, out);
}
export function* polynomialNegateFrames(ctx: ExecutionContext, r: R, a: P): ArithmeticContinuation<P> {
  r.assert(ctx, a); ctx.allocate(a.coefficients.length); const out: unknown[] = [];
  for (const c of a.coefficients) out.push(yield request(r.domain, 'negate', c));
  return r.make(ctx, out);
}
export function* polynomialSubtractFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<P> {
  return yield* polynomialAddFrames(ctx, r, a, yield* polynomialNegateFrames(ctx, r, b));
}
export function* polynomialScaleFrames(ctx: ExecutionContext, r: R, a: P, c: unknown): ArithmeticContinuation<P> {
  r.assert(ctx, a); r.domain.assert(ctx, c); ctx.allocate(a.coefficients.length); const out: unknown[] = [];
  for (const v of a.coefficients) out.push(yield request(r.domain, 'multiply', v, c));
  return r.make(ctx, out);
}
export function* polynomialMultiplyFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<P> {
  r.assert(ctx, a); r.assert(ctx, b); if (!a.coefficients.length || !b.coefficients.length) return r.zero(ctx);
  const n = a.coefficients.length + b.coefficients.length - 1; ctx.degree(n - 1); ctx.allocate(n);
  const out = Array<unknown>(n).fill(r.domain.fromInteger(ctx, 0n));
  for (let i = 0; i < a.coefficients.length; i++) for (let j = 0; j < b.coefficients.length; j++) {
    ctx.tick(); const product = yield request(r.domain, 'multiply', a.coefficients[i], b.coefficients[j]);
    out[i + j] = yield request(r.domain, 'add', out[i + j], product);
  }
  return r.make(ctx, out);
}
export function* polynomialDivideFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<{quotient: P; remainder: P}> {
  r.assert(ctx, a); r.assert(ctx, b); demand(b.coefficients.length > 0, 'division-by-zero', 'polynomial divisor');
  const n = Math.max(0, a.coefficients.length - b.coefficients.length + 1); ctx.allocate(n + a.coefficients.length);
  const quotient = Array<unknown>(n).fill(r.domain.fromInteger(ctx, 0n)), rest = [...a.coefficients];
  const inverse = yield request(r.domain, 'inverse', r.leading(ctx, b));
  while (rest.length >= b.coefficients.length) {
    ctx.tick(); const offset = rest.length - b.coefficients.length, c = yield request(r.domain, 'multiply', rest[rest.length - 1], inverse);
    quotient[offset] = c;
    for (let j = 0; j < b.coefficients.length; j++) {
      const product = yield request(r.domain, 'multiply', c, b.coefficients[j]), negative = yield request(r.domain, 'negate', product);
      rest[offset + j] = yield request(r.domain, 'add', rest[offset + j], negative);
    }
    while (rest.length && r.domain.isZero(ctx, rest[rest.length - 1])) {ctx.tick(); rest.pop();}
  }
  return {quotient: r.make(ctx, quotient), remainder: r.make(ctx, rest)};
}
export function* polynomialExactDivideFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<P> {
  const result = yield* polynomialDivideFrames(ctx, r, a, b);
  demand(r.isZero(ctx, result.remainder), 'nonexact-division', 'polynomial quotient'); return result.quotient;
}
export function* polynomialGcdFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<P> {
  let left = a, right = b;
  while (!r.isZero(ctx, right)) {ctx.tick(); const next = yield* polynomialDivideFrames(ctx, r, left, right); left = right; right = next.remainder;}
  return r.isZero(ctx, left) ? left : yield* polynomialScaleFrames(ctx, r, left, yield request(r.domain, 'inverse', r.leading(ctx, left)));
}
export function* polynomialBezoutFrames(ctx: ExecutionContext, r: R, a: P, b: P): ArithmeticContinuation<{gcd: P; s: P; t: P}> {
  let old = a, next = b, s = r.one(ctx), ns = r.zero(ctx), t = r.zero(ctx), nt = r.one(ctx);
  while (!r.isZero(ctx, next)) {
    ctx.tick(); const division = yield* polynomialDivideFrames(ctx, r, old, next);
    const ss = yield* polynomialSubtractFrames(ctx, r, s, yield* polynomialMultiplyFrames(ctx, r, division.quotient, ns));
    const tt = yield* polynomialSubtractFrames(ctx, r, t, yield* polynomialMultiplyFrames(ctx, r, division.quotient, nt));
    old = next; next = division.remainder; s = ns; ns = ss; t = nt; nt = tt;
  }
  if (!r.isZero(ctx, old)) {
    const inverse = yield request(r.domain, 'inverse', r.leading(ctx, old));
    old = yield* polynomialScaleFrames(ctx, r, old, inverse); s = yield* polynomialScaleFrames(ctx, r, s, inverse); t = yield* polynomialScaleFrames(ctx, r, t, inverse);
  }
  const reconstruction = yield* polynomialAddFrames(ctx, r, yield* polynomialMultiplyFrames(ctx, r, a, s), yield* polynomialMultiplyFrames(ctx, r, b, t));
  demand(r.equal(ctx, reconstruction, old), 'verification-failed', 'arithmetic Bezout identity');
  return {gcd: old, s, t};
}
