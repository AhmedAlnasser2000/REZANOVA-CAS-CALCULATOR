import {describe, expect, it} from 'vitest';
import {bounds, setup} from './differential-test-support';
import * as w from './decision-wire-algebra';
import {encodeStackCodecGraph} from './stack-codec';
import {recursiveArtifactGraphWriterWithin, unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import {inspectExactArtifact} from './artifact-bounds';
import {ExecutionContext} from './execution';

describe('codec continuation execution', () => {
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
