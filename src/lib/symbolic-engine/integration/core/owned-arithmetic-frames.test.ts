// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it} from 'vitest';
import {bounds, setup} from './differential-test-support';
import {DifferentialField as DF} from './differential-field';
import {ExecutionContext} from './execution';
import {runOwnedArithmetic, arithmeticRequest, hasOwnedArithmetic} from './owned-arithmetic-frames';
import {PolynomialRing} from './polynomial';
import {extendedGcd, verifyBezout} from './polynomial-division';
import type {DifferentialElement} from './differential-field';

describe('native coefficient arithmetic continuations', () => {
  it('retains the fraction-free rational-base algorithm and frames recursive coefficients', () => {
    const s = setup(), first = DF.formal(s.ctx, s.f, 't', [], bounds), next = DF.formal(s.ctx, first, 'u', [], bounds);
    expect(hasOwnedArithmetic(first)).toBe(false);
    expect(hasOwnedArithmetic(next)).toBe(true);
    const one = first.fromInteger(s.ctx, 1n), t = first.generator(s.ctx), x = first.embed(s.ctx, s.x);
    const numerator = first.multiply(s.ctx, first.add(s.ctx, t, x), first.add(s.ctx, t, one));
    expect(first.equal(s.ctx, first.exactDivide(s.ctx, numerator, first.add(s.ctx, t, x)), first.add(s.ctx, t, one))).toBe(true);
    const lifted = next.embed(s.ctx, numerator), u = next.generator(s.ctx);
    expect(next.equal(s.ctx, next.exactDivide(s.ctx, next.multiply(s.ctx, lifted, u), u), lifted)).toBe(true);
  });
  it.each([16, 32])('normalizes nonmonomial denominators and cross-products at height %i', height => {
    const s = setup(), deep = {...bounds};
    s.ctx.operation(() => {
      let owner = s.f;
      for (let i = 2; i <= height; i++) owner = DF.formal(s.ctx, owner, `t${i}`, [], deep);
      const t = owner.generator(s.ctx), x = owner.embed(s.ctx, s.x), one = owner.fromInteger(s.ctx, 1n);
      const left = owner.add(s.ctx, t, x), right = owner.add(s.ctx, t, one), sum = owner.add(s.ctx, left, right);
      const a = owner.exactDivide(s.ctx, owner.multiply(s.ctx, left, right), left);
      expect(owner.equal(s.ctx, a, right)).toBe(true);
      const inverseSum = owner.add(s.ctx, owner.inverse(s.ctx, left), owner.inverse(s.ctx, right));
      expect(owner.equal(s.ctx, inverseSum, owner.exactDivide(s.ctx, sum, owner.multiply(s.ctx, left, right)))).toBe(true);
      expect(owner.isZero(s.ctx, owner.add(s.ctx, sum, owner.negate(s.ctx, sum)))).toBe(true);
      const foreign = setup().x;
      expect(() => runOwnedArithmetic(s.ctx, arithmeticRequest(owner, 'add', left, foreign))).toThrow('domain-mismatch');
    });
  });
  it.each([16, 32])('checks fraction-free coefficient content and Bezout identities at height %i', height => {
    const s = setup();
    s.ctx.operation(() => {
      let owner = s.f;
      for (let i = 2; i <= height; i++) owner = DF.formal(s.ctx, owner, `t${i}`, [], bounds);
      const f = owner, one = f.fromInteger(s.ctx, 1n), t = f.generator(s.ctx),
        u = f.embed(s.ctx, f.parent!.generator(s.ctx)), r = new PolynomialRing<DifferentialElement>(f, 'z'),
        coefficient = f.inverse(s.ctx, f.add(s.ctx, f.multiply(s.ctx, t, t), f.add(s.ctx, u, one))),
        common = r.make(s.ctx, [coefficient, one]),
        left = r.multiply(s.ctx, common, r.make(s.ctx, [f.add(s.ctx, coefficient, one), one])),
        right = r.multiply(s.ctx, common, r.make(s.ctx, [f.add(s.ctx, coefficient, f.fromInteger(s.ctx, 2n)), one])),
        result = extendedGcd(s.ctx, r, left, right);
      expect(r.equal(s.ctx, result.gcd, common)).toBe(true);
      verifyBezout(new ExecutionContext(s.ctx.limits), r, left, right, result);
      expect(() => verifyBezout(s.ctx, r, left, right, {...result, s: r.zero(s.ctx)})).toThrow('verification-failed');
    });
  });
  it('rejects zero divisors and retains sticky work/allocation stops across frames', () => {
    const s = setup(), owner = DF.formal(s.ctx, s.f, 't', [], bounds), t = owner.generator(s.ctx), zero = owner.fromInteger(s.ctx, 0n);
    expect(() => owner.inverse(s.ctx, zero)).toThrow('division-by-zero');
    for (const limits of [{...s.ctx.limits, work: 50}, {...s.ctx.limits, allocation: 50}]) {
      const c = new ExecutionContext(limits);
      expect(() => c.operation(() => owner.multiply(c, t, t))).toThrow('resource-limit');
      expect(() => c.tick()).toThrow('resource-limit');
    }
  });
});
