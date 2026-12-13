// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {ExecutionContext} from './execution';

/** Private procedure continuations. Mathematical values, requests and evidence
 * retain their native types; these objects represent execution control only. */
export type RecursiveExecution<T> = Generator<RecursiveExecution<unknown>, T, unknown>;
export function* resumeRecursive<T>(child: RecursiveExecution<T>): RecursiveExecution<T> {return (yield child) as T;}
export function runRecursiveExecution<T>(ctx: ExecutionContext, root: RecursiveExecution<T>): T {
  if(!ctx.operationToken)return ctx.operation(()=>runRecursiveExecution(ctx,root));
  ctx.allocate(8); const pending: RecursiveExecution<unknown>[] = [root]; let result: unknown;
  while (pending.length) {
    ctx.tick(); const next = pending[pending.length - 1].next(result);
    if (next.done) {pending.pop(); result = next.value;}
    else {ctx.allocate(8); pending.push(next.value); result = undefined;}
  }
  return result as T;
}
