// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import type { ExactField } from './field';
import { rationalField as Q } from './field';
import type { Rational } from './rational';
import { factorCoefficientDomain , rationalBaseFactorCoefficientDomain} from './factorization-domain';
import type { DifferentialBounds } from './differential-field';
import { algebraicHeight, isAlgebraicField, type AlgebraicElement, type AlgebraicField } from './algebraic-field';

const key = Symbol('algebraic embedding'), embeddings = new WeakSet<object>();
export function assertAlgebraicEmbedding<S, T>(ctx: ExecutionContext, value: AlgebraicEmbedding<S, T>): void {
  ctx.tick(); demand(value !== null && typeof value === 'object' && embeddings.has(value), 'domain-mismatch', 'owned algebraic embedding');
}
/** Embeddings carry exact generator images; names and equal derivatives grant no
 * compatibility. A parent embedding is part of each extension map. */
export class AlgebraicEmbedding<S, T> {
  readonly source: ExactField<S>;
  readonly target: ExactField<T>;
  readonly kind: 'identity' | 'extension' | 'lift' | 'rational';
  readonly parent: AlgebraicEmbedding<unknown, T> | null;
  readonly basis: readonly T[];
  private constructor(token: symbol, source: ExactField<S>, target: ExactField<T>, parent: AlgebraicEmbedding<unknown, T> | null, basis: readonly T[], kind: 'identity' | 'extension' | 'lift' | 'rational') {
    demand(token === key, 'domain-mismatch', 'private algebraic embedding');
    this.source = source; this.target = target; this.parent = parent; this.basis = basis; this.kind = kind; embeddings.add(this); Object.freeze(this);
  }
  static identity<S>(ctx: ExecutionContext, owner: ExactField<S>, bounds: DifferentialBounds): AlgebraicEmbedding<S, S> {
    algebraicHeight(ctx, owner, bounds); ctx.allocate(6); return new AlgebraicEmbedding(key, owner, owner, null, Object.freeze([]), 'identity');
  }
  static rationals<T>(ctx: ExecutionContext, target: ExactField<T>, bounds: DifferentialBounds): AlgebraicEmbedding<Rational, T> {
    algebraicHeight(ctx, target, bounds);
    ctx.allocate(1); const chain: AlgebraicField<unknown>[] = []; let owner = target as ExactField<unknown>;
    while (isAlgebraicField(owner)) {ctx.tick(); ctx.allocate(1); chain.push(owner); owner = owner.parent;}
    factorCoefficientDomain(ctx, owner); ctx.allocate(6);
    let result = new AlgebraicEmbedding<Rational, unknown>(key, Q, owner, null, Object.freeze([]), 'rational');
    while (chain.length) {ctx.tick(); ctx.allocate(6); result = new AlgebraicEmbedding(key, Q, chain.pop()!, result as AlgebraicEmbedding<unknown, unknown>, Object.freeze([]), 'lift');}
    return result as AlgebraicEmbedding<Rational, T>;
  }
  static ancestor<S, T>(ctx: ExecutionContext, source: ExactField<S>, target: ExactField<T>, bounds: DifferentialBounds): AlgebraicEmbedding<S, T> {
    if (source === target as unknown as ExactField<S>) return AlgebraicEmbedding.identity(ctx, source, bounds) as unknown as AlgebraicEmbedding<S, T>;
    algebraicHeight(ctx, source, bounds); algebraicHeight(ctx, target, bounds);
    ctx.allocate(1); const chain: AlgebraicField<unknown>[] = []; let owner = target as ExactField<unknown>;
    while (owner !== source as ExactField<unknown>) {
      ctx.tick(); demand(isAlgebraicField(owner), 'domain-mismatch', 'embedding requires actual ancestor');
      ctx.allocate(1); chain.push(owner); owner = owner.parent;
    }
    let result: AlgebraicEmbedding<unknown, unknown> = AlgebraicEmbedding.identity(ctx, owner, bounds);
    while (chain.length) {ctx.tick(); ctx.allocate(6); result = new AlgebraicEmbedding(key, source as ExactField<unknown>, chain.pop()!, result, Object.freeze([]), 'lift');}
    return result as AlgebraicEmbedding<S, T>;
  }
  static extension<E, T>(ctx: ExecutionContext, source: AlgebraicField<E>, target: ExactField<T>,
    parent: AlgebraicEmbedding<E, T>, image: T, bounds: DifferentialBounds): AlgebraicEmbedding<AlgebraicElement<E>, T> {
    algebraicHeight(ctx, source, bounds); algebraicHeight(ctx, target, bounds);
    demand(embeddings.has(parent) && parent.source === source.parent && parent.target === target, 'domain-mismatch', 'embedding parent'); target.assert(ctx, image);
    const n = source.ring.degree(ctx, source.modulus); ctx.allocate(n + 5);
    const basis: T[] = []; let power = target.fromInteger(ctx, 1n), sum = target.fromInteger(ctx, 0n);
    for (let i = 0; i <= n; i++) {
      if (i < n) basis.push(power);
      sum = target.add(ctx, sum, target.multiply(ctx, parent.map(ctx, source.modulus.coefficients[i]), power));
      power = target.multiply(ctx, power, image);
    }
    demand(target.isZero(ctx, sum), 'verification-failed', 'embedding defining relation');
    // Irreducibility over the injected parent proves power-basis independence.
    return new AlgebraicEmbedding(key, source, target, parent as unknown as AlgebraicEmbedding<unknown, T>, Object.freeze(basis), 'extension');
  }
  map(ctx: ExecutionContext, value: S): T {
    type Frame = {embedding: AlgebraicEmbedding<unknown, unknown>; value: unknown; children: readonly unknown[]; next: number; results: unknown[]};
    ctx.allocate(1); const frames: Frame[] = [];
    const enter = (embedding: AlgebraicEmbedding<unknown, unknown>, input: unknown): {ready: boolean; value?: unknown} => {
      ctx.tick(); demand(embeddings.has(embedding), 'domain-mismatch', 'embedding owner'); embedding.source.assert(ctx, input);
      if (embedding.parent === null) {
        if (embedding.kind === 'rational') {
          demand(embedding.source === Q as ExactField<unknown>, 'domain-mismatch', 'rational embedding source');
          return {ready: true, value: rationalBaseFactorCoefficientDomain(ctx, embedding.target).fromRational(ctx, input as Rational)};
        }
        demand(embedding.source === embedding.target, 'domain-mismatch', 'identity embedding'); return {ready: true, value: input};
      }
      const lift = embedding.kind === 'lift';
      demand(lift ? isAlgebraicField(embedding.target) : isAlgebraicField(embedding.source), 'domain-mismatch', 'embedding field');
      const children = lift ? [input] : (input as AlgebraicElement<unknown>).representative.coefficients;
      ctx.allocate(children.length + 6); frames.push({embedding, value: input, children, next: 0, results: []}); return {ready: false};
    };
    let result = enter(this as AlgebraicEmbedding<unknown, unknown>, value);
    while (frames.length) {
      ctx.tick(); const frame = frames[frames.length - 1], embedding = frame.embedding;
      if (result.ready) {frame.results.push(result.value); result = {ready: false};}
      if (frame.next < frame.children.length) {result = enter(embedding.parent!, frame.children[frame.next++]); continue;}
      let mapped: unknown;
      if (embedding.kind === 'lift') mapped = (embedding.target as AlgebraicField<unknown>).embed(ctx, frame.results[0]);
      else {
        mapped = embedding.target.fromInteger(ctx, 0n);
        for (let i = 0; i < frame.results.length; i++) mapped = embedding.target.add(ctx, mapped,
          embedding.target.multiply(ctx, frame.results[i], embedding.basis[i]));
      }
      frames.pop(); result = {ready: true, value: mapped};
    }
    return result.value as T;
  }
}
