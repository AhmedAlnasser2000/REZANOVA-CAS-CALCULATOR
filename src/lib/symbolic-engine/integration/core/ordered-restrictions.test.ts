// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe,expect,it} from 'vitest';
import {setup,bounds} from './differential-test-support';
import {demand,ExecutionContext} from './execution';
import {concatenateRestrictions,emptyRestrictions,materializeRestrictions,prefixRestrictions,restrictionEntry,restrictionSequence,
  verifyOrderedRestrictions,type RestrictionNode} from './ordered-restrictions';
import {orderedRestrictionsCodec} from './ordered-restrictions-wire';
import {encodeStackCodecGraph} from './stack-codec';
import {recursiveArtifactGraphWriterWithin,unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import * as w from './decision-wire-algebra';

interface Entry {readonly kind:'denominator';readonly path:string;readonly value:number}
const equal=(a:Entry,b:Entry)=>demand(a.kind===b.kind&&a.path===b.path&&a.value===b.value,'verification-failed','fixture restriction identity');
describe('lossless shared restriction sequences',()=>{
  it('preserves every ordered occurrence, relative path and original array reading',()=>{
    const {ctx}=setup(),leaf=restrictionEntry<Entry>(ctx,Object.freeze({kind:'denominator',path:'',value:3}));
    const root=concatenateRestrictions(ctx,[emptyRestrictions<Entry>(ctx),prefixRestrictions(ctx,'input.numerator.0',leaf),prefixRestrictions(ctx,'input.denominator.0',leaf)]);
    const sequence=restrictionSequence(ctx,root),entries=materializeRestrictions(ctx,sequence,2);
    expect(entries).toEqual([{kind:'denominator',path:'input.numerator.0',value:3},{kind:'denominator',path:'input.denominator.0',value:3}]);
    verifyOrderedRestrictions(ctx,sequence,entries,equal);verifyOrderedRestrictions(ctx,entries,sequence,equal);
    const codec=orderedRestrictionsCodec<Entry>(ctx,w.structure(ctx,{kind:w.literal(ctx,'denominator'),path:w.literal(ctx,'input.numerator.0','input.denominator.0'),value:w.integer(ctx)}));
    expect(codec.encode(entries)).toEqual(entries);expect(codec.decode(entries)).toEqual(entries);
    expect(()=>verifyOrderedRestrictions(ctx,sequence,entries.slice(1),equal)).toThrow('verification-failed');
  });
  it('checks billions of represented occurrences without expanding them and binds the codec interpretation',()=>{
    const s=setup(),ctx=s.ctx;let node:RestrictionNode<Entry>=restrictionEntry(ctx,Object.freeze({kind:'denominator',path:'',value:1}));
    for(let i=0;i<32;i++)node=concatenateRestrictions(ctx,[prefixRestrictions(ctx,'.numerator.0',node),prefixRestrictions(ctx,'.denominator.0',node)]);
    const sequence=restrictionSequence(ctx,node),entry:w.EvidenceCodec<Entry>=w.structure(ctx,{kind:w.literal(ctx,'denominator'),path:w.literal(ctx,''),value:w.integer(ctx)}),codec=orderedRestrictionsCodec(ctx,entry);
    const writer=recursiveArtifactGraphWriterWithin(ctx),graph=writer.finish(encodeStackCodecGraph(codec,sequence,writer));
    expect(graph.nodes.length).toBeLessThan(250);
    const decoded=codec.decode(unpackRecursiveArtifactGraph(new ExecutionContext(ctx.limits),graph,bounds));
    verifyOrderedRestrictions(ctx,sequence,decoded,equal);
    const stop=new ExecutionContext(ctx.limits);expect(()=>materializeRestrictions(stop,sequence,2)).toThrow('restriction expansion');expect(()=>stop.tick()).toThrow('resource-limit');
    const wrong=orderedRestrictionsCodec(ctx,w.structure(ctx,{kind:w.literal(ctx,'denominator'),path:w.literal(ctx,''),value:w.literal(ctx,2)}));
    expect(()=>wrong.decode(unpackRecursiveArtifactGraph(ctx,graph,bounds))).toThrow('invalid-input');
  });
  it('rejects altered paths, missing coverage, accessor nodes and trusted flags',()=>{
    const {ctx}=setup(),leaf=restrictionEntry<Entry>(ctx,{kind:'denominator',path:'',value:1}),sequence=restrictionSequence(ctx,prefixRestrictions(ctx,'input',leaf));
    for(const root of [prefixRestrictions(ctx,'changed',leaf),emptyRestrictions<Entry>(ctx),{...sequence.root,verified:true} as unknown as RestrictionNode<Entry>])
      expect(()=>verifyOrderedRestrictions(ctx,sequence,restrictionSequence(ctx,root),equal)).toThrow('verification-failed');
    const accessor=Object.defineProperty({},'kind',{get(){throw Error('accessor evaluated');}}) as RestrictionNode<Entry>;
    expect(()=>verifyOrderedRestrictions(ctx,sequence,restrictionSequence(ctx,accessor),equal)).toThrow('verification-failed');
    const cycle:{kind:'prefix';prefix:string;child?:unknown}={kind:'prefix',prefix:'loop'};cycle.child=cycle;
    expect(()=>materializeRestrictions(ctx,restrictionSequence(ctx,cycle as RestrictionNode<Entry>),5)).toThrow('cyclic restriction');
  });
});
