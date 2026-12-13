// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it} from 'vitest';
import {ArtifactExportTooLarge, inspectExactArtifact, optionalArtifactExport} from './artifact-bounds';
import {bounds, setup} from './differential-test-support';
import {ExecutionContext} from './execution';

describe('stack-safe exact artifact inspection', () => {
  it('retains JSON byte accounting and conservative control-character charges', () => {
    const s = setup();
    for (const input of [null, true, false, -12, ['\\', '"', 'é', '漢', '😀', '\ud800', '\udfff'],
      {empty: {}, items: [0, {value: 'abc'}]}, Object.assign(Object.create(null), {x: 1})])
      expect(inspectExactArtifact(s.ctx, bounds, input)).toBe(new TextEncoder().encode(JSON.stringify(input)).length);
    expect(inspectExactArtifact(s.ctx, bounds, '\n\t')).toBe(14);
  });
  it('checks deep physical data without using the JavaScript call stack', () => {
    const s = setup(); let input: unknown = 0;
    for (let i = 0; i < 12_000; i++) input = [input];
    const deep = {...bounds, artifactDepth: 12_000};
    expect(inspectExactArtifact(s.ctx, deep, input)).toBe(24_001);
    expect(() => inspectExactArtifact(new ExecutionContext(s.ctx.limits), bounds, input)).toThrow('resource-limit');
  });
  it('rejects getters, symbols, sparse arrays, inherited properties and cycles', () => {
    const s = setup(); let calls = 0;
    const accessor = Object.defineProperty({}, 'a', {enumerable: true, get() {calls++; return 1;}});
    const cycle: unknown[] = []; cycle.push(cycle);
    for (const input of [accessor, {[Symbol('hidden')]: 1}, new Array(1), Object.create({a: 1}), cycle])
      expect(() => inspectExactArtifact(s.ctx, bounds, input)).toThrow('invalid-input');
    expect(calls).toBe(0);
  });
  it('retains optional export failure and charges traversal storage and work', () => {
    const s = setup();
    expect(() => optionalArtifactExport(s.ctx, () => inspectExactArtifact(s.ctx, {...bounds, artifactBytes: 1}, [0])))
      .toThrow(ArtifactExportTooLarge);
    expect(() => s.ctx.tick()).not.toThrow();
    for (const limits of [{...s.ctx.limits, work: 1}, {...s.ctx.limits, allocation: 1}])
      expect(() => inspectExactArtifact(new ExecutionContext(limits), bounds, [0])).toThrow('resource-limit');
  });
});
