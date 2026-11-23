/** Native value mechanics are independent of curve/divisor codec contexts. */
import {demand, type ExecutionContext} from './execution';
import type {ExactField} from './field';
import type {DifferentialBounds, DifferentialElement} from './differential-field';
import {DifferentialField, assertDifferentialFieldOwner, checkDifferentialBounds} from './differential-field';
import {algebraicHeight, isAlgebraicField, type AlgebraicElement} from './algebraic-field';
import {RationalFunctionField, assertRationalFunctionFieldOwner, type RationalFunction} from './rational-function';
import {normalizedFractionCodec} from './normalized-fraction-wire';
import {factorCoefficientDomain} from './factorization-domain';
import * as w from './decision-wire-algebra';

export function algebraicNormalizedValueCodec<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds): w.EvidenceCodec<E> {
  checkDifferentialBounds(ctx, bounds);
  let base = field as ExactField<unknown>, fractions = 0;
  while (base instanceof RationalFunctionField) {
    assertRationalFunctionFieldOwner(ctx, base); fractions++; if (fractions > bounds.towerHeight) ctx.exhaust('tower-height'); base = base.ring.domain;
  }
  if (fractions + algebraicHeight(ctx, base, bounds) > bounds.towerHeight) ctx.exhaust('tower-height');
  ctx.allocate(1); const chain: ExactField<unknown>[] = []; base = field as ExactField<unknown>;
  while (isAlgebraicField(base) || base instanceof RationalFunctionField || base instanceof DifferentialField && base.kind === 'variable') {
    ctx.tick(); ctx.allocate(1); chain.push(base);
    base = isAlgebraicField(base) ? base.parent : base instanceof RationalFunctionField ? base.ring.domain : (base as DifferentialField).parent!;
  }
  let codec = factorCoefficientDomain(ctx, base, bounds.towerHeight).codec(ctx);
  while (chain.length) {
    ctx.tick(); const owner = chain.pop()!;
    if (owner instanceof RationalFunctionField) {codec = normalizedFractionCodec(ctx, owner, codec); continue;}
    if (isAlgebraicField(owner)) {
      const p = w.polynomial(ctx, owner.ring, codec);
      codec = w.mappedCodec(ctx, p, (value: unknown) => {owner.assert(ctx, value as AlgebraicElement<unknown>); return (value as AlgebraicElement<unknown>).representative;},
        value => {demand(value.coefficients.length < owner.modulus.coefficients.length, 'invalid-input', 'unreduced normalized algebraic value'); return owner.make(ctx, value);});
      continue;
    }
    assertDifferentialFieldOwner(ctx, owner);
    demand(owner.kind === 'variable' && owner.parent !== undefined && owner.fractions !== undefined, 'domain-mismatch', 'owned differential rational variable');
    const value = normalizedFractionCodec(ctx, owner.fractions, codec as w.EvidenceCodec<DifferentialElement>);
    codec = w.mappedCodec(ctx, value, (v: unknown) => {owner.assert(ctx, v as DifferentialElement);
      demand((v as DifferentialElement).kind === 'fraction', 'domain-mismatch', 'differential fraction value'); return (v as {value: RationalFunction<DifferentialElement>}).value;},
    v => owner.fraction(ctx, v));
  }
  return codec as w.EvidenceCodec<E>;
}
