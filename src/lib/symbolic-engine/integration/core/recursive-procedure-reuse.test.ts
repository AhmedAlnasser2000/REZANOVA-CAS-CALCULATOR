// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {it,expect} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {CertifiedTowerView} from './recursive-certified-tower';
import {recursiveProcedureKey} from './recursive-procedure-reuse';
import {solveRecursiveParametricRdeWithin,verifyRecursiveParametricRdeWithin} from './recursive-rde';
import {solveRecursiveLimitedIntegrationWithin,verifyRecursiveLimitedIntegrationWithin} from './recursive-limited-integration';
import {ExecutionContext} from './execution';

it('indexes exact owned values with ordered duplicates, zeros, bounds and cold scopes',()=>{
 const s=setup(),view=CertifiedTowerView.rationalFunctions(s.ctx,s.f,bounds);
 const first=s.ctx.operation(()=>{
  const x=s.p([0,1]),same=s.p([0,1]),zero=s.f.fromInteger(s.ctx,0n),one=s.f.fromInteger(s.ctx,1n);
  const key=recursiveProcedureKey(s.ctx,view,[x,one,zero,x],bounds);
  expect(recursiveProcedureKey(s.ctx,view,[same,one,zero,same],bounds)).toBe(key);
  for(const values of [[x,zero,one,x],[x,one,zero],[x,one,zero,zero]])expect(recursiveProcedureKey(s.ctx,view,values,bounds)).not.toBe(key);
  expect(recursiveProcedureKey(s.ctx,view,[x,one,zero,x],{...bounds,artifactBytes:1})).not.toBe(key);
  expect(()=>recursiveProcedureKey(s.ctx,view,[setup().x],bounds)).toThrow('domain-mismatch');return key;
 });
 s.ctx.operation(()=>expect(recursiveProcedureKey(s.ctx,view,[s.x,s.f.fromInteger(s.ctx,1n),s.f.fromInteger(s.ctx,0n),s.x],bounds)).not.toBe(first));
});
it('reuses only complete checked families in a live operation and independently checks fresh requests',()=>{
 const s=setup(),view=CertifiedTowerView.rationalFunctions(s.ctx,s.f,bounds);
 const first=s.ctx.operation(()=>{
  const a=s.f.fromInteger(s.ctx,0n),b=s.f.fromInteger(s.ctx,1n),proof=solveRecursiveParametricRdeWithin(s.ctx,view,a,b,[a,b,b],bounds);
  expect(solveRecursiveParametricRdeWithin(s.ctx,view,s.f.fromInteger(s.ctx,0n),s.p([1]),[s.p([]),s.p([1]),s.p([1])],bounds)).toBe(proof);
  const bad=Object.freeze({...proof,kind:'no-field-solution' as const,family:null});
  for(let i=0;i<2;i++)expect(()=>verifyRecursiveParametricRdeWithin(s.ctx,view,a,b,[a,b,b],bad,bounds)).toThrow('verification-failed');
  verifyRecursiveParametricRdeWithin(s.ctx,view,a,b,[a,b,b],proof,bounds);
  const limited=solveRecursiveLimitedIntegrationWithin(s.ctx,view,b,[a,b,b],bounds);
  expect(solveRecursiveLimitedIntegrationWithin(s.ctx,view,s.p([1]),[s.p([]),s.p([1]),s.p([1])],bounds)).toBe(limited);
  const altered={...limited,family:null};
  expect(()=>verifyRecursiveLimitedIntegrationWithin(s.ctx,view,b,[a,b,b],altered,bounds)).toThrow('verification-failed');return {proof,limited};
 });
 s.ctx.operation(()=>{
  const zero=s.f.fromInteger(s.ctx,0n),one=s.f.fromInteger(s.ctx,1n);
  expect(solveRecursiveParametricRdeWithin(s.ctx,view,zero,one,[zero,one,one],bounds)).not.toBe(first.proof);
  verifyRecursiveParametricRdeWithin(s.ctx,view,zero,one,[zero,one,one],first.proof,bounds);
  verifyRecursiveLimitedIntegrationWithin(s.ctx,view,one,[zero,one,one],first.limited,bounds);
 });
 const small=new ExecutionContext({...s.ctx.limits,allocation:1});
 expect(()=>small.operation(()=>verifyRecursiveLimitedIntegrationWithin(small,view,s.p([1]),[s.p([]),s.p([1]),s.p([1])],first.limited,bounds))).toThrow('resource-limit');
 expect(()=>small.tick()).toThrow('resource-limit');
});
