// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {DifferentialBounds} from './differential-field';
import {PolynomialRing} from './polynomial';
import {normalizationInteger} from './exponential-normalization-wire-values';
import {algebraicNormalizedValueCodec} from './algebraic-normalized-value';
import {encodeNumberFieldEvidenceWithin,numberFieldEvidenceBodyWithin} from './number-field-artifact';
import {numberFieldResultantCodec} from './number-field-resultant-wire';
import {requireNumberFieldBivariateRing, verifyNumberFieldPolynomialResultantWithin, type NumberFieldBivariateRing, type NumberFieldBivariate, type NumberFieldPolynomialResultant} from './number-field-polynomial-resultant';
import * as w from './decision-wire-algebra';
import {choiceCodec,mappedCodec} from './stack-codec';

export function numberFieldPolynomialResultantCodec<E>(ctx: ExecutionContext, ring: NumberFieldBivariateRing<E>, scalar: PolynomialRing<E>, bounds: DifferentialBounds): w.EvidenceCodec<NumberFieldPolynomialResultant<E>> {
  const coefficient = algebraicNormalizedValueCodec(ctx, ring.domain.ring.domain, bounds), inner = w.polynomial(ctx, ring.domain.ring, coefficient), outer = w.polynomial(ctx, ring, inner), integer = normalizationInteger(ctx);
  const common = {inputA: outer, inputB: outer, resultant: inner}, boundary = w.structure(ctx, {...common, method: w.literal(ctx, 'boundary')}), evaluated = w.structure(ctx, {...common, method: w.literal(ctx, 'complete-specialization'), bound: integer,
    points: w.list(ctx, w.structure(ctx, {point: integer, proof: numberFieldResultantCodec(ctx, scalar, bounds)}))});
  return choiceCodec<NumberFieldPolynomialResultant<E>>(ctx,(_direction,data)=>{
    demand(data !== null && typeof data === 'object', 'invalid-input', 'polynomial resultant method'); const method = Object.getOwnPropertyDescriptor(data, 'method'); demand(method !== undefined && 'value' in method, 'invalid-input', 'polynomial resultant discriminator');
    if(method.value==='boundary')return boundary;demand(method.value==='complete-specialization','invalid-input','polynomial resultant method');
    return mappedCodec<ReturnType<typeof evaluated.decode>,Extract<NumberFieldPolynomialResultant<E>,{method:'complete-specialization'}>>(ctx,evaluated,v=>v,proof=>{ctx.allocate(1);return Object.freeze({...proof,scalarRing:scalar});});
  });
}
export function encodeNumberFieldPolynomialResultant<E>(ctx: ExecutionContext, ring: NumberFieldBivariateRing<E>, a: NumberFieldBivariate<E>, b: NumberFieldBivariate<E>, proof: NumberFieldPolynomialResultant<E>, bounds: DifferentialBounds): unknown {
  return ctx.operation(() => {
    verifyNumberFieldPolynomialResultantWithin(ctx, ring, a, b, proof, bounds); const scalar = proof.method === 'complete-specialization' ? proof.scalarRing : new PolynomialRing(ring.domain.ring.domain, ring.variable); ctx.allocate(4);
    return encodeNumberFieldEvidenceWithin(ctx,'number-field-polynomial-resultant',ring.domain.ring.domain,proof,numberFieldPolynomialResultantCodec(ctx,ring,scalar,bounds),bounds);
  });
}
export function decodeNumberFieldPolynomialResultant<E>(ctx: ExecutionContext, ring: NumberFieldBivariateRing<E>, a: NumberFieldBivariate<E>, b: NumberFieldBivariate<E>, data: unknown, bounds: DifferentialBounds): NumberFieldPolynomialResultant<E> {
  return ctx.operation(() => {
    const body=numberFieldEvidenceBodyWithin(ctx,'number-field-polynomial-resultant',ring.domain.ring.domain,data,bounds);
    requireNumberFieldBivariateRing(ctx,ring,bounds);
    ring.assert(ctx, a); ring.assert(ctx, b);
    const scalar=new PolynomialRing(ring.domain.ring.domain,ring.variable),proof=numberFieldPolynomialResultantCodec(ctx,ring,scalar,bounds).decode(body);verifyNumberFieldPolynomialResultantWithin(ctx,ring,a,b,proof,bounds);return proof;
  });
}
