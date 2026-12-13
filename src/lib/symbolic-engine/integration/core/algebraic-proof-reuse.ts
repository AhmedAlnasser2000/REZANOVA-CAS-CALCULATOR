// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import type { DifferentialBounds } from './differential-field';

interface ProofScope {
  readonly immutable: WeakMap<object, boolean>;
  readonly verified: WeakMap<object, Map<object, Set<string>>>;
}
const scopes = new WeakMap<object, ProofScope>();
function immutable(ctx: ExecutionContext, value: unknown, scope: ProofScope): boolean {
  type Frame = {value: object; keys: readonly PropertyKey[]; next: number};
  ctx.allocate(3); const frames: Frame[] = [], active = new WeakSet<object>();
  const enter = (current: unknown): boolean => {
    ctx.tick(); if (current === null || typeof current !== 'object') return true;
    const previous = scope.immutable.get(current); if (previous !== undefined) return previous;
    if (!Object.isFrozen(current)) return false;
    demand(!active.has(current), 'invalid-input', 'cyclic immutable proof');
    const proto = Object.getPrototypeOf(current), keys = Array.isArray(current) || proto === Object.prototype || proto === null ? Reflect.ownKeys(current) : [];
    ctx.allocate(keys.length + 5); active.add(current); frames.push({value: current, keys, next: 0}); return true;
  };
  if (!enter(value)) return false;
  while (frames.length) {
    ctx.tick(); const frame = frames[frames.length - 1];
    if (frame.next === frame.keys.length) {
      ctx.allocate(2); scope.immutable.set(frame.value, true); active.delete(frame.value); frames.pop(); continue;
    }
    const d = Object.getOwnPropertyDescriptor(frame.value, frame.keys[frame.next++])!;
    demand('value' in d, 'invalid-input', 'immutable proof accessor'); if (!enter(d.value)) return false;
  }
  return true;
}
/** Reuse only a successful check of exactly this immutable evidence, expected
 * owner and bounds, in the enclosing fresh operation. Never serialized. */
export function reuseAlgebraicVerification(ctx: ExecutionContext, rule: 'construction-chain' | 'constant-field' | 'owned-place' | 'good-reduction' | 'curve-geometry' | 'reduced-model' | 'balanced-torsion' | 'genus-one-presentation' | 'genus-one-coordinates' | 'genus-one-class' | 'genus-one-torsion', owner: object, proof: object, bounds: DifferentialBounds | null, run: () => void): void {
  const token = ctx.operationToken;
  if (!token) { run(); return; }
  let scope = scopes.get(token);
  if (!scope) {
    ctx.allocate(6); scope = {immutable: new WeakMap(), verified: new WeakMap()}; scopes.set(token, scope);
    ctx.onOperationEnd(() => scopes.delete(token));
  }
  // Some existing positive-characteristic verifiers expose only the enclosing
  // arithmetic context. Null preserves that interface and adds no shape cap.
  const eligible = immutable(ctx, proof, scope), key = bounds === null ? rule : `${rule}:${bounds.artifactDepth}:${bounds.artifactNodes}:${bounds.artifactBytes}`;
  ctx.allocate(key.length + 1);
  if (eligible && scope.verified.get(owner)?.get(proof)?.has(key)) { ctx.tick(); return; }
  run();
  if (eligible) {
    let proofs = scope.verified.get(owner); if (!proofs) { ctx.allocate(3); proofs = new Map(); scope.verified.set(owner, proofs); }
    let keys = proofs.get(proof); if (!keys) { ctx.allocate(3); keys = new Set(); proofs.set(proof, keys); }
    ctx.allocate(key.length + 2); keys.add(key);
  }
}
