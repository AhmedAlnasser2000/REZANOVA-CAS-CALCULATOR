// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {type DifferentialElement, type DifferentialField} from './differential-field';
import type {ExecutionContext} from './execution';

/** Postorder control flow only. Producers and verifiers supply their own
 * arithmetic; no derivative result or mathematical authority is shared. */
export function* differentialCoefficientOrder(ctx: ExecutionContext, owner: DifferentialField,
  input: DifferentialElement): Generator<DifferentialElement> {
  owner.assert(ctx, input);
  type Frame = {value: DifferentialElement; complete: boolean};
  ctx.allocate(5); const pending: Frame[] = [{value: input, complete: false}], seen = new WeakSet<object>();
  while (pending.length) {
    ctx.tick(); const {value, complete} = pending.pop()!;
    if (seen.has(value)) continue;
    if (complete || value.kind === 'scalar') {ctx.allocate(1); seen.add(value); yield value; continue;}
    ctx.allocate(3); pending.push({value, complete: true});
    for (const p of [value.value.denominator, value.value.numerator]) for (let i = p.coefficients.length - 1; i >= 0; i--) {
      ctx.allocate(3); pending.push({value: p.coefficients[i], complete: false});
    }
  }
}
