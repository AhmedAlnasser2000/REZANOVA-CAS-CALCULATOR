// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Compact restriction leaves retain exact inverse ancestor conversions. This
 * changes only the new sequence format; legacy value readers stay unchanged. */
import {demand,type ExecutionContext} from './execution';
import type {DifferentialElement as E,DifferentialField} from './differential-field';
import {differentialOwnerChain} from './differential-owner-chain';
import {factorCoefficientDomain} from './factorization-domain';
import {choiceCodec,mappedCodec} from './stack-codec';
import * as w from './decision-wire-algebra';

function ancestor(ctx:ExecutionContext,input:E):E{
  let value=input;
  while(value.kind==='fraction'){
    ctx.tick();const owner=value.owner,parent=owner.parent!,p=value.value;
    if(p.numerator.coefficients.length>1||p.denominator.coefficients.length!==1)break;
    demand(parent.equal(ctx,p.denominator.coefficients[0],parent.fromInteger(ctx,1n)),'verification-failed','constant denominator normalization');
    const lower=p.numerator.coefficients[0]??parent.fromInteger(ctx,0n);
    demand(owner.equal(ctx,value,owner.embed(ctx,lower)),'verification-failed','restriction ancestor inverse conversion');value=lower;
  }
  return value;
}
export function ancestorDifferentialValueCodec(ctx:ExecutionContext,owner:DifferentialField):w.EvidenceCodec<E>{
  const codecs=new Map<DifferentialField,w.EvidenceCodec<E>>();let operation:object|undefined;ctx.allocate(2);
  function coefficient(source:DifferentialField):w.EvidenceCodec<E>{
    const token=ctx.operationToken;if(operation!==token){codecs.clear();operation=token;
      if(token)ctx.onOperationEnd(()=>{if(operation===token){codecs.clear();operation=undefined;}});}
    let codec=codecs.get(source);if(!codec){ctx.allocate(2);codec=factorCoefficientDomain(ctx, source).codec(ctx);codecs.set(source,codec);}return codec;
  }
  return choiceCodec(ctx,(direction,value)=>{
    const chain=differentialOwnerChain(ctx,owner);
    if(direction==='encode'){
      const input=value as E;owner.assert(ctx,input);const reduced=ancestor(ctx,input),index=chain.index(reduced.owner);
      demand(index!==undefined,'domain-mismatch','restriction ancestor owner');
      const body=w.structure(ctx,{ancestor:w.literal(ctx,index),value:coefficient(reduced.owner)});
      return mappedCodec(ctx,body,()=>({ancestor:index,value:reduced}),raw=>owner.embed(ctx,raw.value));
    }
    const raw=w.record(ctx,value,['ancestor','value']),index=w.integer(ctx).decode(raw.ancestor);
    demand(index<chain.levels.length,'domain-mismatch','restriction expected ancestor index');const source=chain.levels[index];
    const body=w.structure(ctx,{ancestor:w.literal(ctx,index),value:coefficient(source)});
    return mappedCodec(ctx,body,input=>{owner.assert(ctx,input);const reduced=ancestor(ctx,input);
      demand(reduced.owner===source,'verification-failed','restriction ancestor encoding');return {ancestor:index,value:reduced};},decoded=>{
      demand(ancestor(ctx,decoded.value).owner===source,'invalid-input','noncanonical restriction ancestor');
      const result=owner.embed(ctx,decoded.value);demand(owner.equal(ctx,result,owner.embed(ctx,ancestor(ctx,result))),
        'verification-failed','restriction full inverse embedding');return result;
    });
  });
}
