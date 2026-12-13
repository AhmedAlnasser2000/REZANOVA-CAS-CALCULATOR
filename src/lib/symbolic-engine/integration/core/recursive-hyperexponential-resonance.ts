// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Complete parent-field test for alpha - n*eta = D(u)/u. */
import { demand, type ExecutionContext } from './execution';
import { rationalField as Q } from './field';
import type { Rational } from './rational';
import type { DifferentialElement as E, DifferentialBounds } from './differential-field';
import { type CertifiedTowerView, verifyCertifiedTowerWithin } from './recursive-certified-tower';
import { radicalValuations, type RadicalRelation } from './rational-logarithmic-relations';
import { solveRecursiveLogarithmicRelationsWithin, verifyRecursiveLogarithmicRelationsWithin, type RecursiveLogarithmicRelations } from './recursive-logarithmic-relations';
import { verifyRadicalRelationMapping } from './recursive-logarithmic-membership';
import {factorCoefficientDomain} from './factorization-domain';

interface ResonanceCoordinates {
  readonly exponent: Rational | null;
  readonly witness: RadicalRelation | null;
  readonly actual: boolean;
}
export type HyperexponentialResonance=Readonly<ResonanceCoordinates&(
  {relations:RecursiveLogarithmicRelations;rule?:never}|
  {relations:null;rule:'admission-rational-resonance-v1'}
)>;
function admissionCoordinates(ctx:ExecutionContext,exponent:Rational){
  Q.assert(ctx,exponent);return {exponent,witness:radicalValuations(ctx,[Q.fromInteger(ctx,1n),Q.negate(ctx,exponent)],[]),actual:true};
}
function rationalRatio(ctx:ExecutionContext,view:CertifiedTowerView,alpha:E):Rational|null{
  const f=view.parent!.owner,domain=factorCoefficientDomain(ctx, f);
  if(f.isZero(ctx,alpha))return Q.fromInteger(ctx,0n);
  if(f.equal(ctx,alpha,view.rate!))return Q.fromInteger(ctx,1n);
  const ratio=f.exactDivide(ctx,alpha,view.rate!);ctx.allocate(3);const pending:E[]=[ratio],seen=new WeakSet<object>();
  // Inspect both coefficient sides before exact scalar projection. Successful
  // applicability requires complete native equality again in the verifier.
  while(pending.length){ctx.tick();const v=pending.pop()!;if(seen.has(v))continue;ctx.allocate(1);seen.add(v);
    if(v.kind==='scalar')continue;
    if(v.value.numerator.coefficients.length>1||v.value.denominator.coefficients.length!==1)return null;
    ctx.allocate(v.value.numerator.coefficients.length+v.value.denominator.coefficients.length);pending.push(...v.value.numerator.coefficients,...v.value.denominator.coefficients);
  }
  return domain.rational(ctx,ratio);
}
function projection(ctx: ExecutionContext, relations: RecursiveLogarithmicRelations) {
  // Admission excludes a radical logarithmic derivative of eta, hence projection
  // to alpha is injective and the entire relation space has dimension at most one.
  demand(relations.basis.length <= 1, 'verification-failed', 'hyperexponential resonance dimension');
  if (!relations.basis.length) return {exponent: null, witness: null, actual: false};
  const b = relations.basis[0];
  demand(b.coefficients.length === 2 && !Q.isZero(ctx, b.coefficients[0]), 'verification-failed', 'hyperexponential admission resonance independence');
  const inverse = Q.inverse(ctx, b.coefficients[0]), exponent = Q.negate(ctx, Q.multiply(ctx, b.coefficients[1], inverse)); ctx.allocate(b.valuations.length);
  const witness = radicalValuations(ctx, [Q.fromInteger(ctx, 1n), Q.negate(ctx, exponent)], b.valuations.map(c => Q.multiply(ctx, c, inverse)));
  return {exponent, witness, actual: witness.index === 1n};
}
export function solveHyperexponentialResonance(ctx: ExecutionContext, view: CertifiedTowerView, alpha: E, bounds: DifferentialBounds): HyperexponentialResonance {
  verifyCertifiedTowerWithin(ctx, view, bounds);
  demand(view.monomial === 'hyperexponential' && view.parent !== null && view.rate !== null, 'domain-mismatch', 'certified hyperexponential resonance');
  view.parent.owner.assert(ctx, alpha);
  // If alpha=r*eta for rational r, any n other than r contradicts
  // fully checked radical nondependence after clearing denominators.
  const proportional=rationalRatio(ctx,view,alpha);
  if(proportional!==null){
    ctx.allocate(5);const e=Object.freeze({rule:'admission-rational-resonance-v1' as const,relations:null,...admissionCoordinates(ctx,proportional)});
    verifyHyperexponentialResonance(ctx,view,alpha,e,bounds);return e;
  }
  const relations = solveRecursiveLogarithmicRelationsWithin(ctx, view.parent, [alpha, view.rate], bounds); ctx.allocate(4);
  const e = Object.freeze({relations, ...projection(ctx, relations)}); verifyHyperexponentialResonance(ctx, view, alpha, e, bounds); return e;
}
export function verifyHyperexponentialResonance(ctx: ExecutionContext, view: CertifiedTowerView, alpha: E, e: HyperexponentialResonance, bounds: DifferentialBounds): void {
  verifyCertifiedTowerWithin(ctx, view, bounds);
  demand(view.monomial === 'hyperexponential' && view.parent !== null && view.rate !== null, 'domain-mismatch', 'certified hyperexponential resonance');
  if(e.relations===null){
    demand(e.rule==='admission-rational-resonance-v1'&&e.exponent!==null,'verification-failed','admission rational-resonance expected input');
    const expected=admissionCoordinates(ctx,e.exponent),f=view.parent.owner,coefficient=factorCoefficientDomain(ctx, f).fromRational(ctx,e.exponent);
    demand(e.actual&&f.equal(ctx,alpha,f.multiply(ctx,coefficient,view.rate)),'verification-failed','complete admission rational resonance');
    verifyRadicalRelationMapping(ctx,e.witness,expected.witness);return;
  }
  verifyRecursiveLogarithmicRelationsWithin(ctx, view.parent, [alpha, view.rate], e.relations, bounds);
  const expected = projection(ctx, e.relations);
  demand(e.actual === expected.actual && (expected.exponent === null ? e.exponent === null : e.exponent !== null && Q.equal(ctx, e.exponent, expected.exponent)),
    'verification-failed', 'complete hyperexponential resonance exponent');
  verifyRadicalRelationMapping(ctx, e.witness, expected.witness);
}
