// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect,vi} from 'vitest';
import {deepCertifiedTower} from './__tests__/construction-height-support';
import {ExecutionContext} from './execution';
import {produceCompactTranscendentalDecisionCandidate,checkCompactTranscendentalDecisionCandidate} from './transcendental-negative-evidence';
import {encodeCompactTranscendentalNegative,decodeCompactTranscendentalNegative} from './transcendental-negative-wire';
import {disableRecursiveProducers} from './__tests__/recursive-replay-support';

const fixtures=([16,32] as const).flatMap(height=>(['residue','polynomial','laurent'] as const).map(kind=>({height,kind})));
describe('deep complete transcendental obstructions',()=>{
 it.each(fixtures)('retains the $kind obstruction and parent coverage at height $height',({height,kind})=>{
  const s=deepCertifiedTower(height,'exponential'),f=s.owner;
  let first=s.view;while(first.parent?.parent!==null)first=first.parent!;
  const t=first.owner.generator(s.ctx),x=first.owner.embed(s.ctx,s.x);
  let value;
  if(kind==='polynomial'){
   let second=s.view;while(second.parent!==first)second=second.parent!;
   value=second.owner.generator(s.ctx);
  }else value=kind==='residue'?first.owner.inverse(s.ctx,first.owner.add(s.ctx,t,x)):first.owner.inverse(s.ctx,first.owner.multiply(s.ctx,t,x));
  const input=f.embed(s.ctx,value),candidate=produceCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,s.bounds),proof=checkCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,candidate,s.bounds);
  expect(proof.kind).toBe('non-elementary');if(proof.kind!=='non-elementary')throw Error('independently known obstruction');
  const data=encodeCompactTranscendentalNegative(s.ctx,s.view,input,proof,s.bounds);disableRecursiveProducers();try{
   const replay=decodeCompactTranscendentalNegative(new ExecutionContext(s.ctx.limits),s.view,input,structuredClone(data),s.bounds);
   expect(replay.kind).toBe('non-elementary');expect(replay.input.owner).toBe(f);
  }finally{vi.restoreAllMocks();}
 },300_000);
});
