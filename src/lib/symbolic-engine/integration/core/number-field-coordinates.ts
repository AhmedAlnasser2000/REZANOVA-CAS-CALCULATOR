// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { rationalField as Q, type ExactField } from './field';
import type { Rational } from './rational';
import {checkDifferentialBounds,type DifferentialBounds} from './differential-field';
import { algebraicOwnerChain, isAlgebraicField, UnsupportedAlgebraicDomain, type AlgebraicElement, type AlgebraicField } from './algebraic-field';
import { factorCoefficientDomain } from './factorization-domain';
import { verifyAlgebraicChainWithin } from './algebraic-derivative';
import {runRecursiveExecution,resumeRecursive,type RecursiveExecution} from './recursive-execution';

/** Exact tensor power coordinates over Q. The supplied native owner is retained;
 * this is a checked conversion, not a newly trusted coefficient capability. */
export interface NumberFieldCoordinates<E> {
  readonly owner: ExactField<E>;
  readonly basis: readonly E[];
  readonly generators: readonly E[];
  coordinates(ctx: ExecutionContext, value: E): readonly Rational[];
  native(ctx: ExecutionContext, values: readonly Rational[]): E;
}
interface CoordinatePlan {
  readonly view: NumberFieldCoordinates<unknown>;
  native(ctx: ExecutionContext, values: readonly Rational[]): RecursiveExecution<unknown>;
  coordinates(ctx: ExecutionContext, value: unknown): RecursiveExecution<readonly Rational[]>;
}
function compose(ctx: ExecutionContext, owner: ExactField<unknown>, parentPlan: CoordinatePlan|null, bounds: DifferentialBounds): CoordinatePlan {
  checkDifferentialBounds(ctx,bounds);
  const parent=parentPlan?.view??null,scalar=parent?null:factorCoefficientDomain(ctx, owner);
  if (scalar && scalar.fraction!==null) throw new UnsupportedAlgebraicDomain('number-field coordinates require an owned finite extension of Q');
  const degree = isAlgebraicField(owner) ? owner.ring.degree(ctx, owner.modulus) : 1;
  const exactSize=BigInt(degree)*BigInt(parent?.basis.length??1);
  if(exactSize>BigInt(Number.MAX_SAFE_INTEGER)||exactSize>BigInt(ctx.limits.allocation))ctx.exhaust('number-field coordinate dimension');
  const size=Number(exactSize);
  ctx.degree(size); ctx.allocate(size + (parent?.generators.length ?? 0) + 6);
  const basis: unknown[] = [], generators: unknown[] = [];
  if (isAlgebraicField(owner)) {
    const field: AlgebraicField<unknown> = owner;
    let power = field.fromInteger(ctx, 1n);
    for (let i = 0; i < degree; i++) {
      for (const b of parent!.basis) basis.push(field.multiply(ctx, power, field.embed(ctx, b)));
      power = field.multiply(ctx, power, field.generator(ctx));
    }
    for (const g of parent!.generators) generators.push(owner.embed(ctx, g));
    generators.push(owner.generator(ctx));
  } else basis.push(owner.fromInteger(ctx, 1n));
  function* native(c: ExecutionContext, values: readonly Rational[]): RecursiveExecution<unknown> {
    demand(values.length === size, 'invalid-input', 'number-field complete coordinate coverage');
    for (const q of values) Q.assert(c, q);
    if (!parent) {
      const value = scalar!.fromRational(c, values[0]);
      demand(Q.equal(c, scalar!.rational(c, value), values[0]), 'verification-failed', 'number-field rational inverse conversion'); return value;
    }
    demand(isAlgebraicField(owner), 'domain-mismatch', 'number-field extension owner');
    c.allocate(degree); const n = parent.basis.length, coefficients: unknown[]=[];
    for(let i=0;i<degree;i++){
      c.allocate(n);coefficients.push(yield* resumeRecursive(parentPlan!.native(c,values.slice(i*n,(i+1)*n))));
    }
    return owner.make(c, owner.ring.make(c, coefficients));
  }
  function* coordinates(c: ExecutionContext, value: unknown): RecursiveExecution<readonly Rational[]> {
    owner.assert(c, value); c.allocate(size);
    let out: Rational[];
    if (!parent) out = [scalar!.rational(c, value)];
    else {
      demand(isAlgebraicField(owner), 'domain-mismatch', 'number-field extension owner');
      const p = (value as unknown as AlgebraicElement<unknown>).representative;
      out = []; for (let i = 0; i < degree; i++) {
        const vector=yield* resumeRecursive(parentPlan!.coordinates(c,p.coefficients[i]??owner.parent.fromInteger(c,0n)));
        for(const entry of vector){c.tick();out.push(entry);}
      }
    }
    const reconstructed=yield* resumeRecursive(native(c,out));
    demand(owner.equal(c, value, reconstructed), 'verification-failed', 'number-field coordinate reconstruction');
    return Object.freeze(out);
  }
  const view=Object.freeze({owner,basis:Object.freeze(basis),generators:Object.freeze(generators),
    coordinates:(c:ExecutionContext,value:unknown)=>runRecursiveExecution(c,coordinates(c,value)),
    native:(c:ExecutionContext,values:readonly Rational[])=>runRecursiveExecution(c,native(c,values))});
  ctx.allocate(5);return Object.freeze({view,native,coordinates});
}
export function numberFieldCoordinatesWithin<E>(ctx: ExecutionContext, owner: ExactField<E>, bounds: DifferentialBounds): NumberFieldCoordinates<E> {
  verifyAlgebraicChainWithin(ctx, owner, bounds);
  const chain=isAlgebraicField(owner)?algebraicOwnerChain(ctx,owner,bounds):null;
  let plan=compose(ctx,chain?.base??owner as ExactField<unknown>,null,bounds);
  if(chain)for(const field of chain.owners){ctx.tick();plan=compose(ctx,field,plan,bounds);}
  return plan.view as NumberFieldCoordinates<E>;
}
