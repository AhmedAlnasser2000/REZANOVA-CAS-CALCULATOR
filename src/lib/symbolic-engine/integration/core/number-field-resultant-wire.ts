// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Explicit expected-owner scalar-resultant replay, with complete construction
 * binding. Indexed Brown evidence retains its original separate codecs. */
import {demand, type ExecutionContext} from './execution';
import type {DifferentialBounds} from './differential-field';
import {checkDifferentialBounds} from './differential-field';
import type {Polynomial, PolynomialRing} from './polynomial';
import {encodeNumberFieldEvidenceWithin,numberFieldEvidenceBodyWithin} from './number-field-artifact';
import {algebraicNormalizedValueCodec} from './algebraic-normalized-value';
import {verifyNumberFieldModularResultantWithin, type NumberFieldModularResultant} from './number-field-modular-resultant';
import * as w from './decision-wire-algebra';
import {choiceCodec} from './stack-codec';

export function numberFieldResultantCodec<E>(ctx: ExecutionContext, r: PolynomialRing<E>, bounds: DifferentialBounds): w.EvidenceCodec<NumberFieldModularResultant<E>> {
  const coefficient = algebraicNormalizedValueCodec(ctx, r.domain, bounds), p = w.polynomial(ctx, r, coefficient), common = {inputA: p, inputB: p, resultant: coefficient};
  const boundary = w.structure(ctx, {...common, method: w.literal(ctx, 'boundary')}), zero = w.structure(ctx, {...common, method: w.literal(ctx, 'common-factor'), factor: p, quotientA: p, quotientB: p});
  const nonzero = w.structure(ctx, {...common, method: w.literal(ctx, 'modular-lu'), permutation: w.list(ctx, w.integer(ctx)), lower: w.list(ctx, w.list(ctx, coefficient)), upper: w.list(ctx, w.list(ctx, coefficient)), inverses: w.list(ctx, coefficient)});
  return choiceCodec<NumberFieldModularResultant<E>>(ctx,(_direction,data)=>{
    demand(data !== null && typeof data === 'object', 'invalid-input', 'resultant discriminator'); const descriptor = Object.getOwnPropertyDescriptor(data, 'method');
    demand(descriptor !== undefined && 'value' in descriptor, 'invalid-input', 'resultant evidence method');
    if(descriptor.value==='boundary')return boundary;if(descriptor.value==='common-factor')return zero;
    demand(descriptor.value==='modular-lu','invalid-input','resultant evidence method');return nonzero;
  });
}
export function encodeNumberFieldModularResultant<E>(ctx: ExecutionContext, r: PolynomialRing<E>, a: Polynomial<E>, b: Polynomial<E>, proof: NumberFieldModularResultant<E>, bounds: DifferentialBounds): unknown {
  return ctx.operation(() => {
    checkDifferentialBounds(ctx, bounds); verifyNumberFieldModularResultantWithin(ctx, r, a, b, proof, bounds);
    return encodeNumberFieldEvidenceWithin(ctx,'number-field-modular-resultant',r.domain,proof,numberFieldResultantCodec(ctx,r,bounds),bounds);
  });
}
export function decodeNumberFieldModularResultant<E>(ctx: ExecutionContext, r: PolynomialRing<E>, a: Polynomial<E>, b: Polynomial<E>, data: unknown, bounds: DifferentialBounds): NumberFieldModularResultant<E> {
  return ctx.operation(() => {
    checkDifferentialBounds(ctx,bounds);const body=numberFieldEvidenceBodyWithin(ctx,'number-field-modular-resultant',r.domain,data,bounds);
    const proof=numberFieldResultantCodec(ctx,r,bounds).decode(body);verifyNumberFieldModularResultantWithin(ctx,r,a,b,proof,bounds);return proof;
  });
}
