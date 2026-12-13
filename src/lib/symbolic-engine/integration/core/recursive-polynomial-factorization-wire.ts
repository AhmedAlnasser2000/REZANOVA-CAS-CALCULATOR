// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { rationalField as Q } from './field';
import { checkDifferentialBounds, type DifferentialBounds } from './differential-field';
import { PolynomialRing, assertPolynomialRingOwner, type Polynomial } from './polynomial';
import { MultivariateRing } from './multivariate-polynomial';
import { checkArtifactBounds, inspectExactArtifact } from './artifact-bounds';
import { factorCoefficientDomain } from './factorization-domain';
import { normalizationInteger, normalizationKind } from './exponential-normalization-wire-values';
import { rationalFactorizationCodec } from './factorization-codecs';
import { factorConversionCodec, factorMultivariateTreeCodec, factorSparsePrimitiveCodec, factorSparseSquareFreeCodec } from './factorization-recursive-codecs';
import { verifyRecursiveFactorizationInternal, type RecursivePolynomialFactorization } from './recursive-polynomial-factorization';
import * as w from './decision-wire-algebra';
import {choiceCodec,mappedCodec,encodeStackCodecGraph} from './stack-codec';
import {recursiveArtifactGraphWriterWithin,unpackRecursiveArtifactGraph} from './recursive-artifact-graph';

/** Composition helper. Decoding grants no authority; the enclosing verifier checks the complete evidence. */
export function recursiveFactorizationEvidenceCodec<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, bounds: DifferentialBounds): w.EvidenceCodec<RecursivePolynomialFactorization<E>> {
  checkDifferentialBounds(ctx,bounds);
  const domain = factorCoefficientDomain(ctx, ring.domain), element = domain.codec(ctx), p = w.polynomial(ctx, ring, element);
  const zero = w.structure(ctx, {kind: w.literal(ctx, 'zero'), input: p});
  const base = {kind: w.literal(ctx, 'factorization'), input: p, unit: element,
    factors: w.list(ctx, w.structure(ctx, {polynomial: p, multiplicity: normalizationInteger(ctx)}))};
  const constantParts=w.structure(ctx,{...base,route:w.literal(ctx,'unit')}),constant=w.mappedCodec(ctx,constantParts,
    (value:Extract<RecursivePolynomialFactorization<E>,{route:'unit'}>)=>value,value=>{
      demand(value.factors.length===0,'verification-failed','constant factor coverage');ctx.allocate(2);return Object.freeze({...value,factors:Object.freeze([]) as readonly []});
    });
  const unitRoute=(value:unknown)=>value!==null&&typeof value==='object'&&Object.getOwnPropertyDescriptor(value,'route')?.value==='unit';
  if (domain.height === 0) {
    const rational = w.structure(ctx, {...base, route: w.literal(ctx, 'rational'), proof: rationalFactorizationCodec(ctx, new PolynomialRing(Q, ring.variable))});
    return choiceCodec<RecursivePolynomialFactorization<E>>(ctx,(direction,value)=>{if(normalizationKind(value)==='zero')return zero;
      if(unitRoute(value))return constant;
      if(direction==='decode')return rational;const v=value as RecursivePolynomialFactorization<E>;demand(v.kind==='factorization'&&v.route==='rational','verification-failed','factor wire route');
      // Encode the separately owned Q proof in its actual ring, without a printed-name ownership shortcut.
      return w.structure(ctx,{...base,route:w.literal(ctx,'rational'),proof:rationalFactorizationCodec(ctx,v.proof.input.ring)});
    });
  }
  function recursive(auxiliary: MultivariateRing<import('./rational').Rational>) {
    return w.structure(ctx, {...base, route: w.literal(ctx, 'recursive'), conversion: factorConversionCodec(ctx, auxiliary), squareFree: factorSparseSquareFreeCodec(ctx, auxiliary),
      components: w.list(ctx, w.structure(ctx, {primitive: factorSparsePrimitiveCodec(ctx, auxiliary), tree: factorMultivariateTreeCodec(ctx, auxiliary)}))});
  }
  type Recursive=Extract<RecursivePolynomialFactorization<E>,{route:'recursive'}>;
  return choiceCodec<RecursivePolynomialFactorization<E>>(ctx,(direction,value)=>{
    if(normalizationKind(value)==='zero')return zero;
    if(unitRoute(value))return constant;
    const v=value as RecursivePolynomialFactorization<E>;
    if(direction==='encode')demand(v.kind==='factorization'&&v.route==='recursive','verification-failed','factor wire route');
    const auxiliary=direction==='encode'?(v as Recursive).auxiliary:MultivariateRing.create(ctx,Q,domain.height+1),parts=recursive(auxiliary);
    return mappedCodec<ReturnType<typeof parts.decode>,Recursive>(ctx,parts,v=>v,v=>{ctx.allocate(1);return Object.freeze({...v,auxiliary});});
  });
}
export function encodeRecursivePolynomialFactorization<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, input: Polynomial<E>, decision: RecursivePolynomialFactorization<E>, bounds: DifferentialBounds): unknown {
  return ctx.operation(() => {
    checkArtifactBounds(ctx, bounds); verifyRecursiveFactorizationInternal(ctx, ring, input, decision, bounds); ctx.allocate(3);
    const writer=recursiveArtifactGraphWriterWithin(ctx),payload=writer.finish(encodeStackCodecGraph(recursiveFactorizationEvidenceCodec(ctx,ring,bounds),decision,writer));
    const data=Object.freeze({tag:'recursive-polynomial-factorization',version:2,payload});
    inspectExactArtifact(ctx, bounds, data); return data;
  });
}
export function decodeRecursivePolynomialFactorization<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, input: Polynomial<E>, data: unknown, bounds: DifferentialBounds): RecursivePolynomialFactorization<E> {
  return ctx.operation(() => {
    checkDifferentialBounds(ctx, bounds); checkArtifactBounds(ctx, bounds); inspectExactArtifact(ctx, bounds, data);
    assertPolynomialRingOwner(ctx, ring); ring.assert(ctx, input);
    const version=data!==null&&typeof data==='object'?Object.getOwnPropertyDescriptor(data,'version'):undefined;
    const graph=version!==undefined&&'value' in version&&version.value===2;
    const raw=w.record(ctx,data,graph?['tag','version','payload']:['tag','version','decision']);
    demand(raw.tag==='recursive-polynomial-factorization'&&raw.version===(graph?2:1),'invalid-input','factorization artifact version');
    const decision=recursiveFactorizationEvidenceCodec(ctx,ring,bounds).decode(graph?unpackRecursiveArtifactGraph(ctx,raw.payload,bounds):raw.decision);
    verifyRecursiveFactorizationInternal(ctx,ring,input,decision,bounds);return decision;
  });
}
