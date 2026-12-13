// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import type {PositiveField} from './positive-field';
import type {PositivePolynomial, PositivePolynomialRing} from './positive-polynomial';

type Request = {field: PositiveField<unknown>; kind: 'add' | 'multiply' | 'negate' | 'inverse'; a: unknown; b?: unknown};
type Frames<T> = Generator<Request, T, unknown>;
type P = PositivePolynomial<unknown>;
type R = PositivePolynomialRing<unknown>;
const handlers = new WeakMap<object, (ctx: ExecutionContext, request: Request) => Frames<unknown>>();
export function registerPositiveArithmetic(field: object, handler: (ctx: ExecutionContext, request: Request) => Frames<unknown>): void {
  demand(!handlers.has(field), 'domain-mismatch', 'duplicate positive arithmetic handler'); handlers.set(field, handler);
}
export function runPositiveArithmetic<T>(ctx: ExecutionContext, request: Request): T {
  ctx.allocate(2); const pending: Frames<unknown>[] = [];
  const enter = (task: Request): unknown => {
    ctx.tick(); const handler = handlers.get(task.field);
    if (handler) {ctx.allocate(6); pending.push(handler(ctx, task)); return undefined;}
    const {field, kind, a, b} = task;
    return kind === 'add' ? field.add(ctx, a, b) : kind === 'multiply' ? field.multiply(ctx, a, b)
      : kind === 'negate' ? field.negate(ctx, a) : field.inverse(ctx, a);
  };
  let result = enter(request);
  while (pending.length) {
    ctx.tick(); const next = pending[pending.length - 1].next(result);
    if (next.done) {pending.pop(); result = next.value;} else result = enter(next.value);
  }
  return result as T;
}
export function positiveArithmeticRequest<E>(field: PositiveField<E>, kind: Request['kind'], a: E, b?: E): Request {
  return {field: field as PositiveField<unknown>, kind, a, b};
}
function* add(ctx: ExecutionContext, r: R, a: P, b: P): Frames<P> {
  const n = Math.max(a.coefficients.length, b.coefficients.length); ctx.allocate(n);
  const zero = r.field.fromInteger(ctx, 0n), cs: unknown[] = [];
  for (let i = 0; i < n; i++) cs.push(yield {field: r.field, kind: 'add', a: a.coefficients[i] ?? zero, b: b.coefficients[i] ?? zero});
  return r.make(ctx, cs);
}
function* negate(ctx: ExecutionContext, r: R, a: P): Frames<P> {
  ctx.allocate(a.coefficients.length); const cs: unknown[] = [];
  for (const c of a.coefficients) cs.push(yield {field: r.field, kind: 'negate', a: c}); return r.make(ctx, cs);
}
function* subtract(ctx: ExecutionContext, r: R, a: P, b: P): Frames<P> {return yield* add(ctx, r, a, yield* negate(ctx, r, b));}
function* multiply(ctx: ExecutionContext, r: R, a: P, b: P): Frames<P> {
  if (!a.coefficients.length || !b.coefficients.length) return r.zero(ctx);
  const n = a.coefficients.length + b.coefficients.length - 1; ctx.degree(n - 1); ctx.allocate(n);
  const cs = Array<unknown>(n).fill(r.field.fromInteger(ctx, 0n));
  for (let i = 0; i < a.coefficients.length; i++) for (let j = 0; j < b.coefficients.length; j++) {
    const value = yield {field: r.field, kind: 'multiply', a: a.coefficients[i], b: b.coefficients[j]};
    cs[i + j] = yield {field: r.field, kind: 'add', a: cs[i + j], b: value};
  }
  return r.make(ctx, cs);
}
function* scale(ctx: ExecutionContext, r: R, a: P, c: unknown): Frames<P> {
  ctx.allocate(a.coefficients.length); const cs: unknown[] = [];
  for (const value of a.coefficients) cs.push(yield {field: r.field, kind: 'multiply', a: value, b: c}); return r.make(ctx, cs);
}
function* divide(ctx: ExecutionContext, r: R, a: P, b: P): Frames<{quotient: P; remainder: P}> {
  demand(b.coefficients.length > 0, 'division-by-zero', 'positive polynomial division');
  const n = Math.max(0, a.coefficients.length - b.coefficients.length + 1); ctx.allocate(n + a.coefficients.length);
  const cs = Array<unknown>(n).fill(r.field.fromInteger(ctx, 0n)), rest = [...a.coefficients], inverse = yield {field: r.field, kind: 'inverse', a: r.leading(ctx, b)};
  while (rest.length >= b.coefficients.length) {
    ctx.tick(); const offset = rest.length - b.coefficients.length, value = yield {field: r.field, kind: 'multiply', a: rest[rest.length - 1], b: inverse}; cs[offset] = value;
    for (let i = 0; i < b.coefficients.length; i++) {
      const product = yield {field: r.field, kind: 'multiply', a: value, b: b.coefficients[i]}, negative = yield {field: r.field, kind: 'negate', a: product};
      rest[offset + i] = yield {field: r.field, kind: 'add', a: rest[offset + i], b: negative};
    }
    while (rest.length && r.field.isZero(ctx, rest[rest.length - 1])) {ctx.tick(); rest.pop();}
  }
  return {quotient: r.make(ctx, cs), remainder: r.make(ctx, rest)};
}

/** Separate positive-characteristic control path; no characteristic-zero cast
 * or field capability flag is used to obtain arithmetic authority. */
export function* positiveExtensionArithmetic(ctx: ExecutionContext, r: R, modulus: P, request: Request,
  read: (value: unknown) => P, bind: (value: P) => unknown): Frames<unknown> {
  const a = read(request.a); let result: P;
  if (request.kind === 'inverse') {
    demand(a.coefficients.length > 0, 'division-by-zero', 'finite extension inverse');
    if (a.coefficients.length === 1) return bind(r.constant(ctx, yield {field: r.field, kind: 'inverse', a: a.coefficients[0]}));
    let old = a, next = modulus, s = r.one(ctx), ns = r.zero(ctx), t = r.zero(ctx), nt = r.one(ctx);
    while (!r.isZero(ctx, next)) {
      ctx.tick(); const division = yield* divide(ctx, r, old, next), ss = yield* subtract(ctx, r, s, yield* multiply(ctx, r, division.quotient, ns)),
        tt = yield* subtract(ctx, r, t, yield* multiply(ctx, r, division.quotient, nt));
      old = next; next = division.remainder; s = ns; ns = ss; t = nt; nt = tt;
    }
    const inverse = yield {field: r.field, kind: 'inverse', a: r.leading(ctx, old)};
    old = yield* scale(ctx, r, old, inverse); s = yield* scale(ctx, r, s, inverse); t = yield* scale(ctx, r, t, inverse);
    demand(r.equal(ctx, old, r.one(ctx)) && r.equal(ctx, yield* add(ctx, r, yield* multiply(ctx, r, a, s), yield* multiply(ctx, r, modulus, t)), old),
      'verification-failed', 'finite inverse Bezout'); result = s;
  } else if (request.kind === 'negate') result = yield* negate(ctx, r, a);
  else {const b = read(request.b); result = request.kind === 'add' ? yield* add(ctx, r, a, b) : yield* multiply(ctx, r, a, b);}
  if (result.coefficients.length >= modulus.coefficients.length) result = (yield* divide(ctx, r, result, modulus)).remainder;
  return bind(result);
}
