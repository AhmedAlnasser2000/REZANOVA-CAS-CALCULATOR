// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect,vi} from 'vitest';
import {setup} from './differential-test-support';
import {ExecutionContext} from './execution';
import {differentiate,verifyDerivative,composeDifferentialDerivative,verifyComposedDifferentialDerivative} from './differential-derivative';
import * as derivativeProducers from './differential-derivative';

describe('derivative composition preserves cold external boundaries',()=>{
 it('retains the enclosing scope for native production and independent checking',()=>{
  const s=setup(),input=s.p([2n,3n,1n]),operation=vi.spyOn(ExecutionContext.prototype,'operation');
  try{
   s.ctx.operation(()=>{
    const token=s.ctx.operationToken,proof=composeDifferentialDerivative(s.ctx,s.f,input);
    verifyComposedDifferentialDerivative(s.ctx,s.f,input,proof);
    expect(s.ctx.operationToken).toBe(token);expect(operation).toHaveBeenCalledTimes(1);
    expect(()=>verifyComposedDifferentialDerivative(s.ctx,s.f,input,{...proof,derivative:s.x})).toThrow('verification-failed');
    differentiate(s.ctx,s.f,input);verifyDerivative(s.ctx,s.f,input,proof);
    expect(operation).toHaveBeenCalledTimes(3);expect(s.ctx.operationToken).toBe(token);
   });
  }finally{operation.mockRestore();}
 });
 it('opens a fresh scope for a direct subsidiary call and preserves exact output',()=>{
  const s=setup(),proof=composeDifferentialDerivative(s.ctx,s.f,s.p([0n,0n,1n]));
  expect(s.ctx.operationToken).toBeUndefined();expect(s.f.equal(s.ctx,proof.derivative,s.p([0n,2n]))).toBe(true);
  verifyComposedDifferentialDerivative(s.ctx,s.f,proof.input,proof);expect(s.ctx.operationToken).toBeUndefined();
 });
 it('keeps independent arithmetic separate from producer answers and clears it at exit',()=>{
  const s=setup(),input=s.p([1n,2n,3n]),proof=differentiate(s.ctx,s.f,input),stop=vi.spyOn(derivativeProducers,'differentiateWithin').mockImplementation(()=>{throw Error('producer disabled');});
  try{
   for(let i=0;i<2;i++)s.ctx.operation(()=>{
    verifyComposedDifferentialDerivative(s.ctx,s.f,input,proof);
    expect(()=>verifyComposedDifferentialDerivative(s.ctx,s.f,input,{...proof,derivative:input})).toThrow('verification-failed');
    verifyComposedDifferentialDerivative(s.ctx,s.f,input,proof);
   });
   const strict=new ExecutionContext({...s.ctx.limits,integerBits:1});
   expect(()=>verifyDerivative(strict,s.f,input,proof)).toThrow('resource-limit');
  }finally{stop.mockRestore();}
 });
});
