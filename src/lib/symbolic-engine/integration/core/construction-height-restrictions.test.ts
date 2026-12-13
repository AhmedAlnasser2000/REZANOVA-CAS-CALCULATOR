// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,expect,it} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {DifferentialField as DF,type DifferentialElement as E} from './differential-field';
import {ExecutionContext} from './execution';
import {factorCoefficientDomain} from './factorization-domain';
import {recursiveConditions,verifyRecursiveConditions,type RecursiveCondition,type RecursiveConditionSource} from './recursive-conditions';
import {concatenateRestrictions,materializeRestrictions,prefixRestrictions,restrictionEntry,restrictionSequence,type RestrictionNode} from './ordered-restrictions';
import {classifyRestrictions} from './restriction-classification';
import {orderedRestrictionsCodec} from './ordered-restrictions-wire';
import {encodeStackCodecGraph} from './stack-codec';
import {recursiveArtifactGraphWriterWithin,unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import {normalizationText} from './exponential-normalization-wire-values';
import * as w from './decision-wire-algebra';

describe('complete compressed native evaluation provenance',()=>{
  it('matches the original full traversal and ordering on nontrivial shared coefficients',()=>{
    const s=setup(),t=DF.formal(s.ctx,s.f,'t',[s.p([1])],bounds),input=t.make(s.ctx,[s.p([1],[0,1]),s.p([2],[1,1])],[s.p([3],[2,1]),s.p([1])]);
    const sources:RecursiveConditionSource[]=[{path:'construction.argument',value:s.x,nonzero:true},{path:'input',value:input}],expected:RecursiveCondition[]=[];
    const add=(kind:RecursiveCondition['kind'],path:string,value:E)=>expected.push({kind,path,value:t.embed(s.ctx,value)});
    function visit(value:E,path:string){
      if(value.kind==='scalar')return;
      const field=value.owner.fractions!,ring=field.ring;
      add('denominator',path,value.owner.fraction(s.ctx,field.make(s.ctx,value.value.denominator,ring.one(s.ctx))));
      for(const side of ['numerator','denominator'] as const)for(let i=0;i<value.value[side].coefficients.length;i++)visit(value.value[side].coefficients[i],`${path}.${side}.${i}`);
    }
    for(const source of sources){if(source.nonzero)add('logarithm-argument',source.path,source.value);visit(source.value,source.path);}
    const sequence=recursiveConditions(s.ctx,t,sources),expanded=materializeRestrictions(s.ctx,sequence,bounds.artifactNodes);
    expect(expanded.map(e=>[e.kind,e.path])).toEqual(expected.map(e=>[e.kind,e.path]));
    for(let i=0;i<expected.length;i++)expect(t.equal(s.ctx,expanded[i].value,expected[i].value)).toBe(true);
    verifyRecursiveConditions(s.ctx,t,sources,expected);verifyRecursiveConditions(s.ctx,t,sources,sequence);
  });
  it('preserves exact classification across split path tokens and source remapping',()=>{
    const s=setup(),entry=(kind:RecursiveCondition['kind'],path:string)=>restrictionEntry(s.ctx,Object.freeze({kind,path,value:s.p([1])}));
    const node=concatenateRestrictions(s.ctx,[
      prefixRestrictions(s.ctx,'constr',prefixRestrictions(s.ctx,'uction.2.argument',entry('denominator',''))),
      prefixRestrictions(s.ctx,'input.numer',prefixRestrictions(s.ctx,'ator.',entry('denominator','0'))),
      prefixRestrictions(s.ctx,'primitive.log.1.no',entry('logarithm-argument','rm')),
      prefixRestrictions(s.ctx,'input',entry('denominator','')),
    ]),source=restrictionSequence(s.ctx,node),mapped=classifyRestrictions(s.ctx,s.f,source,'native');
    const original=materializeRestrictions(s.ctx,source,4),expanded=materializeRestrictions(s.ctx,mapped,4);
    expect(expanded.map(e=>e.path)).toEqual(original.map(e=>e.path));
    expect(expanded.map(e=>e.category)).toEqual(['construction','coefficient-denominator','log-norm','outer-denominator']);
    expect(materializeRestrictions(s.ctx,classifyRestrictions(s.ctx,s.f,source,'subsidiary'),4).map(e=>e.category))
      .toEqual(['construction','coefficient-denominator','coefficient-denominator','coefficient-denominator']);
  });
  it.each([16,32])('constructs, checks and replays every logical denominator occurrence at height %i',height=>{
    const s=setup(),deep={...bounds};
    s.ctx.operation(()=>{
      let owner=s.f;for(let i=2;i<=height;i++)owner=DF.formal(s.ctx,owner,`t${i}`,[owner.fromInteger(s.ctx,1n)],deep);
      const input=owner.fromInteger(s.ctx,1n),sources=[{path:'input',value:input}],sequence=recursiveConditions(s.ctx,owner,sources);
      const counts=new Map<RestrictionNode<RecursiveCondition>,bigint>(),pending=[{node:sequence.root,complete:false}];
      while(pending.length){const {node,complete}=pending.pop()!;if(counts.has(node))continue;
        const children=node.kind==='prefix'?[node.child]:node.kind==='concat'?node.parts:[];
        if(!complete){pending.push({node,complete:true});for(const child of children)pending.push({node:child,complete:false});}
        else counts.set(node,node.kind==='entry'?1n:children.reduce((sum,c)=>sum+counts.get(c)!,0n));
      }
      expect(counts.get(sequence.root)).toBe((1n<<BigInt(height))-1n);
      verifyRecursiveConditions(new ExecutionContext(s.ctx.limits),owner,sources,sequence);
      const value=factorCoefficientDomain(s.ctx, owner).codec(s.ctx),codec=orderedRestrictionsCodec(s.ctx,w.structure(s.ctx,{
        kind:w.literal(s.ctx,'denominator','logarithm-argument'),path:normalizationText(s.ctx),value}));
      const writer=recursiveArtifactGraphWriterWithin(s.ctx),graph=writer.finish(encodeStackCodecGraph(codec,sequence,writer));
      expect(graph.nodes.length).toBeLessThan(bounds.artifactNodes);
      const raw=unpackRecursiveArtifactGraph(new ExecutionContext(s.ctx.limits),structuredClone(graph),bounds),decoded=codec.decode(raw);
      verifyRecursiveConditions(new ExecutionContext(s.ctx.limits),owner,sources,decoded);
      expect(()=>verifyRecursiveConditions(s.ctx,owner,sources,restrictionSequence(s.ctx,prefixRestrictions(s.ctx,'changed',sequence.root)))).toThrow('verification-failed');
      expect(()=>verifyRecursiveConditions(s.ctx,owner,sources,[])).toThrow('verification-failed');
    });
  },300_000);
});
