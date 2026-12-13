// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {ExactField} from './field';

export type ArithmeticRequest = Readonly<{field: ExactField<unknown>; kind: 'add' | 'multiply' | 'negate' | 'inverse' | 'make-fraction'; a: unknown; b?: unknown}>;
export type ArithmeticContinuation<T> = Generator<ArithmeticRequest, T, unknown>;
type Handler = (ctx: ExecutionContext, request: ArithmeticRequest) => ArithmeticContinuation<unknown>;
const handlers = new WeakMap<object, Handler>();

/** Registered by native constructors only. This table stores control flow,
 * never field authority, a proof result or caller-supplied capability flags. */
export function registerOwnedArithmetic(field: object, handler: Handler): void {
  demand(!handlers.has(field), 'domain-mismatch', 'duplicate native arithmetic handler'); handlers.set(field, handler);
}
export function hasOwnedArithmetic(field: object): boolean {return handlers.has(field);}
export function arithmeticRequest<E>(field: ExactField<E>, kind: ArithmeticRequest['kind'], a: E, b?: E): ArithmeticRequest {
  return {field: field as ExactField<unknown>, kind, a, b};
}
export function runOwnedArithmetic<E>(ctx: ExecutionContext, request: ArithmeticRequest): E {
  if(!ctx.operationToken)return ctx.operation(()=>runOwnedArithmetic<E>(ctx,request));
  ctx.allocate(2); const frames: ArithmeticContinuation<unknown>[] = [];
  const enter = (next: ArithmeticRequest): {ready: boolean; value?: unknown} => {
    ctx.tick(); const handler = handlers.get(next.field);
    if (handler) {ctx.allocate(6); frames.push(handler(ctx, next)); return {ready: false};}
    const {field, kind, a, b} = next;
    demand(kind !== 'make-fraction', 'domain-mismatch', 'unregistered fraction arithmetic');
    return {ready: true, value: kind === 'add' ? field.add(ctx, a, b) : kind === 'multiply' ? field.multiply(ctx, a, b)
      : kind === 'negate' ? field.negate(ctx, a) : field.inverse(ctx, a)};
  };
  let result = enter(request);
  while (frames.length) {
    ctx.tick(); const next = frames[frames.length - 1].next(result.value);
    if (next.done) {frames.pop(); result = {ready: true, value: next.value};}
    else result = enter(next.value);
  }
  return result.value as E;
}
