// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {describe, expect, it} from 'vitest';
import {ExecutionContext} from './execution';
import {runRecursiveExecution, resumeRecursive, type RecursiveExecution} from './recursive-execution';
import {retainImmutableExactEvidence} from './owned-validation';
import {bounds, setup} from './differential-test-support';
import {DifferentialField as DF, type DifferentialElement as E} from './differential-field';
import {factorCoefficientDomain} from './factorization-domain';
import {flattenFactorCoefficient, unflattenFactorCoefficient} from './factorization-conversion';
import {MultivariateRing} from './multivariate-polynomial';
import {rationalField as Q} from './field';
import {extractRecursiveConstant, verifyRecursiveConstantExtraction} from './recursive-constant-extraction';

describe('height-independent procedure control and coefficient conversion', () => {
  it('resumes beyond the host call stack and starts each operation cold', () => {
    const {ctx} = setup();
    function* descend(n: number): RecursiveExecution<number> {
      if (!n) return 7;
      const lower = yield* resumeRecursive(descend(n - 1)); return lower + 1;
    }
    const before = ctx.usage;
    expect(ctx.operation(() => runRecursiveExecution(ctx, descend(12_000)))).toBe(12_007);
    const first = ctx.usage;
    expect(ctx.operation(() => runRecursiveExecution(ctx, descend(12_000)))).toBe(12_007);
    expect(ctx.usage.work - first.work).toBe(first.work - before.work);
    expect(ctx.usage.allocation - first.allocation).toBe(first.allocation - before.allocation);
  });
  it('preserves sticky exhaustion and never resumes a parent after failed work', () => {
    const ctx = new ExecutionContext({...setup().ctx.limits, allocation: 200}); let resumed = 0;
    function* descend(n: number): RecursiveExecution<number> {
      if (!n) return 1;
      const lower = yield* resumeRecursive(descend(n - 1)); resumed++; return lower + 1;
    }
    expect(() => ctx.operation(() => runRecursiveExecution(ctx, descend(1_000)))).toThrow('resource-limit');
    expect(resumed).toBe(0); expect(() => ctx.operation(() => 0)).toThrow('resource-limit');
    const host = new TypeError('unexpected host failure');
    function* fail(n=1): RecursiveExecution<never> {if(n)yield* resumeRecursive(fail(n-1));throw host;}
    expect(() => runRecursiveExecution(setup().ctx, fail())).toThrow(host);
  });
  it('retains native identities while copying deep mutable containers', () => {
    const s = setup(), native = s.p([2, 1]); let source: {value: E; child: unknown} = {value: native, child: null};
    for (let i = 0; i < 12_000; i++) source = {value: native, child: source};
    const retained = retainImmutableExactEvidence(s.ctx, source); let cursor: unknown = retained;
    for (let i = 0; i <= 12_000; i++) {
      const record = cursor as typeof source; expect(Object.isFrozen(record)).toBe(true);
      expect(record.value).toBe(native); expect(record.value.owner).toBe(s.f); cursor = record.child;
    }
    expect(cursor).toBe(null); expect(Object.isFrozen(source)).toBe(false);
    expect(retainImmutableExactEvidence(s.ctx, retained)).toBe(retained);
    const cycle: {child?: unknown} = {}; cycle.child = cycle;
    expect(() => retainImmutableExactEvidence(s.ctx, cycle)).toThrow('invalid-input');
    const accessor = Object.defineProperty({}, 'hidden', {get() {throw Error('accessor evaluated');}});
    expect(() => retainImmutableExactEvidence(s.ctx, accessor)).toThrow('exact evidence accessor');
  });
  it.each([16, 32])('converts a nontrivial height-%i fraction and extracts constants with checked reconstruction', height => {
    const s = setup(), deep = {...bounds};
    s.ctx.operation(() => {
      let owner = s.f; const generators: E[] = [s.x];
      for (let i = 2; i <= height; i++) {
        owner = DF.formal(s.ctx, owner, `t${i}`, [owner.fromInteger(s.ctx, 1n)], deep);
        generators.push(owner.generator(s.ctx));
      }
      const a = owner.embed(s.ctx, generators[Math.floor(height / 2)]), top = owner.generator(s.ctx);
      const numerator = owner.add(s.ctx, owner.multiply(s.ctx, top, a), owner.fromInteger(s.ctx, 3n));
      const denominator = owner.add(s.ctx, owner.embed(s.ctx, s.x), owner.fromInteger(s.ctx, 1n));
      const input = owner.exactDivide(s.ctx, numerator, denominator), domain = factorCoefficientDomain(s.ctx, owner);
      const ring = MultivariateRing.create(s.ctx, Q, height), flat = flattenFactorCoefficient(s.ctx, domain, ring, input);
      const n = unflattenFactorCoefficient(s.ctx, domain, ring, flat.numerator), d = unflattenFactorCoefficient(s.ctx, domain, ring, flat.denominator);
      expect(owner.equal(s.ctx, n, owner.multiply(s.ctx, input, d))).toBe(true);
      const polynomial = owner.add(s.ctx, top, owner.fromInteger(s.ctx, 5n));
      const extraction = extractRecursiveConstant(s.ctx, owner, polynomial);
      expect(extraction.constant.numerator).toBe(5n);
      verifyRecursiveConstantExtraction(s.ctx, owner, polynomial, extraction);
      expect(() => verifyRecursiveConstantExtraction(s.ctx, owner, polynomial, {...extraction, constant: Q.fromInteger(s.ctx, 6n)})).toThrow('verification-failed');
      expect(() => flattenFactorCoefficient(s.ctx, domain, ring, setup().x)).toThrow('domain-mismatch');
    });
  }, 300_000);
});
