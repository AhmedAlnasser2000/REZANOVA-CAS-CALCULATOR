// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { rationalField as Q } from './field';
import { PolynomialRing } from './polynomial';
import { DifferentialField, type DifferentialBounds } from './differential-field';
import { factorCoefficientDomain , scalarFactorCoefficientDomain} from './factorization-domain';
import { coefficientSystemCodec } from './recursive-coefficient-system-wire';
import { integerRootEvidenceCodec } from './rde-wire-evidence';
import { normalizationInteger, normalizationKind } from './exponential-normalization-wire-values';
import type { RecursiveIntegerRootEvidence } from './recursive-integer-roots';
import * as w from './decision-wire-algebra';
import {choiceCodec} from './stack-codec';

/** Stored indicial evidence only; no root search is used during decoding. */
export function recursiveIntegerRootsEvidenceCodec<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, bounds: DifferentialBounds): w.EvidenceCodec<RecursiveIntegerRootEvidence<E>> {
  const input = w.polynomial(ctx, ring, factorCoefficientDomain(ctx, ring.domain).codec(ctx));
  const comparison = coefficientSystemCodec(ctx, ring.domain, bounds);
  function common(qr: PolynomialRing<import('./rational').Rational>) {
    const p = w.polynomial(ctx, qr, w.scalar(ctx)); return {input, comparison, gcds: w.list(ctx, w.bezout(ctx, p)), polynomial: p};
  }
  function finite(qr: PolynomialRing<import('./rational').Rational>, ar: PolynomialRing<import('./differential-field').DifferentialElement>) {
    const scalar = scalarFactorCoefficientDomain(ctx, ar.domain).codec(ctx), integers = integerRootEvidenceCodec(ctx, ar, scalar);
    return w.structure(ctx, {...common(qr), kind: w.literal(ctx, 'finite'), positive: integers, negative: integers,
      zero: w.literal(ctx, false, true), roots: w.list(ctx, normalizationInteger(ctx))});
  }
  return choiceCodec<RecursiveIntegerRootEvidence<E>>(ctx,(direction,value)=>{
    const e=value as RecursiveIntegerRootEvidence<E>,kind=direction==='encode'?e.kind:normalizationKind(value),qr=direction==='encode'?e.ring:new PolynomialRing(Q,ring.variable);
    if(kind==='all-integers')return w.mappedCodec(ctx,w.structure(ctx,{...common(qr),kind:w.literal(ctx,'all-integers')}),
      (v:RecursiveIntegerRootEvidence<E>)=>{demand(v.kind==='all-integers','invalid-input','indicial root outcome');return v;},
      decoded=>{ctx.allocate(2);return Object.freeze({...decoded,ring:qr});});
    demand(kind==='finite','invalid-input','indicial root outcome');
    const auxiliary=direction==='encode'?(e as Extract<typeof e,{kind:'finite'}>).auxiliary:new PolynomialRing(DifferentialField.rationals(ctx,bounds),ring.variable);
    return w.mappedCodec(ctx,finite(qr,auxiliary),
      (v:RecursiveIntegerRootEvidence<E>)=>{demand(v.kind==='finite','invalid-input','indicial root outcome');return v;},
      decoded=>{ctx.allocate(3);return Object.freeze({...decoded,ring:qr,auxiliary});});
  });
}
