// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect,vi} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {ExecutionContext} from './execution';
import {DifferentialField} from './differential-field';
import {PolynomialRing} from './polynomial';
import {factorRecursivePolynomial,verifyRecursivePolynomialFactorization} from './recursive-polynomial-factorization';
import {encodeRecursivePolynomialFactorization,decodeRecursivePolynomialFactorization} from './recursive-polynomial-factorization-wire';
import * as factorization from './recursive-polynomial-factorization';
import * as multivariate from './factorization-multivariate';
import * as gcd from './multivariate-gcd';

describe('complete recursive coefficient factorization through height 32',()=>{
 it.each([16,32])('replays checked linear terminal irreducibility at height %i',height=>{
  const s=setup(),deep={...bounds};
  const {owner,ring,input,proof}=s.ctx.operation(()=>{
   let owner=s.f;for(let i=2;i<=height;i++)owner=DifferentialField.formal(s.ctx,owner,`t${i}`,[owner.fromInteger(s.ctx,1n)],deep);
   const ring=new PolynomialRing(owner,'z'),input=ring.make(s.ctx,[owner.negate(s.ctx,owner.generator(s.ctx)),owner.fromInteger(s.ctx,1n)]);
   const proof=factorRecursivePolynomial(s.ctx,ring,input,deep);expect(proof.kind==='factorization'&&proof.factors.length).toBe(1);return {owner,ring,input,proof};
  });
  const data=encodeRecursivePolynomialFactorization(s.ctx,ring,input,proof,deep);expect(data).toMatchObject({version:2});
  for(const spy of [vi.spyOn(factorization,'factorRecursivePolynomial'),vi.spyOn(factorization,'factorRecursivePolynomialWithin'),vi.spyOn(multivariate,'factorMultivariatePolynomial'),vi.spyOn(gcd,'multivariateContent'),vi.spyOn(gcd,'multivariateGcd')])
   spy.mockImplementation(()=>{throw Error('producer disabled');});
  try{
   const fresh=()=>new ExecutionContext(s.ctx.limits),replay=decodeRecursivePolynomialFactorization(fresh(),ring,input,structuredClone(data),deep);
   verifyRecursivePolynomialFactorization(fresh(),ring,input,replay,deep);expect(replay.input.ring.domain).toBe(owner);
   expect(()=>decodeRecursivePolynomialFactorization(fresh(),ring,ring.one(s.ctx),data,deep)).toThrow('verification-failed');
  }finally{vi.restoreAllMocks();}
 },300_000);
});
