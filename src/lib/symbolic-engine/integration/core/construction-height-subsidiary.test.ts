// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect,vi} from 'vitest';
import {deepCertifiedTower} from './__tests__/construction-height-support';
import {ExecutionContext} from './execution';
import {DifferentialField} from './differential-field';
import {solveRecursiveParametricRde,verifyRecursiveParametricRde} from './recursive-rde';
import {solveRecursiveLimitedIntegration} from './recursive-limited-integration';
import {encodeRecursiveParametricRde,decodeRecursiveParametricRde,encodeRecursiveLimitedIntegration,decodeRecursiveLimitedIntegration} from './recursive-rde-wire';
import {certifyRecursiveDifferentialExtension,verifyRecursiveDifferentialExtension} from './recursive-differential-admission';
import {encodeRecursiveDifferentialAdmission,decodeRecursiveDifferentialAdmission} from './recursive-differential-admission-wire';
import {disableRecursiveProducers} from './__tests__/recursive-replay-support';

describe('complete deep subsidiary families and admission',()=>{
 it.each([16,32])('replays general primitive admission through height %i',height=>{
  const s=deepCertifiedTower(height-1,'exponential'),parent=s.owner,rate=parent.embed(s.ctx,s.p([1n],[0n,1n])),deep={...s.bounds};
  const owner=DifferentialField.formal(s.ctx,parent,'generalPrimitive',[rate],deep),construction={kind:'primitive' as const,integrand:rate};
  const proof=certifyRecursiveDifferentialExtension(s.ctx,s.view,owner,construction,deep);expect(proof.kind).toBe('admitted');
  const data=encodeRecursiveDifferentialAdmission(s.ctx,s.view,owner,construction,proof,deep);disableRecursiveProducers();try{
   const replay=decodeRecursiveDifferentialAdmission(new ExecutionContext(s.ctx.limits),s.view,owner,construction,structuredClone(data),deep);
   verifyRecursiveDifferentialExtension(new ExecutionContext(s.ctx.limits),s.view,owner,construction,replay,deep);
  }finally{vi.restoreAllMocks();}
 },300_000);
 it.each([16,32])('retains resonance, duplicates, zeros and homogeneous freedom at height %i',height=>{
  const s=deepCertifiedTower(height,'exponential'),f=s.owner,zero=f.fromInteger(s.ctx,0n),t=f.generator(s.ctx),a=f.negate(s.ctx,f.embed(s.ctx,s.view.rate!)),forcing=[t,t,zero];
  const proof=solveRecursiveParametricRde(s.ctx,s.view,a,zero,forcing,s.bounds);
  expect(proof.kind).toBe('solutions');expect(proof.family!.directions).toHaveLength(4);
  expect(proof.family!.directions.some(p=>f.isZero(s.ctx,p.value)&&p.coefficients.some(c=>c.numerator!==0n))).toBe(true);
  expect(proof.family!.directions.some(p=>p.coefficients.every(c=>c.numerator===0n)&&!f.isZero(s.ctx,p.value))).toBe(true);
  const data=encodeRecursiveParametricRde(s.ctx,s.view,a,zero,forcing,proof,s.bounds);disableRecursiveProducers();try{
   const replay=decodeRecursiveParametricRde(new ExecutionContext(s.ctx.limits),s.view,a,zero,forcing,structuredClone(data),s.bounds);
   verifyRecursiveParametricRde(new ExecutionContext(s.ctx.limits),s.view,a,zero,forcing,replay,s.bounds);
  }finally{vi.restoreAllMocks();}
 },300_000);
 it.each([16,32])('replays a complete field-exactness failure in a nested logarithm tower at height %i',height=>{
  const s=deepCertifiedTower(height,'logarithm'),f=s.owner,input=f.exactDivide(s.ctx,f.embed(s.ctx,s.view.rate!),f.generator(s.ctx));
  const proof=solveRecursiveLimitedIntegration(s.ctx,s.view,input,[],s.bounds);expect(proof.kind).toBe('no-field-solution');
  const data=encodeRecursiveLimitedIntegration(s.ctx,s.view,input,[],proof,s.bounds);disableRecursiveProducers();try{
   expect(decodeRecursiveLimitedIntegration(new ExecutionContext(s.ctx.limits),s.view,input,[],structuredClone(data),s.bounds).kind).toBe('no-field-solution');
  }finally{vi.restoreAllMocks();}
 },300_000);
 it.each([16,32])('preserves general hyperexponential admission and least radical dependence through height %i',height=>{
  const s=deepCertifiedTower(height-1,'exponential'),parent=s.owner,rate=parent.generator(s.ctx),deep={...s.bounds};
  const owner=DifferentialField.formal(s.ctx,parent,'generalHyper',[parent.fromInteger(s.ctx,0n),rate],deep),construction={kind:'hyperexponential' as const,integrand:rate};
  const proof=certifyRecursiveDifferentialExtension(s.ctx,s.view,owner,construction,deep);expect(proof.kind).toBe('admitted');
  const data=encodeRecursiveDifferentialAdmission(s.ctx,s.view,owner,construction,proof,deep);disableRecursiveProducers();try{
   const replay=decodeRecursiveDifferentialAdmission(new ExecutionContext(s.ctx.limits),s.view,owner,construction,structuredClone(data),deep);
   verifyRecursiveDifferentialExtension(new ExecutionContext(s.ctx.limits),s.view,owner,construction,replay,deep);
  }finally{vi.restoreAllMocks();}
  const half=parent.embed(s.ctx,s.p([1n],[2n])),dependentOwner=DifferentialField.formal(s.ctx,parent,'dependentHyper',[parent.fromInteger(s.ctx,0n),half],deep),request={kind:'hyperexponential' as const,integrand:half};
  const dependent=certifyRecursiveDifferentialExtension(s.ctx,s.view,dependentOwner,request,deep);
  expect(dependent.kind).toBe('dependent');if(dependent.kind!=='dependent'||dependent.invariant.kind!=='multiplicative')throw Error('least radical invariant');
  expect(dependent.invariant.index).toBe(2n);
 },300_000);
 it.each([16,32])('replays the least radical dependence at height %i without producers',height=>{
  const s=deepCertifiedTower(height-1,'exponential'),parent=s.owner,rate=parent.embed(s.ctx,s.p([1n],[2n])),
    owner=DifferentialField.formal(s.ctx,parent,'dependentHyper',[parent.fromInteger(s.ctx,0n),rate],s.bounds),
    construction={kind:'hyperexponential' as const,integrand:rate},
    proof=certifyRecursiveDifferentialExtension(s.ctx,s.view,owner,construction,s.bounds);
  expect(proof.kind==='dependent'&&proof.invariant.kind==='multiplicative'&&proof.invariant.index).toBe(2n);
  const data=encodeRecursiveDifferentialAdmission(s.ctx,s.view,owner,construction,proof,s.bounds);disableRecursiveProducers();try{
   const replay=decodeRecursiveDifferentialAdmission(new ExecutionContext(s.ctx.limits),s.view,owner,construction,structuredClone(data),s.bounds);
   verifyRecursiveDifferentialExtension(new ExecutionContext(s.ctx.limits),s.view,owner,construction,replay,s.bounds);
  }finally{vi.restoreAllMocks();}
 },300_000);
 it.each([16,32])('replays an inconsistent affine request with no forcing coordinates at height %i',height=>{
  const s=deepCertifiedTower(height,'exponential'),f=s.owner,zero=f.fromInteger(s.ctx,0n),input=f.embed(s.ctx,s.p([1n],[0n,1n])),
    proof=solveRecursiveParametricRde(s.ctx,s.view,zero,input,[],s.bounds);
  expect(proof.kind).toBe('no-field-solution');
  const data=encodeRecursiveParametricRde(s.ctx,s.view,zero,input,[],proof,s.bounds);disableRecursiveProducers();try{
   const replay=decodeRecursiveParametricRde(new ExecutionContext(s.ctx.limits),s.view,zero,input,[],structuredClone(data),s.bounds);
   verifyRecursiveParametricRde(new ExecutionContext(s.ctx.limits),s.view,zero,input,[],replay,s.bounds);
  }finally{vi.restoreAllMocks();}
 },300_000);
});
