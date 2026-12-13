// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Complete affine families; all recursive calls decrease certified tower height. */
import { demand, type ExecutionContext } from './execution';
import { rationalField as Q } from './field';
import type { Rational } from './rational';
import type { DifferentialElement as E, DifferentialBounds } from './differential-field';
import { differentiateWithin,verifyDerivativeWithin } from './differential-derivative';
import { solveLinearSystem, verifyLinearSolution, type LinearSystem } from './linear-system';
import { solveRationalParametricRde, verifyRationalParametricRdeWithin } from './rational-parametric-rde';
import { type CertifiedTowerView, verifyCertifiedTowerWithin } from './recursive-certified-tower';
import { descendCoefficientSystemWithin, verifyCoefficientSystemWithin, matrixCapacity } from './recursive-coefficient-system';
import { normalizeRecursiveRde, verifyRecursiveWeakNormalization } from './recursive-rde-normalization';
import { boundRecursiveDenominator, verifyRecursiveDenominatorBound } from './recursive-rde-denominator';
import { recursivePolynomialEquation, verifyRecursivePolynomialEquation } from './recursive-rde-equation';
import { boundRecursiveDegreeFrames, verifyRecursiveDegreeBoundFrames } from './recursive-rde-degree';
import { solveRecursivePolynomialFrames, verifyRecursivePolynomialSolutionFrames } from './recursive-rde-polynomial';
import { runRecursiveExecution, resumeRecursive, type RecursiveExecution } from './recursive-execution';
import { recursivePolynomialValue } from './recursive-rde-poles';
import { rationalInOwner, nativeCombination, rationalVectorCombination, verifyRecursiveRdePair,
  type RecursiveRdePair, type RecursiveRdeFamily } from './recursive-rde-family';
import { recursiveConditions, verifyRecursiveConditions, certifiedTowerConditionSources } from './recursive-conditions';
import type { RecursiveHomogeneousReduction, RecursiveHomogeneousRde, RecursiveParametricRdeDecision } from './recursive-rde-types';
import {recursiveProcedureKey,RecursiveProcedureResults,RecursiveProcedureVerified} from './recursive-procedure-reuse';
const homogeneousResults=new RecursiveProcedureResults<RecursiveHomogeneousRde>(),parametricResults=new RecursiveProcedureResults<RecursiveParametricRdeDecision>();
const homogeneousChecks=new RecursiveProcedureVerified(),reductionChecks=new RecursiveProcedureVerified(),parametricChecks=new RecursiveProcedureVerified();

function validate(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], bounds: DifferentialBounds): void {
  verifyCertifiedTowerWithin(ctx, view, bounds); view.owner.assert(ctx, a);
  demand(Array.isArray(forcing), 'invalid-input', 'recursive RDE forcing list');
  for (const f of forcing) view.owner.assert(ctx, f);
}
function independenceSystem(ctx: ExecutionContext, view: CertifiedTowerView, forcing: number, basis: readonly RecursiveRdePair[]): LinearSystem<E> {
  const owner = view.owner, columns = basis.length, rows = forcing + 1; matrixCapacity(ctx, rows, columns);
  const matrix: (readonly E[])[] = [], rhs: E[] = [];
  for (let i = 0; i < rows; i++) {
    ctx.allocate(columns); matrix.push(Object.freeze(basis.map(p => i === forcing ? p.value : rationalInOwner(ctx, owner, p.coefficients[i])))); rhs.push(owner.fromInteger(ctx, 0n));
  }
  ctx.allocate(4); return Object.freeze({rows, columns, matrix: Object.freeze(matrix), rhs: Object.freeze(rhs)});
}
function producedPair(ctx: ExecutionContext, view: CertifiedTowerView, coefficients: readonly Rational[], value: E): RecursiveRdePair {
  ctx.allocate(3); return Object.freeze({coefficients, value, derivative: differentiateWithin(ctx, view.owner, value)});
}
export function solveRecursiveHomogeneousRdeWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveHomogeneousRde {
  return runRecursiveExecution(ctx, solveRecursiveHomogeneousRdeFrames(ctx, view, a, forcing, bounds));
}
export function* solveRecursiveHomogeneousRdeFrames(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveExecution<RecursiveHomogeneousRde> {
  validate(ctx,view,a,forcing,bounds);ctx.allocate(forcing.length+1);const key=recursiveProcedureKey(ctx,view,[a,...forcing],bounds),retained=homogeneousResults.get(ctx,key);
  if(retained)return retained;
  const reduced = yield* resumeRecursive(solveRecursiveHomogeneousReductionFrames(ctx, view, a, forcing, bounds));
  const independent = solveLinearSystem(ctx, Q, reduced.independence.system); ctx.allocate(reduced.route === 'rational' ? 8 : 12);
  const proof = Object.freeze({...reduced, independent});
  yield* resumeRecursive(verifyRecursiveHomogeneousRdeFrames(ctx, view, a, forcing, proof, bounds));homogeneousResults.retain(ctx,key,proof);return proof;
}
/** Shared complete reduction only; callers independently establish paired rank. */
export function solveRecursiveHomogeneousReductionWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveHomogeneousReduction {
  return runRecursiveExecution(ctx, solveRecursiveHomogeneousReductionFrames(ctx, view, a, forcing, bounds));
}
export function* solveRecursiveHomogeneousReductionFrames(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveExecution<RecursiveHomogeneousReduction> {
  validate(ctx, view, a, forcing, bounds); const owner = view.owner; let evidence;
  if (view.monomial === 'variable') {
    const rational = solveRationalParametricRde(ctx, owner, a, owner.fromInteger(ctx, 0n), forcing);
    demand(rational.family !== null, 'verification-failed', 'homogeneous base equation consistency');
    evidence = {route: 'rational' as const, rational, basis: rational.family.directions};
  } else {
    const normalization = normalizeRecursiveRde(ctx, view, a, forcing, bounds);
    const denominator = boundRecursiveDenominator(ctx, view, normalization.coefficient, normalization.forcing, bounds);
    const equation = recursivePolynomialEquation(ctx, view, normalization.coefficient, normalization.forcing, denominator.denominator);
    const degree = yield* resumeRecursive(boundRecursiveDegreeFrames(ctx, view, equation.A, equation.B, equation.C, bounds));
    const polynomial = yield* resumeRecursive(solveRecursivePolynomialFrames(ctx, view, equation.A, equation.B, equation.C, degree.bound, bounds));
    const divisor = owner.multiply(ctx, normalization.gauge, recursivePolynomialValue(ctx, owner, denominator.denominator)); ctx.allocate(polynomial.basis.length);
    const basis = Object.freeze(polynomial.basis.map(p => producedPair(ctx, view, p.coefficients, owner.exactDivide(ctx, p.value, divisor))));
    evidence = {route: 'recursive' as const, normalization, denominator, equation, degree, polynomial, basis};
  }
  const independence = descendCoefficientSystemWithin(ctx, owner, independenceSystem(ctx, view, forcing.length, evidence.basis), bounds);
  ctx.allocate(forcing.length + 5);
  return Object.freeze({...evidence, view, a, forcing: Object.freeze([...forcing]), independence});
}
export function verifyRecursiveHomogeneousRdeWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], e: RecursiveHomogeneousRde, bounds: DifferentialBounds): void {
  runRecursiveExecution(ctx, verifyRecursiveHomogeneousRdeFrames(ctx, view, a, forcing, e, bounds));
}
export function* verifyRecursiveHomogeneousRdeFrames(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], e: RecursiveHomogeneousRde, bounds: DifferentialBounds): RecursiveExecution<void> {
  validate(ctx,view,a,forcing,bounds);ctx.allocate(forcing.length+1);const key=recursiveProcedureKey(ctx,view,[a,...forcing],bounds);
  if(homogeneousChecks.contains(ctx,key,e))return;
  yield* resumeRecursive(verifyRecursiveHomogeneousReductionFrames(ctx, view, a, forcing, e, bounds));
  verifyLinearSolution(ctx, Q, e.independence.system, e.independent);
  demand(e.independent.kind === 'consistent' && e.independent.nullspace.length === 0, 'verification-failed', 'paired solution independence');
  homogeneousChecks.retain(ctx,key,e);
}
export function verifyRecursiveHomogeneousReductionWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], e: RecursiveHomogeneousReduction, bounds: DifferentialBounds): void {
  runRecursiveExecution(ctx, verifyRecursiveHomogeneousReductionFrames(ctx, view, a, forcing, e, bounds));
}
export function* verifyRecursiveHomogeneousReductionFrames(ctx: ExecutionContext, view: CertifiedTowerView, a: E, forcing: readonly E[], e: RecursiveHomogeneousReduction, bounds: DifferentialBounds): RecursiveExecution<void> {
  validate(ctx, view, a, forcing, bounds); const owner = view.owner, zero = owner.fromInteger(ctx, 0n);
  ctx.allocate(forcing.length+1);const key=recursiveProcedureKey(ctx,view,[a,...forcing],bounds);if(reductionChecks.contains(ctx,key,e))return;
  demand(e.view === view && owner.equal(ctx, a, e.a) && e.forcing.length === forcing.length, 'verification-failed', 'homogeneous recursive expected request');
  for (let i = 0; i < forcing.length; i++) demand(owner.equal(ctx, forcing[i], e.forcing[i]), 'verification-failed', 'homogeneous forcing order');
  let expected: readonly {readonly coefficients: readonly Rational[]; readonly value: E}[];
  if (view.monomial === 'variable') {
    demand(e.route === 'rational', 'verification-failed', 'homogeneous rational route');
    verifyRationalParametricRdeWithin(ctx, owner, a, zero, forcing, e.rational);
    demand(e.rational.family !== null && owner.isZero(ctx, e.rational.family.particular.value)
      && e.rational.family.particular.coefficients.every(c => Q.isZero(ctx, c)), 'verification-failed', 'homogeneous base particular origin');
    expected = e.rational.family.directions;
  } else {
    demand(e.route === 'recursive', 'verification-failed', 'homogeneous recursive route');
    verifyRecursiveWeakNormalization(ctx, view, a, forcing, e.normalization, bounds);
    verifyRecursiveDenominatorBound(ctx, view, e.normalization.coefficient, e.normalization.forcing, e.denominator, bounds);
    verifyRecursivePolynomialEquation(ctx, view, e.normalization.coefficient, e.normalization.forcing, e.denominator.denominator, e.equation);
    yield* resumeRecursive(verifyRecursiveDegreeBoundFrames(ctx, view, e.equation.A, e.equation.B, e.equation.C, e.degree, bounds));
    yield* resumeRecursive(verifyRecursivePolynomialSolutionFrames(ctx, view, e.equation.A, e.equation.B, e.equation.C, e.degree.bound, e.polynomial, bounds));
    const divisor = owner.multiply(ctx, e.normalization.gauge, recursivePolynomialValue(ctx, owner, e.denominator.denominator)); ctx.allocate(e.polynomial.basis.length);
    expected = e.polynomial.basis.map(p => ({coefficients: p.coefficients, value: owner.exactDivide(ctx, p.value, divisor)}));
  }
  demand(e.basis.length === expected.length, 'verification-failed', 'homogeneous complete paired basis');
  for (let i = 0; i < expected.length; i++) {
    const p = e.basis[i]; demand(owner.equal(ctx, p.value, expected[i].value) && p.coefficients.length === expected[i].coefficients.length, 'verification-failed', 'homogeneous native family reconstruction');
    for (let j = 0; j < p.coefficients.length; j++) demand(Q.equal(ctx, p.coefficients[j], expected[i].coefficients[j]), 'verification-failed', 'homogeneous parameter reconstruction');
    verifyRecursiveRdePair(ctx, owner, a, zero, forcing, p);
  }
  verifyCoefficientSystemWithin(ctx, owner, independenceSystem(ctx, view, forcing.length, e.basis), e.independence, bounds);
  reductionChecks.retain(ctx,key,e);
}
export function recursiveRdeSliceSystemWithin(ctx: ExecutionContext, basis: readonly RecursiveRdePair[]): LinearSystem<Rational> {
  matrixCapacity(ctx, 1, basis.length); ctx.allocate(basis.length + 5);
  return Object.freeze({rows: 1, columns: basis.length, matrix: Object.freeze([Object.freeze(basis.map(p => p.coefficients[0]))]), rhs: Object.freeze([Q.fromInteger(ctx, 1n)])});
}
export function recursiveRdeAffinePairWithin(ctx: ExecutionContext, view: CertifiedTowerView, basis: readonly RecursiveRdePair[], vector: readonly Rational[], forcing: number): RecursiveRdePair {
  ctx.allocate(basis.length * 3 + forcing+5);
  const cs = rationalVectorCombination(ctx, basis.map(p => p.coefficients), vector, forcing + 1), value = nativeCombination(ctx, view.owner, basis.map(p => p.value), vector);
  const derivative=Object.freeze({input:value,derivative:nativeCombination(ctx,view.owner,basis.map(p=>p.derivative.derivative),vector)});
  verifyDerivativeWithin(ctx,view.owner,value,derivative);
  return Object.freeze({coefficients:Object.freeze(cs.slice(1)),value,derivative});
}
export function recursiveRdeConditionSources(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], family: RecursiveRdeFamily | null) {
  const construction = certifiedTowerConditionSources(ctx, view); ctx.allocate(construction.length + forcing.length * 2 + 4);
  const out = [...construction, {path: 'request.a', value: a}, {path: 'request.b', value: b}, ...forcing.map((value, i) => ({path: `request.forcing.${i}`, value}))];
  if (family) {
    ctx.allocate(family.directions.length * 2 + 2); out.push({path: 'family.particular', value: family.particular.value});
    for (let i = 0; i < family.directions.length; i++) out.push({path: `family.direction.${i}`, value: family.directions[i].value});
  }
  return out;
}
export function solveRecursiveParametricRdeWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveParametricRdeDecision {
  return runRecursiveExecution(ctx, solveRecursiveParametricRdeFrames(ctx, view, a, b, forcing, bounds));
}
export function* solveRecursiveParametricRdeFrames(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveExecution<RecursiveParametricRdeDecision> {
  validate(ctx, view, a, forcing, bounds); view.owner.assert(ctx, b); ctx.allocate(forcing.length + 1);
  ctx.allocate(forcing.length+2);const key=recursiveProcedureKey(ctx,view,[a,b,...forcing],bounds),retained=parametricResults.get(ctx,key);if(retained)return retained;
  const homogeneous = yield* resumeRecursive(solveRecursiveHomogeneousRdeFrames(ctx, view, a, [b, ...forcing], bounds));
  const slice = solveLinearSystem(ctx, Q, recursiveRdeSliceSystemWithin(ctx, homogeneous.basis));
  let family: RecursiveRdeFamily | null = null;
  if (slice.kind === 'consistent') {
    ctx.allocate(slice.nullspace.length + 2); family = Object.freeze({particular: recursiveRdeAffinePairWithin(ctx, view, homogeneous.basis, slice.particular, forcing.length),
      directions: Object.freeze(slice.nullspace.map(v => recursiveRdeAffinePairWithin(ctx, view, homogeneous.basis, v, forcing.length)))});
  }
  ctx.allocate(forcing.length + 10); const e = Object.freeze({rule: 'recursive-parametric-rde-completeness-v1' as const, view, a, b, forcing: Object.freeze([...forcing]), homogeneous, slice,
    kind: family ? 'solutions' as const : 'no-field-solution' as const, family, conditions: recursiveConditions(ctx, view.owner, recursiveRdeConditionSources(ctx, view, a, b, forcing, family))});
  yield* resumeRecursive(verifyRecursiveParametricRdeFrames(ctx, view, a, b, forcing, e, bounds));parametricResults.retain(ctx,key,e);return e;
}
export function verifyRecursiveParametricRdeWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], e: RecursiveParametricRdeDecision, bounds: DifferentialBounds): void {
  runRecursiveExecution(ctx, verifyRecursiveParametricRdeFrames(ctx, view, a, b, forcing, e, bounds));
}
export function* verifyRecursiveParametricRdeFrames(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], e: RecursiveParametricRdeDecision, bounds: DifferentialBounds): RecursiveExecution<void> {
  validate(ctx, view, a, forcing, bounds); const owner = view.owner; owner.assert(ctx, b);
  ctx.allocate(forcing.length+2);const key=recursiveProcedureKey(ctx,view,[a,b,...forcing],bounds);if(parametricChecks.contains(ctx,key,e))return;
  demand(e.view === view && e.rule === 'recursive-parametric-rde-completeness-v1' && owner.equal(ctx, a, e.a) && owner.equal(ctx, b, e.b) && e.forcing.length === forcing.length,
    'verification-failed', 'recursive affine expected request');
  for (let i = 0; i < forcing.length; i++) demand(owner.equal(ctx, forcing[i], e.forcing[i]), 'verification-failed', 'recursive affine forcing order');
  ctx.allocate(forcing.length + 1); yield* resumeRecursive(verifyRecursiveHomogeneousRdeFrames(ctx, view, a, [b, ...forcing], e.homogeneous, bounds));
  verifyLinearSolution(ctx, Q, recursiveRdeSliceSystemWithin(ctx, e.homogeneous.basis), e.slice);
  verifyRecursiveConditions(ctx, owner, recursiveRdeConditionSources(ctx, view, a, b, forcing, e.family), e.conditions);
  verifyRecursiveAffineFamilyMappingWithin(ctx, view, a, b, forcing, e.homogeneous.basis, e.slice, e.kind, e.family);
  parametricChecks.retain(ctx,key,e);
}
/** Identical native affine mapping, after a caller verifies complete reduction
 * and its own exact slice certificate. This helper grants no rank authority. */
export function verifyRecursiveAffineFamilyMappingWithin(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], basis: readonly RecursiveRdePair[],
  slice: Readonly<{kind: 'consistent'; particular: readonly Rational[]; nullspace: readonly (readonly Rational[])[]} | {kind: 'inconsistent'}>, kind: 'solutions' | 'no-field-solution', family: RecursiveRdeFamily | null): void {
  const owner = view.owner;
  if (slice.kind === 'inconsistent') {demand(kind === 'no-field-solution' && family === null, 'verification-failed', 'recursive affine negative witness'); return;}
  demand(kind === 'solutions' && family !== null && family.directions.length === slice.nullspace.length, 'verification-failed', 'recursive affine complete family');
  ctx.allocate(slice.nullspace.length + family.directions.length + 2);
  const vectors = [slice.particular, ...slice.nullspace], actual = [family.particular, ...family.directions];
  for (let i = 0; i < vectors.length; i++) {
    const cs = rationalVectorCombination(ctx, basis.map(p => p.coefficients), vectors[i], forcing.length + 1);
    demand(Q.equal(ctx, cs[0], Q.fromInteger(ctx, i ? 0n : 1n)) && actual[i].coefficients.length === forcing.length
      && owner.equal(ctx, actual[i].value, nativeCombination(ctx, owner, basis.map(p => p.value), vectors[i])), 'verification-failed', 'affine slice native map');
    for (let j = 0; j < forcing.length; j++) demand(Q.equal(ctx, cs[j + 1], actual[i].coefficients[j]), 'verification-failed', 'affine slice coefficient map');
    verifyRecursiveRdePair(ctx, owner, a, i ? owner.fromInteger(ctx, 0n) : b, forcing, actual[i]);
  }
}
export function solveRecursiveParametricRde(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], bounds: DifferentialBounds): RecursiveParametricRdeDecision {
  return ctx.operation(() => solveRecursiveParametricRdeWithin(ctx, view, a, b, forcing, bounds));
}
export function verifyRecursiveParametricRde(ctx: ExecutionContext, view: CertifiedTowerView, a: E, b: E, forcing: readonly E[], e: RecursiveParametricRdeDecision, bounds: DifferentialBounds): void {
  ctx.operation(() => verifyRecursiveParametricRdeWithin(ctx, view, a, b, forcing, e, bounds));
}
