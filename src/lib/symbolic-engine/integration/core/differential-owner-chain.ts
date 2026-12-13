// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import {assertDifferentialFieldOwner, type DifferentialField} from './differential-field';

export interface DifferentialOwnerChain {
  readonly levels: readonly DifferentialField[];
  index(owner: DifferentialField): number | undefined;
}
const operations = new WeakMap<object, Map<DifferentialField, DifferentialOwnerChain>>();

/** Registered constructions, never descriptive metadata alone, establish the
 * chain. The index is private to an operation and contains no admission verdict. */
export function differentialOwnerChain(ctx: ExecutionContext, field: DifferentialField): DifferentialOwnerChain {
  assertDifferentialFieldOwner(ctx, field);
  const token = ctx.operationToken; let cache = token ? operations.get(token) : undefined;
  const retained = cache?.get(field); if (retained) {ctx.tick(); return retained;}
  ctx.allocate(3); const levels: DifferentialField[] = [], seen = new Set<DifferentialField>();
  for (let owner: DifferentialField | undefined = field; owner; owner = owner.parent) {
    assertDifferentialFieldOwner(ctx, owner);
    demand(!seen.has(owner) && Object.isFrozen(owner), 'domain-mismatch', 'cyclic/mutable differential construction');
    ctx.allocate(2); seen.add(owner); levels.push(owner);
  }
  levels.reverse(); ctx.allocate(1); const indices = new Map<DifferentialField, number>();
  for (let i = 0; i < levels.length; i++) {
    ctx.tick(); const owner = levels[i];
    demand(owner.height === i && (i === 0 ? owner.kind === 'rational' && owner.parent === undefined
      : owner.parent === levels[i - 1] && owner.fractions!.ring.domain === levels[i - 1]),
    'domain-mismatch', 'differential construction height/parent');
    ctx.allocate(2); indices.set(owner, i);
  }
  ctx.allocate(2); const result = Object.freeze({levels: Object.freeze(levels), index: (owner: DifferentialField) => indices.get(owner)});
  if (token) {
    if (!cache) {ctx.allocate(2); cache = new Map(); operations.set(token, cache); ctx.onOperationEnd(() => operations.delete(token));}
    ctx.allocate(2); cache.set(field, result);
  }
  return result;
}
