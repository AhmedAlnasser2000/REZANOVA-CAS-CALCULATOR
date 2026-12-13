// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { AlgebraError, demand, type ExecutionContext } from './execution';
import { rationalField as Q, type ExactField } from './field';
import { DifferentialField, assertDifferentialFieldOwner } from './differential-field';
import { fractionCoefficient, type FractionCoefficient } from './fraction-coefficient';
import { rational, type Rational } from './rational';
import type { EvidenceCodec } from './decision-wire-algebra';
import * as w from './decision-wire-algebra';

export class UnsupportedFactorizationDomain extends AlgebraError {
  constructor() { super('domain-mismatch', 'unsupported factorization coefficient domain'); this.name = 'UnsupportedFactorizationDomain'; }
}
export interface FactorCoefficientDomain<E> {
  readonly field: ExactField<E>;
  readonly height: number;
  readonly child: FactorCoefficientDomain<unknown> | null;
  readonly fraction: FractionCoefficient<E, unknown> | null;
  rational(ctx: ExecutionContext, value: E): Rational;
  fromRational(ctx: ExecutionContext, value: Rational): E;
  codec(ctx: ExecutionContext): EvidenceCodec<E>;
}
const domainScopes=new WeakMap<object,WeakMap<object,FactorCoefficientDomain<unknown>>>();
const codecScopes=new WeakMap<object,WeakMap<object,EvidenceCodec<unknown>>>();
function scalarDomain<E>(ctx: ExecutionContext, field: ExactField<E>): FactorCoefficientDomain<E> | null {
  if (field === Q as unknown as ExactField<E>) {
    return Object.freeze({field, height: 0, child: null, fraction: null,
      rational(c: ExecutionContext, v: E) { field.assert(c, v); return v as unknown as Rational; },
      fromRational(c: ExecutionContext, v: Rational) { Q.assert(c, v); return v as unknown as E; },
      codec: w.scalar as unknown as (c: ExecutionContext) => EvidenceCodec<E>});
  }
  if (field instanceof DifferentialField && field.kind === 'rational') {
    assertDifferentialFieldOwner(ctx, field);
    const from = (c: ExecutionContext, v: Rational) => field.scalar(c, v) as E;
    const read = (c: ExecutionContext, v: E) => {
      field.assert(c, v as Parameters<typeof field.assert>[1]);
      const value = v as Parameters<typeof field.assert>[1]; demand(value.kind === 'scalar', 'domain-mismatch', 'rational wrapper'); return value.value;
    };
    return Object.freeze({field, height: 0, child: null, fraction: null, rational: read, fromRational: from,
      codec(c: ExecutionContext) { return {encode(v: E) { return w.scalar(c).encode(read(c, v)); }, decode(v: unknown) { return from(c, w.scalar(c).decode(v)); }}; }});
  }
  return null;
}
function project(ctx: ExecutionContext, root: FactorCoefficientDomain<unknown>, input: unknown): Rational {
  type Frame = {domain: FactorCoefficientDomain<unknown>; value: unknown; complete: boolean};
  ctx.allocate(4); const frames: Frame[] = [{domain: root, value: input, complete: false}], results = new Map<unknown, Rational>();
  while (frames.length) {
    ctx.tick(); const {domain, value, complete} = frames.pop()!;
    if (results.has(value)) continue;
    if (!domain.fraction) {ctx.allocate(2); results.set(value, domain.rational(ctx, value)); continue;}
    const f = domain.fraction.read(ctx, value);
    demand(f.numerator.coefficients.length <= 1 && f.denominator.coefficients.length === 1, 'domain-mismatch', 'nonconstant rational projection');
    if (!f.numerator.coefficients.length) {ctx.allocate(2); results.set(value, rational(ctx, 0n)); continue;}
    const n = f.numerator.coefficients[0], d = f.denominator.coefficients[0];
    if (complete) {ctx.allocate(2); results.set(value, Q.multiply(ctx, results.get(n)!, Q.inverse(ctx, results.get(d)!)));}
    else {
      ctx.allocate(9); frames.push({domain, value, complete: true}, {domain: domain.child!, value: d, complete: false}, {domain: domain.child!, value: n, complete: false});
    }
  }
  return results.get(input)!;
}
function embed(ctx: ExecutionContext, root: FactorCoefficientDomain<unknown>, value: Rational): unknown {
  ctx.allocate(1); const chain: FactorCoefficientDomain<unknown>[] = []; let domain = root;
  while (domain.fraction) {ctx.tick(); ctx.allocate(1); chain.push(domain); domain = domain.child!;}
  let out = domain.fromRational(ctx, value);
  while (chain.length) {ctx.tick(); const fraction = chain.pop()!.fraction!; out = fraction.make(ctx, fraction.ring.constant(ctx, out), fraction.ring.one(ctx));}
  return out;
}
function coefficientCodec(ctx: ExecutionContext, root: FactorCoefficientDomain<unknown>): EvidenceCodec<unknown> {
  if(!ctx.operationToken)return ctx.operation(()=>coefficientCodec(ctx,root));
  const token=ctx.operationToken;let codecs=codecScopes.get(token);
  if(!codecs){ctx.allocate(3);codecs=new WeakMap();codecScopes.set(token,codecs);ctx.onOperationEnd(()=>codecScopes.delete(token));}
  const saved=codecs.get(root.field);if(saved){ctx.tick();return saved;}
  ctx.allocate(1); const chain: FactorCoefficientDomain<unknown>[] = []; let domain = root;
  while (domain.fraction&&!codecs.has(domain.field)) {ctx.tick(); ctx.allocate(1); chain.push(domain); domain = domain.child!;}
  let codec = codecs.get(domain.field)??domain.codec(ctx);
  while (chain.length) {
    ctx.tick();const current=chain.pop()!; const fraction = current.fraction!, p = w.polynomial(ctx, fraction.ring, codec), parts = w.structure(ctx, {numerator: p, denominator: p});
    codec = w.mappedCodec(ctx, parts, value => fraction.read(ctx, value), f => {
      const result = fraction.make(ctx, f.numerator, f.denominator), back = fraction.read(ctx, result);
      demand(fraction.ring.equal(ctx, f.numerator, back.numerator) && fraction.ring.equal(ctx, f.denominator, back.denominator), 'invalid-input', 'noncanonical factorization coefficient'); return result;
    });
    ctx.allocate(2);codecs.set(current.field,codec);
  }
  return codec;
}
export function factorCoefficientDomain<E>(ctx: ExecutionContext, field: ExactField<E>): FactorCoefficientDomain<E> {
  ctx.tick();
  if(!ctx.operationToken)return ctx.operation(()=>factorCoefficientDomain(ctx, field));
  const token=ctx.operationToken;let domains=domainScopes.get(token);
  if(!domains){ctx.allocate(3);domains=new WeakMap();domainScopes.set(token,domains);ctx.onOperationEnd(()=>domainScopes.delete(token));}
  type Entry = {field: ExactField<unknown>; fraction: FractionCoefficient<unknown, unknown>};
  ctx.allocate(3); const chain: Entry[] = [], seen = new Set<object>(); let current = field as ExactField<unknown>, result: FactorCoefficientDomain<unknown>;
  for (;;) {
    ctx.tick(); demand(!seen.has(current), 'domain-mismatch', 'cyclic factorization coefficient domain'); ctx.allocate(1); seen.add(current);
    const previous=domains.get(current);if(previous){result=previous;break;}
    const scalar = scalarDomain(ctx, current); if (scalar) {result = scalar; break;}
    const fraction = fractionCoefficient(current); if (!fraction) throw new UnsupportedFactorizationDomain();
    ctx.allocate(3); chain.push({field: current, fraction}); current = fraction.ring.domain;
  }
  while (chain.length) {
    ctx.tick(); const {field: owner, fraction} = chain.pop()!, child = result; ctx.allocate(7);
    const view: FactorCoefficientDomain<unknown> = {field: owner, height: child.height + 1, child, fraction,
      rational: (c, v) => project(c, view, v), fromRational: (c, v) => embed(c, view, v), codec: c => coefficientCodec(c, view)};
    result = Object.freeze(view);
    ctx.allocate(2);domains.set(owner,result);
  }
  return result as FactorCoefficientDomain<E>;
}
/** Domain restrictions are mathematical assertions, independent of descriptive
 * construction height and of all resource profiles. */
export function scalarFactorCoefficientDomain<E>(ctx:ExecutionContext,field:ExactField<E>):FactorCoefficientDomain<E>{
  const domain=factorCoefficientDomain(ctx,field);demand(domain.fraction===null&&domain.child===null,'domain-mismatch','rational scalar coefficient domain');return domain;
}
export function rationalBaseFactorCoefficientDomain<E>(ctx:ExecutionContext,field:ExactField<E>):FactorCoefficientDomain<E>{
  const domain=factorCoefficientDomain(ctx,field);
  demand(domain.fraction===null||domain.child!==null&&domain.child.fraction===null,'domain-mismatch','rational scalar or single rational-variable coefficient domain');return domain;
}
