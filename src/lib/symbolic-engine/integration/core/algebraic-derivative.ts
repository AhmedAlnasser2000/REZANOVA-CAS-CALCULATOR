// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import type { ExactField } from './field';
import type { Polynomial } from './polynomial';
import type { Bezout } from './polynomial-division';
import { factorCoefficientDomain } from './factorization-domain';
import {checkDifferentialBounds,type DifferentialBounds} from './differential-field';
import { algebraicHeight, isAlgebraicField, verifyAlgebraicConstructionWithin, type AlgebraicElement, type AlgebraicField } from './algebraic-field';
import { reuseAlgebraicVerification } from './algebraic-proof-reuse';

export interface AlgebraicGeneratorDerivative<E> {
  readonly coefficients: readonly AlgebraicDerivative<E>[];
  readonly separant: AlgebraicElement<E>;
  readonly inverse: AlgebraicElement<E>;
  readonly bezout: Bezout<E>;
  readonly derivative: AlgebraicElement<E>;
}
export type AlgebraicDerivative<E> = Readonly<{input: E; derivative: E} & (
  {kind: 'base'} | {kind: 'embedded'; coefficient: AlgebraicDerivative<unknown> | null} |
  {kind: 'algebraic'; rule: AlgebraicGeneratorDerivative<unknown>; coefficients: readonly AlgebraicDerivative<unknown>[]})>;
export function verifyAlgebraicChainWithin<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds): void {
  algebraicHeight(ctx, field, bounds);
  ctx.allocate(1); const chain: AlgebraicField<unknown>[] = [];
  for (let owner = field as ExactField<unknown>; isAlgebraicField(owner); owner = owner.parent) {ctx.tick(); ctx.allocate(1); chain.push(owner);}
  while (chain.length) {
    const owner = chain.pop()!;
    reuseAlgebraicVerification(ctx, 'construction-chain', owner, owner, bounds, () =>
      verifyAlgebraicConstructionWithin(ctx, owner.ring, owner.construction.relation, owner.construction, bounds));
  }
}
function baseDerivative<E>(ctx: ExecutionContext, field: ExactField<E>, value: E, bounds: DifferentialBounds): E {
  checkDifferentialBounds(ctx,bounds);
  field.assert(ctx, value); const base = factorCoefficientDomain(ctx, field);
  if (!base.fraction) return field.fromInteger(ctx, 0n);
  const f = base.fraction.read(ctx, value), r = base.fraction.ring;
  // Independent quotient/dual-number rule; coefficients here are owned rationals.
  return base.fraction.make(ctx, r.subtract(ctx, r.multiply(ctx, r.derivative(ctx, f.numerator), f.denominator),
    r.multiply(ctx, f.numerator, r.derivative(ctx, f.denominator))), r.multiply(ctx, f.denominator, f.denominator));
}
function evaluate<E>(ctx: ExecutionContext, field: AlgebraicField<E>, p: Polynomial<E>): AlgebraicElement<E> {
  return field.make(ctx, p);
}
/** Horner in dual numbers, independent of the field differentiation producer. */
function dual<E>(ctx: ExecutionContext, field: AlgebraicField<E>, coefficients: readonly AlgebraicDerivative<E>[], tangent: AlgebraicElement<E>) {
  let value = field.fromInteger(ctx, 0n), derivative = value;
  const alpha = field.generator(ctx);
  for (let i = coefficients.length - 1; i >= 0; i--) {
    derivative = field.add(ctx, field.add(ctx, field.multiply(ctx, derivative, alpha), field.multiply(ctx, value, tangent)), field.embed(ctx, coefficients[i].derivative));
    value = field.add(ctx, field.multiply(ctx, value, alpha), field.embed(ctx, coefficients[i].input));
  }
  return {value, derivative};
}
export function differentiateAlgebraicWithin<E>(ctx: ExecutionContext, field: ExactField<E>, input: E, bounds: DifferentialBounds): AlgebraicDerivative<E> {
  field.assert(ctx, input); algebraicHeight(ctx, field, bounds);
  type Frame = {field: ExactField<unknown>; input: unknown; complete: boolean};
  ctx.allocate(5); const pending: Frame[] = [{field: field as ExactField<unknown>, input, complete: false}], results = new Map<ExactField<unknown>, Map<unknown, AlgebraicDerivative<unknown>>>();
  const get = (owner: ExactField<unknown>, value: unknown) => results.get(owner)?.get(value);
  const retain = (owner: ExactField<unknown>, value: unknown, proof: AlgebraicDerivative<unknown>) => {
    let cache = results.get(owner); if (!cache) {ctx.allocate(2); cache = new Map(); results.set(owner, cache);} ctx.allocate(2); cache.set(value, proof);
  };
  while (pending.length) {
    ctx.tick(); const frame = pending.pop()!, owner = frame.field; if (get(owner, frame.input)) continue;
    owner.assert(ctx, frame.input);
    if (!isAlgebraicField(owner)) {ctx.allocate(3); retain(owner, frame.input, Object.freeze({kind: 'base', input: frame.input, derivative: baseDerivative(ctx, owner, frame.input, bounds)})); continue;}
    const value = frame.input as AlgebraicElement<unknown>, cs = value.representative.coefficients;
    if (!frame.complete) {
      ctx.allocate(4); pending.push({...frame, complete: true});
      for (let i = cs.length - 1; i >= 0; i--) {ctx.allocate(4); pending.push({field: owner.parent, input: cs[i], complete: false});}
      if (cs.length > 1) for (const c of owner.modulus.coefficients) {ctx.allocate(4); pending.push({field: owner.parent, input: c, complete: false});}
      continue;
    }
    if (cs.length <= 1) {
      const coefficient = cs.length ? get(owner.parent, cs[0])! : null; ctx.allocate(4);
      retain(owner, value, Object.freeze({kind: 'embedded', input: value, derivative: coefficient ? owner.embed(ctx, coefficient.derivative) : owner.fromInteger(ctx, 0n), coefficient})); continue;
    }
    const r = owner.ring; ctx.allocate(owner.modulus.coefficients.length + cs.length + 7);
    const rc = Object.freeze(owner.modulus.coefficients.map(c => get(owner.parent, c)!));
    const separant = evaluate(ctx, owner, r.derivative(ctx, owner.modulus)), unit = owner.inverseEvidence(ctx, separant);
    const coefficientDerivative = r.make(ctx, rc.map(c => c.derivative));
    const derivative = owner.negate(ctx, owner.multiply(ctx, owner.make(ctx, coefficientDerivative), unit.inverse));
    const rule = Object.freeze({coefficients: rc, separant, inverse: unit.inverse, bezout: unit.bezout, derivative});
    const coefficients = Object.freeze(cs.map(c => get(owner.parent, c)!)), parts = owner.make(ctx, r.make(ctx, coefficients.map(c => c.derivative)));
    const out = owner.add(ctx, parts, owner.multiply(ctx, owner.make(ctx, r.derivative(ctx, value.representative)), derivative));
    retain(owner, value, Object.freeze({kind: 'algebraic', input: value, derivative: out, rule, coefficients}));
  }
  const result = get(field as ExactField<unknown>, input)! as AlgebraicDerivative<E>;
  verifyAlgebraicDerivativeWithin(ctx, field, input, result, bounds); return result;
}
export function verifyAlgebraicDerivativeWithin<E>(ctx: ExecutionContext, field: ExactField<E>, input: E,
  proof: AlgebraicDerivative<E>, bounds: DifferentialBounds): void {
  type Frame = {field: ExactField<unknown>; input: unknown; proof: AlgebraicDerivative<unknown>; complete: boolean};
  ctx.allocate(5); const pending: Frame[] = [{field: field as ExactField<unknown>, input, proof, complete: false}], checked = new Map<ExactField<unknown>, Map<unknown, Set<object>>>();
  const remember = (frame: Frame) => {
    if (!Object.isFrozen(frame.proof)) return;
    let inputs = checked.get(frame.field); if (!inputs) {ctx.allocate(2); inputs = new Map(); checked.set(frame.field, inputs);}
    let proofs = inputs.get(frame.input); if (!proofs) {ctx.allocate(2); proofs = new Set(); inputs.set(frame.input, proofs);} ctx.allocate(1); proofs.add(frame.proof);
  };
  while (pending.length) {
    ctx.tick(); const frame = pending.pop()!, owner = frame.field, current = frame.proof;
    if (checked.get(owner)?.get(frame.input)?.has(current)) continue;
    demand(current !== null && typeof current === 'object', 'verification-failed', 'algebraic derivative evidence');
    owner.assert(ctx, frame.input); owner.assert(ctx, current.derivative);
    demand(owner.equal(ctx, current.input, frame.input), 'verification-failed', 'algebraic derivative input');
    if (!isAlgebraicField(owner)) {
      algebraicHeight(ctx, owner, bounds);
      demand(current.kind === 'base' && owner.equal(ctx, current.derivative, baseDerivative(ctx, owner, frame.input, bounds)), 'verification-failed', 'base derivative'); remember(frame); continue;
    }
    const value = frame.input as AlgebraicElement<unknown>;
    if (current.kind === 'embedded') {
      demand(value.representative.coefficients.length <= 1, 'verification-failed', 'embedded derivative input');
      if (current.coefficient === null) {
        demand(value.representative.coefficients.length === 0 && owner.isZero(ctx, current.derivative as AlgebraicElement<unknown>), 'verification-failed', 'embedded zero derivative'); remember(frame); continue;
      }
      demand(value.representative.coefficients.length === 1, 'verification-failed', 'embedded coefficient coverage');
      if (!frame.complete) {
        ctx.allocate(10); pending.push({...frame, complete: true}, {field: owner.parent, input: value.representative.coefficients[0], proof: current.coefficient, complete: false}); continue;
      }
      demand(owner.equal(ctx, owner.embed(ctx, current.coefficient.derivative), current.derivative as AlgebraicElement<unknown>), 'verification-failed', 'embedded derivative identity'); remember(frame); continue;
    }
    demand(current.kind === 'algebraic', 'verification-failed', 'algebraic derivative kind'); const rule = current.rule;
    if (!frame.complete) {
      ctx.allocate(5); pending.push({...frame, complete: true});
      const children = (p: Polynomial<unknown>, cs: readonly AlgebraicDerivative<unknown>[]) => {
        demand(Array.isArray(cs) && p.coefficients.length === cs.length, 'verification-failed', 'derivative coefficient coverage');
        for (let i = cs.length - 1; i >= 0; i--) {ctx.allocate(5); pending.push({field: owner.parent, input: p.coefficients[i], proof: cs[i], complete: false});}
      };
      children(value.representative, current.coefficients); children(owner.modulus, rule.coefficients); continue;
    }
    demand(owner.equal(ctx, rule.separant, owner.make(ctx, owner.ring.derivative(ctx, owner.modulus))), 'verification-failed', 'generator separant');
    owner.verifyInverse(ctx, rule.separant, rule.inverse, rule.bezout);
    const relation = dual(ctx, owner, rule.coefficients, rule.derivative);
    demand(owner.isZero(ctx, relation.value) && owner.isZero(ctx, relation.derivative), 'verification-failed', 'differentiated defining relation');
    const result = dual(ctx, owner, current.coefficients, rule.derivative);
    demand(owner.equal(ctx, result.value, value) && owner.equal(ctx, result.derivative, current.derivative as AlgebraicElement<unknown>),
      'verification-failed', 'algebraic dual-number derivative'); remember(frame);
  }
}
export function differentiateAlgebraic<E>(ctx: ExecutionContext, field: ExactField<E>, input: E, bounds: DifferentialBounds) {
  return ctx.operation(() => { verifyAlgebraicChainWithin(ctx, field, bounds); return differentiateAlgebraicWithin(ctx, field, input, bounds); });
}
export function verifyAlgebraicDerivative<E>(ctx: ExecutionContext, field: ExactField<E>, input: E, target: E,
  proof: AlgebraicDerivative<E>, bounds: DifferentialBounds): void {
  ctx.operation(() => {
    verifyAlgebraicChainWithin(ctx, field, bounds); verifyAlgebraicDerivativeWithin(ctx, field, input, proof, bounds);
    demand(field.equal(ctx, proof.derivative, target), 'verification-failed', 'explicit algebraic derivative target');
  });
}
