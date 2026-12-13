// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,expect,it,vi} from 'vitest';
import {deepCertifiedTower} from './__tests__/construction-height-support';
import {ExecutionContext} from './execution';
import {produceCompactTranscendentalDecisionCandidate,checkCompactTranscendentalDecisionCandidate} from './transcendental-negative-evidence';
import {encodeCompactTranscendentalElementary,decodeCompactTranscendentalElementary} from './transcendental-elementary-wire';
import {verifyCompactTranscendentalElementary} from './transcendental-elementary-evidence';
import {disableRecursiveProducers} from './__tests__/recursive-replay-support';

describe('deep complete exp/log execution',()=>{
  it.each([16,32])('constructs and completely checks a height-%i independent exponential tower',height=>{
    const s=deepCertifiedTower(height,'exponential'),fresh=()=>new ExecutionContext(s.ctx.limits),input=s.owner.fromInteger(s.ctx,1n);
    const candidate=produceCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,s.bounds);
    expect(candidate.kind).toBe('elementary');
    const proof=checkCompactTranscendentalDecisionCandidate(s.ctx,s.view,input,candidate,s.bounds);
    if(proof.kind!=='elementary')throw Error('rational primitive in supplied tower');
    expect(s.owner.equal(s.ctx,proof.primitive.fieldPart,s.owner.embed(s.ctx,s.x))).toBe(true);
    const data=encodeCompactTranscendentalElementary(s.ctx,s.view,input,proof,s.bounds);
    disableRecursiveProducers();try{
      const replay=decodeCompactTranscendentalElementary(fresh(),s.view,input,structuredClone(data),s.bounds);
      verifyCompactTranscendentalElementary(fresh(),s.view,input,replay,s.bounds);
    }finally{vi.restoreAllMocks();}
  },300_000);
});
