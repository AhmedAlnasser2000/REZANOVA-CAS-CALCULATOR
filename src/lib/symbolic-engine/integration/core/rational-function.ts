// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { requireField, type ExactField } from './field';
import type { Polynomial, PolynomialRing } from './polynomial';
import { exactDivide, extendedGcd, polynomialGcd } from './polynomial-division';
import { fractionCoefficient, isRationalCoefficient, registerFractionCoefficient } from './fraction-coefficient';
import {checkedLinearPowerGcd} from './polynomial-linear-power';
import {numberFieldPolynomialGcd} from './number-field-polynomial-gcd';
import {OwnedValidation} from './owned-validation';
import {arithmeticRequest, hasOwnedArithmetic, registerOwnedArithmetic, runOwnedArithmetic} from './owned-arithmetic-frames';
import {fractionArithmeticFrames} from './fraction-arithmetic-frames';
import {isAlgebraicField} from './algebraic-field';

export interface RationalFunction<E> {
  readonly field: RationalFunctionField<E>;
  readonly numerator: Polynomial<E>;
  readonly denominator: Polynomial<E>;
}
const owners = new WeakSet<object>();
/** Native ownership is separate from the narrower rational-tower conversion bridge. */
export function assertRationalFunctionFieldOwner(ctx: ExecutionContext, owner: unknown): asserts owner is RationalFunctionField<unknown> {
  ctx.tick(); demand(owner instanceof RationalFunctionField && owners.has(owner), 'domain-mismatch', 'rational function field owner');
}

export class RationalFunctionField<E> implements ExactField<RationalFunction<E>> {
  readonly capability = 'field' as const;
  readonly identity = Symbol('fraction-field');
  readonly characteristic = 0 as const;
  readonly ring: PolynomialRing<E>;
  #values = new WeakSet<object>();
  #validation = new OwnedValidation();
  #coefficientUnits = new WeakMap<object, {zero?: RationalFunction<E>; one?: RationalFunction<E>}>();
  constructor(ring: PolynomialRing<E>) {
    requireField(ring.domain); this.ring = ring;
    owners.add(this);
    registerFractionCoefficient(this, { ring,
      read: (ctx, value) => { this.assert(ctx, value); return value; },
      make: (ctx, n, d) => this.make(ctx, n, d) });
    const parentFraction = fractionCoefficient(ring.domain);
    // Preserve the checked fraction-free PRS over the explicit rational
    // function base. Its local polynomial recursion ends in registered Q,
    // independently of any enclosing tower. Higher coefficient constructions
    // suspend into frames; this is a coefficient-domain assertion, not a
    // construction-height threshold or an alternative after exhaustion.
    const rationalBase = parentFraction !== undefined && isRationalCoefficient(parentFraction.ring.domain);
    if ((parentFraction && !rationalBase) || hasOwnedArithmetic(ring.domain)) {
      registerOwnedArithmetic(this, (ctx, task) => fractionArithmeticFrames(ctx, this as RationalFunctionField<unknown>, task, parts => {
        this.ring.assert(ctx, parts.numerator as Polynomial<E>); this.ring.assert(ctx, parts.denominator as Polynomial<E>);
        ctx.allocate(3); const value = Object.freeze({field: this, numerator: parts.numerator as Polynomial<E>, denominator: parts.denominator as Polynomial<E>});
        this.#values.add(value); return value;
      }));
    }
    Object.freeze(this);
  }
  assert(ctx: ExecutionContext, a: RationalFunction<E>): void {
    if (fractionCoefficient(this)) {
      ctx.tick(); demand(typeof a === 'object' && a !== null && this.#values.has(a), 'domain-mismatch', 'rational function field');
      if (this.#validation.known(ctx, a)) return;
      type Frame = {field: RationalFunctionField<unknown>; value: RationalFunction<unknown>};
      ctx.allocate(6); const pending: Frame[] = [{field: this as RationalFunctionField<unknown>, value: a}], visited: Frame[] = [], seen = new WeakSet<object>();
      while (pending.length) {
        ctx.tick(); const {field, value} = pending.pop()!; field.assertStructure(ctx, value);
        if (seen.has(value) || field.#validation.known(ctx, value)) continue;
        ctx.allocate(2); seen.add(value); visited.push({field, value});
        const domain = field.ring.domain;
        for (const p of [value.numerator, value.denominator]) for (const c of p.coefficients) {
          if (domain instanceof RationalFunctionField && owners.has(domain)) {ctx.allocate(3); pending.push({field: domain, value: c as RationalFunction<unknown>});}
          else (domain as ExactField<unknown>).assert(ctx, c);
        }
      }
      // No failed child can enter any owner's successful table.
      for (const {field, value} of visited) field.#validation.remember(ctx, value);
      return;
    }
    ctx.tick();
    demand(typeof a === 'object' && a !== null && this.#values.has(a), 'domain-mismatch', 'rational function field');
    this.ring.assert(ctx, a.numerator); this.ring.assert(ctx, a.denominator);
  }
  /** Does not establish coefficient authority; the closed owner traversal
   * checks all numerator/denominator coefficients independently. */
  assertStructure(ctx: ExecutionContext, a: RationalFunction<E>): void {
    ctx.tick();
    demand(typeof a === 'object' && a !== null && this.#values.has(a), 'domain-mismatch', 'rational function field');
    this.ring.assertStructure(ctx, a.numerator); this.ring.assertStructure(ctx, a.denominator);
  }
  /** Nonzero polynomial c*t^k. Callers have already checked ring ownership. */
  private monomial(ctx: ExecutionContext, p: Polynomial<E>): boolean {
    if (!p.coefficients.length) return false;
    for (let i = 0; i < p.coefficients.length - 1; i++) {
      ctx.tick(); if (!this.ring.domain.isZero(ctx, p.coefficients[i])) return false;
    }
    return true;
  }
  private shift(ctx: ExecutionContext, p: Polynomial<E>, power: number): Polynomial<E> {
    if (!p.coefficients.length || power === 0) return p;
    const size = p.coefficients.length + power;
    ctx.degree(size - 1); ctx.allocate(size);
    const cs: E[] = Array(power).fill(this.ring.domain.fromInteger(ctx, 0n));
    for (const c of p.coefficients) { ctx.tick(); cs.push(c); }
    return this.ring.make(ctx, cs);
  }
  private order(ctx: ExecutionContext, p: Polynomial<E>, limit: number): number {
    let k = 0;
    while (k < limit && k < p.coefficients.length && this.ring.domain.isZero(ctx, p.coefficients[k])) { ctx.tick(); k++; }
    return k;
  }
  private removePower(ctx: ExecutionContext, p: Polynomial<E>, k: number): Polynomial<E> {
    if (!k) return p;
    ctx.allocate(p.coefficients.length - k);
    const out = this.ring.make(ctx, p.coefficients.slice(k));
    demand(this.ring.equal(ctx, this.shift(ctx, out, k), p), 'verification-failed', 'monomial cancellation');
    return out;
  }
  make(ctx: ExecutionContext, numerator: Polynomial<E>, denominator: Polynomial<E>): RationalFunction<E> {
    const r = this.ring;
    r.assert(ctx, numerator); r.assert(ctx, denominator);
    demand(!r.isZero(ctx, denominator), 'division-by-zero', 'rational function denominator');
    if (hasOwnedArithmetic(this) && r.degree(ctx, denominator) > 0 && !this.monomial(ctx, denominator))
      return runOwnedArithmetic(ctx, {field: this as ExactField<unknown>, kind: 'make-fraction', a: numerator, b: denominator});
    let n: Polynomial<E>, d: Polynomial<E>, monomial = false, coprime = false;
    if (r.degree(ctx, denominator) === 0) {
      // A nonzero constant is a unit: normalization needs no Euclidean algorithm.
      n = r.scale(ctx, numerator, r.domain.inverse(ctx, r.leading(ctx, denominator))); d = r.one(ctx);
    } else if (r.isZero(ctx, numerator)) { n = r.zero(ctx); d = r.one(ctx); }
    else if (this.monomial(ctx, denominator)) {
      monomial = true;
      const k = denominator.coefficients.length - 1;
      const cancel = this.order(ctx, numerator, k);
      // A nonzero numerator has a nonzero final coefficient, so this scan
      // cannot pass its end. Cancellation is checked by the identity below.
      ctx.allocate(numerator.coefficients.length - cancel + k - cancel + 1);
      n = r.scale(ctx, r.make(ctx, numerator.coefficients.slice(cancel)), r.domain.inverse(ctx, r.leading(ctx, denominator)));
      const cs: E[] = Array(k - cancel).fill(r.domain.fromInteger(ctx, 0n));
      cs.push(r.domain.fromInteger(ctx, 1n)); d = r.make(ctx, cs);
    } else {
      const linear=checkedLinearPowerGcd(ctx,r,numerator,denominator)??numberFieldPolynomialGcd(ctx,r,numerator,denominator);
      if(linear!==null){n=exactDivide(ctx,r,numerator,linear);d=exactDivide(ctx,r,denominator,linear);const inverse=r.domain.inverse(ctx,r.leading(ctx,d));n=r.scale(ctx,n,inverse);d=r.scale(ctx,d,inverse);
        const remaining=checkedLinearPowerGcd(ctx,r,n,d)??numberFieldPolynomialGcd(ctx,r,n,d);coprime=r.degree(ctx,d)===0||(remaining!==null&&r.equal(ctx,remaining,r.one(ctx)));
      }else{
      const proof = extendedGcd(ctx, r, numerator, denominator);
      n = exactDivide(ctx, r, numerator, proof.gcd); d = exactDivide(ctx, r, denominator, proof.gcd);
      const inverse = r.domain.inverse(ctx, r.leading(ctx, d));
      n = r.scale(ctx, n, inverse); d = r.scale(ctx, d, inverse);
      // s*N+t*D=g and N=g*n/c, D=g*d/c imply s*n+t*d=c.
      // A checked nonzero constant combination proves coprimality without
      // producing a second Euclidean sequence for the normalized pair.
      coprime = !r.domain.isZero(ctx, inverse) && r.equal(ctx,
        r.add(ctx, r.multiply(ctx, proof.s, n), r.multiply(ctx, proof.t, d)), r.constant(ctx, inverse));
      }
    }
    demand(r.domain.equal(ctx, r.leading(ctx, d), r.domain.fromInteger(ctx, 1n)), 'verification-failed', 'fraction denominator not monic');
    // Monic degree-zero denominator is exactly one, hence coprime to every numerator.
    // For t^k, coprimality is exactly n(0) != 0. Recheck the normalized
    // denominator shape independently of the cancellation scan.
    demand(r.degree(ctx, d) === 0 || (monomial
      ? this.monomial(ctx, d) && !r.domain.isZero(ctx, n.coefficients[0])
      : coprime), 'verification-failed', 'fraction not coprime');
    demand(r.equal(ctx, r.multiply(ctx, n, denominator), r.multiply(ctx, numerator, d)), 'verification-failed', 'fraction normalization changed value');
    ctx.allocate(3);
    const value = Object.freeze({ field: this, numerator: n, denominator: d });
    this.#values.add(value); return value;
  }
  /** Reconstruction-only entry for new explicit normalization evidence. A
   * complete unit combination proves coprimality without running GCD search.
   * Existing make(), arithmetic and version-1 codecs retain their signatures. */
  bindNormalized(ctx: ExecutionContext, numerator: Polynomial<E>, denominator: Polynomial<E>,
    evidence: Readonly<{s: Polynomial<E>; t: Polynomial<E>}>): RationalFunction<E> {
    assertRationalFunctionFieldOwner(ctx, this); const r = this.ring, c = r.domain;
    for (const p of [numerator, denominator, evidence.s, evidence.t]) r.assert(ctx, p);
    demand(!r.isZero(ctx, denominator) && c.equal(ctx, r.leading(ctx, denominator), c.fromInteger(ctx, 1n)), 'verification-failed', 'canonical normalized denominator');
    demand(!r.isZero(ctx, numerator) || r.equal(ctx, denominator, r.one(ctx)), 'verification-failed', 'canonical zero fraction');
    const size = Math.max(1, evidence.s.coefficients.length && numerator.coefficients.length ? evidence.s.coefficients.length + numerator.coefficients.length - 1 : 0,
      evidence.t.coefficients.length && denominator.coefficients.length ? evidence.t.coefficients.length + denominator.coefficients.length - 1 : 0);
    demand(Number.isSafeInteger(size), 'invalid-input', 'normalization identity dimension');
    for (let k = 0; k < size; k++) {
      let value = c.fromInteger(ctx, 0n);
      for (let term = 0; term < 2; term++) {
        ctx.tick(); const left = term === 0 ? numerator : denominator, right = term === 0 ? evidence.s : evidence.t;
        for (let i = Math.max(0, k + 1 - right.coefficients.length); i <= Math.min(k, left.coefficients.length - 1); i++)
          value = c.add(ctx, value, c.multiply(ctx, left.coefficients[i], right.coefficients[k - i]));
      }
      demand(c.equal(ctx, value, c.fromInteger(ctx, k === 0 ? 1n : 0n)), 'verification-failed', 'complete fraction normalization unit identity');
    }
    ctx.allocate(3); const value = Object.freeze({field: this, numerator, denominator}); this.#values.add(value); return value;
  }
  fromInteger(ctx: ExecutionContext, n: bigint): RationalFunction<E> {
    if(!ctx.operationToken)return ctx.operation(()=>this.fromInteger(ctx,n));
    if (!fractionCoefficient(this)) return this.fromCoefficient(ctx, this.ring.domain.fromInteger(ctx, n));
    ctx.allocate(2); const chain: RationalFunctionField<unknown>[] = [];
    let field: RationalFunctionField<unknown> = this as RationalFunctionField<unknown>;
    while (field.ring.domain instanceof RationalFunctionField && owners.has(field.ring.domain)) {
      ctx.tick(); ctx.allocate(1); chain.push(field); field = field.ring.domain;
    }
    let value: unknown = field.fromCoefficient(ctx, field.ring.domain.fromInteger(ctx, n));
    while (chain.length) {ctx.tick(); value = chain.pop()!.fromCoefficient(ctx, value);}
    return value as RationalFunction<E>;
  }
  fromCoefficient(ctx: ExecutionContext, a: E): RationalFunction<E> {
    if(!ctx.operationToken)return ctx.operation(()=>this.fromCoefficient(ctx,a));
    this.ring.domain.assert(ctx, a);
    // Only registered immutable rational towers qualify. The exact owner and
    // fresh operation token bind these two checked native constants.
    const token = ctx.operationToken, eligible = token !== undefined && fractionCoefficient(this) !== undefined;
    let units = eligible ? this.#coefficientUnits.get(token) : undefined;
    if (units?.zero && this.ring.domain.isZero(ctx, a)) { this.assert(ctx, units.zero); return units.zero; }
    if (units?.one && this.ring.domain.equal(ctx, a, units.one.numerator.coefficients[0])) { this.assert(ctx, units.one); return units.one; }
    // The canonical embedding is a/1. There is no GCD or leading-coefficient
    // inversion to discover here; both polynomials check every owned value.
    const numerator = this.ring.constant(ctx, a), denominator = this.ring.one(ctx);
    ctx.allocate(3); const value = Object.freeze({field: this, numerator, denominator}); this.#values.add(value);
    if (eligible) {
      const zero = this.ring.isZero(ctx, value.numerator), one = this.ring.equal(ctx, value.numerator, value.denominator);
      if (zero || one) {
        if (!units) { ctx.allocate(4); units = {}; this.#coefficientUnits.set(token, units); ctx.onOperationEnd(() => this.#coefficientUnits.delete(token)); }
        ctx.allocate(1); if (zero) units.zero = value; else units.one = value;
      }
    }
    return value;
  }
  equal(ctx: ExecutionContext, a: RationalFunction<E>, b: RationalFunction<E>) {
    this.assert(ctx, a); this.assert(ctx, b);
    if (!fractionCoefficient(this)) return this.ring.equal(ctx, a.numerator, b.numerator) && this.ring.equal(ctx, a.denominator, b.denominator);
    type Frame = {field: RationalFunctionField<unknown>; a: RationalFunction<unknown>; b: RationalFunction<unknown>};
    ctx.allocate(6); const pending: Frame[] = [{field: this as RationalFunctionField<unknown>, a, b}], seen = new WeakMap<object, WeakSet<object>>();
    while (pending.length) {
      ctx.tick(); const frame = pending.pop()!; if (frame.a === frame.b) continue;
      let rights = seen.get(frame.a); if (rights?.has(frame.b)) continue;
      if (!rights) {ctx.allocate(2); rights = new WeakSet(); seen.set(frame.a, rights);} ctx.allocate(1); rights.add(frame.b);
      const domain = frame.field.ring.domain;
      for (const key of ['numerator', 'denominator'] as const) {
        const left = frame.a[key].coefficients, right = frame.b[key].coefficients; if (left.length !== right.length) return false;
        for (let i = 0; i < left.length; i++) {
          if (domain instanceof RationalFunctionField && owners.has(domain)) {ctx.allocate(4); pending.push({field: domain, a: left[i] as RationalFunction<unknown>, b: right[i] as RationalFunction<unknown>});}
          else if (!(domain as ExactField<unknown>).equal(ctx, left[i], right[i])) return false;
        }
      }
    }
    return true;
  }
  isZero(ctx: ExecutionContext, a: RationalFunction<E>) { this.assert(ctx, a); return this.ring.isZero(ctx, a.numerator); }
  negate(ctx: ExecutionContext, a: RationalFunction<E>): RationalFunction<E> {
    this.assert(ctx, a); if (hasOwnedArithmetic(this)) return runOwnedArithmetic(ctx, arithmeticRequest(this, 'negate', a));
    return this.make(ctx, this.ring.negate(ctx, a.numerator), a.denominator);
  }
  add(ctx: ExecutionContext, a: RationalFunction<E>, b: RationalFunction<E>): RationalFunction<E> {
    this.assert(ctx, a); this.assert(ctx, b); const r = this.ring;
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic<RationalFunction<E>>(ctx, arithmeticRequest(this, 'add', a, b));
    if (r.isZero(ctx, a.numerator)) return b;
    if (r.isZero(ctx, b.numerator)) return a;
    if (r.equal(ctx, a.denominator, b.denominator)) return this.make(ctx, r.add(ctx, a.numerator, b.numerator), a.denominator);
    if (this.monomial(ctx, a.denominator) && this.monomial(ctx, b.denominator)) {
      const ak = a.denominator.coefficients.length - 1, bk = b.denominator.coefficients.length - 1, k = Math.max(ak, bk);
      return this.make(ctx, r.add(ctx, this.shift(ctx, a.numerator, k - ak), this.shift(ctx, b.numerator, k - bk)),
        ak >= bk ? a.denominator : b.denominator);
    }
    const g = polynomialGcd(ctx, r, a.denominator, b.denominator);
    const ad = exactDivide(ctx, r, a.denominator, g), bd = exactDivide(ctx, r, b.denominator, g);
    return this.make(ctx, r.add(ctx, r.multiply(ctx, a.numerator, bd), r.multiply(ctx, b.numerator, ad)), r.multiply(ctx, ad, b.denominator));
  }
  multiply(ctx: ExecutionContext, a: RationalFunction<E>, b: RationalFunction<E>): RationalFunction<E> {
    this.assert(ctx, a); this.assert(ctx, b); const r = this.ring;
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic<RationalFunction<E>>(ctx, arithmeticRequest(this, 'multiply', a, b));
    if (r.isZero(ctx, a.numerator)) return a;
    if (r.isZero(ctx, b.numerator)) return b;
    if (r.equal(ctx, a.numerator, a.denominator)) return b;
    if (r.equal(ctx, b.numerator, b.denominator)) return a;
    if (this.monomial(ctx, a.denominator) && this.monomial(ctx, b.denominator)) {
      const ak = a.denominator.coefficients.length - 1, bk = b.denominator.coefficients.length - 1;
      const ac = this.order(ctx, a.numerator, bk), bc = this.order(ctx, b.numerator, ak);
      // Cancel across the product before allocating it: t^m*(1+t^m)/t^m
      // must not require an intermediate degree 2m merely for normalization.
      const an = this.removePower(ctx, a.numerator, ac), bn = this.removePower(ctx, b.numerator, bc);
      const d = this.shift(ctx, this.removePower(ctx, a.denominator, bc), bk - ac);
      return this.make(ctx, r.multiply(ctx, an, bn), d);
    }
    const g = polynomialGcd(ctx, r, a.numerator, b.denominator), h = polynomialGcd(ctx, r, b.numerator, a.denominator);
    return this.make(ctx,
      r.multiply(ctx, exactDivide(ctx, r, a.numerator, g), exactDivide(ctx, r, b.numerator, h)),
      r.multiply(ctx, exactDivide(ctx, r, a.denominator, h), exactDivide(ctx, r, b.denominator, g)));
  }
  subtract(ctx: ExecutionContext, a: RationalFunction<E>, b: RationalFunction<E>): RationalFunction<E> { return this.add(ctx, a, this.negate(ctx, b)); }
  inverse(ctx: ExecutionContext, a: RationalFunction<E>): RationalFunction<E> {
    this.assert(ctx, a);
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic<RationalFunction<E>>(ctx, arithmeticRequest(this, 'inverse', a));
    if (this.ring.equal(ctx, a.numerator, a.denominator)) {
      if (fractionCoefficient(this) || isAlgebraicField(this.ring.domain)) return a;
      // A custom owner can mutate coefficients after construction. Rebuild
      // the common polynomial so a changed 0/0 cannot take the unit shortcut.
      const common = this.ring.make(ctx, a.numerator.coefficients);
      return this.make(ctx, common, common);
    }
    // An owned normalized n/n is exactly one. Its reciprocal is the same
    // native value; rebuilding it recursively repeats unit normalization.
    if (fractionCoefficient(this) && this.ring.equal(ctx, a.numerator, a.denominator)) return a;
    return this.make(ctx, a.denominator, a.numerator);
  }
  exactDivide(ctx: ExecutionContext, a: RationalFunction<E>, b: RationalFunction<E>): RationalFunction<E> {
    const q = this.multiply(ctx, a, this.inverse(ctx, b));
    demand(this.equal(ctx, this.multiply(ctx, q, b), a), 'verification-failed', 'fraction exact division');
    return q;
  }
  derivative(ctx: ExecutionContext, a: RationalFunction<E>) {
    this.assert(ctx, a); const r = this.ring;
    return this.make(ctx,
      r.subtract(ctx, r.multiply(ctx, r.derivative(ctx, a.numerator), a.denominator), r.multiply(ctx, a.numerator, r.derivative(ctx, a.denominator))),
      r.multiply(ctx, a.denominator, a.denominator));
  }
}
