// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { AlgebraError, demand, type ExecutionContext } from './execution';
import { rationalField as Q, type ExactField } from './field';
import { PolynomialRing, assertPolynomialRingOwner, type Polynomial } from './polynomial';
import { extendedGcd, polynomialDivide, verifyBezout, type Bezout } from './polynomial-division';
import { assertDifferentialFieldOwner, checkDifferentialBounds, DifferentialField, type DifferentialBounds } from './differential-field';
import { requireRationalVariable } from './differential-admission';
import { RationalFunctionField } from './rational-function';
import { factorCoefficientDomain, UnsupportedFactorizationDomain } from './factorization-domain';
import { factorAlgebraicPolynomialWithin, verifyAlgebraicFactorizationWithin, type AlgebraicFactorization } from './algebraic-factorization';
import {OwnedValidation, requireImmutableExactEvidence} from './owned-validation';
import {arithmeticRequest, hasOwnedArithmetic, registerOwnedArithmetic, runOwnedArithmetic, type ArithmeticContinuation, type ArithmeticRequest} from './owned-arithmetic-frames';
import {polynomialAddFrames, polynomialMultiplyFrames, polynomialNegateFrames, polynomialDivideFrames, polynomialBezoutFrames} from './polynomial-arithmetic-frames';

export interface AlgebraicElement<E> {
  readonly owner: AlgebraicField<E>;
  readonly representative: Polynomial<E>;
}
export interface AlgebraicConstruction<E> {
  readonly relation: Polynomial<E>;
  readonly monic: Polynomial<E>;
  readonly normalization: E;
  readonly factorization: AlgebraicFactorization<E>;
  readonly separable: Bezout<E>;
}
const key = Symbol('algebraic construction');
const owners = new WeakSet<object>();
export class UnsupportedAlgebraicDomain extends AlgebraError {
  constructor(reason = 'unsupported algebraic coefficient domain') { super('domain-mismatch', reason); this.name = 'UnsupportedAlgebraicDomain'; }
}
export function isAlgebraicField(field: unknown): field is AlgebraicField<unknown> {
  return field instanceof AlgebraicField && owners.has(field);
}
export function assertAlgebraicOwner<E>(ctx: ExecutionContext, field: AlgebraicField<E>): void {
  ctx.tick(); demand(isAlgebraicField(field), 'domain-mismatch', 'algebraic field owner');
}
interface AlgebraicOwnerChain {
  readonly base: ExactField<unknown>;
  readonly owners: readonly AlgebraicField<unknown>[];
  readonly height: number;
  index(owner: ExactField<unknown>): number | undefined;
}
const chains = new WeakMap<object, WeakMap<object, AlgebraicOwnerChain>>();
/** Closed native base admission. Transcendental/formal owners cannot opt in. */
export function algebraicHeight<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds): number {
  checkDifferentialBounds(ctx, bounds);
  if (field instanceof AlgebraicField) {
    const chain = algebraicOwnerChain(ctx, field, bounds);

    return chain.height;
  }
  if (field instanceof DifferentialField) {
    assertDifferentialFieldOwner(ctx, field);
    if (field.kind === 'formal') throw new UnsupportedAlgebraicDomain();
    if (field.kind !== 'rational') requireRationalVariable(ctx, field);
  }
  if (!(field === Q as unknown as ExactField<E> || field instanceof DifferentialField || field instanceof RationalFunctionField)) throw new UnsupportedAlgebraicDomain();
  let base;
  try { base = factorCoefficientDomain(ctx, field); }
  catch (error) { if (error instanceof UnsupportedFactorizationDomain) throw new UnsupportedAlgebraicDomain(); throw error; }
  if (base.fraction!==null&&base.child?.fraction!==null) throw new UnsupportedAlgebraicDomain('algebraic base requires Q or Q(x)');
  return base.height;
}
/** No stored height or owner name establishes an ancestor relation. */
export function algebraicOwnerChain<E>(ctx: ExecutionContext, field: AlgebraicField<E>, bounds: DifferentialBounds): AlgebraicOwnerChain {
  assertAlgebraicOwner(ctx, field); const token = ctx.operationToken; let cache = token ? chains.get(token) : undefined;
  const previous = cache?.get(field); if (previous) {ctx.tick(); return previous;}
  ctx.allocate(3); const owners: AlgebraicField<unknown>[] = [], seen = new Set<object>(); let base: ExactField<unknown> = field as ExactField<unknown>;
  while (base instanceof AlgebraicField) {
    assertAlgebraicOwner(ctx, base); demand(!seen.has(base) && Object.isFrozen(base), 'domain-mismatch', 'cyclic/mutable algebraic construction');
    ctx.allocate(2); seen.add(base); owners.push(base); base = base.parent;
  }
  const offset = algebraicHeight(ctx, base, bounds); owners.reverse(); ctx.allocate(1); const indices = new Map<ExactField<unknown>, number>([[base, offset]]);
  for (let i = 0; i < owners.length; i++) {
    ctx.tick(); const owner = owners[i];
    demand(owner.height === offset + i + 1 && owner.parent === (i ? owners[i - 1] : base) && owner.ring.domain === owner.parent,
      'domain-mismatch', 'algebraic construction height/parent'); ctx.allocate(2); indices.set(owner, offset + i + 1);
  }
  const height = offset + owners.length; demand(Number.isSafeInteger(height), 'invalid-input', 'algebraic construction height'); ctx.allocate(4);
  const result = Object.freeze({base, owners: Object.freeze(owners), height, index: (owner: ExactField<unknown>) => indices.get(owner)});
  if (token) {
    if (!cache) {ctx.allocate(2); cache = new WeakMap(); chains.set(token, cache); ctx.onOperationEnd(() => chains.delete(token));}
    ctx.allocate(2); cache.set(field, result);
  }
  return result;
}
/** Proof records must be immutable before they can become owner authority. Native
 * owners/values are already privately registered; verifiers check their ownership. */
export function verifyAlgebraicConstructionWithin<E>(ctx: ExecutionContext, ring: PolynomialRing<E>,
  relation: Polynomial<E>, proof: AlgebraicConstruction<E>, bounds: DifferentialBounds): void {
  assertPolynomialRingOwner(ctx, ring); algebraicHeight(ctx, ring.domain, bounds); ring.assert(ctx, relation);
  demand(ring.degree(ctx, relation) > 0, 'invalid-input', 'nonconstant algebraic defining relation required');
  demand(ring.equal(ctx, proof.relation, relation) && ring.domain.equal(ctx, proof.normalization, ring.leading(ctx, relation))
    && ring.equal(ctx, ring.scale(ctx, proof.monic, proof.normalization), relation)
    && ring.domain.equal(ctx, ring.leading(ctx, proof.monic), ring.domain.fromInteger(ctx, 1n)),
  'verification-failed', 'algebraic monic normalization');
  verifyAlgebraicFactorizationWithin(ctx, ring, proof.monic, proof.factorization, bounds);
  const f = proof.factorization;
  demand(f.kind === 'factorization' && f.factors.length === 1 && f.factors[0].multiplicity === 1n
    && ring.equal(ctx, f.factors[0].polynomial, proof.monic), 'invalid-input', 'irreducible algebraic relation required');
  verifyBezout(ctx, ring, proof.monic, ring.derivative(ctx, proof.monic), proof.separable);
  demand(ring.equal(ctx, proof.separable.gcd, ring.one(ctx)), 'verification-failed', 'algebraic separability');
}
/** An irreducible quotient field, distinct from the square-free quotient rings
 * used for all-root logarithms. No constant-field claim is made here. */
export class AlgebraicField<E> implements ExactField<AlgebraicElement<E>> {
  readonly identity = Symbol('algebraic field');
  readonly capability = 'field' as const;
  readonly characteristic = 0 as const;
  readonly parent: ExactField<E>;
  readonly ring: PolynomialRing<E>;
  readonly construction: AlgebraicConstruction<E>;
  readonly height: number;
  #values = new WeakSet<object>();
  #validation = new OwnedValidation();
  #units = new WeakMap<object, {zero?: AlgebraicElement<E>; one?: AlgebraicElement<E>}>();
  private constructor(token: symbol, ring: PolynomialRing<E>, proof: AlgebraicConstruction<E>, height: number) {
    demand(token === key, 'domain-mismatch', 'private algebraic constructor');
    this.parent = ring.domain; this.ring = ring; this.construction = proof; this.height = height;
    if (isAlgebraicField(this.parent) || hasOwnedArithmetic(this.parent)) registerOwnedArithmetic(this, (ctx, task) => this.arithmeticFrames(ctx, task));
    owners.add(this); Object.freeze(this);
  }
  private *arithmeticFrames(ctx: ExecutionContext, task: ArithmeticRequest): ArithmeticContinuation<AlgebraicElement<E>> {
    const a = task.a as AlgebraicElement<E>; this.assert(ctx, a);
    const ring = this.ring as PolynomialRing<unknown>, p = a.representative as Polynomial<unknown>;
    let result: Polynomial<unknown>;
    if (task.kind === 'inverse') {
      demand(p.coefficients.length > 0, 'division-by-zero', 'algebraic inverse');
      if (p.coefficients.length === 1) return this.embed(ctx, (yield arithmeticRequest(this.parent, 'inverse', p.coefficients[0] as E)) as E);
      const proof = yield* polynomialBezoutFrames(ctx, ring, p, this.modulus as Polynomial<unknown>);
      demand(ring.equal(ctx, proof.gcd, ring.one(ctx)), 'verification-failed', 'algebraic inverse identity'); result = proof.s;
    } else if (task.kind === 'negate') result = yield* polynomialNegateFrames(ctx, ring, p);
    else {
      demand(task.kind === 'add' || task.kind === 'multiply', 'invalid-input', 'algebraic arithmetic request');
      const b = task.b as AlgebraicElement<E>; this.assert(ctx, b);
      result = task.kind === 'add' ? yield* polynomialAddFrames(ctx, ring, p, b.representative as Polynomial<unknown>)
        : yield* polynomialMultiplyFrames(ctx, ring, p, b.representative as Polynomial<unknown>);
    }
    if (result.coefficients.length >= this.modulus.coefficients.length)
      result = (yield* polynomialDivideFrames(ctx, ring, result, this.modulus as Polynomial<unknown>)).remainder;
    return this.make(ctx, result as Polynomial<E>);
  }
  /** Reconstruction helper, not an irreducibility or factorization producer. */
  static fromEvidence<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, relation: Polynomial<E>,
    proof: AlgebraicConstruction<E>, bounds: DifferentialBounds): AlgebraicField<E> {
    verifyAlgebraicConstructionWithin(ctx, ring, relation, proof, bounds); requireImmutableExactEvidence(ctx, proof);
    const height = algebraicHeight(ctx, ring.domain, bounds) + 1;

    ctx.allocate(9); return new AlgebraicField(key, ring, proof, height);
  }
  get modulus(): Polynomial<E> { return this.construction.monic; }
  assert(ctx: ExecutionContext, value: AlgebraicElement<E>): void {
    assertAlgebraicOwner(ctx, this);
    demand(value !== null && typeof value === 'object' && this.#values.has(value), 'domain-mismatch', 'algebraic element owner');
    // Construction admits only registered immutable Q/Q(x)/algebraic parents.
    // Membership is checked before operation-local coefficient validation.
    if (this.#validation.known(ctx, value)) return;
    type Frame = {owner: AlgebraicField<unknown>; value: AlgebraicElement<unknown>; complete: boolean};
    ctx.allocate(5); const pending: Frame[] = [{owner: this as AlgebraicField<unknown>, value, complete: false}], completed = new WeakSet<object>();
    while (pending.length) {
      ctx.tick(); const frame = pending.pop()!, owner = frame.owner, current = frame.value;
      demand(current !== null && typeof current === 'object' && owner.#values.has(current), 'domain-mismatch', 'algebraic element owner');
      if (frame.complete) {ctx.allocate(1); completed.add(current); owner.#validation.remember(ctx, current); continue;}
      if (completed.has(current) || owner.#validation.known(ctx, current)) continue;
      owner.ring.assertStructure(ctx, current.representative); ctx.allocate(4); pending.push({...frame, complete: true});
      for (const c of current.representative.coefficients) {
        if (isAlgebraicField(owner.parent)) {ctx.allocate(4); pending.push({owner: owner.parent, value: c as AlgebraicElement<unknown>, complete: false});}
        else owner.parent.assert(ctx, c);
      }
    }
  }
  make(ctx: ExecutionContext, p: Polynomial<E>): AlgebraicElement<E> {
    assertAlgebraicOwner(ctx, this);
    this.ring.assert(ctx, p);
    const representative = p.coefficients.length < this.modulus.coefficients.length ? p
      : polynomialDivide(ctx, this.ring, p, this.modulus).remainder;
    ctx.allocate(2); const v = Object.freeze({owner: this, representative}); this.#values.add(v); return v;
  }
  embed(ctx: ExecutionContext, value: E): AlgebraicElement<E> {
    this.parent.assert(ctx, value); return this.make(ctx, this.ring.constant(ctx, value));
  }
  fromInteger(ctx: ExecutionContext, n: bigint):AlgebraicElement<E> {
    if(!ctx.operationToken)return ctx.operation(()=>this.fromInteger(ctx,n));
    assertAlgebraicOwner(ctx, this);
    ctx.integer(n); const token = ctx.operationToken, name = n === 0n ? 'zero' : n === 1n ? 'one' : null;
    ctx.allocate(2); const chain: AlgebraicField<unknown>[] = []; let field: ExactField<unknown> = this as ExactField<unknown>, value: unknown;
    for (;;) {
      ctx.tick(); if (!isAlgebraicField(field)) {value = field.fromInteger(ctx, n); break;}
      const retained = token && name ? field.#units.get(token)?.[name] : undefined;
      if (retained) {field.assert(ctx, retained); value = retained; break;}
      ctx.allocate(1); chain.push(field); field = field.parent;
    }
    while (chain.length) {
      ctx.tick(); const owner = chain.pop()!; value = owner.embed(ctx, value);
      if (token && name) {
        let units = owner.#units.get(token);
        if (!units) {ctx.allocate(4); units = {}; owner.#units.set(token, units); ctx.onOperationEnd(() => owner.#units.delete(token));}
        ctx.allocate(1); units[name] = value as AlgebraicElement<unknown>;
      }
    }
    return value as AlgebraicElement<E>;
  }
  generator(ctx: ExecutionContext) { return this.make(ctx, this.ring.make(ctx, [this.parent.fromInteger(ctx, 0n), this.parent.fromInteger(ctx, 1n)])); }
  add(ctx: ExecutionContext, a: AlgebraicElement<E>, b: AlgebraicElement<E>): AlgebraicElement<E> {
    this.assert(ctx, a); this.assert(ctx, b);
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic(ctx, arithmeticRequest(this, 'add', a, b));
    if (a.representative.coefficients.length <= 1 && b.representative.coefficients.length <= 1)
      return AlgebraicField.coefficientBinary(ctx, this as AlgebraicField<unknown>, a, b, 'add') as AlgebraicElement<E>;
    return this.make(ctx, this.ring.add(ctx, a.representative, b.representative));
  }
  private static coefficientBinary(ctx: ExecutionContext, field: AlgebraicField<unknown>, a: AlgebraicElement<unknown>, b: AlgebraicElement<unknown>, operation: 'add' | 'multiply'): AlgebraicElement<unknown> {
    ctx.allocate(2); const chain: AlgebraicField<unknown>[] = []; let owner: ExactField<unknown> = field, left: unknown = a, right: unknown = b, value: unknown;
    while (isAlgebraicField(owner)) {
      ctx.tick(); const l = left as AlgebraicElement<unknown>, r = right as AlgebraicElement<unknown>, lc = l.representative.coefficients, rc = r.representative.coefficients;
      if (!lc.length || !rc.length) {
        value = operation === 'add' ? !lc.length ? r : l : owner.fromInteger(ctx, 0n); break;
      }
      if (lc.length > 1 || rc.length > 1) {
        value = operation === 'add' ? owner.add(ctx, l, r) : owner.multiply(ctx, l, r); break;
      }
      ctx.allocate(1); chain.push(owner); owner = owner.parent; left = lc[0]; right = rc[0];
    }
    if (!isAlgebraicField(owner)) value = operation === 'add' ? owner.add(ctx, left, right) : owner.multiply(ctx, left, right);
    while (chain.length) {ctx.tick(); value = chain.pop()!.embed(ctx, value);}
    return value as AlgebraicElement<unknown>;
  }
  negate(ctx: ExecutionContext, a: AlgebraicElement<E>): AlgebraicElement<E> {
    this.assert(ctx, a);
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic(ctx, arithmeticRequest(this, 'negate', a));
    type Frame = {owner: AlgebraicField<unknown>; value: AlgebraicElement<unknown>; complete: boolean};
    ctx.allocate(5); const pending: Frame[] = [{owner: this as AlgebraicField<unknown>, value: a, complete: false}], results = new WeakMap<object, AlgebraicElement<unknown>>();
    while (pending.length) {
      ctx.tick(); const {owner, value, complete} = pending.pop()!; if (results.has(value)) continue;
      const cs = value.representative.coefficients;
      if (!isAlgebraicField(owner.parent)) {
        ctx.allocate(2); results.set(value, owner.make(ctx, owner.ring.negate(ctx, value.representative))); continue;
      }
      if (complete) {
        ctx.allocate(cs.length + 2); results.set(value, owner.make(ctx, owner.ring.make(ctx, cs.map(c => results.get(c as object)!))));
      } else {
        ctx.allocate(4); pending.push({owner, value, complete: true});
        for (const c of cs) {ctx.allocate(4); pending.push({owner: owner.parent, value: c as AlgebraicElement<unknown>, complete: false});}
      }
    }
    return results.get(a) as AlgebraicElement<E>;
  }
  subtract(ctx: ExecutionContext, a: AlgebraicElement<E>, b: AlgebraicElement<E>) { return this.add(ctx, a, this.negate(ctx, b)); }
  multiply(ctx: ExecutionContext, a: AlgebraicElement<E>, b: AlgebraicElement<E>): AlgebraicElement<E> {
    this.assert(ctx, a); this.assert(ctx, b);
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic(ctx, arithmeticRequest(this, 'multiply', a, b));
    if (a.representative.coefficients.length <= 1 && b.representative.coefficients.length <= 1)
      return AlgebraicField.coefficientBinary(ctx, this as AlgebraicField<unknown>, a, b, 'multiply') as AlgebraicElement<E>;
    return this.make(ctx, this.ring.multiply(ctx, a.representative, b.representative));
  }
  equal(ctx: ExecutionContext, a: AlgebraicElement<E>, b: AlgebraicElement<E>) {
    this.assert(ctx, a); this.assert(ctx, b);
    type Frame = {field: ExactField<unknown>; a: unknown; b: unknown};
    ctx.allocate(6); const pending: Frame[] = [{field: this as ExactField<unknown>, a, b}], compared = new WeakMap<object, WeakSet<object>>();
    while (pending.length) {
      ctx.tick(); const frame = pending.pop()!; if (frame.a === frame.b) continue;
      if (!isAlgebraicField(frame.field)) {if (!frame.field.equal(ctx, frame.a, frame.b)) return false; continue;}
      const left = frame.a as AlgebraicElement<unknown>, right = frame.b as AlgebraicElement<unknown>;
      let rights = compared.get(left); if (rights?.has(right)) continue;
      if (!rights) {ctx.allocate(2); rights = new WeakSet(); compared.set(left, rights);} ctx.allocate(1); rights.add(right);
      const l = left.representative.coefficients, r = right.representative.coefficients; if (l.length !== r.length) return false;
      for (let i = 0; i < l.length; i++) {ctx.allocate(4); pending.push({field: frame.field.parent, a: l[i], b: r[i]});}
    }
    return true;
  }
  isZero(ctx: ExecutionContext, a: AlgebraicElement<E>) { this.assert(ctx, a); return this.ring.isZero(ctx, a.representative); }
  inverseEvidence(ctx: ExecutionContext, a: AlgebraicElement<E>) {
    this.assert(ctx, a); demand(!this.isZero(ctx, a), 'division-by-zero', 'algebraic inverse');
    const bezout = extendedGcd(ctx, this.ring, a.representative, this.modulus);
    const inverse = this.make(ctx, bezout.s); this.verifyInverse(ctx, a, inverse, bezout);
    ctx.allocate(3); return Object.freeze({input: a, inverse, bezout});
  }
  verifyInverse(ctx: ExecutionContext, a: AlgebraicElement<E>, inverse: AlgebraicElement<E>, bezout: Bezout<E>): void {
    this.assert(ctx, a); this.assert(ctx, inverse);
    verifyBezout(ctx, this.ring, a.representative, this.modulus, bezout);
    demand(this.ring.equal(ctx, bezout.gcd, this.ring.one(ctx)) && this.equal(ctx, inverse, this.make(ctx, bezout.s))
      && this.equal(ctx, this.multiply(ctx, a, inverse), this.fromInteger(ctx, 1n)), 'verification-failed', 'algebraic inverse identity');
  }
  inverse(ctx: ExecutionContext, a: AlgebraicElement<E>): AlgebraicElement<E> {
    this.assert(ctx, a);
    if (hasOwnedArithmetic(this)) return runOwnedArithmetic(ctx, arithmeticRequest(this, 'inverse', a));
    ctx.allocate(2); const chain: AlgebraicField<unknown>[] = []; let owner: ExactField<unknown> = this as ExactField<unknown>, value: unknown = a;
    while (isAlgebraicField(owner)) {
      ctx.tick(); const element = value as AlgebraicElement<unknown>;
      if (element.representative.coefficients.length !== 1) {value = owner.inverseEvidence(ctx, element).inverse; break;}
      ctx.allocate(1); chain.push(owner); value = element.representative.coefficients[0]; owner = owner.parent;
    }
    if (!isAlgebraicField(owner)) value = owner.inverse(ctx, value);
    while (chain.length) {ctx.tick(); value = chain.pop()!.embed(ctx, value);}
    return value as AlgebraicElement<E>;
  }
  exactDivide(ctx: ExecutionContext, a: AlgebraicElement<E>, b: AlgebraicElement<E>) { return this.multiply(ctx, a, this.inverse(ctx, b)); }
}
export function constructAlgebraicExtensionWithin<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, relation: Polynomial<E>,
  bounds: DifferentialBounds): AlgebraicField<E> {
  algebraicHeight(ctx, ring.domain, bounds); ring.assert(ctx, relation);
  demand(ring.degree(ctx, relation) > 0, 'invalid-input', 'nonconstant algebraic defining relation required');
  const normalization = ring.leading(ctx, relation), monic = ring.scale(ctx, relation, ring.domain.inverse(ctx, normalization));
  const factorization = factorAlgebraicPolynomialWithin(ctx, ring, monic, bounds);
  const proof = Object.freeze({relation, monic, normalization, factorization, separable: extendedGcd(ctx, ring, monic, ring.derivative(ctx, monic))});
  return AlgebraicField.fromEvidence(ctx, ring, relation, proof, bounds);
}
export function constructAlgebraicExtension<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, relation: Polynomial<E>, bounds: DifferentialBounds): AlgebraicField<E> {
  return ctx.operation(() => constructAlgebraicExtensionWithin(ctx, ring, relation, bounds));
}
export function verifyAlgebraicExtension<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, relation: Polynomial<E>,
  owner: AlgebraicField<E>, bounds: DifferentialBounds): void {
  ctx.operation(() => {
    assertAlgebraicOwner(ctx, owner); demand(owner.ring === ring, 'domain-mismatch', 'algebraic construction ring');
    verifyAlgebraicConstructionWithin(ctx, ring, relation, owner.construction, bounds);
  });
}
export function algebraicScalarBase<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds) {
  demand(!isAlgebraicField(field), 'domain-mismatch', 'algebraic scalar base');
  algebraicHeight(ctx, field, bounds); return factorCoefficientDomain(ctx, field);
}
export { Q as algebraicRationals };
