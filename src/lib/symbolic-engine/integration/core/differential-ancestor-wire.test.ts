// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,expect,it} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {DifferentialField as DF} from './differential-field';
import {ancestorDifferentialValueCodec} from './differential-ancestor-wire';
import {factorCoefficientDomain} from './factorization-domain';
import {ExecutionContext} from './execution';

describe('checked ancestor storage for compressed restriction leaves',()=>{
  it('reconstructs exact native owners and enforces the least ancestor',()=>{
    const s=setup(),deep={...bounds};let owner=s.f,middle=s.f;
    s.ctx.operation(()=>{for(let i=2;i<=16;i++){
      owner=DF.formal(s.ctx,owner,`t${i}`,[owner.fromInteger(s.ctx,1n)],deep);if(i===8)middle=owner;
    }});
    const codec=ancestorDifferentialValueCodec(s.ctx,owner),one=owner.fromInteger(s.ctx,1n),stored=codec.encode(one) as {ancestor:number;value:unknown};
    expect(stored.ancestor).toBe(0);const value=codec.decode(stored);expect(value.owner).toBe(owner);expect(owner.equal(s.ctx,value,one)).toBe(true);
    const input=owner.embed(s.ctx,middle.generator(s.ctx)),data=codec.encode(input) as {ancestor:number;value:unknown};expect(data.ancestor).toBe(8);
    expect(owner.equal(s.ctx,input,codec.decode(data))).toBe(true);
    const nested=factorCoefficientDomain(s.ctx, owner).codec(s.ctx).encode(one);
    expect(()=>codec.decode({ancestor:owner.height,value:nested})).toThrow('noncanonical restriction ancestor');
    expect(()=>codec.decode({...stored,ancestor:17})).toThrow('domain-mismatch');
    expect(()=>codec.decode({...stored,verified:true})).toThrow('invalid-input');
    expect(()=>codec.encode(setup().p([1]))).toThrow('domain-mismatch');
  });
  it('starts fresh reconstruction scopes and retains sticky/stricter budgets',()=>{
    const s=setup(),ctx=new ExecutionContext(s.ctx.limits),codec=ancestorDifferentialValueCodec(ctx,s.f),input=s.p([1],[0,1]);
    const before=ctx.usage,wire=codec.encode(input),first=ctx.usage;codec.encode(input);
    expect(ctx.usage.work-first.work).toBe(first.work-before.work);expect(ctx.usage.allocation-first.allocation).toBe(first.allocation-before.allocation);
    const stopped=new ExecutionContext({...s.ctx.limits,allocation:20});
    expect(()=>ancestorDifferentialValueCodec(stopped,s.f).decode(wire)).toThrow('resource-limit');expect(()=>stopped.tick()).toThrow('resource-limit');
  });
});
