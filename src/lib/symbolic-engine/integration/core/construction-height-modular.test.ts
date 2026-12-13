// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect} from 'vitest';
import {fresh,bounds} from './__tests__/algebraic-support';
import {rationalField as Q} from './field';
import {PolynomialRing} from './polynomial';
import {constructAlgebraicExtensionWithin,type AlgebraicField} from './algebraic-field';
import {numberFieldModularDescriptor,numberFieldModularImage} from './number-field-modular-image';
import {FactorPrimeField} from './factorization-modular';
import {NumberFieldModularRing} from './number-field-modular-ring';
import {ModularCoefficientPolynomialRing,type ModularCoefficientRing} from './modular-coefficient-polynomial';
import {NestedModularRing} from './nested-modular-ring';

describe('deep modular quotient control without field authority',()=>{
  it.each([16,32])('preserves tensor reconstruction, units and nonunits at height %i',height=>{
    const ctx=fresh(),deep={...bounds};ctx.operation(()=>{
      const r=new PolynomialRing(Q,'a');let field:AlgebraicField<unknown>=constructAlgebraicExtensionWithin(ctx,r,r.make(ctx,[-2n,0n,1n].map(n=>Q.fromInteger(ctx,n))),deep);
      for(let i=2;i<=height;i++){
        const r=new PolynomialRing(field,`a${i}`);field=constructAlgebraicExtensionWithin(ctx,r,r.make(ctx,[field.negate(ctx,field.generator(ctx)),field.fromInteger(ctx,1n)]),deep);
      }
      const descriptor=numberFieldModularDescriptor(ctx,field),p=new FactorPrimeField(ctx,7n),image=numberFieldModularImage(ctx,descriptor,p)!;
      const v=field.add(ctx,field.fromInteger(ctx,3n),field.multiply(ctx,field.fromInteger(ctx,2n),field.generator(ctx)));
      const a=image.fromCoordinates(ctx,descriptor.coordinates(ctx,v))!,ring=image.coefficients;
      expect(image.coordinates(ctx,a)).toEqual([3n,2n]);expect(ring.equal(ctx,image.bind(ctx,[3n,2n]),a)).toBe(true);
      const inverse=ring.inverse(ctx,a);expect(inverse).not.toBeNull();expect(ring.equal(ctx,ring.multiply(ctx,a,inverse),ring.one(ctx))).toBe(true);
      const nonunit=image.bind(ctx,[4n,1n]);expect(ring.isZero(ctx,nonunit)).toBe(false);expect(ring.inverse(ctx,nonunit)).toBeNull();
      const nilImage=numberFieldModularImage(ctx,descriptor,new FactorPrimeField(ctx,2n))!,nil=nilImage.bind(ctx,[0n,1n]);
      expect(nilImage.coefficients.isZero(ctx,nil)).toBe(false);expect(nilImage.coefficients.isZero(ctx,nilImage.coefficients.multiply(ctx,nil,nil))).toBe(true);
      expect(nilImage.coefficients.inverse(ctx,nil)).toBeNull();
      expect(()=>ring.assert(ctx,{...(a as object)})).toThrow('domain-mismatch');
      expect(()=>ring.assert(ctx,nil)).toThrow('domain-mismatch');
      expect(()=>image.bind(ctx,[7n,0n])).toThrow('domain-mismatch');
      expect(()=>image.fromCoordinates(ctx,[Q.fromInteger(ctx,1n)])).toThrow('invalid-input');
      expect(ring).toMatchObject({capability:'ring'});
    });
  },300_000);
  it('processes modular quotient arithmetic through the approved height-32 test chain',()=>{
    const ctx=fresh();ctx.operation(()=>{
      const p=new FactorPrimeField(ctx,7n);let ring:ModularCoefficientRing<unknown>=new NumberFieldModularRing(ctx,p,p.make(ctx,[5n,0n,1n]));
      for(let i=1;i<32;i++){
        const polynomials=new ModularCoefficientPolynomialRing(ctx,ring),one=ring.one(ctx);
        ring=new NestedModularRing(ctx,polynomials,polynomials.make(ctx,[ring.zero(ctx),one]));
      }
      const one=ring.one(ctx),two=ring.add(ctx,one,one),inverse=ring.inverse(ctx,two);
      expect(inverse).not.toBeNull();expect(ring.equal(ctx,ring.multiply(ctx,two,inverse),one)).toBe(true);
      expect(ring.isZero(ctx,ring.add(ctx,two,ring.negate(ctx,two)))).toBe(true);
    });
  },300_000);
});
