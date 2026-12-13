// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// PORT1 G5 (rational) and PORT2 G5 (exponential): the records between today's TypeScript pipeline and Rust's
// `rezanova-integration` contract (`crates/rezanova-integration/src/contract.rs`), as plain JSON data.
// - problemRecord: today's lowering as the problem document (`rezanova-integration/problem`, version 1);
// - resultRecord: the TypeScript kernel's rational outcome as the compared part of the result document
//   (`rezanova-integration/result`, version 1), which Rust must reproduce byte for byte;
// - projectResultRecord: a result record projected into today's schema-7 document. It rebuilds the polynomials and
//   uses today's tree builders, so the round trip resultRecord -> projectResultRecord reproduces
//   rationalDecisionResultWithin's document byte for byte (tools/integration-port/records.ts checks the whole corpus,
//   rust-records.test.ts a handful of cases). It never runs the TypeScript kernel.
// - exponentialResultRecord (PORT2): an exponential antiderivative or a non-elementary result, with the
//   normalization's restrictions over the exponential basis; projectResultRecord rebuilds
//   exponentialDecisionResultWithin's document from it byte for byte, with the same tree builders.
import type { CanonicalResultDocument } from '../../../types/calculator/canonical-result-current';
import type { SerializableMathJson as Tree } from '../../../types/calculator';
import { buildCanonicalResultDocument } from '../../result-contract/current';
import { AlgebraError, demand, type ExecutionContext } from '../../symbolic-engine/integration/core/execution';
import type { DifferentialElement, DifferentialField } from '../../symbolic-engine/integration/core/differential-field';
import type { ExponentialExpression, ExponentialNormalization } from '../../symbolic-engine/integration/core/exponential-normalization-types';
import { toRationalPrimitiveInput } from '../../symbolic-engine/integration/core/exponential-sum-bridge';
import { FormalPrimitiveDomain, type QPolynomial, type QRationalFunction } from '../../symbolic-engine/integration/core/formal-primitive';
import { rational, type Rational } from '../../symbolic-engine/integration/core/rational';
import type { CompactRationalElementary } from '../../symbolic-engine/integration/core/rational-elementary-evidence';
import type { CompactExponentialDecision } from '../../symbolic-engine/integration/core/first-level-elementary-evidence';
import type { MultivariatePolynomial } from '../../symbolic-engine/integration/core/multivariate-polynomial';
import type { lowerExponentialIntegral } from './exponential-lowering';
import { fractionTree, polynomialTree, provenMath, rationalTree, treeFraction } from './exact-math';
import { freshName, integrationMath, powersTree } from './exponential-math';

export const PROBLEM_CONTRACT = 'rezanova-integration/problem';
export const RESULT_CONTRACT = 'rezanova-integration/result';
export const RECORD_VERSION = 1;

/** A polynomial over Q: `"n"` or `"n/d"` coefficients from low to high (`[]` for zero). */
export type PolynomialRecord = string[];
export interface FractionRecord { n: PolynomialRecord; d: PolynomialRecord }
export type ProblemNode =
  | {q: FractionRecord} | {exp: FractionRecord}
  | {add: [number, number]} | {sub: [number, number]} | {mul: [number, number]} | {div: [number, number]}
  | {neg: number} | {pow: [number, string]};
export interface ProblemRecord {
  contract: typeof PROBLEM_CONTRACT; version: typeof RECORD_VERSION; variable: string;
  nodes: ProblemNode[]; root: number; supplied: {root: number; provenance: string}[];
  limits?: {work: string; allocation: string};
}
/** A multivariate polynomial over Q(x) in the exponential basis: its terms in the ring's order. */
export type MvRecord = {powers: number[]; coefficient: FractionRecord}[];
/** A restriction over the exponential basis (PORT2). */
export interface MvRestrictionRecord {node: number; kind: string; provenance: string; numerator: MvRecord; denominator: MvRecord}
/** An element of Q(x)(t): numerator and denominator coefficients in t, each in Q(x). */
export interface ElementRecord {n: FractionRecord[]; d: FractionRecord[]}
export interface ExpConditionRecord {category: string; path: string; value: ElementRecord}
interface ExpCommonRecord {
  variable: string; argument: FractionRecord; integrand: ElementRecord; basis: FractionRecord[]; restrictions: MvRestrictionRecord[];
}
export interface ExpAnswerRecord extends ExpCommonRecord {
  fieldPart: ElementRecord;
  terms: {modulus: PolynomialRecord; weight: PolynomialRecord; argument: ElementRecord[]; norm: ElementRecord}[];
  conditions: ExpConditionRecord[];
}
export interface NonElementaryRecord extends ExpCommonRecord {obstruction: 'nonconstant-residue' | 'laurent'; conditions: ExpConditionRecord[]}
export interface AnswerRecord {
  variable: string; integrand: FractionRecord;
  /** Present when the problem holds exponentials that cancel (PORT2); its restrictions are then MvRestrictionRecords. */
  basis?: FractionRecord[];
  restrictions: ({node: number; kind: string; provenance: string; value: FractionRecord} | MvRestrictionRecord)[];
  rationalPart: FractionRecord;
  terms: {modulus: PolynomialRecord; weight: PolynomialRecord; argument: PolynomialRecord[]; norm: PolynomialRecord}[];
  conditions: {inputDenominator: PolynomialRecord; rationalDenominator: PolynomialRecord; logNorms: PolynomialRecord[]};
}
export type ResultRecord = {contract: typeof RESULT_CONTRACT; version: typeof RECORD_VERSION} & (
  | {outcome: 'antiderivative'; answer: AnswerRecord}
  | {outcome: 'exponential-antiderivative'; answer: ExpAnswerRecord}
  | {outcome: 'non-elementary'; answer: NonElementaryRecord}
  | {outcome: 'unsupported'}
  | {outcome: 'error'; error: {code: string}});

const q = (v: Rational) => (v.denominator === 1n ? `${v.numerator}` : `${v.numerator}/${v.denominator}`);
const poly = (p: QPolynomial): PolynomialRecord => p.coefficients.map(q);
const fraction = (f: QRationalFunction): FractionRecord => ({n: poly(f.numerator), d: poly(f.denominator)});

type Lowered = ReturnType<typeof lowerExponentialIntegral>;

/** Today's lowering as the problem document. The nodes follow normalizationNodes' visiting order: children first,
 * left before right; the main expression, then each supplied restriction's expression. */
export function problemRecord(ctx: ExecutionContext, lowered: Lowered, limits?: {work: bigint; allocation: bigint}): ProblemRecord {
  const {variable, base, native, input} = lowered;
  const atom = (v: DifferentialElement) => fraction(toRationalPrimitiveInput(ctx, base, native, v));
  const nodes: ProblemNode[] = [];
  const visit = (e: ExponentialExpression): number => {
    ctx.tick();
    switch (e.kind) {
      case 'rational': nodes.push({q: atom(e.value)}); break;
      case 'exponential': nodes.push({exp: atom(e.value)}); break;
      case 'negate': { const v = visit(e.value); nodes.push({neg: v}); break; }
      case 'power': { const v = visit(e.value); nodes.push({pow: [v, `${e.exponent}`]}); break; }
      default: {
        const l = visit(e.left), r = visit(e.right);
        const pair: [number, number] = [l, r];
        nodes.push(e.kind === 'add' ? {add: pair} : e.kind === 'subtract' ? {sub: pair} : e.kind === 'multiply' ? {mul: pair} : {div: pair});
      }
    }
    return nodes.length - 1;
  };
  const root = visit(input.expression);
  const supplied = input.restrictions.map(r => ({root: visit(r.expression), provenance: r.provenance}));
  return {contract: PROBLEM_CONTRACT, version: RECORD_VERSION, variable, nodes, root, supplied,
    ...(limits ? {limits: {work: `${limits.work}`, allocation: `${limits.allocation}`}} : {})};
}

const header = {contract: RESULT_CONTRACT, version: RECORD_VERSION} as const;

/** The TypeScript kernel's rational antiderivative as the compared result record. */
export function resultRecord(ctx: ExecutionContext, lowered: Lowered, normalization: ExponentialNormalization,
  input: QRationalFunction, decision: CompactRationalElementary): ResultRecord {
  const {base, native} = lowered;
  const p = decision.primitive, k = decision.conditions;
  const tail = {rationalPart: fraction(p.rationalPart),
    terms: p.terms.map(t => ({modulus: poly(t.modulus), weight: poly(t.weight), argument: t.argument.coefficients.map(poly), norm: poly(t.norm)})),
    conditions: {inputDenominator: poly(k.inputDenominator), rationalDenominator: poly(k.rationalDenominator), logNorms: k.logNorms.map(poly)}};
  if (normalization.basis.coordinates.length) {
    // The exponentials cancel: the restrictions keep them, over the exponential basis.
    const e = expParts(ctx, lowered, normalization);
    return {...header, outcome: 'antiderivative', answer: {variable: lowered.variable, integrand: fraction(input),
      basis: e.basis, restrictions: e.restrictions, ...tail}};
  }
  type Value = ExponentialNormalization['restrictions'][number]['value'];
  // Without exponential arguments every restriction is a constant of the multivariate ring: one value in Q(x).
  const scalar = (p: Value['numerator']) => {
    demand(p.terms.length <= 1 && p.terms.every(t => t.powers.every(n => n === 0)), 'verification-failed', 'a constant restriction');
    return p.terms.length ? toRationalPrimitiveInput(ctx, base, native, p.terms[0].coefficient) : native.fractions.fromInteger(ctx, 0n);
  };
  const value = (v: Value) => fraction(native.fractions.exactDivide(ctx, scalar(v.numerator), scalar(v.denominator)));
  return {...header, outcome: 'antiderivative', answer: {
    variable: lowered.variable, integrand: fraction(input),
    restrictions: normalization.restrictions.map(r => ({node: r.node, kind: r.kind, provenance: r.provenance, value: value(r.value)})),
    ...tail,
  }};
}

/** The exponential basis and the restrictions over it, as records. */
function expParts(ctx: ExecutionContext, lowered: Lowered, normalization: ExponentialNormalization) {
  const qx = (v: DifferentialElement) => fraction(toRationalPrimitiveInput(ctx, lowered.base, lowered.native, v));
  const mv = (p: MultivariatePolynomial<DifferentialElement>): MvRecord => p.terms.map(t => ({powers: [...t.powers], coefficient: qx(t.coefficient)}));
  return {qx, basis: normalization.basis.basis.map(qx),
    restrictions: normalization.restrictions.map(r => ({node: r.node, kind: r.kind, provenance: r.provenance,
      numerator: mv(r.value.numerator), denominator: mv(r.value.denominator)}))};
}

/** The TypeScript kernel's checked exponential decision (an antiderivative or a non-elementary result) as the compared
 * result record. */
export function exponentialResultRecord(ctx: ExecutionContext, lowered: Lowered, normalization: ExponentialNormalization,
  field: DifferentialField, input: DifferentialElement, decision: CompactExponentialDecision): ResultRecord {
  const e = expParts(ctx, lowered, normalization), qx = e.qx;
  const element = (v: DifferentialElement): ElementRecord => {
    demand(v.kind === 'fraction', 'domain-mismatch', 'an element of Q(x)(t)');
    return {n: v.value.numerator.coefficients.map(qx), d: v.value.denominator.coefficients.map(qx)};
  };
  const common = {variable: lowered.variable, argument: qx(field.admission!.argument), integrand: element(input), basis: e.basis,
    restrictions: e.restrictions};
  const conditions = decision.conditions.map(c => ({category: c.category, path: c.path, value: element(c.value)}));
  if (decision.kind === 'non-elementary') return {...header, outcome: 'non-elementary', answer: {...common, obstruction: decision.obstruction, conditions}};
  const terms = decision.primitive.terms.map(t => ({modulus: poly(t.modulus), weight: poly(t.weight),
    argument: t.argument.coefficients.map(element), norm: element(t.norm)}));
  return {...header, outcome: 'exponential-antiderivative', answer: {...common, fieldPart: element(decision.primitive.fieldPart), terms, conditions}};
}

/** A typed failure as a result record: `unsupported`, or `error` with the kernel's code. */
export function failureRecord(error: unknown): ResultRecord {
  if (error instanceof AlgebraError) return {...header, outcome: 'error', error: {code: error.code}};
  throw error;
}
export const unsupportedRecord: ResultRecord = Object.freeze({...header, outcome: 'unsupported'});

/** Projects an antiderivative record into today's schema-7 document, with today's tree builders. */
export function projectResultRecord(ctx: ExecutionContext, record: ResultRecord): CanonicalResultDocument {
  demand(record.contract === RESULT_CONTRACT && record.version === RECORD_VERSION, 'invalid-input', 'not a version 1 Integration result');
  if (record.outcome === 'exponential-antiderivative' || record.outcome === 'non-elementary') return projectExponential(ctx, record);
  demand(record.outcome === 'antiderivative', 'invalid-input', 'only an answer projects into a document');
  const a = record.answer, x = a.variable;
  const owner = new FormalPrimitiveDomain(x, x === 'z' ? 'r' : 'z');
  const coefficient = (s: string) => {
    const [n, d = '1'] = s.split('/');
    demand(/^-?\d+$/u.test(n) && /^\d+$/u.test(d), 'invalid-input', 'a rational record');
    ctx.integerText(n); ctx.integerText(d);
    return rational(ctx, BigInt(n), BigInt(d));
  };
  const read = (p: PolynomialRecord) => owner.x.make(ctx, p.map(coefficient));
  const readFraction = (f: FractionRecord) => owner.fractions.make(ctx, read(f.n), read(f.d));
  // As projectRationalCandidateWithin: each polynomial is round-tripped exactly in its own variable.
  const polynomial = (p: QPolynomial, variable = x) => {
    const tree = polynomialTree(ctx, p, variable);
    const o = new FormalPrimitiveDomain(variable, variable === 'z' ? 'r' : 'z');
    const rebound = o.x.make(ctx, p.coefficients);
    demand(o.fractions.equal(ctx, treeFraction(ctx, o, tree), o.fractions.make(ctx, rebound, o.x.one(ctx))), 'verification-failed', 'polynomial projection');
    return provenMath(ctx, tree);
  };
  const used = new Set([x]), constant = freshName('C', used);
  const rationalPart = readFraction(a.rationalPart), rationalTreeOut = fractionTree(ctx, rationalPart, x);
  demand(owner.fractions.equal(ctx, treeFraction(ctx, owner, rationalTreeOut), rationalPart), 'verification-failed', 'rational projection');
  const conditions = {
    inputDenominator: polynomial(read(a.conditions.inputDenominator)),
    rationalDenominator: polynomial(read(a.conditions.rationalDenominator)),
    logNorms: a.conditions.logNorms.map(p => polynomial(read(p))),
  };
  const terms = a.terms.map((t, index) => {
    const rootVariable = freshName('a', used);
    const coefficients = t.argument.map(c => polynomial(read(c), rootVariable));
    const parts: Tree[] = coefficients.map((c, i) => i === 0 ? c.mathJson : ['Multiply', c.mathJson, i === 1 ? x : ['Power', x, i]]);
    const argumentTree: Tree = parts.length === 1 ? parts[0] : ['Add', ...parts];
    return {rootVariable, modulus: polynomial(read(t.modulus), rootVariable), weight: polynomial(read(t.weight), rootVariable),
      argument: provenMath(ctx, argumentTree), norm: conditions.logNorms[index]};
  });
  // As normalizationRestrictions on a rational integrand: each value is one element of Q(x), printed by elementTree.
  const restriction = (r: AnswerRecord['restrictions'][number]) => {
    if ('numerator' in r) return mvRestriction(ctx, a.basis ?? [], r, x);
    const n = powersTree(ctx, r.value.n.map(c => rationalTree(coefficient(c))), x);
    const d = powersTree(ctx, r.value.d.map(c => rationalTree(coefficient(c))), x);
    const one = typeof d === 'object' && !Array.isArray(d) && d !== null && 'num' in d && d.num === '1';
    return {kind: 'nonzero' as const, value: integrationMath(ctx, one ? n : ['Divide', n, d]),
      origins: [{category: r.kind === 'argument-denominator' ? 'argument-denominator' as const : 'source' as const,
        path: r.provenance || `source.node.${r.node}.${r.kind}`}]};
  };
  const primary = {kind: 'rational-antiderivative' as const, semantics: 'formal-local-complex' as const, variable: x,
    integrationConstant: constant, rationalPart: provenMath(ctx, rationalTreeOut), terms, restrictions: [
      ...a.restrictions.map(restriction),
      {kind: 'nonzero' as const, value: conditions.inputDenominator, origins: [{category: 'input-denominator' as const, path: 'input.denominator'}]},
      {kind: 'nonzero' as const, value: conditions.rationalDenominator, origins: [{category: 'primitive-denominator' as const, path: 'primitive.denominator'}]},
      ...conditions.logNorms.map((value, i) => ({kind: 'nonzero' as const, value, origins: [{category: 'log-norm' as const, path: `primitive.log.${i}`}]})),
    ]};
  return buildCanonicalResultDocument({outcomeKind: 'success', title: 'Verified antiderivative',
    warnings: ['Formal local complex primitive; logarithm choices differ locally by constants.'], primary});
}

/** A record's rational coefficient `"n"` or `"n/d"`, checked. */
function coefficientOf(ctx: ExecutionContext, s: string): Rational {
  const [n, d = '1'] = s.split('/');
  demand(/^-?\d+$/u.test(n) && /^\d+$/u.test(d), 'invalid-input', 'a rational record');
  ctx.integerText(n); ctx.integerText(d);
  return rational(ctx, BigInt(n), BigInt(d));
}
const isOne = (t: Tree) => typeof t === 'object' && !Array.isArray(t) && t !== null && 'num' in t && t.num === '1';
/** An element of Q(x) as elementTree prints it. */
function qxTree(ctx: ExecutionContext, f: FractionRecord, x: string): Tree {
  const n = powersTree(ctx, f.n.map(c => rationalTree(coefficientOf(ctx, c))), x);
  const d = powersTree(ctx, f.d.map(c => rationalTree(coefficientOf(ctx, c))), x);
  return isOne(d) ? n : ['Divide', n, d];
}
/** A restriction over the exponential basis, as normalizationRestrictions prints it. */
function mvRestriction(ctx: ExecutionContext, basis: FractionRecord[], r: MvRestrictionRecord, x: string) {
  const args = basis.map(b => qxTree(ctx, b, x));
  const tree = (p: MvRecord): Tree => {
    const terms = p.map(term => {
      const factors: Tree[] = [qxTree(ctx, term.coefficient, x)];
      term.powers.forEach((n, i) => { if (n) { const e: Tree = ['Exp', args[i]]; factors.push(n === 1 ? e : ['Power', e, n]); } });
      return factors.length === 1 ? factors[0] : ['Multiply', ...factors] as Tree;
    });
    return terms.length === 0 ? {num: '0'} : terms.length === 1 ? terms[0] : ['Add', ...terms];
  };
  const one = r.denominator.length === 1 && r.denominator[0].powers.every(n => n === 0)
    && r.denominator[0].coefficient.n.length === 1 && r.denominator[0].coefficient.n[0] === '1'
    && r.denominator[0].coefficient.d.length === 1 && r.denominator[0].coefficient.d[0] === '1';
  const n = tree(r.numerator), value = integrationMath(ctx, one ? n : ['Divide', n, tree(r.denominator)]);
  return {kind: 'nonzero' as const, value, origins: [{category: r.kind === 'argument-denominator' ? 'argument-denominator' as const : 'source' as const,
    path: r.provenance || `source.node.${r.node}.${r.kind}`}]};
}
/** Projects an exponential record into exponentialDecisionResultWithin's document, with today's tree builders. */
function projectExponential(ctx: ExecutionContext, record: Extract<ResultRecord, {outcome: 'exponential-antiderivative' | 'non-elementary'}>): CanonicalResultDocument {
  const a = record.answer, x = a.variable, used = new Set([x]);
  const generator = freshName('t', used), integrationConstant = freshName('C', used);
  const element = (e: ElementRecord): Tree => {
    const n = powersTree(ctx, e.n.map(c => qxTree(ctx, c, x)), generator), d = powersTree(ctx, e.d.map(c => qxTree(ctx, c, x)), generator);
    return isOne(d) ? n : ['Divide', n, d];
  };
  const construction = {kind: 'rational-exponential' as const, generator, argument: integrationMath(ctx, qxTree(ctx, a.argument, x))};
  const restrictions = [...a.restrictions.map(r => mvRestriction(ctx, a.basis, r, x)), ...a.conditions.map(c => ({kind: 'nonzero' as const,
    value: integrationMath(ctx, element(c.value)), origins: [{category: c.category === 'construction' ? 'argument-denominator' as const
      : c.category === 'outer-denominator' ? c.path.startsWith('input') ? 'input-denominator' as const : 'primitive-denominator' as const
      : c.category as 'coefficient-denominator' | 'log-norm', path: c.path}]}))];
  if (record.outcome === 'non-elementary') {
    const n = record.answer;
    return buildCanonicalResultDocument({outcomeKind: 'success', title: 'Verified non-elementary', warnings: [], primary: {kind: 'non-elementary',
      variable: x, subject: integrationMath(ctx, element(n.integrand)), construction, supportedClass: 'rational-in-one-rational-exponential',
      obstruction: n.obstruction === 'laurent' ? 'laurent-component' : 'nonconstant-residue', restrictions}});
  }
  const answer = record.answer;
  const terms = answer.terms.map(t => {
    const rootVariable = freshName('a', used), o = new FormalPrimitiveDomain(rootVariable, rootVariable === 'z' ? 'r' : 'z');
    const q = (p: PolynomialRecord) => integrationMath(ctx, polynomialTree(ctx, o.x.make(ctx, p.map(c => coefficientOf(ctx, c))), rootVariable));
    return {rootVariable, modulus: q(t.modulus), weight: q(t.weight),
      argument: integrationMath(ctx, powersTree(ctx, t.argument.map(element), rootVariable)), norm: integrationMath(ctx, element(t.norm))};
  });
  return buildCanonicalResultDocument({outcomeKind: 'success', title: 'Verified antiderivative',
    warnings: ['Formal local complex primitive; logarithm choices differ locally by constants.'],
    primary: {kind: 'exponential-antiderivative', semantics: 'formal-local-complex', variable: x, integrationConstant, construction,
      fieldPart: integrationMath(ctx, element(answer.fieldPart)), terms, restrictions}});
}
