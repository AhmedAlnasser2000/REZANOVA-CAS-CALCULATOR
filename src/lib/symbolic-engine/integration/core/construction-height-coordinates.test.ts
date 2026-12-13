// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,expect,it} from 'vitest';
import {bounds,fresh,quadratic} from './__tests__/algebraic-support';
import {AlgebraicField,constructAlgebraicExtensionWithin} from './algebraic-field';
import {AlgebraicEmbedding} from './algebraic-embedding';
import {PolynomialRing} from './polynomial';
import {rationalField as Q} from './field';
import {numberFieldCoordinatesWithin} from './number-field-coordinates';
import {algebraicCoordinates} from './algebraic-presentation';

describe('deep exact algebraic coordinate composition',()=>{
  it.each([16,32])('retains a genuine number field and linear owner chain at height %i',height=>{
    const ctx=fresh(),deep={...bounds};ctx.operation(()=>{
      const ring=new PolynomialRing(Q,'a');let owner:AlgebraicField<unknown>=constructAlgebraicExtensionWithin(ctx,ring,
        ring.make(ctx,[-2n,0n,1n].map(n=>Q.fromInteger(ctx,n))),deep);
      for(let i=2;i<=height;i++){
        const r=new PolynomialRing(owner,`a${i}`);
        owner=constructAlgebraicExtensionWithin(ctx,r,r.make(ctx,[owner.negate(ctx,owner.generator(ctx)),owner.fromInteger(ctx,1n)]),deep);
      }
      const value=owner.add(ctx,owner.fromInteger(ctx,3n),owner.multiply(ctx,owner.fromInteger(ctx,2n),owner.generator(ctx)));
      const coordinates=numberFieldCoordinatesWithin(ctx,owner,deep),vector=coordinates.coordinates(ctx,value);
      expect(vector.map(c=>[c.numerator,c.denominator])).toEqual([[3n,1n],[2n,1n]]);
      expect(owner.equal(ctx,coordinates.native(ctx,vector),value)).toBe(true);expect(coordinates.generators).toHaveLength(height);
      expect(()=>coordinates.native(ctx,vector.slice(1))).toThrow('invalid-input');
    });
  },300_000);
  it.each([16,32])('retains a nonlinear function extension and hidden constants through height %i',height=>{
    const s=quadratic(),ctx=s.ctx,deep={...bounds};ctx.operation(()=>{
      const r=new PolynomialRing(s.owner,'constantRoot');let owner:AlgebraicField<unknown>=constructAlgebraicExtensionWithin(ctx,r,
        r.make(ctx,[-2n,0n,1n].map(n=>s.owner.fromInteger(ctx,n))),deep);
      for(let i=owner.height+1;i<=height;i++){
        const p=new PolynomialRing(owner,`linear${i}`);
        owner=constructAlgebraicExtensionWithin(ctx,p,p.make(ctx,[owner.negate(ctx,owner.generator(ctx)),owner.fromInteger(ctx,1n)]),deep);
      }
      const ancestor=AlgebraicEmbedding.ancestor(ctx,s.owner,owner,deep),value=owner.add(ctx,ancestor.map(ctx,s.a),owner.generator(ctx));
      const coordinates=algebraicCoordinates(ctx,owner,deep),vector=coordinates.coordinates(ctx,value),base=coordinates.base;
      expect(vector).toHaveLength(4);for(let i=0;i<4;i++)expect(base.equal(ctx,vector[i],base.fromInteger(ctx,i===1||i===2?1n:0n))).toBe(true);
      expect(owner.equal(ctx,coordinates.native(ctx,vector),value)).toBe(true);expect(owner.height).toBe(height);
      expect(()=>coordinates.coordinates(ctx,s.a)).toThrow('domain-mismatch');
    });
  },300_000);
});
