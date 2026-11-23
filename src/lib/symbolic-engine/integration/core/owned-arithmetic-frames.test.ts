import {describe, expect, it} from 'vitest';
import {bounds, setup} from './differential-test-support';
import {DifferentialField as DF} from './differential-field';
import {ExecutionContext} from './execution';
import {runOwnedArithmetic, arithmeticRequest} from './owned-arithmetic-frames';

describe('native coefficient arithmetic continuations', () => {
  it.each([16, 32])('normalizes nonmonomial denominators and cross-products at height %i', height => {
    const s = setup(), deep = {...bounds, towerHeight: height};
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
