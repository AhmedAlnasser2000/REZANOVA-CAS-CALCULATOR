// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it, vi} from 'vitest';
import {DifferentialField as DF, type DifferentialElement} from './differential-field';
import {bounds, setup} from './differential-test-support';
import {ExecutionContext} from './execution';
import {differentiateWithin, verifyDerivative} from './differential-derivative';
import * as derivatives from './differential-derivative';
import {differentialOwnerChain} from './differential-owner-chain';
import {decodeDifferentialArtifact, encodeDifferentialArtifact} from './differential-wire';

describe('deep registered differential arithmetic foundations', () => {
  it.each([16, 32])('constructs, embeds and independently differentiates a height-%i cross-level quotient', height => {
    const s = setup(), deep = {...bounds};
    const {owner, input, expected, proof, middle} = s.ctx.operation(() => {
      let owner = s.f; const generators: DifferentialElement[] = [s.x];
      for (let level = 2; level <= height; level++) {
        owner = DF.formal(s.ctx, owner, `t${level}`, [owner.fromInteger(s.ctx, 0n), owner.fromInteger(s.ctx, BigInt(level))], deep);
        generators.push(owner.generator(s.ctx));
      }
      const middle = generators[height / 2 - 1], x = owner.embed(s.ctx, s.x), t = owner.embed(s.ctx, middle);
      const inverse = owner.inverse(s.ctx, owner.generator(s.ctx));
      const input = owner.add(s.ctx, owner.multiply(s.ctx, x, t), inverse);
      const expected = owner.subtract(s.ctx, owner.multiply(s.ctx, t,
        owner.add(s.ctx, owner.fromInteger(s.ctx, 1n), owner.multiply(s.ctx, x, owner.fromInteger(s.ctx, BigInt(height / 2))))),
      owner.multiply(s.ctx, owner.fromInteger(s.ctx, BigInt(height)), inverse));
      const proof = differentiateWithin(s.ctx, owner, input);
      expect(owner.equal(s.ctx, proof.derivative, expected)).toBe(true);
      const chain = differentialOwnerChain(s.ctx, owner);
      expect(chain.levels).toHaveLength(height + 1); expect(chain.index(middle.owner)).toBe(height / 2);
      expect(differentialOwnerChain(s.ctx, owner)).toBe(chain);
      return {owner, input, expected, proof, middle};
    });
    const disabled = vi.spyOn(derivatives, 'differentiateWithin').mockImplementation(() => {throw new Error('producer called');});
    try {verifyDerivative(new ExecutionContext(s.ctx.limits), owner, input, proof);} finally {disabled.mockRestore();}
    const wire = encodeDifferentialArtifact(new ExecutionContext(s.ctx.limits), owner, {elements: [input, middle], derivatives: [proof]}, deep);
    expect((wire as {version: number}).version).toBe(2);
    const replay = decodeDifferentialArtifact(new ExecutionContext(s.ctx.limits), owner, JSON.parse(JSON.stringify(wire)), deep);
    expect(replay.owner.height).toBe(height); expect(replay.owner).not.toBe(owner);
    expect(encodeDifferentialArtifact(new ExecutionContext(s.ctx.limits), replay.owner, replay, deep)).toEqual(wire);
    expect(() => verifyDerivative(new ExecutionContext(s.ctx.limits), owner, input, {...proof, derivative: input})).toThrow('verification-failed');
    expect(() => owner.embed(s.ctx, setup().x)).toThrow('domain-mismatch');
    expect(() => middle.owner.assert(s.ctx, input)).toThrow('domain-mismatch');
    expect(Object.isFrozen(expected)).toBe(true);
  }, 300_000);
  it('rechecks retained values under fresh degree/integer limits and rejects forged metadata', () => {
    const s = setup(), huge = s.p([2n ** 60n, 1n]);
    s.ctx.operation(() => s.f.assert(s.ctx, huge));
    for (const limits of [{...s.ctx.limits, integerBits: 16}, {...s.ctx.limits, degree: 0}]) {
      const strict = new ExecutionContext(limits);
      expect(() => strict.operation(() => s.f.assert(strict, huge))).toThrow('resource-limit');
    }
    expect(() => differentialOwnerChain(s.ctx, Object.assign(Object.create(DF.prototype), {height: 0}))).toThrow('domain-mismatch');
    expect(() => s.f.assert(s.ctx, {...huge, owner: s.f})).toThrow('domain-mismatch');
  });
  it('indexes the approved height-32 owned construction chain', () => {
    const s = setup(), deep = {...bounds};
    s.ctx.operation(() => {
      let owner = s.q;
      for (let i = 1; i <= 32; i++) owner = DF.formal(s.ctx, owner, `t${i}`, [], deep);
      const chain = differentialOwnerChain(s.ctx, owner);
      expect(chain.levels).toHaveLength(33); expect(chain.index(s.q)).toBe(0); expect(chain.index(owner)).toBe(32);
      expect(Object.isFrozen(chain)).toBe(true); expect(Object.isFrozen(chain.levels)).toBe(true);
    });
  });
});
