// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Identical finite construction snapshot ritual, independent of algorithms. */
import {demand} from './execution';
import {PositivePrimeField, type FiniteField} from './positive-field';
import {isPositiveFiniteExtension} from './positive-extension';
import type {PositiveWireContext} from './positive-wire';
import * as w from './decision-wire-algebra';

export function encodeFiniteFieldSnapshot<E>(s: PositiveWireContext, field: FiniteField<E>): unknown {
  s.ctx.allocate(1); const chain = []; let owner = field as FiniteField<unknown>;
  while (isPositiveFiniteExtension(owner)) {s.ctx.tick(); s.ctx.allocate(1); chain.push(owner); owner = owner.parent;}
  demand(owner instanceof PositivePrimeField, 'domain-mismatch', 'finite snapshot extension');
  let value: unknown = Object.freeze({kind: 'prime', characteristic: s.integer().encode(owner.characteristic)});
  while (chain.length) {s.ctx.tick(); const next = chain.pop()!; s.ctx.allocate(3); value = Object.freeze({kind: 'extension', parent: value, evidence: s.extension(next.parent).encode(next)});}
  return value;
}
export function verifyFiniteFieldSnapshot<E>(s: PositiveWireContext, field: FiniteField<E>, data: unknown): void {
  s.ctx.allocate(1); const chain = []; let owner = field as FiniteField<unknown>, value = data;
  while (isPositiveFiniteExtension(owner)) {
    const raw = w.record(s.ctx, value, ['kind', 'parent', 'evidence']); demand(raw.kind === 'extension', 'domain-mismatch', 'finite expected extension');
    s.ctx.allocate(3); chain.push({owner, evidence: raw.evidence}); owner = owner.parent; value = raw.parent;
  }
  demand(owner instanceof PositivePrimeField, 'domain-mismatch', 'finite expected coefficient field');
  const raw = w.record(s.ctx, value, ['kind', 'characteristic']); demand(raw.kind === 'prime' && s.integer().decode(raw.characteristic) === owner.characteristic, 'domain-mismatch', 'finite expected prime');
  while (chain.length) {
    s.ctx.tick(); const next = chain.pop()!, fresh = s.extension(next.owner.parent).decode(next.evidence);
    demand(fresh.ring.variable === next.owner.ring.variable && next.owner.ring.equal(s.ctx, next.owner.modulus, next.owner.ring.make(s.ctx, fresh.modulus.coefficients)), 'domain-mismatch', 'complete finite coefficient construction');
  }
}
