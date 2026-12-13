// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect} from 'vitest';
import {deepAlgebraicFixture} from './__tests__/construction-height-algebraic-support';
import {produceAlgebraicCandidate,checkAlgebraicCandidate} from './algebraic-decision';
import {constructCompactAlgebraicCandidateWithin,checkCompactAlgebraicCandidateWithin} from './algebraic-elementary-evidence';
import {encodeCompactAlgebraicElementary,decodeCompactAlgebraicElementary} from './algebraic-elementary-wire';
import {encodeAlgebraicDecision,decodeAlgebraicDecision} from './algebraic-decision-wire';
import {disableAlgebraicIntegrationProducers} from './__tests__/algebraic-integration-producers';
import {ExecutionContext} from './execution';

describe('deep complete algebraic decisions and actual constants',()=>{
 it.each([16,32])('constructs a primitive over hidden constants through height %i',height=>{
  const s=deepAlgebraicFixture(height,false),candidate=produceAlgebraicCandidate(s.ctx,s.curve,s.input,s.bounds);
  expect(candidate.kind).toBe('elementary');if(candidate.kind!=='elementary')throw Error('known quadratic primitive');
  expect(s.constants.basis).toHaveLength(2);expect(s.owner.equal(s.ctx,candidate.primitive.fieldPart,s.expected)).toBe(true);
  const proof=s.ctx.operation(()=>checkCompactAlgebraicCandidateWithin(s.ctx,s.curve,s.input,constructCompactAlgebraicCandidateWithin(s.ctx,s.curve,s.input,candidate.primitive,s.bounds),s.bounds)),data=encodeCompactAlgebraicElementary(s.ctx,s.curve,s.input,proof,s.bounds);
  const restore=disableAlgebraicIntegrationProducers();try{
   const replay=decodeCompactAlgebraicElementary(new ExecutionContext(s.ctx.limits),s.curve,s.input,structuredClone(data),s.bounds);
   expect(s.owner.equal(s.ctx,replay.primitive.fieldPart,s.expected)).toBe(true);
  }finally{restore();}
 },300_000);
 it.each([16,32])('retains a holomorphic non-elementarity certificate through height %i',height=>{
  const s=deepAlgebraicFixture(height,true),candidate=produceAlgebraicCandidate(s.ctx,s.curve,s.input,s.bounds),proof=checkAlgebraicCandidate(s.ctx,s.curve,s.input,candidate,s.bounds);
  expect(proof.kind==='non-elementary'&&proof.reason).toBe('nonzero-holomorphic-remainder');
  const data=encodeAlgebraicDecision(s.ctx,s.curve,s.input,proof,s.bounds),restore=disableAlgebraicIntegrationProducers();try{
   const replay=decodeAlgebraicDecision(new ExecutionContext(s.ctx.limits),s.curve,s.input,structuredClone(data),s.bounds);
   expect(replay.kind==='non-elementary'&&replay.reason).toBe('nonzero-holomorphic-remainder');
  }finally{restore();}
 },300_000);
});
