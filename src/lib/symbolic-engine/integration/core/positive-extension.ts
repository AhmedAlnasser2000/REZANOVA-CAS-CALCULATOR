// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { type FiniteField, type PositiveField, positivePower, immutablePositiveEvidence } from './positive-field';
import { PositivePolynomialRing, positiveBezout, verifyPositiveBezout, type PositivePolynomial, type PositiveBezout } from './positive-polynomial';
import { OwnedValidation } from './owned-validation';
import {positiveArithmeticRequest, positiveExtensionArithmetic, registerPositiveArithmetic, runPositiveArithmetic} from './positive-arithmetic-frames';

export interface FiniteIrreducibility<E> { readonly frobenius: readonly PositivePolynomial<E>[]; readonly exclusions: readonly Readonly<{index: number; bezout: PositiveBezout<E>}>[] }
function indices(ctx: ExecutionContext, degree: number) {
  ctx.degree(degree); const result: number[] = []; let n = degree;
  for (let d = 2; d * d <= n; d++) { ctx.tick(); if (n % d) continue; ctx.allocate(1); result.push(degree / d); while (n % d === 0) n /= d; }
  if (n > 1) { ctx.allocate(1); result.push(degree / n); } return result;
}
export function finiteIrreducibility<E>(ctx: ExecutionContext, r: PositivePolynomialRing<E>, f: PositivePolynomial<E>, size: bigint): FiniteIrreducibility<E> {
  const n = r.degree(ctx, f), x = r.divide(ctx, r.x(ctx), f).remainder, frobenius = [x]; let h = x; ctx.allocate(n + 1);
  for (let i = 0; i < n; i++) { h = r.powMod(ctx, h, size, f); frobenius.push(h); }
  const exclusions = indices(ctx, n).map(index => Object.freeze({index, bezout: positiveBezout(ctx, r, f, r.subtract(ctx, frobenius[index], x))}));
  const proof = Object.freeze({frobenius: Object.freeze(frobenius), exclusions: Object.freeze(exclusions)}); verifyFiniteExtensionIrreducibility(ctx, r, f, size, proof); return proof;
}
export function verifyFiniteExtensionIrreducibility<E>(ctx: ExecutionContext, r: PositivePolynomialRing<E>, f: PositivePolynomial<E>, size: bigint, proof: FiniteIrreducibility<E>): void {
  const n = r.degree(ctx, f); demand(n > 0 && r.field.equal(ctx, r.leading(ctx, f), r.field.fromInteger(ctx, 1n)) && proof.frobenius.length === n + 1, 'verification-failed', 'finite irreducibility degree/coverage');
  const x = r.divide(ctx, r.x(ctx), f).remainder; demand(r.equal(ctx, proof.frobenius[0], x), 'verification-failed', 'finite Frobenius initial');
  for (let i = 1; i <= n; i++) demand(r.equal(ctx, r.powMod(ctx, proof.frobenius[i - 1], size, f), proof.frobenius[i]), 'verification-failed', 'finite Frobenius recurrence');
  demand(r.equal(ctx, proof.frobenius[n], x), 'verification-failed', 'finite Frobenius final');
  const expected = indices(ctx, n); demand(expected.length === proof.exclusions.length, 'verification-failed', 'finite irreducibility complete exclusions');
  for (let i = 0; i < expected.length; i++) { const e = proof.exclusions[i]; demand(e.index === expected[i], 'verification-failed', 'finite exclusion index');
    verifyPositiveBezout(ctx, r, f, r.subtract(ctx, proof.frobenius[e.index], x), e.bezout); demand(r.equal(ctx, e.bezout.gcd, r.one(ctx)), 'verification-failed', 'finite irreducibility exclusion'); }
}
export interface FiniteExtensionValue<E> { readonly owner: PositiveFiniteExtension<E>; readonly polynomial: PositivePolynomial<E> }
const extensions = new WeakSet<object>();
export function isPositiveFiniteExtension(value:unknown):value is PositiveFiniteExtension<unknown>{return value!==null&&typeof value==='object'&&extensions.has(value);}
export class PositiveFiniteExtension<E> implements FiniteField<FiniteExtensionValue<E>> {
  readonly identity = Symbol('positive-finite-extension'); readonly capability = 'field' as const;
  readonly characteristic: bigint; readonly size: bigint; readonly parent: FiniteField<E>;
  readonly ring: PositivePolynomialRing<E>; readonly modulus: PositivePolynomial<E>; readonly irreducibility: FiniteIrreducibility<E>;
  #values = new WeakSet<object>();
  #validation = new OwnedValidation();
  #units=new Map<bigint,FiniteExtensionValue<E>>();
  constructor(ctx: ExecutionContext, parent: FiniteField<E>, ring: PositivePolynomialRing<E>, modulus: PositivePolynomial<E>, proof: FiniteIrreducibility<E>) {
    immutablePositiveEvidence(ctx, proof);
    demand(ring.field === parent, 'domain-mismatch', 'finite extension parent'); verifyFiniteExtensionIrreducibility(ctx, ring, modulus, parent.size, proof);
    this.parent = parent; this.ring = ring; this.modulus = modulus; this.irreducibility = proof; this.characteristic = parent.characteristic;
    let size = 1n; for (let i = 0; i < ring.degree(ctx, modulus); i++) size = ctx.multiply(size, parent.size); this.size = size;
    if (isPositiveFiniteExtension(parent)) registerPositiveArithmetic(this, (ctx, request) => positiveExtensionArithmetic(ctx,
      this.ring as PositivePolynomialRing<unknown>, this.modulus as PositivePolynomial<unknown>, request,
      value => {this.assert(ctx, value as FiniteExtensionValue<E>); return (value as FiniteExtensionValue<E>).polynomial;},
      value => this.make(ctx, value as PositivePolynomial<E>)));
    ctx.allocate(8); extensions.add(this); Object.freeze(this);
  }
  assert(ctx: ExecutionContext, a: FiniteExtensionValue<E>): void {
    ctx.tick(); demand(extensions.has(this) && a !== null && typeof a === 'object' && this.#values.has(a), 'domain-mismatch', 'owned finite extension value');
    if (this.#validation.known(ctx, a)) return;
    type Frame = {owner: PositiveFiniteExtension<unknown>; value: FiniteExtensionValue<unknown>; complete: boolean};
    ctx.allocate(5); const pending: Frame[] = [{owner: this as PositiveFiniteExtension<unknown>, value: a, complete: false}], seen = new WeakSet<object>();
    while (pending.length) {
      ctx.tick(); const frame = pending.pop()!, owner = frame.owner, value = frame.value;
      demand(value !== null && typeof value === 'object' && owner.#values.has(value), 'domain-mismatch', 'owned finite extension value');
      if (frame.complete) {ctx.allocate(1); seen.add(value); owner.#validation.remember(ctx, value); continue;}
      if (seen.has(value) || owner.#validation.known(ctx, value)) continue;
      owner.ring.assertStructure(ctx, value.polynomial); ctx.allocate(4); pending.push({...frame, complete: true});
      for (const c of value.polynomial.coefficients) {
        if (isPositiveFiniteExtension(owner.parent)) {ctx.allocate(4); pending.push({owner: owner.parent, value: c as FiniteExtensionValue<unknown>, complete: false});}
        else owner.parent.assert(ctx, c);
      }
    }
  }
  make(ctx: ExecutionContext, p: PositivePolynomial<E>): FiniteExtensionValue<E> { this.ring.assert(ctx,p); let polynomial:PositivePolynomial<E>;
    if(p.coefficients.length<this.modulus.coefficients.length)polynomial=p;
    else if(this.modulus.coefficients.length===2){const root=this.parent.negate(ctx,this.modulus.coefficients[0]);let value=this.parent.fromInteger(ctx,0n);for(let i=p.coefficients.length-1;i>=0;i--)value=this.parent.add(ctx,this.parent.multiply(ctx,value,root),p.coefficients[i]);polynomial=this.ring.constant(ctx,value);}
    else polynomial = this.ring.divide(ctx, p, this.modulus).remainder; ctx.allocate(2); const result = Object.freeze({owner: this, polynomial}); this.#values.add(result); return result; }
  embed(ctx: ExecutionContext, c: E) { return this.make(ctx, this.ring.constant(ctx, c)); }
  fromInteger(ctx: ExecutionContext, n: bigint) {
    ctx.integer(n); const key = ctx.remainder(n, this.characteristic); ctx.allocate(2);
    const chain: PositiveFiniteExtension<unknown>[] = []; let owner: FiniteField<unknown> = this as FiniteField<unknown>, value: unknown;
    while (isPositiveFiniteExtension(owner)) {
      ctx.tick(); const previous = key === 0n || key === 1n ? owner.#units.get(key) : undefined;
      if (previous) {owner.assert(ctx, previous); value = previous; break;}
      ctx.allocate(1); chain.push(owner); owner = owner.parent;
    }
    if (!isPositiveFiniteExtension(owner)) value = owner.fromInteger(ctx, n);
    while (chain.length) {
      ctx.tick(); const field = chain.pop()!; value = field.embed(ctx, value);
      if (key === 0n || key === 1n) {ctx.allocate(2); field.#units.set(key, value as FiniteExtensionValue<unknown>);}
    }
    return value as FiniteExtensionValue<E>;
  }
  generator(ctx: ExecutionContext) { return this.make(ctx, this.ring.x(ctx)); }
  equal(ctx: ExecutionContext, a: FiniteExtensionValue<E>, b: FiniteExtensionValue<E>): boolean {
    this.assert(ctx, a); this.assert(ctx, b); ctx.allocate(4);
    const pending: {owner: PositiveFiniteExtension<unknown>; a: FiniteExtensionValue<unknown>; b: FiniteExtensionValue<unknown>}[] = [{owner: this as PositiveFiniteExtension<unknown>, a, b}], seen = new WeakMap<object, WeakSet<object>>();
    while (pending.length) {
      ctx.tick(); const frame = pending.pop()!; if (frame.a === frame.b) continue;
      let rights = seen.get(frame.a); if (rights?.has(frame.b)) continue;
      if (!rights) {ctx.allocate(2); rights = new WeakSet(); seen.set(frame.a, rights);} ctx.allocate(1); rights.add(frame.b);
      const left = frame.a.polynomial.coefficients, right = frame.b.polynomial.coefficients; if (left.length !== right.length) return false;
      for (let i = 0; i < left.length; i++) {
        if (isPositiveFiniteExtension(frame.owner.parent)) {ctx.allocate(4); pending.push({owner: frame.owner.parent, a: left[i] as FiniteExtensionValue<unknown>, b: right[i] as FiniteExtensionValue<unknown>});}
        else if (!frame.owner.parent.equal(ctx, left[i], right[i])) return false;
      }
    }
    return true;
  }
  isZero(ctx: ExecutionContext, a: FiniteExtensionValue<E>) { this.assert(ctx, a); return this.ring.isZero(ctx, a.polynomial); }
  add(ctx: ExecutionContext, a: FiniteExtensionValue<E>, b: FiniteExtensionValue<E>): FiniteExtensionValue<E> { this.assert(ctx, a); this.assert(ctx, b); if (isPositiveFiniteExtension(this.parent)) return runPositiveArithmetic(ctx, positiveArithmeticRequest(this, 'add', a, b)); return this.make(ctx, this.ring.add(ctx, a.polynomial, b.polynomial)); }
  negate(ctx: ExecutionContext, a: FiniteExtensionValue<E>): FiniteExtensionValue<E> { this.assert(ctx, a); if (isPositiveFiniteExtension(this.parent)) return runPositiveArithmetic(ctx, positiveArithmeticRequest(this, 'negate', a)); return this.make(ctx, this.ring.negate(ctx, a.polynomial)); }
  subtract(ctx: ExecutionContext, a: FiniteExtensionValue<E>, b: FiniteExtensionValue<E>) { return this.add(ctx, a, this.negate(ctx, b)); }
  multiply(ctx: ExecutionContext, a: FiniteExtensionValue<E>, b: FiniteExtensionValue<E>): FiniteExtensionValue<E> { this.assert(ctx, a); this.assert(ctx, b); if (isPositiveFiniteExtension(this.parent)) return runPositiveArithmetic(ctx, positiveArithmeticRequest(this, 'multiply', a, b)); if(this.modulus.coefficients.length===2)return this.embed(ctx,this.parent.multiply(ctx,a.polynomial.coefficients[0]??this.parent.fromInteger(ctx,0n),b.polynomial.coefficients[0]??this.parent.fromInteger(ctx,0n)));return this.make(ctx, this.ring.multiply(ctx, a.polynomial, b.polynomial)); }
  inverse(ctx: ExecutionContext, a: FiniteExtensionValue<E>): FiniteExtensionValue<E> { this.assert(ctx, a); demand(!this.isZero(ctx, a), 'division-by-zero', 'finite extension inverse');
    if (isPositiveFiniteExtension(this.parent)) return runPositiveArithmetic(ctx, positiveArithmeticRequest(this, 'inverse', a));
    if(a.polynomial.coefficients.length===1)return this.embed(ctx,this.parent.inverse(ctx,a.polynomial.coefficients[0]));
    const proof = positiveBezout(ctx, this.ring, a.polynomial, this.modulus); demand(this.ring.equal(ctx, proof.gcd, this.ring.one(ctx)), 'verification-failed', 'finite inverse Bezout'); const value = this.make(ctx, proof.s);
    demand(this.equal(ctx, this.multiply(ctx, a, value), this.fromInteger(ctx, 1n)), 'verification-failed', 'finite inverse identity'); return value; }
  exactDivide(ctx: ExecutionContext, a: FiniteExtensionValue<E>, b: FiniteExtensionValue<E>) { return this.multiply(ctx, a, this.inverse(ctx, b)); }
  element(ctx: ExecutionContext, index: bigint): FiniteExtensionValue<E> {
    ctx.integer(index); demand(index >= 0n && index < this.size, 'invalid-input', 'finite extension element index');
    type Frame = {owner: PositiveFiniteExtension<unknown>; indices: bigint[]; values: unknown[]; next: number};
    ctx.allocate(2); const pending: Frame[] = [];
    const enter = (owner: FiniteField<unknown>, value: bigint): unknown => {
      ctx.tick(); if (!isPositiveFiniteExtension(owner)) return owner.element(ctx, value);
      const count = owner.ring.degree(ctx, owner.modulus); ctx.allocate(count * 2 + 5); const indices: bigint[] = []; let n = value;
      for (let i = 0; i < count; i++) {indices.push(ctx.remainder(n, owner.parent.size)); n = ctx.quotient(n, owner.parent.size);}
      pending.push({owner, indices, values: [], next: 0}); return undefined;
    };
    let result = enter(this as FiniteField<unknown>, index);
    while (pending.length) {
      ctx.tick(); const frame = pending[pending.length - 1]; if (result !== undefined) frame.values.push(result);
      if (frame.next < frame.indices.length) {result = enter(frame.owner.parent, frame.indices[frame.next++]); continue;}
      result = frame.owner.make(ctx, frame.owner.ring.make(ctx, frame.values)); pending.pop();
    }
    return result as FiniteExtensionValue<E>;
  }
  index(ctx: ExecutionContext, a: FiniteExtensionValue<E>): bigint {
    this.assert(ctx, a); type Frame = {owner: PositiveFiniteExtension<unknown>; value: FiniteExtensionValue<unknown>; complete: boolean};
    ctx.allocate(5); const pending: Frame[] = [{owner: this as PositiveFiniteExtension<unknown>, value: a, complete: false}], results = new WeakMap<object, bigint>();
    while (pending.length) {
      ctx.tick(); const {owner, value, complete} = pending.pop()!; if (results.has(value)) continue;
      const cs = value.polynomial.coefficients;
      if (!complete && isPositiveFiniteExtension(owner.parent)) {
        ctx.allocate(4); pending.push({owner, value, complete: true});
        for (const c of cs) {ctx.allocate(4); pending.push({owner: owner.parent, value: c as FiniteExtensionValue<unknown>, complete: false});}
        continue;
      }
      let n = 0n;
      for (let i = cs.length - 1; i >= 0; i--) n = ctx.add(ctx.multiply(n, owner.parent.size),
        isPositiveFiniteExtension(owner.parent) ? results.get(cs[i] as object)! : owner.parent.index(ctx, cs[i]));
      ctx.allocate(2); results.set(value, n);
    }
    return results.get(a)!;
  }
}
export function finiteInverseFrobenius<E>(ctx: ExecutionContext, field: FiniteField<E>, a: E) { return positivePower(ctx, field, a, ctx.quotient(field.size, field.characteristic)); }
export type AnyPositiveField<E> = PositiveField<E>;
