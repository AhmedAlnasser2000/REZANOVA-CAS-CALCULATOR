// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect,vi} from 'vitest';
import {deepCertifiedTower,deepCrossLevelPrimitive,type DeepTowerKind} from './__tests__/construction-height-support';
import {ExecutionContext} from './execution';
import {differentiateWithin} from './differential-derivative';
import {produceCompactTranscendentalDecisionCandidate,checkCompactTranscendentalDecisionCandidate} from './transcendental-negative-evidence';
import {encodeCompactTranscendentalElementary,decodeCompactTranscendentalElementary} from './transcendental-elementary-wire';
import {disableRecursiveProducers} from './__tests__/recursive-replay-support';

const fixtures=([16,32] as const).flatMap(height=>(['logarithm','mixed-exp-first','mixed-log-first'] as const).map(kind=>({height,kind})));
describe('deep exp/log positives with complete fresh replay',()=>{
  it.each([16,32])('reconstructs nonzero base, middle and top components at height %i',height=>{
    const s=deepCertifiedTower(height,'exponential'),f=s.owner,expected=deepCrossLevelPrimitive(s),
      input=s.ctx.operation(()=>differentiateWithin(s.ctx,f,expected).derivative),
      candidate=produceCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,s.bounds),
      proof=checkCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,candidate,s.bounds);
    if(proof.kind!=='elementary')throw Error('sum of three independently known derivatives');
    expect(f.equal(s.ctx,proof.primitive.fieldPart,expected)).toBe(true);
    const data=encodeCompactTranscendentalElementary(s.ctx,s.view,input,proof,s.bounds);disableRecursiveProducers();try{
      const replay=decodeCompactTranscendentalElementary(new ExecutionContext(s.ctx.limits),s.view,input,structuredClone(data),s.bounds);
      expect(f.equal(s.ctx,replay.primitive.fieldPart,expected)).toBe(true);
    }finally{vi.restoreAllMocks();}
  },300_000);
  it.each([16,32])('retains a nonempty formal logarithm and its complete conditions at height %i',height=>{
    const s=deepCertifiedTower(height,'logarithm'),f=s.owner,input=f.exactDivide(s.ctx,f.embed(s.ctx,s.view.rate!),f.generator(s.ctx)),
      candidate=produceCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,s.bounds),
      proof=checkCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,candidate,s.bounds);
    if(proof.kind!=='elementary')throw Error('D(log(t)) = D(t)/t');
    expect(proof.primitive.terms.length).toBeGreaterThan(0);
    const data=encodeCompactTranscendentalElementary(s.ctx,s.view,input,proof,s.bounds);disableRecursiveProducers();try{
      const replay=decodeCompactTranscendentalElementary(new ExecutionContext(s.ctx.limits),s.view,input,structuredClone(data),s.bounds);
      expect(replay.primitive.terms).toHaveLength(proof.primitive.terms.length);
    }finally{vi.restoreAllMocks();}
  },300_000);
  it.each(fixtures)('checks $kind at height $height',({height,kind}:{height:number;kind:DeepTowerKind})=>{
    const s=deepCertifiedTower(height,kind),f=s.owner;
    const expected=f.multiply(s.ctx,f.embed(s.ctx,s.x),f.generator(s.ctx)),input=s.ctx.operation(()=>differentiateWithin(s.ctx,f,expected).derivative);
    const candidate=produceCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,s.bounds);
    expect(candidate.kind).toBe('elementary');
    const proof=checkCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,candidate,s.bounds);
    if(proof.kind!=='elementary')throw Error('known product primitive');
    expect(f.equal(s.ctx,proof.primitive.fieldPart,expected)).toBe(true);
    const data=encodeCompactTranscendentalElementary(s.ctx,s.view,input,proof,s.bounds);
    disableRecursiveProducers();try{
      const replay=decodeCompactTranscendentalElementary(new ExecutionContext(s.ctx.limits),s.view,input,structuredClone(data),s.bounds);
      expect(f.equal(s.ctx,replay.primitive.fieldPart,expected)).toBe(true);
    }finally{vi.restoreAllMocks();}
  },300_000);
});
