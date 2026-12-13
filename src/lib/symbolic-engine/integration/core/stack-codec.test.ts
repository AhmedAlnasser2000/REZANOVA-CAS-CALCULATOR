// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it} from 'vitest';
import {bounds, setup} from './differential-test-support';
import * as w from './decision-wire-algebra';
import {deferredCodec,encodeStackCodecGraph,memoStackCodec,ScopedCodecFactory} from './stack-codec';
import {recursiveArtifactGraphWriterWithin, unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import {inspectExactArtifact} from './artifact-bounds';
import {ExecutionContext} from './execution';

describe('codec continuation execution', () => {
  it('binds factory reuse to an exact operation, owner and interpretation key',()=>{
    const s=setup(),factory=new ScopedCodecFactory(),owner={},other={},key={},strict={};let builds=0;
    const get=(o:object,k:object,value:1|2)=>factory.get(s.ctx,o,()=>k,()=>{builds++;return w.structure(s.ctx,{a:w.literal(s.ctx,value)});});
    const first=s.ctx.operation(()=>{
      const a=get(owner,key,1);expect(get(owner,key,1)).toBe(a);const data=Object.freeze({a:1});a.decode(data);
      expect(()=>get(other,key,2).decode(data)).toThrow('invalid-input');
      expect(()=>get(owner,strict,2).decode(data)).toThrow('invalid-input');return a;
    });
    expect(builds).toBe(3);s.ctx.operation(()=>expect(get(owner,key,1)).not.toBe(first));expect(builds).toBe(4);
  });
  it('never reuses a shallow-frozen datum with mutable descendants',()=>{
    const s=setup(),cache=new WeakMap<object,unknown>();let checked=0;
    const parts=w.structure(s.ctx,{items:w.list(s.ctx,w.literal(s.ctx,1))}),codec=memoStackCodec(s.ctx,w.mappedCodec(s.ctx,parts,v=>v,v=>{checked++;return v;}),()=>cache);
    s.ctx.operation(()=>{
      const items=[1],raw=Object.freeze({items});codec.decode(raw);items[0]=2;
      expect(()=>codec.decode(raw)).toThrow('invalid-input');expect(checked).toBe(1);
      const immutable=Object.freeze({items:Object.freeze([1])});codec.decode(immutable);codec.decode(immutable);expect(checked).toBe(2);
    });
  });
  it('builds only visited recursive branches and discards deferred plans at operation exit', () => {
    const s=setup();let built=0;
    function factory(n:number):w.EvidenceCodec<unknown>{
      built++;return n?w.structure(s.ctx,{child:deferredCodec(s.ctx,()=>factory(n-1))}):w.literal(s.ctx,0);
    }
    const unused=w.optional(deferredCodec(s.ctx,()=>{throw Error('unvisited branch built');}));
    expect(unused.encode(null)).toBe(null);expect(unused.decode(null)).toBe(null);
    const codec=factory(12_000);let value:unknown=0;
    for(let i=0;i<12_000;i++)value=Object.freeze({child:value});
    expect(built).toBe(1);
    const first=s.ctx.operation(()=>{const writer=recursiveArtifactGraphWriterWithin(s.ctx);return writer.finish(encodeStackCodecGraph(codec,value,writer));});
    expect(built).toBe(12_001);
    const second=s.ctx.operation(()=>{const writer=recursiveArtifactGraphWriterWithin(s.ctx);return writer.finish(encodeStackCodecGraph(codec,value,writer));});
    expect(built).toBe(24_001);expect(second).toEqual(first);
  });
  it('directly encodes and reconstructs 12,000 logical codec levels', () => {
    const s = setup(); let codec: w.EvidenceCodec<unknown> = w.literal(s.ctx, 0), value: unknown = 0;
    for (let i = 0; i < 12_000; i++) {codec = w.structure(s.ctx, {child: codec}); value = Object.freeze({child: value});}
    const writer = recursiveArtifactGraphWriterWithin(s.ctx), graph = writer.finish(encodeStackCodecGraph(codec, value, writer));
    inspectExactArtifact(s.ctx, bounds, graph); expect(graph.nodes).toHaveLength(12_001);
    const raw = unpackRecursiveArtifactGraph(new ExecutionContext(s.ctx.limits), graph, bounds);
    let decoded = codec.decode(raw);
    for (let i = 0; i < 12_000; i++) {expect(Object.isFrozen(decoded)).toBe(true); decoded = (decoded as {child: unknown}).child;}
    expect(decoded).toBe(0);
  });
  it('retains wire shapes and distinguishes codec interpretations of shared immutable data', () => {
    const s = setup(), left = w.structure(s.ctx, {a: w.literal(s.ctx, 1)}), right = w.structure(s.ctx, {a: w.literal(s.ctx, 2)});
    const codec = w.structure(s.ctx, {left, right}), shared = Object.freeze({a: 1});
    expect(() => codec.decode(Object.freeze({left: shared, right: shared}))).toThrow('invalid-input');
    const input = {left: {a: 1 as const}, right: {a: 2 as const}}, writer = recursiveArtifactGraphWriterWithin(s.ctx);
    const graph = writer.finish(encodeStackCodecGraph(codec, input, writer));
    expect(unpackRecursiveArtifactGraph(s.ctx, graph, bounds)).toEqual(codec.encode(input));
    expect(codec.decode(codec.encode(input))).toEqual(input);
  });
  it('retains failed-child validation and sticky resource checks', () => {
    const s = setup(), codec = w.list(s.ctx, w.literal(s.ctx, 1)), bad = Object.freeze([2]);
    for (let i = 0; i < 2; i++) expect(() => codec.decode(bad)).toThrow('invalid-input');
    const ctx = new ExecutionContext({...s.ctx.limits, allocation: 2});
    expect(() => w.list(ctx, w.literal(ctx, 1)).decode([1])).toThrow('resource-limit');
    expect(() => ctx.tick()).toThrow('resource-limit');
  });
});
