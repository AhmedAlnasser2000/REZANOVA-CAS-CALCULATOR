// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Serial deep acceptance uses the same parent watchdog as the retained corpus.
 * Mathematical assertions are independent fixtures, never timing assertions. */
import {ExecutionContext} from '../execution';
import {deepCertifiedTower,deepCrossLevelPrimitive,type DeepTowerKind} from './construction-height-support';
import {deepAlgebraicFixture} from './construction-height-algebraic-support';
import {differentiateWithin} from '../differential-derivative';
import {produceCompactTranscendentalDecisionCandidate,checkCompactTranscendentalDecisionCandidate} from '../transcendental-negative-evidence';
import {encodeCompactTranscendentalElementary,decodeCompactTranscendentalElementary} from '../transcendental-elementary-wire';
import {encodeCompactTranscendentalNegative,decodeCompactTranscendentalNegative} from '../transcendental-negative-wire';
import {produceAlgebraicCandidate,checkAlgebraicCandidate} from '../algebraic-decision';
import {constructCompactAlgebraicCandidateWithin,checkCompactAlgebraicCandidateWithin} from '../algebraic-elementary-evidence';
import {encodeCompactAlgebraicElementary,decodeCompactAlgebraicElementary} from '../algebraic-elementary-wire';
import {encodeAlgebraicDecision,decodeAlgebraicDecision} from '../algebraic-decision-wire';
import type {PerformanceEvent} from './performance-watchdog';
import {runDeepSubsidiaryWorkload} from './construction-height-subsidiary-workload';

export type DeepMeasure=<T>(stage:string,sample:number,ctx:ExecutionContext,run:()=>T)=>T;
export function runConstructionHeightWorkload(fixture:string,measure:DeepMeasure,send:(event:PerformanceEvent)=>void,fresh:()=>ExecutionContext):void{
 const match=/^construction-height-(16|32)-(exponential|logarithm|mixed-exp-first|mixed-log-first|cross-levels|logarithmic-primitive|algebraic-positive|algebraic-negative|residue|polynomial|laurent|family|inconsistent|limited|primitive|hyperexponential|dependent)$/.exec(fixture);
 if(!match)throw Error('unknown construction-height acceptance fixture');const height=Number(match[1]),kind=match[2];
 if(['family','inconsistent','limited','primitive','hyperexponential','dependent'].includes(kind))return runDeepSubsidiaryWorkload(fixture,height,kind,measure,send,fresh);
 for(let sample=-2;sample<5;sample++){
  send({event:'cycle-started',fixture,sample});const ctx=fresh();let data:unknown;
  if(kind.startsWith('algebraic-')){
   const negative=kind==='algebraic-negative',s=measure('construction',sample,ctx,()=>deepAlgebraicFixture(height,negative,ctx)),
     candidate=measure('solving',sample,ctx,()=>produceAlgebraicCandidate(ctx,s.curve,s.input,s.bounds));
   if(negative){
    const proof=measure('checking',sample,ctx,()=>checkAlgebraicCandidate(ctx,s.curve,s.input,candidate,s.bounds));
    if(proof.kind!=='non-elementary'||proof.reason!=='nonzero-holomorphic-remainder')throw Error('known holomorphic obstruction');
    data=measure('encoding',sample,ctx,()=>encodeAlgebraicDecision(ctx,s.curve,s.input,proof,s.bounds));
    const replayCtx=fresh();measure('decoding',sample,replayCtx,()=>{
     const replay=decodeAlgebraicDecision(replayCtx,s.curve,s.input,structuredClone(data),s.bounds);
     if(replay.kind!=='non-elementary'||replay.reason!==proof.reason)throw Error('deep algebraic obstruction replay');
    });
   }else{
    if(candidate.kind!=='elementary'||s.constants.basis.length!==2||!s.owner.equal(ctx,candidate.primitive.fieldPart,s.expected))throw Error('known hidden-constant primitive');
    const proof=measure('checking',sample,ctx,()=>ctx.operation(()=>checkCompactAlgebraicCandidateWithin(ctx,s.curve,s.input,
      constructCompactAlgebraicCandidateWithin(ctx,s.curve,s.input,candidate.primitive,s.bounds),s.bounds)));
    data=measure('encoding',sample,ctx,()=>encodeCompactAlgebraicElementary(ctx,s.curve,s.input,proof,s.bounds));
    const replayCtx=fresh();measure('decoding',sample,replayCtx,()=>{
     const replay=decodeCompactAlgebraicElementary(replayCtx,s.curve,s.input,structuredClone(data),s.bounds);
     if(!s.owner.equal(replayCtx,replay.primitive.fieldPart,s.expected))throw Error('deep algebraic primitive replay');
    });
   }
  }else if(['residue','polynomial','laurent'].includes(kind)){
   const s=measure('construction',sample,ctx,()=>{
    const s=deepCertifiedTower(height,'exponential',ctx),f=s.owner;let first=s.view;while(first.parent?.parent!==null)first=first.parent!;
    const t=first.owner.generator(ctx),x=first.owner.embed(ctx,s.x);let value;
    if(kind==='polynomial'){let second=s.view;while(second.parent!==first)second=second.parent!;value=second.owner.generator(ctx);}
    else value=kind==='residue'?first.owner.inverse(ctx,first.owner.add(ctx,t,x)):first.owner.inverse(ctx,first.owner.multiply(ctx,t,x));
    return {...s,input:f.embed(ctx,value)};
   }),candidate=measure('solving',sample,ctx,()=>produceCompactTranscendentalDecisionCandidate(ctx,s.view,s.input,s.bounds)),
     proof=measure('checking',sample,ctx,()=>checkCompactTranscendentalDecisionCandidate(ctx,s.view,s.input,candidate,s.bounds));
   if(proof.kind!=='non-elementary')throw Error('known deep obstruction');
   data=measure('encoding',sample,ctx,()=>encodeCompactTranscendentalNegative(ctx,s.view,s.input,proof,s.bounds));
   const replay=fresh();measure('decoding',sample,replay,()=>decodeCompactTranscendentalNegative(replay,s.view,s.input,structuredClone(data),s.bounds));
  }else{
   const s=measure('construction',sample,ctx,()=>{
     const actual=kind==='cross-levels'?'exponential':kind==='logarithmic-primitive'?'logarithm':kind as DeepTowerKind,
       s=deepCertifiedTower(height,actual,ctx),f=s.owner,
       expected=kind==='cross-levels'?deepCrossLevelPrimitive(s):kind==='logarithmic-primitive'?f.fromInteger(ctx,0n):f.multiply(ctx,f.embed(ctx,s.x),f.generator(ctx)),
       input=kind==='logarithmic-primitive'?f.exactDivide(ctx,f.embed(ctx,s.view.rate!),f.generator(ctx)):ctx.operation(()=>differentiateWithin(ctx,f,expected).derivative);
     return {...s,expected,input};
    }),f=s.owner,{expected,input}=s,
     candidate=measure('solving',sample,ctx,()=>produceCompactTranscendentalDecisionCandidate(ctx,s.view,input,s.bounds)),
     proof=measure('checking',sample,ctx,()=>checkCompactTranscendentalDecisionCandidate(ctx,s.view,input,candidate,s.bounds));
   if(proof.kind!=='elementary'||kind!=='logarithmic-primitive'&&!f.equal(ctx,proof.primitive.fieldPart,expected))throw Error('known deep primitive');
   if(kind==='logarithmic-primitive'&&proof.primitive.terms.length===0)throw Error('known nonempty formal logarithm');
   data=measure('encoding',sample,ctx,()=>encodeCompactTranscendentalElementary(ctx,s.view,input,proof,s.bounds));
   const replayCtx=fresh();measure('decoding',sample,replayCtx,()=>{
    const replay=decodeCompactTranscendentalElementary(replayCtx,s.view,input,structuredClone(data),s.bounds);
    if(kind==='logarithmic-primitive'?replay.primitive.terms.length===0:!f.equal(replayCtx,replay.primitive.fieldPart,expected))throw Error('deep primitive replay');
   });
  }
  send({event:'sample',fixture,stage:'artifact',sample,bytes:Buffer.byteLength(JSON.stringify(data))});
  send({event:'cycle-finished',fixture,sample});
 }
}
