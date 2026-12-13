// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { rationalField, type ExactField } from './field';
import { copyAdmission, verifyAdmission, type FunctionAdmission } from './differential-admission';
import { rational, type Rational } from './rational';
import { PolynomialRing, type Polynomial } from './polynomial';
import { OwnedValidation } from './owned-validation';
import { RationalFunctionField, type RationalFunction } from './rational-function';
import { registerFractionCoefficient, registerRationalCoefficient } from './fraction-coefficient';
import {arithmeticRequest, hasOwnedArithmetic, registerOwnedArithmetic, type ArithmeticContinuation, type ArithmeticRequest} from './owned-arithmetic-frames';

export interface DifferentialBounds {
  readonly artifactDepth: number;
  readonly artifactNodes: number;
  readonly artifactBytes: number;
}
export function checkDifferentialBounds(ctx: ExecutionContext, bounds: DifferentialBounds): void {
  for (const key of ['artifactDepth', 'artifactNodes', 'artifactBytes'] as const) {
    ctx.tick();
    demand(Number.isSafeInteger(bounds[key]) && bounds[key] > 0, 'invalid-input', `differential bound ${key}`);
  }
}
export type DifferentialElement = Readonly<{ owner: DifferentialField } & (
  { kind: 'scalar'; value: Rational } | { kind: 'fraction'; value: RationalFunction<DifferentialElement> }
)>;

const constructionKey = Symbol('owned differential construction');
const owners = new WeakSet<object>();
/** Reject prototype-forged contexts before invoking private instance methods. */
export function assertDifferentialFieldOwner(ctx: ExecutionContext, owner: unknown): asserts owner is DifferentialField {
  ctx.tick(); demand(owner instanceof DifferentialField && owners.has(owner), 'domain-mismatch', 'differential field owner');
}

/** A wrapper makes recursive coefficients explicit without erasing their types. */
export class DifferentialField implements ExactField<DifferentialElement> {
  readonly capability = 'field' as const;
  readonly characteristic = 0 as const;
  readonly identity = Symbol('differential-field');
  readonly parent: DifferentialField | undefined;
  readonly fractions: RationalFunctionField<DifferentialElement> | undefined;
  readonly rule: Polynomial<DifferentialElement> | undefined;
  readonly height: number;
  readonly admission: FunctionAdmission | undefined;
  readonly kind: 'rational' | 'variable' | 'formal';
  readonly constantField: 'Q' | 'unestablished';
  #values = new WeakSet<object>();
  #validation = new OwnedValidation();
  #units = new WeakMap<object, {zero?: DifferentialElement; one?: DifferentialElement;generator?:DifferentialElement}>();
  #embeddings = new WeakMap<object, {current: WeakMap<object, DifferentialElement>; previous: WeakMap<object, DifferentialElement>; count: number}>();
  private constructor(key: symbol, parent?: DifferentialField, fractions?: RationalFunctionField<DifferentialElement>,
    rule?: Polynomial<DifferentialElement>, kind: 'rational' | 'variable' | 'formal' = 'rational', admission?: FunctionAdmission) {
    demand(key === constructionKey, 'domain-mismatch', 'private differential constructor');
    owners.add(this);
    this.parent = parent; this.fractions = fractions; this.rule = rule;
    this.admission = admission;
    this.height = parent ? parent.height + 1 : 0; this.kind = kind;
    this.constantField = kind === 'formal' && !admission ? 'unestablished' : 'Q';
    if (kind === 'rational') registerRationalCoefficient(this);
    if (fractions) registerFractionCoefficient(this, { ring: fractions.ring,
      read: (ctx, value) => {
        this.assert(ctx, value); demand(value.kind === 'fraction', 'domain-mismatch', 'fraction coefficient'); return value.value;
      }, make: (ctx, n, d) => this.fraction(ctx, fractions.make(ctx, n, d)) });
    if (fractions && hasOwnedArithmetic(fractions)) registerOwnedArithmetic(this, (ctx, task) => this.arithmeticFrames(ctx, task));
    Object.freeze(this);
  }
  private *arithmeticFrames(ctx: ExecutionContext, task: ArithmeticRequest): ArithmeticContinuation<DifferentialElement> {
    const a = task.a as DifferentialElement; this.assert(ctx, a);
    demand(a.kind === 'fraction' && task.kind !== 'make-fraction', 'domain-mismatch', 'differential arithmetic frame');
    let b: RationalFunction<DifferentialElement> | undefined;
    if (task.kind === 'add' || task.kind === 'multiply') {
      const right = task.b as DifferentialElement; this.assert(ctx, right); demand(right.kind === 'fraction', 'domain-mismatch', 'fraction operands'); b = right.value;
    }
    const value = yield arithmeticRequest(this.fractions!, task.kind, a.value, b);
    return this.fraction(ctx, value as RationalFunction<DifferentialElement>);
  }
  static rationals(ctx: ExecutionContext, bounds: DifferentialBounds): DifferentialField {
    checkDifferentialBounds(ctx, bounds); ctx.allocate(10); return new DifferentialField(constructionKey);
  }
  static rationalFunctions(ctx: ExecutionContext, base: DifferentialField, variable: string,
    bounds: DifferentialBounds): DifferentialField {
    demand(base instanceof DifferentialField && owners.has(base) && base.kind === 'rational', 'domain-mismatch', 'Q(x) requires owned Q');
    return DifferentialField.extend(ctx, base, variable, [base.fromInteger(ctx, 1n)], bounds, 'variable');
  }
  static formal(ctx: ExecutionContext, parent: DifferentialField, variable: string,
    rule: readonly DifferentialElement[], bounds: DifferentialBounds): DifferentialField {
    return DifferentialField.extend(ctx, parent, variable, rule, bounds, 'formal');
  }
  static certified(ctx: ExecutionContext, parent: DifferentialField, variable: string,
    rule: readonly DifferentialElement[], bounds: DifferentialBounds, evidence: FunctionAdmission): DifferentialField {
    const formal = DifferentialField.formal(ctx, parent, variable, rule, bounds);
    const admission = copyAdmission(ctx, evidence);
    verifyAdmission(ctx, formal, admission);
    ctx.allocate(10);
    return new DifferentialField(constructionKey, parent, formal.fractions, formal.rule, 'formal', admission);
  }
  private static extend(ctx: ExecutionContext, parent: DifferentialField, variable: string,
    coefficients: readonly DifferentialElement[], bounds: DifferentialBounds, kind: 'variable' | 'formal'): DifferentialField {
    checkDifferentialBounds(ctx, bounds);
    demand(parent instanceof DifferentialField && owners.has(parent), 'domain-mismatch', 'differential parent');

    ctx.degree(coefficients.length - 1); ctx.allocate(12);
    const ring = new PolynomialRing(parent, variable), fractions = new RationalFunctionField(ring);
    return new DifferentialField(constructionKey, parent, fractions, ring.make(ctx, coefficients), kind);
  }
  assert(ctx: ExecutionContext, a: DifferentialElement): void {
    ctx.tick(); demand(a !== null && typeof a === 'object' && this.#values.has(a), 'domain-mismatch', 'differential element owner');
    if (this.#validation.known(ctx, a)) return;
    if (a.kind === 'scalar') {rationalField.assert(ctx, a.value); this.#validation.remember(ctx, a); return;}
    type Frame = {owner: DifferentialField; value: DifferentialElement; complete: boolean};
    ctx.allocate(5); const frames: Frame[] = [{owner: this, value: a, complete: false}], completed = new WeakSet<object>();
    while (frames.length) {
      ctx.tick(); const frame = frames.pop()!, owner = frame.owner, value = frame.value;
      demand(value !== null && typeof value === 'object' && owner.#values.has(value), 'domain-mismatch', 'differential element owner');
      if (frame.complete) {ctx.allocate(1); completed.add(value); owner.#validation.remember(ctx, value); continue;}
      if (completed.has(value) || owner.#validation.known(ctx, value)) continue;
      if (value.kind === 'scalar') {rationalField.assert(ctx, value.value); ctx.allocate(1); completed.add(value); owner.#validation.remember(ctx, value); continue;}
      owner.fractions!.assertStructure(ctx, value.value);
      ctx.allocate(4); frames.push({owner, value, complete: true});
      for (const p of [value.value.numerator, value.value.denominator]) for (const coefficient of p.coefficients) {
        ctx.allocate(4); frames.push({owner: owner.parent!, value: coefficient, complete: false});
      }
    }
  }
  scalar(ctx: ExecutionContext, value: Rational): DifferentialElement {
    demand(this.kind === 'rational', 'domain-mismatch', 'scalar requires Q owner');
    rationalField.assert(ctx, value); ctx.allocate(3);
    const result = Object.freeze({ owner: this, kind: 'scalar' as const, value });
    this.#values.add(result); return result;
  }
  fraction(ctx: ExecutionContext, value: RationalFunction<DifferentialElement>): DifferentialElement {
    demand(this.fractions !== undefined, 'domain-mismatch', 'fraction requires extension');
    this.fractions.assert(ctx, value); ctx.allocate(3);
    const result = Object.freeze({ owner: this, kind: 'fraction' as const, value });
    this.#values.add(result); return result;
  }
  fromInteger(ctx: ExecutionContext, n: bigint): DifferentialElement {
    if(this.parent&&!ctx.operationToken)return ctx.operation(()=>this.fromInteger(ctx,n));
    ctx.integer(n); const token = ctx.operationToken, unit = token !== undefined && (n === 0n || n === 1n);
    ctx.allocate(2); const pending: DifferentialField[] = [], cursor = {owner: this as DifferentialField}; let value: DifferentialElement;
    for (;;) {
      const owner = cursor.owner;
      ctx.tick(); const retained = unit ? (n === 0n ? owner.#units.get(token)?.zero : owner.#units.get(token)?.one) : undefined;
      if (retained) {owner.assert(ctx, retained); value = retained; break;}
      if (!owner.parent) {value = owner.scalar(ctx, rational(ctx, n)); owner.retainUnit(ctx, n, value); break;}
      ctx.allocate(1); pending.push(owner); cursor.owner = owner.parent;
    }
    while (pending.length) {
      ctx.tick(); const next = pending.pop()!;
      value = next.fraction(ctx, next.fractions!.fromCoefficient(ctx, value)); next.retainUnit(ctx, n, value);
    }
    return value;
  }
  private retainUnit(ctx: ExecutionContext, n: bigint, value: DifferentialElement): void {
    const token = ctx.operationToken; if (!token || n !== 0n && n !== 1n) return;
    let units = this.#units.get(token);
    if (!units) {ctx.allocate(4); units = {}; ctx.onOperationEnd(() => this.#units.delete(token)); this.#units.set(token, units);}
    ctx.allocate(1); if (n === 0n) units.zero = value; else units.one = value;
  }
  /** Only ancestors embed. Equal printed names never establish an embedding. */
  embed(ctx: ExecutionContext, a: DifferentialElement): DifferentialElement {
    if(!ctx.operationToken)return ctx.operation(()=>this.embed(ctx,a));
    demand(a?.owner instanceof DifferentialField && owners.has(a.owner), 'domain-mismatch', 'embedding source');
    a.owner.assert(ctx, a);
    const token = ctx.operationToken; ctx.allocate(1); const pending: DifferentialField[] = [];
    ctx.allocate(1); const cursor = {owner: this as DifferentialField}; let value = a;
    while (cursor.owner !== a.owner) {
      const owner = cursor.owner;
      ctx.tick(); const embeddings = token ? owner.#embeddings.get(token) : undefined;
      const retained = embeddings?.current.get(a) ?? embeddings?.previous.get(a);
      if (retained) {owner.assert(ctx, retained); value = retained; break;}
      demand(owner.parent !== undefined, 'domain-mismatch', 'not an ancestor field');
      ctx.allocate(1); pending.push(owner); cursor.owner = owner.parent;
    }
    while (pending.length) {
      ctx.tick(); const next = pending.pop()!;
      value = next.fraction(ctx, next.fractions!.fromCoefficient(ctx, value)); next.retainEmbedding(ctx, a, value);
    }
    return value;
  }
  private retainEmbedding(ctx: ExecutionContext, a: DifferentialElement, value: DifferentialElement): void {
    const token = ctx.operationToken; let embeddings = token ? this.#embeddings.get(token) : undefined;
    if (token) {
      if (!embeddings) {
        ctx.allocate(5); embeddings = {current: new WeakMap(), previous: new WeakMap(), count: 0};
        ctx.onOperationEnd(() => this.#embeddings.delete(token)); this.#embeddings.set(token, embeddings);
      }
      // Weak keys do not keep arithmetic temporaries alive. Retention capacity
      // retires an old generation and never limits the mathematical request.
      if (embeddings.count === 4096) {ctx.allocate(2); embeddings.previous = embeddings.current; embeddings.current = new WeakMap(); embeddings.count = 0;}
      ctx.allocate(2); embeddings.current.set(a, value); embeddings.count++;
    }
  }
  generator(ctx: ExecutionContext): DifferentialElement {
    demand(this.parent !== undefined, 'domain-mismatch', 'Q has no generator');
    if(!ctx.operationToken)return ctx.operation(()=>this.generator(ctx));
    let values=this.#units.get(ctx.operationToken);
    if(values?.generator){ctx.tick();return values.generator;}
    const value=this.make(ctx, [this.parent.fromInteger(ctx, 0n), this.parent.fromInteger(ctx, 1n)]);
    if(!values){this.retainUnit(ctx,0n,this.fromInteger(ctx,0n));values=this.#units.get(ctx.operationToken)!;}
    ctx.allocate(1);values.generator=value;return value;
  }
  make(ctx: ExecutionContext, numerator: readonly DifferentialElement[], denominator?: readonly DifferentialElement[]): DifferentialElement {
    demand(this.fractions !== undefined, 'domain-mismatch', 'polynomial requires extension');
    const ring = this.fractions.ring;
    return this.fraction(ctx, this.fractions.make(ctx, ring.make(ctx, numerator), denominator ? ring.make(ctx, denominator) : ring.one(ctx)));
  }
  add(ctx: ExecutionContext, a: DifferentialElement, b: DifferentialElement): DifferentialElement {
    this.assert(ctx, a); this.assert(ctx, b);
    if (a.kind === 'scalar' && b.kind === 'scalar') return this.scalar(ctx, rationalField.add(ctx, a.value, b.value));
    demand(a.kind === 'fraction' && b.kind === 'fraction', 'domain-mismatch', 'fraction operands');
    return this.fraction(ctx, this.fractions!.add(ctx, a.value, b.value));
  }
  multiply(ctx: ExecutionContext, a: DifferentialElement, b: DifferentialElement): DifferentialElement {
    this.assert(ctx, a); this.assert(ctx, b);
    if (a.kind === 'scalar' && b.kind === 'scalar') return this.scalar(ctx, rationalField.multiply(ctx, a.value, b.value));
    demand(a.kind === 'fraction' && b.kind === 'fraction', 'domain-mismatch', 'fraction operands');
    return this.fraction(ctx, this.fractions!.multiply(ctx, a.value, b.value));
  }
  negate(ctx: ExecutionContext, a: DifferentialElement): DifferentialElement {
    this.assert(ctx, a);
    return a.kind === 'scalar' ? this.scalar(ctx, rationalField.negate(ctx, a.value))
      : this.fraction(ctx, this.fractions!.negate(ctx, a.value));
  }
  subtract(ctx: ExecutionContext, a: DifferentialElement, b: DifferentialElement): DifferentialElement { return this.add(ctx, a, this.negate(ctx, b)); }
  inverse(ctx: ExecutionContext, a: DifferentialElement): DifferentialElement {
    this.assert(ctx, a);
    return a.kind === 'scalar' ? this.scalar(ctx, rationalField.inverse(ctx, a.value))
      : this.fraction(ctx, this.fractions!.inverse(ctx, a.value));
  }
  exactDivide(ctx: ExecutionContext, a: DifferentialElement, b: DifferentialElement): DifferentialElement {
    const q = this.multiply(ctx, a, this.inverse(ctx, b));
    demand(this.equal(ctx, this.multiply(ctx, q, b), a), 'verification-failed', 'differential division'); return q;
  }
  equal(ctx: ExecutionContext, a: DifferentialElement, b: DifferentialElement): boolean {
    this.assert(ctx, a); this.assert(ctx, b);
    ctx.allocate(4); const pending: [DifferentialElement, DifferentialElement][] = [[a, b]], compared = new WeakMap<object, WeakSet<object>>();
    while (pending.length) {
      ctx.tick(); const [left, right] = pending.pop()!; if (left === right) continue;
      let rights = compared.get(left); if (rights?.has(right)) continue;
      if (!rights) {ctx.allocate(2); rights = new WeakSet(); compared.set(left, rights);}
      ctx.allocate(1); rights.add(right);
      if (left.kind === 'scalar' && right.kind === 'scalar') {if (!rationalField.equal(ctx, left.value, right.value)) return false; continue;}
      demand(left.kind === 'fraction' && right.kind === 'fraction', 'domain-mismatch', 'fraction equality');
      for (const key of ['numerator', 'denominator'] as const) {
        const l = left.value[key].coefficients, r = right.value[key].coefficients; if (l.length !== r.length) return false;
        for (let i = 0; i < l.length; i++) {ctx.allocate(3); pending.push([l[i], r[i]]);}
      }
    }
    return true;
  }
  isZero(ctx: ExecutionContext, a: DifferentialElement): boolean {
    this.assert(ctx, a); return a.kind === 'scalar' ? rationalField.isZero(ctx, a.value) : this.fractions!.isZero(ctx, a.value);
  }
}
