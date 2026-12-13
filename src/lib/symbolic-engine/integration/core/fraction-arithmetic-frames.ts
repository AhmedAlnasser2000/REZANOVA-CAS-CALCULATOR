// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {Polynomial, PolynomialRing} from './polynomial';
import type {RationalFunction, RationalFunctionField} from './rational-function';
import {arithmeticRequest as request, type ArithmeticContinuation, type ArithmeticRequest} from './owned-arithmetic-frames';
import {polynomialAddFrames as add, polynomialMultiplyFrames as multiply, polynomialNegateFrames as negate,
  polynomialScaleFrames as scale, polynomialExactDivideFrames as divide, polynomialGcdFrames as gcd, polynomialBezoutFrames as bezout} from './polynomial-arithmetic-frames';

type P = Polynomial<unknown>;
type R = PolynomialRing<unknown>;
type F = RationalFunction<unknown>;
type Parts = {numerator: P; denominator: P};
function monomial(ctx: ExecutionContext, r: R, p: P): boolean {
  if (!p.coefficients.length) return false;
  for (let i = 0; i < p.coefficients.length - 1; i++) {ctx.tick(); if (!r.domain.isZero(ctx, p.coefficients[i])) return false;}
  return true;
}
function order(ctx: ExecutionContext, r: R, p: P, limit: number): number {
  let result = 0; while (result < limit && result < p.coefficients.length && r.domain.isZero(ctx, p.coefficients[result])) {ctx.tick(); result++;} return result;
}
function shift(ctx: ExecutionContext, r: R, p: P, power: number): P {
  if (!p.coefficients.length || !power) return p;
  const size = p.coefficients.length + power; ctx.degree(size - 1); ctx.allocate(size);
  return r.make(ctx, [...Array<unknown>(power).fill(r.domain.fromInteger(ctx, 0n)), ...p.coefficients]);
}
function remove(ctx: ExecutionContext, r: R, p: P, power: number): P {
  if (!power) return p; ctx.allocate(p.coefficients.length - power); const out = r.make(ctx, p.coefficients.slice(power));
  demand(r.equal(ctx, shift(ctx, r, out, power), p), 'verification-failed', 'monomial cancellation'); return out;
}
function* normalize(ctx: ExecutionContext, r: R, numerator: P, denominator: P): ArithmeticContinuation<Parts> {
  r.assert(ctx, numerator); r.assert(ctx, denominator); demand(!r.isZero(ctx, denominator), 'division-by-zero', 'rational function denominator');
  let n: P, d: P, coprime = false, special = false;
  if (r.degree(ctx, denominator) === 0) {
    n = yield* scale(ctx, r, numerator, yield request(r.domain, 'inverse', r.leading(ctx, denominator))); d = r.one(ctx);
  } else if (r.isZero(ctx, numerator)) {n = r.zero(ctx); d = r.one(ctx);}
  else if (monomial(ctx, r, denominator)) {
    special = true; const k = denominator.coefficients.length - 1, cancel = order(ctx, r, numerator, k);
    ctx.allocate(numerator.coefficients.length - cancel + k - cancel + 1);
    n = yield* scale(ctx, r, r.make(ctx, numerator.coefficients.slice(cancel)), yield request(r.domain, 'inverse', r.leading(ctx, denominator)));
    const cs = Array<unknown>(k - cancel).fill(r.domain.fromInteger(ctx, 0n)); cs.push(r.domain.fromInteger(ctx, 1n)); d = r.make(ctx, cs);
  } else {
    const proof = yield* bezout(ctx, r, numerator, denominator), nn = yield* divide(ctx, r, numerator, proof.gcd), dd = yield* divide(ctx, r, denominator, proof.gcd);
    const inverse = yield request(r.domain, 'inverse', r.leading(ctx, dd)); n = yield* scale(ctx, r, nn, inverse); d = yield* scale(ctx, r, dd, inverse);
    coprime = !r.domain.isZero(ctx, inverse) && r.equal(ctx,
      yield* add(ctx, r, yield* multiply(ctx, r, proof.s, n), yield* multiply(ctx, r, proof.t, d)), r.constant(ctx, inverse));
  }
  demand(r.domain.equal(ctx, r.leading(ctx, d), r.domain.fromInteger(ctx, 1n)), 'verification-failed', 'fraction denominator not monic');
  demand(r.degree(ctx, d) === 0 || (special ? monomial(ctx, r, d) && !r.domain.isZero(ctx, n.coefficients[0]) : coprime), 'verification-failed', 'fraction not coprime');
  demand(r.equal(ctx, yield* multiply(ctx, r, n, denominator), yield* multiply(ctx, r, numerator, d)), 'verification-failed', 'fraction normalization changed value');
  return {numerator: n, denominator: d};
}

/** Native polynomial/fraction control frames. Coefficient operations suspend
 * into the parent task stack; local polynomial degrees retain their checks. */
export function* fractionArithmeticFrames(ctx: ExecutionContext, field: RationalFunctionField<unknown>, task: ArithmeticRequest,
  bind: (parts: Parts) => F): ArithmeticContinuation<F> {
  const r = field.ring;
  if (task.kind === 'make-fraction') return bind(yield* normalize(ctx, r, task.a as P, task.b as P));
  const a = task.a as F; field.assert(ctx, a);
  if (task.kind === 'negate') return bind(yield* normalize(ctx, r, yield* negate(ctx, r, a.numerator), a.denominator));
  if (task.kind === 'inverse') {
    if (r.equal(ctx, a.numerator, a.denominator)) return a;
    return bind(yield* normalize(ctx, r, a.denominator, a.numerator));
  }
  const b = task.b as F; field.assert(ctx, b);
  if (task.kind === 'add') {
    if (r.isZero(ctx, a.numerator)) return b; if (r.isZero(ctx, b.numerator)) return a;
    if (r.equal(ctx, a.denominator, b.denominator)) return bind(yield* normalize(ctx, r, yield* add(ctx, r, a.numerator, b.numerator), a.denominator));
    if (monomial(ctx, r, a.denominator) && monomial(ctx, r, b.denominator)) {
      const ak = a.denominator.coefficients.length - 1, bk = b.denominator.coefficients.length - 1, k = Math.max(ak, bk);
      return bind(yield* normalize(ctx, r, yield* add(ctx, r, shift(ctx, r, a.numerator, k - ak), shift(ctx, r, b.numerator, k - bk)), ak >= bk ? a.denominator : b.denominator));
    }
    const g = yield* gcd(ctx, r, a.denominator, b.denominator), ad = yield* divide(ctx, r, a.denominator, g), bd = yield* divide(ctx, r, b.denominator, g);
    return bind(yield* normalize(ctx, r, yield* add(ctx, r, yield* multiply(ctx, r, a.numerator, bd), yield* multiply(ctx, r, b.numerator, ad)), yield* multiply(ctx, r, ad, b.denominator)));
  }
  demand(task.kind === 'multiply', 'invalid-input', 'fraction arithmetic request');
  if (r.isZero(ctx, a.numerator)) return a; if (r.isZero(ctx, b.numerator)) return b;
  if (r.equal(ctx, a.numerator, a.denominator)) return b; if (r.equal(ctx, b.numerator, b.denominator)) return a;
  if (monomial(ctx, r, a.denominator) && monomial(ctx, r, b.denominator)) {
    const ak = a.denominator.coefficients.length - 1, bk = b.denominator.coefficients.length - 1,
      ac = order(ctx, r, a.numerator, bk), bc = order(ctx, r, b.numerator, ak);
    const an = remove(ctx, r, a.numerator, ac), bn = remove(ctx, r, b.numerator, bc), d = shift(ctx, r, remove(ctx, r, a.denominator, bc), bk - ac);
    return bind(yield* normalize(ctx, r, yield* multiply(ctx, r, an, bn), d));
  }
  const g = yield* gcd(ctx, r, a.numerator, b.denominator), h = yield* gcd(ctx, r, b.numerator, a.denominator);
  return bind(yield* normalize(ctx, r,
    yield* multiply(ctx, r, yield* divide(ctx, r, a.numerator, g), yield* divide(ctx, r, b.numerator, h)),
    yield* multiply(ctx, r, yield* divide(ctx, r, a.denominator, h), yield* divide(ctx, r, b.denominator, g))));
}
