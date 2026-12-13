// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {bounds,quadratic} from './algebraic-support';
import {AlgebraicField,constructAlgebraicExtensionWithin} from '../algebraic-field';
import {AlgebraicEmbedding} from '../algebraic-embedding';
import {PolynomialRing} from '../polynomial';
import {certifyAlgebraicConstantFieldWithin} from '../algebraic-constant-field';
import {certifyAlgebraicCurveWithin} from '../algebraic-curve';
import type {ExecutionContext} from '../execution';

/** Genuine nonlinear function extension plus the hidden constant b/a on the
 * rational model. Linear owner steps preserve every supplied construction. */
export function deepAlgebraicFixture(height:number,negative:boolean,ctx?:ExecutionContext,observe:(stage:string)=>void=()=>{}){
 observe('field-construction');
 const s=quadratic(negative?[1n,-1n,0n,1n]:[0n,1n],ctx),deep={...bounds};
 const {owner,input,expected}=s.ctx.operation(()=>{
  let owner:AlgebraicField<unknown>=s.owner;
  if(!negative){
   const r=new PolynomialRing(owner,'hiddenConstantRoot'),rate=owner.multiply(s.ctx,owner.fromInteger(s.ctx,2n),owner.embed(s.ctx,s.x));
   owner=constructAlgebraicExtensionWithin(s.ctx,r,r.make(s.ctx,[owner.negate(s.ctx,rate),owner.fromInteger(s.ctx,0n),owner.fromInteger(s.ctx,1n)]),deep);
  }
  for(let level=owner.height+1;level<=height;level++){
   const r=new PolynomialRing(owner,`linear${level}`);
   owner=constructAlgebraicExtensionWithin(s.ctx,r,r.make(s.ctx,[owner.negate(s.ctx,owner.generator(s.ctx)),owner.fromInteger(s.ctx,1n)]),deep);
  }
  const a=AlgebraicEmbedding.ancestor(s.ctx,s.owner,owner,deep).map(s.ctx,s.a),input=owner.inverse(s.ctx,a),expected=owner.multiply(s.ctx,owner.fromInteger(s.ctx,2n),a);
  return {owner,input,expected};
 });
 const {constants,curve}=s.ctx.operation(()=>{
  observe('constant-certification');const constants=certifyAlgebraicConstantFieldWithin(s.ctx,owner,deep);
  observe('curve-certification');const curve=certifyAlgebraicCurveWithin(s.ctx,owner,constants,deep);return {constants,curve};
 });
 return {...s,owner,input,expected,constants,curve,bounds:deep};
}
