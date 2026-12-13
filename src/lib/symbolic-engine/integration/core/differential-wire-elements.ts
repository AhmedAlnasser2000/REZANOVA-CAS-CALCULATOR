// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {DifferentialElement as E, DifferentialField} from './differential-field';
import {rational} from './rational';
import * as w from './decision-wire-algebra';

/** Exact-level interpretation is part of the reconstruction cache key. The
 * caller creates a fresh reader whenever it changes the supplied owner list. */
export function differentialWireElements(ctx: ExecutionContext, owners: readonly DifferentialField[]) {
  const completed = new WeakMap<object, Map<DifferentialField, E>>();
  const integer = (v: unknown) => {
    demand(typeof v === 'string', 'invalid-input', 'artifact integer string'); ctx.integerText(v);
    demand(/^(0|-?[1-9][0-9]*)$/.test(v), 'invalid-input', 'artifact integer'); const n = BigInt(v); ctx.integer(n); return n;
  };
  type Frame = {raw: Record<string, unknown>; owner: DifferentialField; numerator: readonly unknown[]; denominator: readonly unknown[]};
  const read = (input: unknown, expectedLevel?: number): E => {
    ctx.allocate(2); const frames: Frame[] = [];
    const known = (value: unknown, level: number): E | undefined => {
      ctx.tick();
      demand(value !== null && typeof value === 'object', 'invalid-input', 'artifact element');
      return completed.get(value)?.get(owners[level]);
    };
    const retain = (raw: object, owner: DifferentialField, value: E) => {
      let byOwner = completed.get(raw); if (!byOwner) {ctx.allocate(2); byOwner = new Map(); completed.set(raw, byOwner);}
      ctx.allocate(2); byOwner.set(owner, value);
    };
    const enter = (v: unknown, level?: number): E | undefined => {
      demand(v !== null && typeof v === 'object', 'invalid-input', 'artifact element');
      const raw = w.record(ctx, v, Object.hasOwn(v, 'scalar') ? ['level', 'scalar'] : ['level', 'numerator', 'denominator']);
      demand(typeof raw.level === 'number' && Number.isSafeInteger(raw.level) && raw.level >= 0 && raw.level < owners.length
        && (level === undefined || level === raw.level), 'domain-mismatch', 'forward or incompatible field reference');
      const owner = owners[raw.level], retained = completed.get(v)?.get(owner); if (retained) return retained;
      if (raw.level === 0) {
        const pair = w.array(ctx, raw.scalar); demand(pair.length === 2, 'invalid-input', 'rational pair');
        const n = integer(pair[0]), d = integer(pair[1]), q = rational(ctx, n, d);
        demand(q.numerator === n && q.denominator === d, 'invalid-input', 'noncanonical rational');
        const result = owner.scalar(ctx, q); retain(v, owner, result); return result;
      }
      const numerator = w.array(ctx, raw.numerator), denominator = w.array(ctx, raw.denominator);
      ctx.degree(Math.max(numerator.length, denominator.length) - 1); ctx.allocate(6);
      frames.push({raw, owner, numerator, denominator}); return undefined;
    };
    let result = enter(input, expectedLevel);
    while (frames.length) {
      ctx.tick(); const frame = frames[frames.length - 1], level = frame.owner.height - 1;
      let missing = false;
      for (const cs of [frame.numerator, frame.denominator]) {
        for (const c of cs) {if (!known(c, level)) {enter(c, level); missing = true; break;}}
        if (missing) break;
      }
      if (missing) continue;
      ctx.allocate(frame.numerator.length + frame.denominator.length);
      const numerator = frame.numerator.map(c => known(c, level)!), denominator = frame.denominator.map(c => known(c, level)!);
      result = frame.owner.make(ctx, numerator, denominator);
      demand(result.kind === 'fraction', 'invalid-input', 'fraction encoding'); const ring = frame.owner.fractions!.ring;
      demand(result.value.numerator.coefficients.length === numerator.length && result.value.denominator.coefficients.length === denominator.length
        && ring.equal(ctx, result.value.numerator, ring.make(ctx, numerator)) && ring.equal(ctx, result.value.denominator, ring.make(ctx, denominator)),
      'invalid-input', 'noncanonical fraction');
      retain(frame.raw, frame.owner, result); frames.pop();
    }
    return result!;
  };
  return read;
}
