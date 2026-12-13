// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand,type ExecutionContext} from './execution';
import type {DifferentialElement as E,DifferentialBounds} from './differential-field';
import type {CertifiedTowerView} from './recursive-certified-tower';
import {TranscendentalDomain} from './transcendental-domain';
import {FormalPrimitiveDomain} from './formal-primitive';
import {toRationalPrimitiveInput} from './exponential-sum-bridge';
import {encodeRationalDecisionWithin,decodeRationalDecisionWithin} from './rational-decision-wire';
import type {RationalDecision} from './rational-decision-internal';
import {firstLevelReductionCodecs} from './first-level-rational-reduction-codecs';
import {constantExtractionCodec,recursiveLimitedIntegrationEvidenceCodec,recursiveParametricRdeEvidenceCodec} from './recursive-rde-wire';
import {transcendentalFamilyReductionCodecs} from './transcendental-reduction-codecs';
import {TRANSCENDENTAL_RULE,verifyTranscendentalDecisionWithin,type TranscendentalDecision} from './transcendental-decision';
import {transcendentalCodecEnvelopeWithin,transcendentalArtifactBody} from './transcendental-artifact';
import {choiceCodec,deferredCodec,mappedCodec} from './stack-codec';
import * as w from './decision-wire-algebra';
import {transcendentalConditionsCodec} from './transcendental-conditions-wire';

/** Composition only: all values are rebound to the explicit native owner chain. */
function transcendentalDecisionEvidenceCodec(ctx: ExecutionContext,view: CertifiedTowerView,bounds: DifferentialBounds): w.EvidenceCodec<TranscendentalDecision> {
  return choiceCodec(ctx,(direction,value) => {
    const d=direction==='encode'?(value as TranscendentalDecision).domain:new TranscendentalDomain(ctx,view,bounds);
    demand(d.view===view,'domain-mismatch','transcendental codec expected view');
    return decisionCodec(ctx,d,bounds);
  });
}
function decisionCodec(ctx: ExecutionContext,d: TranscendentalDomain,bounds: DifferentialBounds): w.EvidenceCodec<TranscendentalDecision> {
  const view=d.view,c=firstLevelReductionCodecs(ctx,d);
  const common={rule:w.literal(ctx,TRANSCENDENTAL_RULE),input:c.e,kind:w.literal(ctx,'elementary','non-elementary'),
    stage:w.literal(ctx,'rational','logarithmic','exponential'),primitive:w.optional(c.primitive),derivative:w.optional(c.proof),conditions:transcendentalConditionsCodec(ctx,d)};
  if(view.monomial==='variable'){
    // A saved rational residue variable is a binder, never the mathematical owner.
    const rational: w.EvidenceCodec<unknown>={
      encode(value){const e=value as RationalDecision;return encodeRationalDecisionWithin(ctx,e.primitive.owner,e);},decode:value=>value,
    };
    const body=w.structure(ctx,{...common,rational});
    return mappedCodec(ctx,body,e=>e,e=>{
        const r=w.record(ctx,e.rational,['kind','version','variable','residueVariable','input','primitive','normEvidence','hermite','lrt','derivative','conditions']);
        demand(r.variable===d.t.variable&&typeof r.residueVariable==='string','domain-mismatch','rational base expected bindings');
        const owner=new FormalPrimitiveDomain(d.t.variable,r.residueVariable),input=toRationalPrimitiveInput(ctx,d.field,owner,e.input);
        const rational=decodeRationalDecisionWithin(ctx,owner,input,e.rational);ctx.allocate(18);
        return Object.freeze({...e,domain:d,rational,hermite:null,residue:null,remainder:null,polynomial:null,laurent:null,parent:null,embedding:null,obstruction:null});
      });
  }
  const residue=w.structure(ctx,{evidence:c.residue,descent:w.list(ctx,constantExtractionCodec(ctx,d.base,bounds))});
  const remainder=w.structure(ctx,{logarithms:c.primitive,derivative:c.proof,value:c.e});
  const parent=deferredCodec(ctx,()=>transcendentalDecisionEvidenceCodec(ctx,view.parent!,bounds));
  const {polynomial,laurent}=transcendentalFamilyReductionCodecs(ctx,d,recursiveLimitedIntegrationEvidenceCodec(ctx,view.parent!,bounds),recursiveParametricRdeEvidenceCodec(ctx,view.parent!,bounds));
  const body=w.structure(ctx,{...common,hermite:w.optional(c.hermite),residue:w.optional(residue),remainder:w.optional(remainder),
    polynomial:w.optional(polynomial),laurent:w.optional(laurent),parent:w.optional(parent),embedding:w.optional(c.primitive),
    obstruction:w.optional(w.structure(ctx,{kind:w.literal(ctx,'normal-residue','logarithmic-coefficient','exponential-component','parent-decision'),index:w.optional(w.integer(ctx)),level:w.integer(ctx,1)}))});
  return mappedCodec(ctx,body,e=>e,e=>{ctx.allocate(2);return Object.freeze({...e,domain:d,rational:null});});
}
export function encodeTranscendentalDecision(ctx: ExecutionContext,view: CertifiedTowerView,input: E,e: TranscendentalDecision,bounds: DifferentialBounds): unknown {
  return ctx.operation(()=>{
    verifyTranscendentalDecisionWithin(ctx,view,input,e,bounds);
    // Encoding selects each retained native domain; decoding creates fresh ones.
    return transcendentalCodecEnvelopeWithin(ctx,view,'transcendental-decision',transcendentalDecisionEvidenceCodec(ctx,view,bounds),e,bounds);
  });
}
export function decodeTranscendentalDecision(ctx: ExecutionContext,view: CertifiedTowerView,input: E,data: unknown,bounds: DifferentialBounds): TranscendentalDecision {
  return ctx.operation(()=>{
    const body=transcendentalArtifactBody(ctx,view,'transcendental-decision',data,bounds),e=transcendentalDecisionEvidenceCodec(ctx,view,bounds).decode(body);
    verifyTranscendentalDecisionWithin(ctx,view,input,e,bounds);return e;
  });
}
