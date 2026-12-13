// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it, vi} from 'vitest';
import {bounds, fresh, quadratic} from './__tests__/algebraic-support';
import {AlgebraicField, constructAlgebraicExtensionWithin} from './algebraic-field';
import {AlgebraicEmbedding} from './algebraic-embedding';
import {PolynomialRing} from './polynomial';
import {differentiateAlgebraicWithin, verifyAlgebraicDerivative} from './algebraic-derivative';
import {decodeAlgebraicDerivative, decodeAlgebraicValue, encodeAlgebraicDerivative, encodeAlgebraicValue} from './algebraic-wire';
import * as derivatives from './algebraic-derivative';
import * as factorization from './algebraic-factorization';
import * as construction from './algebraic-field';

describe('deep algebraic construction foundations', () => {
  it.each([16, 32])('retains two nonlinear extensions and supplied linear owners through height %i', height => {
    const s = quadratic(), deep = {...bounds};
    const {owner, input, proof, expected} = s.ctx.operation(() => {
      const c = s.ctx, ring = new PolynomialRing(s.owner, 'constantRoot');
      let owner: AlgebraicField<unknown> = constructAlgebraicExtensionWithin(c, ring,
        ring.make(c, [s.owner.fromInteger(c, -2n), s.owner.fromInteger(c, 0n), s.owner.fromInteger(c, 1n)]), deep);
      const hidden = owner.generator(c), lower = owner.embed(c, s.a), original = owner.add(c, lower, hidden), start = owner;
      for (let level = owner.height + 1; level <= height; level++) {
        const r = new PolynomialRing(owner, `linear${level}`);
        owner = constructAlgebraicExtensionWithin(c, r, r.make(c, [owner.negate(c, owner.generator(c)), owner.fromInteger(c, 1n)]), deep);
      }
      const embedding = AlgebraicEmbedding.ancestor(c, start, owner, deep), input = embedding.map(c, original);
      const expected = embedding.map(c, start.inverse(c, start.multiply(c, start.fromInteger(c, 2n), lower)));
      const proof = differentiateAlgebraicWithin(c, owner, input, deep);
      expect(owner.equal(c, expected, proof.derivative)).toBe(true); expect(owner.height).toBe(height);
      return {owner, input, proof, expected};
    });
    verifyAlgebraicDerivative(fresh(), owner, input, expected, proof, deep);
    const valueData = encodeAlgebraicValue(fresh(), owner, input, deep), derivativeData = encodeAlgebraicDerivative(fresh(), owner, input, expected, proof, deep);
    expect((valueData as {version: number}).version).toBe(2); expect((derivativeData as {version: number}).version).toBe(2);
    const disabled = [vi.spyOn(derivatives, 'differentiateAlgebraicWithin'), vi.spyOn(factorization, 'factorAlgebraicPolynomialWithin'),
      vi.spyOn(construction, 'constructAlgebraicExtensionWithin')];
    for (const spy of disabled) spy.mockImplementation(() => {throw Error('producer disabled');});
    try {
      const decoded = decodeAlgebraicValue(fresh(), owner, JSON.parse(JSON.stringify(valueData)), deep);
      expect(owner.equal(s.ctx, decoded, input)).toBe(true);
      const replay = decodeAlgebraicDerivative(fresh(), owner, input, expected, JSON.parse(JSON.stringify(derivativeData)), deep);
      verifyAlgebraicDerivative(fresh(), owner, input, expected, replay, deep);
    } finally {vi.restoreAllMocks();}
  }, 300_000);
});
