// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { rationalField as Q, type ExactField } from './field';
import type { Rational } from './rational';
import { PolynomialRing } from './polynomial';
import { RationalFunctionField } from './rational-function';
import type { DifferentialBounds } from './differential-field';
import { isAlgebraicField, type AlgebraicField } from './algebraic-field';
import { verifyAlgebraicChainWithin } from './algebraic-derivative';
import { algebraicCoefficientCodec, algebraicDerivativeCodec, encodeAlgebraicSnapshotGraphWithin, verifyAlgebraicSnapshot } from './algebraic-wire';
import { algebraicCoordinates, type AlgebraicPresentation, type FunctionScalar } from './algebraic-presentation';
import type { AlgebraicIntegralModel } from './algebraic-integral-model';
import type { AlgebraicConstantSpace } from './algebraic-constant-space';
import { verifyAlgebraicConstantFieldWithin, type AlgebraicConstantField } from './algebraic-constant-field';
import { matrixInverseCodec, auxiliaryAlgebraicCodec, polynomialDenominatorCodec, algebraicIntegralBasisCodec } from './algebraic-module-wire';
import { linearEvidenceCodec } from './linear-wire';
import { coefficientSystemCodec } from './recursive-coefficient-system-wire';
import { normalizationInteger, normalizationText } from './exponential-normalization-wire-values';
import { inspectExactArtifact } from './artifact-bounds';
import { recursiveArtifactGraphWriterWithin, unpackRecursiveArtifactGraph } from './recursive-artifact-graph';
import * as w from './decision-wire-algebra';
import {codecChild,deferredCodec,encodeStackCodecGraph,stackCodec} from './stack-codec';

function presentationParts<E>(ctx: ExecutionContext, owner: ExactField<E>, auxiliary: AlgebraicField<FunctionScalar>, bounds: DifferentialBounds) {
  const scalar = algebraicCoefficientCodec(ctx, auxiliary.parent, bounds), native = algebraicCoefficientCodec(ctx, owner, bounds);
  return w.structure(ctx, {combination: w.list(ctx, normalizationInteger(ctx)), primitive: native, powers: w.list(ctx, native),
    basis: matrixInverseCodec(ctx, scalar), generatorCoordinates: w.list(ctx, w.list(ctx, scalar))});
}
function presentationCodec<E>(ctx: ExecutionContext, owner: ExactField<E>, bounds: DifferentialBounds,
  suppliedBase?:RationalFunctionField<Rational>): w.EvidenceCodec<AlgebraicPresentation<E>> {
  return stackCodec(ctx,(direction,value)=>{
    if(direction==='encode'){
      const v=value as AlgebraicPresentation<E>;return {children:[codecChild(auxiliaryAlgebraicCodec(ctx,v.auxiliary.parent,bounds),v.auxiliary),
        codecChild(presentationParts(ctx,owner,v.auxiliary,bounds),v)],finish:values=>Object.freeze({auxiliary:values[0],evidence:values[1]})};
    }
    const raw=w.record(ctx,value,['auxiliary','evidence']),base=algebraicCoordinates(ctx,owner,bounds,suppliedBase).base,
      auxiliary=auxiliaryAlgebraicCodec(ctx,base,bounds).decode(raw.auxiliary),parts=presentationParts(ctx,owner,auxiliary,bounds);
    return {children:[codecChild(parts,raw.evidence)],finish:values=>{ctx.allocate(2);return Object.freeze({...values[0] as ReturnType<typeof parts.decode>,auxiliary});}};
  });
}
const infinityCharts=new WeakMap<object,WeakMap<object,RationalFunctionField<Rational>>>();
function infinityChart(ctx:ExecutionContext,parent:object):RationalFunctionField<Rational>{
  const token=ctx.operationToken;if(!token)return new RationalFunctionField(new PolynomialRing(Q,'u'));
  let charts=infinityCharts.get(token);if(!charts){ctx.allocate(3);charts=new WeakMap();infinityCharts.set(token,charts);ctx.onOperationEnd(()=>infinityCharts.delete(token));}
  let chart=charts.get(parent);if(!chart){ctx.allocate(3);chart=new RationalFunctionField(new PolynomialRing(Q,'u'));charts.set(parent,chart);}return chart;
}
function integralModelCodec(ctx: ExecutionContext, presentation: AlgebraicField<FunctionScalar>, infinity: boolean, bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicIntegralModel> {
  function parts(field: AlgebraicField<FunctionScalar>) {
    const base = field.parent as RationalFunctionField<Rational>, scalar = w.fraction(ctx, base, w.scalar(ctx));
    return w.structure(ctx, {infinity: w.literal(ctx, infinity), transformed: w.polynomial(ctx, field.ring, scalar), denominators: polynomialDenominatorCodec(ctx, base.ring)});
  }
  return stackCodec(ctx,(direction,value)=>{
    if(direction==='encode'){
      const v=value as AlgebraicIntegralModel;return {children:[codecChild(auxiliaryAlgebraicCodec(ctx,v.field.parent,bounds),v.field),codecChild(parts(v.field),v)],
        finish:values=>Object.freeze({field:values[0],evidence:values[1]})};
    }
    const raw=w.record(ctx,value,['field','evidence']),parent=infinity?infinityChart(ctx,presentation.parent):presentation.parent,
      field=auxiliaryAlgebraicCodec(ctx,parent,bounds).decode(raw.field),codec=parts(field);
    return {children:[codecChild(codec,raw.evidence)],finish:values=>{ctx.allocate(2);return Object.freeze({...values[0] as ReturnType<typeof codec.decode>,field});}};
  });
}
function constantSpaceCodec(ctx: ExecutionContext, presentation: AlgebraicField<FunctionScalar>, infinity: AlgebraicIntegralModel, bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicConstantSpace> {
  const base = presentation.parent as RationalFunctionField<Rational>, p = w.polynomial(ctx, base.ring, w.scalar(ctx)), scalar = w.fraction(ctx, base, w.scalar(ctx));
  return w.structure(ctx, {finiteInverse: matrixInverseCodec(ctx, scalar), transition: matrixInverseCodec(ctx, scalar), degrees: w.list(ctx, w.integer(ctx, -1)),
    denominators: w.list(ctx, polynomialDenominatorCodec(ctx, (infinity.field.parent as RationalFunctionField<Rational>).ring)),
    elimination: linearEvidenceCodec(ctx, w.scalar(ctx)), vectors: w.list(ctx, w.list(ctx, p)), basis: w.list(ctx, algebraicCoefficientCodec(ctx, presentation, bounds))});
}
function constantParts<E>(ctx: ExecutionContext, owner: ExactField<E>, presentation: AlgebraicPresentation<E>, finite: AlgebraicIntegralModel,
  infinity: AlgebraicIntegralModel, numberField: AlgebraicField<Rational>, bounds: DifferentialBounds) {
  const native = algebraicCoefficientCodec(ctx, owner, bounds), base = algebraicCoefficientCodec(ctx, presentation.auxiliary.parent, bounds);
  const condition = w.structure(ctx, {kind: w.literal(ctx, 'denominator', 'nonzero'), path: normalizationText(ctx), value: native});
  return w.structure(ctx, {finiteClosure: algebraicIntegralBasisCodec(ctx, finite, bounds), infinityClosure: algebraicIntegralBasisCodec(ctx, infinity, bounds),
    space: constantSpaceCodec(ctx, presentation.auxiliary, infinity, bounds), basis: w.list(ctx, native), derivatives: w.list(ctx, algebraicDerivativeCodec(ctx, owner, bounds)),
    combination: w.list(ctx, normalizationInteger(ctx)), primitive: native, powers: w.list(ctx, native), rank: linearEvidenceCodec(ctx, base), coordinates: matrixInverseCodec(ctx, base),
    relation: w.structure(ctx, {descent: coefficientSystemCodec(ctx, presentation.auxiliary.parent, bounds), elimination: linearEvidenceCodec(ctx, w.scalar(ctx))}),
    parentCoordinates: w.list(ctx, algebraicCoefficientCodec(ctx, numberField, bounds)), conditions: w.list(ctx, condition)});
}
export function algebraicConstantFieldCodec<E>(ctx: ExecutionContext, owner: ExactField<E>, bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicConstantField<E>> {
  const p = presentationCodec(ctx, owner, bounds), number = auxiliaryAlgebraicCodec(ctx, Q, bounds);
  const parent=isAlgebraicField(owner)?deferredCodec(ctx,()=>algebraicConstantFieldCodec(ctx,owner.parent,bounds)):null;
  return stackCodec(ctx,(direction,value)=>{
    if(direction==='encode'){
      const v=value as AlgebraicConstantField<E>;ctx.allocate(6);
      const children=[codecChild(p,v.presentation),codecChild(integralModelCodec(ctx,v.presentation.auxiliary,false,bounds),v.finite),
        codecChild(integralModelCodec(ctx,v.presentation.auxiliary,true,bounds),v.infinity),codecChild(number,v.numberField),
        codecChild(constantParts(ctx,owner,v.presentation,v.finite,v.infinity,v.numberField,bounds),v)];
      if(parent)children.unshift(codecChild(parent,v.parent));
      else demand(v.parent===null,'verification-failed','constant artifact base prefix');
      return {children,finish(values){const offset=parent?1:0;return Object.freeze({parent:parent?values[0]:null,presentation:values[offset],
        finite:values[offset+1],infinity:values[offset+2],numberField:values[offset+3],evidence:values[offset+4]});}};
    }
    const raw=w.record(ctx,value,['parent','presentation','finite','infinity','numberField','evidence']);
    if(!parent)demand(raw.parent===null,'invalid-input','constant artifact base prefix');
    // Resolve the supplied native parent first. Its fresh Q(x) proof domain is
    // then the explicitly expected scalar interpretation for this prefix too.
    // Shared auxiliary evidence can reconstruct once, without identifying any
    // supplied native owners or inheriting unverified mathematical authority.
    return {children:parent?[codecChild(parent,raw.parent)]:[],finish(values){
      const parentProof=parent?values[0] as AlgebraicConstantField<unknown>:null;
      const presentation=presentationCodec(ctx,owner,bounds,parentProof?.presentation.auxiliary.parent as RationalFunctionField<Rational>|undefined).decode(raw.presentation),
        finite=integralModelCodec(ctx,presentation.auxiliary,false,bounds).decode(raw.finite),
        infinity=integralModelCodec(ctx,presentation.auxiliary,true,bounds).decode(raw.infinity),numberField=number.decode(raw.numberField),
        evidence=constantParts(ctx,owner,presentation,finite,infinity,numberField,bounds).decode(raw.evidence);
      ctx.allocate(6);return Object.freeze({...evidence,parent:parentProof,presentation,finite,infinity,numberField});
    }};
  });
}
export function encodeAlgebraicConstantField<E>(ctx: ExecutionContext, owner: ExactField<E>, proof: AlgebraicConstantField<E>, bounds: DifferentialBounds): unknown {
  return ctx.operation(() => {
    verifyAlgebraicChainWithin(ctx, owner, bounds);
    verifyAlgebraicConstantFieldWithin(ctx, owner, proof, bounds);
    const writer=recursiveArtifactGraphWriterWithin(ctx),construction=encodeAlgebraicSnapshotGraphWithin(ctx,owner,bounds,writer);
    const evidence=encodeStackCodecGraph(algebraicConstantFieldCodec(ctx,owner,bounds),proof,writer),payload=writer.finish(writer.record([['construction',construction],['evidence',evidence]]));
    ctx.allocate(3); const data = Object.freeze({tag: 'algebraic-constant-field', version: 1, payload}); inspectExactArtifact(ctx, bounds, data); return data;
  });
}
export function decodeAlgebraicConstantField<E>(ctx: ExecutionContext, owner: ExactField<E>, data: unknown, bounds: DifferentialBounds): AlgebraicConstantField<E> {
  return ctx.operation(() => {
    inspectExactArtifact(ctx, bounds, data); const raw = w.record(ctx, data, ['tag', 'version', 'payload']);
    demand(raw.tag === 'algebraic-constant-field' && raw.version === 1, 'invalid-input', 'algebraic constant artifact tag/version');
    const body = w.record(ctx, unpackRecursiveArtifactGraph(ctx, raw.payload, bounds), ['construction', 'evidence']);
    verifyAlgebraicSnapshot(ctx, owner, body.construction, bounds);
    const proof = algebraicConstantFieldCodec(ctx, owner, bounds).decode(body.evidence); verifyAlgebraicConstantFieldWithin(ctx, owner, proof, bounds); return proof;
  });
}
