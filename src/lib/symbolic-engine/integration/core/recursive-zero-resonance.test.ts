// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect,vi} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {buildExponential} from './differential-admission';
import {CertifiedTowerView} from './recursive-certified-tower';
import {solveHyperexponentialResonance,verifyHyperexponentialResonance} from './recursive-hyperexponential-resonance';
import * as relations from './recursive-logarithmic-relations';
import {hyperResonanceCodec} from './recursive-rde-wire-algebra';
import {rationalField as Q} from './field';

describe('rational resonance from complete hyperexponential admission',()=>{
 it('agrees with the full relation procedure and requires no relation search on replay',()=>{
  const s=setup(),parent=CertifiedTowerView.rationalFunctions(s.ctx,s.f,bounds),admission=buildExponential(s.ctx,s.f,'t',[s.x],bounds);
  if(admission.status!=='supported')throw Error('known exp(x) construction');
  const view=CertifiedTowerView.firstLevel(s.ctx,parent,admission.field,admission.field.admission!,bounds),zero=parent.owner.fromInteger(s.ctx,0n);
  const full=relations.solveRecursiveLogarithmicDerivativeRelations(s.ctx,parent,[zero,view.rate!],bounds);
  expect(full.basis).toHaveLength(1);expect(full.basis[0].coefficients[0].numerator).not.toBe(0n);expect(full.basis[0].coefficients[1].numerator).toBe(0n);
  const stop=vi.spyOn(relations,'solveRecursiveLogarithmicRelationsWithin').mockImplementation(()=>{throw Error('relation search disabled');});
  try{
   const proof=s.ctx.operation(()=>solveHyperexponentialResonance(s.ctx,view,zero,bounds));
   expect(proof.relations).toBeNull();expect(proof.exponent?.numerator).toBe(0n);expect(proof.witness?.index).toBe(1n);
   const data=s.ctx.operation(()=>hyperResonanceCodec(s.ctx,view,bounds).encode(proof));
   s.ctx.operation(()=>verifyHyperexponentialResonance(s.ctx,view,zero,hyperResonanceCodec(s.ctx,view,bounds).decode(data),bounds));
   expect(()=>s.ctx.operation(()=>verifyHyperexponentialResonance(s.ctx,view,parent.owner.fromInteger(s.ctx,1n),proof,bounds))).toThrow('verification-failed');
   expect(()=>s.ctx.operation(()=>verifyHyperexponentialResonance(s.ctx,view,zero,{...proof,actual:false},bounds))).toThrow('verification-failed');
   expect(()=>s.ctx.operation(()=>verifyHyperexponentialResonance(s.ctx,view,zero,{...proof,exponent:Q.fromInteger(s.ctx,1n)},bounds))).toThrow('verification-failed');
   for(const [n,d] of [[2n,1n],[-3n,1n],[1n,2n]]){
    const alpha=parent.owner.exactDivide(s.ctx,parent.owner.fromInteger(s.ctx,n),parent.owner.fromInteger(s.ctx,d));
    const p=s.ctx.operation(()=>solveHyperexponentialResonance(s.ctx,view,alpha,bounds));
    expect(p.relations).toBeNull();expect(p.exponent).toEqual({numerator:n,denominator:d});
    s.ctx.operation(()=>verifyHyperexponentialResonance(s.ctx,view,alpha,p,bounds));
   }
  }finally{stop.mockRestore();}
  const nonproportional=s.ctx.operation(()=>solveHyperexponentialResonance(s.ctx,view,s.x,bounds));
  expect(nonproportional.relations).not.toBeNull();expect(nonproportional.exponent).toBeNull();
 });
});
