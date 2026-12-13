// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,it,expect} from 'vitest';
import {fresh,bounds} from './__tests__/algebraic-support';
import {packAlgebraicArtifactData,packAlgebraicCodecData,unpackAlgebraicArtifactData} from './algebraic-artifact-keys';
import {packRecursiveArtifactGraph} from './recursive-artifact-graph';
import {packAlgebraicArtifactEdges,unpackAlgebraicArtifactEdges} from './algebraic-artifact-edges';
import * as w from './decision-wire-algebra';
import {choiceCodec} from './stack-codec';
import {rationalField as Q} from './field';
describe('bounded Gate B record-key sharing',()=>{
 it('emits direct codec graphs with the existing key dictionary and reader',()=>{
  const ctx=fresh(),q=w.scalar(ctx),codec=w.structure(ctx,{pair:w.structure(ctx,{left:q,right:q}),items:w.list(ctx,q)}),one=Q.fromInteger(ctx,1n);
  const value=Object.freeze({pair:Object.freeze({left:one,right:one}),items:Object.freeze([one])});
  const direct=ctx.operation(()=>packAlgebraicCodecData(ctx,codec,value,bounds)),legacy=packAlgebraicArtifactData(fresh(),codec.encode(value),bounds);
  const decoded=unpackAlgebraicArtifactData(fresh(),direct,bounds);expect(decoded).toEqual(unpackAlgebraicArtifactData(fresh(),legacy,bounds));
  const result=codec.decode(decoded);expect(result.pair.left).toEqual(one);expect(result.items).toHaveLength(1);
 });
 it('writes deeply nested logical codec data directly without expanding a temporary tree',()=>{
  const ctx=fresh();type Value=null|Readonly<{child:Value}>;
  const leaf:w.EvidenceCodec<null>={encode:value=>{expect(value).toBeNull();return null;},decode:value=>{expect(value).toBeNull();return null;}};
  const tree:w.EvidenceCodec<Value>=choiceCodec(ctx,(_direction,value)=>value===null?leaf:branch);
  const branch:w.EvidenceCodec<Readonly<{child:Value}>>=w.structure(ctx,{child:tree});let value:Value=null;
  for(let i=0;i<12_000;i++)value=Object.freeze({child:value});
  const data=ctx.operation(()=>packAlgebraicCodecData(ctx,tree,value,bounds));let result=unpackAlgebraicArtifactData(fresh(),data,bounds) as Value;
  for(let i=0;i<12_000;i++){expect(result).not.toBeNull();result=result!.child;}expect(result).toBeNull();
 });
 it('round trips exact data and preserves structural sharing without proof authority',()=>{const child=Object.freeze({numerator:'987654321',denominator:'7'}),input={left:child,right:child,list:[-1,0,null,false,{verified:true}]},data=packAlgebraicArtifactData(fresh(),input,bounds),result=unpackAlgebraicArtifactData(fresh(),structuredClone(data),bounds)as typeof input;expect(result).toEqual(input);expect(result.left).toBe(result.right);expect(Object.isFrozen(result.left)).toBe(true);expect(result.list[4]).toEqual({verified:true});});
 it.each(['keys','index','coverage','unused'])('rejects altered compact %s',mutation=>{const data=packAlgebraicArtifactData(fresh(),{a:'1',b:['2']},bounds),body=structuredClone(unpackAlgebraicArtifactEdges(fresh(),data,bounds))as{keys:string[][];value:unknown[]};if(mutation==='keys')body.keys[0]=['a','a'];if(mutation==='index')body.value[0]=12345;if(mutation==='coverage')body.value.pop();if(mutation==='unused')body.keys.push(['unused']);expect(()=>unpackAlgebraicArtifactData(fresh(),packAlgebraicArtifactEdges(fresh(),body,bounds),bounds)).toThrow(/invalid-input/);});
 it('bounds whole artifacts before reconstructing shapes and rejects cycles/accessors',()=>{const data=packAlgebraicArtifactData(fresh(),{a:'1'},bounds),c=fresh();expect(()=>unpackAlgebraicArtifactData(c,data,{...bounds,artifactNodes:1})).toThrow(/resource-limit/);expect(()=>c.tick()).toThrow(/resource-limit/);const cycle:unknown[]=[];cycle.push(cycle);expect(()=>packAlgebraicArtifactData(fresh(),cycle,bounds)).toThrow(/invalid-input.*cyclic/);expect(()=>packAlgebraicArtifactData(fresh(),Object.defineProperty({},'x',{get(){throw Error('getter must not run');},enumerable:true}),bounds)).toThrow(/invalid-input.*accessor/);});
 it('expands a deep acyclic shared graph iteratively',()=>{const nodes:unknown[]=[['atom',-1],['atom',null],['list','']];let previous=1;for(let i=0;i<2000;i++){nodes.push(['list','0,'+previous]);previous=nodes.length-1;}nodes.push(['record',['keys','value'],'2,'+previous]);const graph={format:'canonical-decimal-edges-v1',root:nodes.length-1,nodes},decoded=unpackAlgebraicArtifactData(fresh(),graph,bounds);let current=decoded;for(let i=0;i<2000;i++){expect(Array.isArray(current)).toBe(true);current=(current as unknown[])[0];}expect(current).toBe(null);});
 it('reduces repeated transport keys while keeping the whole-data node limit',()=>{const input=Array.from({length:1500},(_,i)=>Object.fromEntries(Array.from({length:50},(_,j)=>['field'+j,String(i)])));expect(()=>packRecursiveArtifactGraph(fresh(),input,bounds)).toThrow(/resource-limit.*artifact-nodes/);const data=packAlgebraicArtifactData(fresh(),input,bounds);expect(unpackAlgebraicArtifactData(fresh(),data,bounds)).toEqual(input);expect(()=>packAlgebraicArtifactData(fresh(),input,{...bounds,artifactNodes:100})).toThrow(/resource-limit/);});
});
