// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { DifferentialField, type DifferentialElement } from './differential-field';
import type { Polynomial } from './polynomial';
import {differentialCoefficientOrder} from './differential-coefficient-order';

export interface DerivativeEvidence {
  readonly input: DifferentialElement;
  readonly derivative: DifferentialElement;
}
const producedDerivatives=new WeakMap<object,WeakMap<DifferentialElement,DifferentialElement>>();
const independentDuals=new WeakMap<object,WeakMap<DifferentialElement,Pair>>();
function arithmeticTable<T>(ctx:ExecutionContext,scopes:WeakMap<object,WeakMap<DifferentialElement,T>>):WeakMap<DifferentialElement,T>{
  const token=ctx.operationToken!;let table=scopes.get(token);
  if(!table){ctx.allocate(3);table=new WeakMap();scopes.set(token,table);ctx.onOperationEnd(()=>scopes.delete(token));}return table;
}

// Producing path: coefficient derivatives plus the polynomial chain rule.
function compute(ctx: ExecutionContext, owner: DifferentialField, a: DifferentialElement): DifferentialElement {
  const derivatives = arithmeticTable(ctx,producedDerivatives);const old=derivatives.get(a);if(old){ctx.tick();return old;}
  for (const value of differentialCoefficientOrder(ctx, owner, a)) {
    if(derivatives.has(value)){ctx.tick();continue;}
    const current = value.owner; let result: DifferentialElement;
    if (value.kind === 'scalar') result = current.fromInteger(ctx, 0n);
    else {
      const field = current.fractions!, ring = field.ring;
      const polynomial = (p: Polynomial<DifferentialElement>) => {
        ctx.allocate(p.coefficients.length);
        const coefficients = p.coefficients.map(c => derivatives.get(c)!);
        return ring.add(ctx, ring.make(ctx, coefficients), ring.multiply(ctx, ring.derivative(ctx, p), current.rule!));
      };
      const n = value.value.numerator, d = value.value.denominator;
      result = current.fraction(ctx, field.make(ctx, ring.subtract(ctx, ring.multiply(ctx, polynomial(n), d),
        ring.multiply(ctx, n, polynomial(d))), ring.multiply(ctx, d, d)));
    }
    ctx.allocate(2); derivatives.set(value, result);
  }
  return derivatives.get(a)!;
}

type Pair = readonly [DifferentialElement, DifferentialElement];
/** Independent checker: Horner evaluation in dual numbers, no derivative calls. */
function dual(ctx: ExecutionContext, owner: DifferentialField, a: DifferentialElement): Pair {
  const evaluations = arithmeticTable(ctx,independentDuals);const old=evaluations.get(a);if(old){ctx.tick();return old;}
  for (const value of differentialCoefficientOrder(ctx, owner, a)) {
    if(evaluations.has(value)){ctx.tick();continue;}
    const current = value.owner;
    if (value.kind === 'scalar') {ctx.allocate(4); evaluations.set(value, [value, current.fromInteger(ctx, 0n)]); continue;}
    const zero = current.fromInteger(ctx, 0n);
  const add = (u: Pair, v: Pair): Pair => {
    ctx.allocate(2); return [current.add(ctx, u[0], v[0]), current.add(ctx, u[1], v[1])];
  };
  const multiply = (u: Pair, v: Pair): Pair => {
    ctx.allocate(2); return [current.multiply(ctx, u[0], v[0]), current.add(ctx,
      current.multiply(ctx, u[0], v[1]), current.multiply(ctx, u[1], v[0]))];
  };
  ctx.allocate(2);
  const t: Pair = [current.generator(ctx), current.make(ctx, current.rule!.coefficients)];
  const evaluate = (p: Polynomial<DifferentialElement>): Pair => {
    ctx.allocate(2);
    let out: Pair = [zero, zero];
    for (let i = p.coefficients.length - 1; i >= 0; i--) {
      ctx.allocate(2); const c = evaluations.get(p.coefficients[i])!;
      out = add(multiply(out, t), [current.embed(ctx, c[0]), current.embed(ctx, c[1])]);
    }
    return out;
  };
  const n = evaluate(value.value.numerator), d = evaluate(value.value.denominator), inverse = current.inverse(ctx, d[0]);
  ctx.allocate(2);
    const result = multiply(n, [inverse, current.negate(ctx, current.multiply(ctx, d[1], current.multiply(ctx, inverse, inverse)))]);
    ctx.allocate(2); evaluations.set(value, result);
  }
  return evaluations.get(a)!;
}
function check(ctx: ExecutionContext, owner: DifferentialField, input: DifferentialElement, evidence: DerivativeEvidence): void {
  owner.assert(ctx, input); owner.assert(ctx, evidence.input); owner.assert(ctx, evidence.derivative);
  demand(owner.equal(ctx, input, evidence.input), 'verification-failed', 'derivative evidence input');
  const evaluated = dual(ctx, owner, input);
  demand(owner.equal(ctx, evaluated[0], input) && owner.equal(ctx, evaluated[1], evidence.derivative),
    'verification-failed', 'dual-number derivative identity');
}
export function verifyDerivative(ctx: ExecutionContext, owner: DifferentialField, input: DifferentialElement, evidence: DerivativeEvidence): void {
  ctx.operation(() => verifyDerivativeWithin(ctx, owner, input, evidence));
}
/** Composition entries preserve the caller's proof scope and cumulative budget. */
export function verifyDerivativeWithin(ctx: ExecutionContext, owner: DifferentialField, input: DifferentialElement, evidence: DerivativeEvidence): void {
  demand(ctx.operationToken !== undefined, 'invalid-input', 'derivative verification requires operation scope');
  check(ctx, owner, input, evidence);
}
export function differentiateWithin(ctx: ExecutionContext, owner: DifferentialField, input: DifferentialElement): DerivativeEvidence {
  demand(ctx.operationToken !== undefined, 'invalid-input', 'differentiation requires operation scope');
  const derivative = compute(ctx, owner, input); ctx.allocate(2);
  const evidence = Object.freeze({ input, derivative }); check(ctx, owner, input, evidence); return evidence;
}
export function differentiate(ctx: ExecutionContext, owner: DifferentialField, input: DifferentialElement): DerivativeEvidence {
  return ctx.operation(() => differentiateWithin(ctx, owner, input));
}
/** Private algorithm composition retains the enclosing proof state. A direct
 * subsidiary invocation still starts a cold operation when none exists. */
export function composeDifferentialDerivative(ctx:ExecutionContext,owner:DifferentialField,input:DifferentialElement):DerivativeEvidence{
  return ctx.operationToken?differentiateWithin(ctx,owner,input):differentiate(ctx,owner,input);
}
export function verifyComposedDifferentialDerivative(ctx:ExecutionContext,owner:DifferentialField,input:DifferentialElement,evidence:DerivativeEvidence):void{
  if(ctx.operationToken)verifyDerivativeWithin(ctx,owner,input,evidence);else verifyDerivative(ctx,owner,input,evidence);
}
