// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Recursive polynomial-part constant extraction; never evaluate at a point. */
import { demand, type ExecutionContext } from './execution';
import { rationalField as Q } from './field';
import type { Rational } from './rational';
import type { DifferentialField, DifferentialElement as E } from './differential-field';
import { polynomialDivide, verifyDivision, type Division } from './polynomial-division';
import { recursiveFraction } from './recursive-rde-poles';

export interface RecursiveConstantExtraction {
  readonly input: E;
  readonly division: Division<E> | null;
  readonly parent: RecursiveConstantExtraction | null;
  readonly constant: Rational;
}
export function extractRecursiveConstant(ctx: ExecutionContext, owner: DifferentialField, input: E): RecursiveConstantExtraction {
  ctx.allocate(1); const pending: {input: E; division: Division<E>}[] = [];
  let current = owner, value = input;
  while (current.kind !== 'rational') {
    current.assert(ctx, value); const f = recursiveFraction(ctx, current, value), division = polynomialDivide(ctx, current.fractions!.ring, f.numerator, f.denominator);
    ctx.allocate(3); pending.push({input: value, division}); current = current.parent!;
    value = division.quotient.coefficients[0] ?? current.fromInteger(ctx, 0n);
  }
  current.assert(ctx, value); demand(value.kind === 'scalar', 'domain-mismatch', 'recursive scalar constant'); ctx.allocate(4);
  let result: RecursiveConstantExtraction = Object.freeze({input: value, division: null, parent: null, constant: value.value});
  while (pending.length) {ctx.tick(); const frame = pending.pop()!; ctx.allocate(4); result = Object.freeze({...frame, parent: result, constant: result.constant});}
  return result;
}
export function verifyRecursiveConstantExtraction(ctx: ExecutionContext, owner: DifferentialField, input: E, e: RecursiveConstantExtraction): void {
  let current = owner, value = input, proof = e;
  for (;;) {
  const owner = current, input = value, e = proof;
  owner.assert(ctx, input); demand(owner.equal(ctx, input, e.input), 'verification-failed', 'recursive constant expected input'); Q.assert(ctx, e.constant);
  if (owner.kind === 'rational') {
    demand(input.kind === 'scalar' && e.division === null && e.parent === null && Q.equal(ctx, input.value, e.constant), 'verification-failed', 'recursive scalar extraction'); return;
  }
  const f = recursiveFraction(ctx, owner, input);
  demand(e.division !== null && e.parent !== null, 'verification-failed', 'complete recursive constant coverage');
  verifyDivision(ctx, owner.fractions!.ring, f.numerator, f.denominator, e.division);
  demand(Q.equal(ctx, e.parent.constant, e.constant), 'verification-failed', 'recursive constant mapping');
  ctx.tick(); current = owner.parent!; value = e.division.quotient.coefficients[0] ?? current.fromInteger(ctx, 0n); proof = e.parent;
  }
}
