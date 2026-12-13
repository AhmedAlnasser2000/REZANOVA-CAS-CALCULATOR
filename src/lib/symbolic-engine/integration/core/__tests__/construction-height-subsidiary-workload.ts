// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {DifferentialField} from '../differential-field';
import type {ExecutionContext} from '../execution';
import {deepCertifiedTower} from './construction-height-support';
import {solveRecursiveParametricRde,verifyRecursiveParametricRde} from '../recursive-rde';
import {solveRecursiveLimitedIntegration,verifyRecursiveLimitedIntegration} from '../recursive-limited-integration';
import {encodeRecursiveParametricRde,decodeRecursiveParametricRde,encodeRecursiveLimitedIntegration,decodeRecursiveLimitedIntegration} from '../recursive-rde-wire';
import {certifyRecursiveDifferentialExtension,verifyRecursiveDifferentialExtension} from '../recursive-differential-admission';
import {encodeRecursiveDifferentialAdmission,decodeRecursiveDifferentialAdmission} from '../recursive-differential-admission-wire';
import type {DeepMeasure} from './construction-height-workload';
import type {PerformanceEvent} from './performance-watchdog';

export function runDeepSubsidiaryWorkload(fixture:string,height:number,kind:string,measure:DeepMeasure,send:(e:PerformanceEvent)=>void,fresh:()=>ExecutionContext):void{
 for(let sample=-2;sample<5;sample++){
  send({event:'cycle-started',fixture,sample});const ctx=fresh();let data:unknown;
  if(kind==='family'||kind==='inconsistent'){
   const s=measure('construction',sample,ctx,()=>{
    const s=deepCertifiedTower(height,'exponential',ctx),f=s.owner,zero=f.fromInteger(ctx,0n),t=f.generator(ctx),
      a=kind==='family'?f.negate(ctx,f.embed(ctx,s.view.rate!)):zero,
      b=kind==='family'?zero:f.embed(ctx,s.p([1n],[0n,1n])),forcing=kind==='family'?[t,t,zero]:[];
    return {...s,a,b,forcing};
   }),proof=measure('solving',sample,ctx,()=>solveRecursiveParametricRde(ctx,s.view,s.a,s.b,s.forcing,s.bounds));
   if(kind==='family'?(proof.kind!=='solutions'||proof.family?.directions.length!==4):proof.kind!=='no-field-solution')throw Error('known complete parametric family');
   measure('checking',sample,ctx,()=>verifyRecursiveParametricRde(ctx,s.view,s.a,s.b,s.forcing,proof,s.bounds));
   data=measure('encoding',sample,ctx,()=>encodeRecursiveParametricRde(ctx,s.view,s.a,s.b,s.forcing,proof,s.bounds));
   const replay=fresh();measure('decoding',sample,replay,()=>decodeRecursiveParametricRde(replay,s.view,s.a,s.b,s.forcing,structuredClone(data),s.bounds));
  }else if(kind==='limited'){
   const s=measure('construction',sample,ctx,()=>{
    const s=deepCertifiedTower(height,'logarithm',ctx),f=s.owner;return {...s,input:f.exactDivide(ctx,f.embed(ctx,s.view.rate!),f.generator(ctx))};
   }),proof=measure('solving',sample,ctx,()=>solveRecursiveLimitedIntegration(ctx,s.view,s.input,[],s.bounds));
   if(proof.kind!=='no-field-solution')throw Error('known limited integration field failure');
   measure('checking',sample,ctx,()=>verifyRecursiveLimitedIntegration(ctx,s.view,s.input,[],proof,s.bounds));
   data=measure('encoding',sample,ctx,()=>encodeRecursiveLimitedIntegration(ctx,s.view,s.input,[],proof,s.bounds));
   const replay=fresh();measure('decoding',sample,replay,()=>decodeRecursiveLimitedIntegration(replay,s.view,s.input,[],structuredClone(data),s.bounds));
  }else{
   const s=measure('construction',sample,ctx,()=>{
    const s=deepCertifiedTower(height-1,'exponential',ctx),parent=s.owner,primitive=kind==='primitive',
      rate=primitive?parent.embed(ctx,s.p([1n],[0n,1n])):kind==='dependent'?parent.embed(ctx,s.p([1n],[2n])):parent.generator(ctx),
      owner=DifferentialField.formal(ctx,parent,'general',primitive?[rate]:[parent.fromInteger(ctx,0n),rate],s.bounds),
      construction=Object.freeze({kind:primitive?'primitive' as const:'hyperexponential' as const,integrand:rate});
    return {...s,extension:owner,construction};
   }),proof=measure('solving',sample,ctx,()=>certifyRecursiveDifferentialExtension(ctx,s.view,s.extension,s.construction,s.bounds));
   if(kind==='dependent'?(proof.kind!=='dependent'||proof.invariant.kind!=='multiplicative'||proof.invariant.index!==2n):proof.kind!=='admitted')throw Error('known general admission and minimal dependence');
   measure('checking',sample,ctx,()=>verifyRecursiveDifferentialExtension(ctx,s.view,s.extension,s.construction,proof,s.bounds));
   data=measure('encoding',sample,ctx,()=>encodeRecursiveDifferentialAdmission(ctx,s.view,s.extension,s.construction,proof,s.bounds));
   const replay=fresh();measure('decoding',sample,replay,()=>decodeRecursiveDifferentialAdmission(replay,s.view,s.extension,s.construction,structuredClone(data),s.bounds));
  }
  send({event:'sample',fixture,stage:'artifact',sample,bytes:Buffer.byteLength(JSON.stringify(data))});send({event:'cycle-finished',fixture,sample});
 }
}
