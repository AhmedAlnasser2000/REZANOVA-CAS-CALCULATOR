// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { rationalField as Q } from './field';
import { rational, integerGcd, type Rational } from './rational';
import type { Polynomial, PolynomialRing } from './polynomial';
import type { FactorCoefficientDomain } from './factorization-domain';
import { MultivariateRing, type MultivariatePolynomial as P } from './multivariate-polynomial';
import { multivariateContent, verifyMultivariateContent, type MultivariateContent } from './multivariate-gcd';

export interface FactorFlatFraction { readonly numerator: P<Rational>; readonly denominator: P<Rational> }
export interface FactorConversion {
  readonly coefficients: readonly FactorFlatFraction[];
  readonly denominator: P<Rational>;
  readonly quotients: readonly P<Rational>[];
  readonly cleared: P<Rational>;
  readonly content: MultivariateContent<Rational>;
  readonly integerScale: Rational;
  readonly working: P<Rational>;
}
function flatPolynomial<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, ring: MultivariateRing<Rational>, values: readonly E[], convert = (v: E) => flattenFactorCoefficient(ctx, domain, ring.lower!, v)): FactorFlatFraction {
  const lower = ring.lower!; ctx.allocate(values.length);
  const cs = values.map(convert);
  let denominator = lower.one(ctx); for (const c of cs) denominator = lower.multiply(ctx, denominator, c.denominator);
  let numerator = ring.zero(ctx);
  for (let i = 0; i < cs.length; i++) numerator = ring.add(ctx, numerator,
    ring.lift(ctx, lower.multiply(ctx, cs[i].numerator, lower.exactDivide(ctx, denominator, cs[i].denominator)), i));
  return Object.freeze({numerator, denominator: ring.lift(ctx, denominator)});
}
export function flattenFactorPolynomial<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, ring: MultivariateRing<Rational>, input: Polynomial<E>): FactorFlatFraction {
  input.ring.assert(ctx, input); return flatPolynomial(ctx, domain, ring, input.coefficients);
}
export function flattenFactorCoefficient<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, ring: MultivariateRing<Rational>, value: E): FactorFlatFraction {
  domain.field.assert(ctx, value); demand(ring.arity === domain.height, 'domain-mismatch', 'factor flatten coordinates');
  type Frame = {domain: FactorCoefficientDomain<unknown>; ring: MultivariateRing<Rational>; value: unknown; complete: boolean};
  ctx.allocate(5); const pending: Frame[] = [{domain: domain as FactorCoefficientDomain<unknown>, ring, value, complete: false}], results = new Map<object, Map<unknown, FactorFlatFraction>>();
  const get = (d: FactorCoefficientDomain<unknown>, v: unknown) => results.get(d)?.get(v);
  const retain = (d: FactorCoefficientDomain<unknown>, v: unknown, result: FactorFlatFraction) => {
    let cache = results.get(d); if (!cache) {ctx.allocate(2); cache = new Map(); results.set(d, cache);} ctx.allocate(2); cache.set(v, result);
  };
  while (pending.length) {
    ctx.tick(); const frame = pending.pop()!, d = frame.domain, r = frame.ring; if (get(d, frame.value)) continue;
    d.field.assert(ctx, frame.value); demand(r.arity === d.height, 'domain-mismatch', 'factor flatten coordinates');
    if (!d.fraction) {ctx.allocate(2); retain(d, frame.value, Object.freeze({numerator: r.constant(ctx, d.rational(ctx, frame.value)), denominator: r.one(ctx)})); continue;}
    const f = d.fraction.read(ctx, frame.value);
    if (!f.numerator.coefficients.length) {ctx.allocate(2); retain(d, frame.value, Object.freeze({numerator: r.zero(ctx), denominator: r.one(ctx)})); continue;}
    if (!frame.complete) {
      ctx.allocate(5); pending.push({...frame, complete: true});
      for (const p of [f.denominator, f.numerator]) for (const c of p.coefficients) {
        ctx.allocate(5); pending.push({domain: d.child!, ring: r.lower!, value: c, complete: false});
      }
      continue;
    }
    const convert = (v: unknown) => get(d.child!, v)!, n = flatPolynomial(ctx, d.child!, r, f.numerator.coefficients, convert),
      denominator = flatPolynomial(ctx, d.child!, r, f.denominator.coefficients, convert); ctx.allocate(2);
    retain(d, frame.value, Object.freeze({numerator: r.multiply(ctx, n.numerator, denominator.denominator), denominator: r.multiply(ctx, n.denominator, denominator.numerator)}));
  }
  return get(domain as FactorCoefficientDomain<unknown>, value)!;
}
export function unflattenFactorCoefficient<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, ring: MultivariateRing<Rational>, value: P<Rational>): E {
  ring.assert(ctx, value); demand(ring.arity === domain.height, 'domain-mismatch', 'factor inverse coordinates');
  type Frame = {domain: FactorCoefficientDomain<unknown>; ring: MultivariateRing<Rational>; value: P<Rational>; coefficients: readonly P<Rational>[]; next: number; converted: unknown[]};
  ctx.allocate(2); const pending: Frame[] = [];
  const enter = (d: FactorCoefficientDomain<unknown>, r: MultivariateRing<Rational>, v: P<Rational>): unknown => {
    ctx.tick(); r.assert(ctx, v); demand(r.arity === d.height, 'domain-mismatch', 'factor inverse coordinates');
    if (!d.fraction) return d.fromRational(ctx, v.terms.length ? v.terms[0].coefficient : rational(ctx, 0n));
    const coefficients = r.coefficients(ctx, v); ctx.allocate(coefficients.length + 7); pending.push({domain: d, ring: r, value: v, coefficients, next: 0, converted: []});
    return undefined;
  };
  let result = enter(domain as FactorCoefficientDomain<unknown>, ring, value);
  while (pending.length) {
    ctx.tick(); const frame = pending[pending.length - 1]; if (result !== undefined) frame.converted.push(result);
    if (frame.next < frame.coefficients.length) {result = enter(frame.domain.child!, frame.ring.lower!, frame.coefficients[frame.next++]); continue;}
    const f = frame.domain.fraction!; result = f.make(ctx, f.ring.make(ctx, frame.converted), f.ring.one(ctx)); pending.pop();
  }
  return result as E;
}
export function nativeFactorPolynomial<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, ring: PolynomialRing<E>, working: P<Rational>): Polynomial<E> {
  const cs = working.ring.coefficients(ctx, working); ctx.allocate(cs.length);
  return ring.make(ctx, cs.map(c => unflattenFactorCoefficient(ctx, domain, working.ring.lower!, c)));
}
export function integralSparse(ctx: ExecutionContext, ring: MultivariateRing<Rational>, p: P<Rational>): {scale: Rational; polynomial: P<Rational>} {
  ring.assert(ctx, p); demand(p.terms.length > 0, 'verification-failed', 'zero integer conversion');
  let denominator = 1n, content = 0n;
  for (const t of p.terms) denominator = ctx.multiply(ctx.quotient(denominator, integerGcd(ctx, denominator, t.coefficient.denominator)), t.coefficient.denominator);
  for (const t of p.terms) content = integerGcd(ctx, content, ctx.multiply(t.coefficient.numerator, ctx.quotient(denominator, t.coefficient.denominator)));
  if (p.terms[0].coefficient.numerator < 0n) content = -content;
  const scale = rational(ctx, denominator, content); return {scale, polynomial: ring.scale(ctx, p, scale)};
}
export function verifyIntegralSparse(ctx: ExecutionContext, p: P<Rational>): void {
  p.ring.assert(ctx, p); demand(p.terms.length > 0 && p.terms[0].coefficient.numerator > 0n, 'verification-failed', 'integer working orientation');
  let content = 0n;
  for (const t of p.terms) { demand(t.coefficient.denominator === 1n, 'verification-failed', 'noninteger working coefficient'); content = integerGcd(ctx, content, t.coefficient.numerator); }
  demand(content === 1n, 'verification-failed', 'integer working content');
}
export function convertFactorPolynomial<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, native: PolynomialRing<E>, input: Polynomial<E>, ring: MultivariateRing<Rational>): FactorConversion {
  const lower = ring.lower!; ctx.allocate(input.coefficients.length * 2);
  const coefficients = Object.freeze(input.coefficients.map(c => flattenFactorCoefficient(ctx, domain, lower, c)));
  let denominator = lower.one(ctx); for (const c of coefficients) denominator = lower.multiply(ctx, denominator, c.denominator);
  const quotients = Object.freeze(coefficients.map(c => lower.exactDivide(ctx, denominator, c.denominator)));
  let cleared = ring.zero(ctx);
  for (let i = 0; i < coefficients.length; i++) cleared = ring.add(ctx, cleared, ring.lift(ctx, lower.multiply(ctx, coefficients[i].numerator, quotients[i]), i));
  const content = multivariateContent(ctx, ring, cleared), integer = integralSparse(ctx, ring, content.primitive);
  const result = Object.freeze({coefficients, denominator, quotients, cleared, content, integerScale: integer.scale, working: integer.polynomial});
  verifyFactorConversion(ctx, domain, native, input, ring, result); return result;
}
export function verifyFactorConversion<E>(ctx: ExecutionContext, domain: FactorCoefficientDomain<E>, native: PolynomialRing<E>, input: Polynomial<E>, ring: MultivariateRing<Rational>, proof: FactorConversion): void {
  native.assert(ctx, input); demand(ring.arity === domain.height + 1, 'domain-mismatch', 'factor conversion coordinates');
  const lower = ring.lower!;
  demand(Array.isArray(proof.coefficients) && proof.coefficients.length === input.coefficients.length
    && Array.isArray(proof.quotients) && proof.quotients.length === proof.coefficients.length, 'verification-failed', 'factor conversion coverage');
  demand(!lower.isZero(ctx, proof.denominator), 'verification-failed', 'factor clearing denominator');
  let cleared = ring.zero(ctx);
  for (let i = 0; i < proof.coefficients.length; i++) {
    const c = proof.coefficients[i]; demand(!lower.isZero(ctx, c.denominator), 'verification-failed', 'factor coefficient denominator');
    const expected = flattenFactorCoefficient(ctx, domain, lower, input.coefficients[i]);
    demand(lower.equal(ctx, lower.multiply(ctx, c.numerator, expected.denominator), lower.multiply(ctx, expected.numerator, c.denominator)), 'verification-failed', 'factor coefficient conversion');
    demand(lower.equal(ctx, lower.multiply(ctx, c.denominator, proof.quotients[i]), proof.denominator), 'verification-failed', 'factor common denominator quotient');
    cleared = ring.add(ctx, cleared, ring.lift(ctx, lower.multiply(ctx, c.numerator, proof.quotients[i]), i));
  }
  demand(ring.equal(ctx, cleared, proof.cleared), 'verification-failed', 'factor cleared reconstruction');
  verifyMultivariateContent(ctx, ring, cleared, proof.content); Q.assert(ctx, proof.integerScale);
  demand(!Q.isZero(ctx, proof.integerScale) && ring.equal(ctx, proof.working, ring.scale(ctx, proof.content.primitive, proof.integerScale)), 'verification-failed', 'factor integer scalar identity');
  verifyIntegralSparse(ctx, proof.working);
  // The coefficient identities and checked content/scalar reconstruction give
  // the exact inverse conversion, without rebuilding deep native arithmetic.
}
