// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {DifferentialField} from './differential-field';
import {factorCoefficientDomain, rationalBaseFactorCoefficientDomain} from './factorization-domain';

describe('exact operation-local coefficient interpretation',()=>{
 it('shares actual owners only, preserves cold scopes and enforces explicit scalar/base restrictions',()=>{
  const s=setup(),owner=DifferentialField.formal(s.ctx,s.f,'t',[s.f.fromInteger(s.ctx,1n)],bounds);
  const first=s.ctx.operation(()=>{
   const a=factorCoefficientDomain(s.ctx, owner),b=factorCoefficientDomain(s.ctx, owner);
   expect(b).toBe(a);expect(a.child?.field).toBe(s.f);expect(b.codec(s.ctx)).toBe(a.codec(s.ctx));
   expect(()=>factorCoefficientDomain(s.ctx, Object.create(owner))).toThrow('domain-mismatch');
   return a;
  });
  s.ctx.operation(()=>expect(factorCoefficientDomain(s.ctx, owner)).not.toBe(first));
  const t=setup();t.ctx.operation(()=>{
   factorCoefficientDomain(t.ctx, owner);
   expect(()=>rationalBaseFactorCoefficientDomain(t.ctx, owner)).toThrow('domain-mismatch');
   expect(factorCoefficientDomain(t.ctx,owner).height).toBe(2);
  });
 });
});
