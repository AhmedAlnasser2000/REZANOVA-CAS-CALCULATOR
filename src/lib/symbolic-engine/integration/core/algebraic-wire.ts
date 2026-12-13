// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import type { ExactField } from './field';
import { PolynomialRing, type Polynomial } from './polynomial';
import { PolynomialDomain } from './polynomial-domain';
import type { DifferentialBounds } from './differential-field';
import { inspectExactArtifact } from './artifact-bounds';
import { factorCoefficientDomain } from './factorization-domain';
import { recursiveFactorizationEvidenceCodec } from './recursive-polynomial-factorization-wire';
import { factorSquareFreeCodec } from './factorization-codecs';
import { normalizationInteger, normalizationKind, normalizationText } from './exponential-normalization-wire-values';
import { algebraicConstructionSources, algebraicConditions, verifyAlgebraicConditions, type AlgebraicConditionSource } from './algebraic-conditions';
import { AlgebraicField, algebraicHeight, isAlgebraicField, verifyAlgebraicConstructionWithin,
  type AlgebraicConstruction, type AlgebraicElement } from './algebraic-field';
import { verifyAlgebraicFactorizationWithin, type AlgebraicFactorization, type AlgebraicFactorComponent, type AlgebraicNorm, type AlgebraicFactorNorm } from './algebraic-factorization';
import { verifyAlgebraicChainWithin, verifyAlgebraicDerivativeWithin, type AlgebraicDerivative, type AlgebraicGeneratorDerivative } from './algebraic-derivative';
import {numberFieldPolynomialNormEvidenceCodec} from './number-field-polynomial-norm-wire';
import * as w from './decision-wire-algebra';
import {choiceCodec, codecChild, encodeStackCodecGraph, stackCodec} from './stack-codec';
import {recursiveArtifactGraphWriterWithin, unpackRecursiveArtifactGraph} from './recursive-artifact-graph';

export function algebraicCoefficientCodec<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds): w.EvidenceCodec<E> {
  algebraicHeight(ctx, field, bounds);
  ctx.allocate(1); const chain: AlgebraicField<unknown>[] = []; let base = field as ExactField<unknown>;
  while (isAlgebraicField(base)) {ctx.tick(); ctx.allocate(1); chain.push(base); base = base.parent;}
  let codec = factorCoefficientDomain(ctx, base).codec(ctx);
  while (chain.length) {
    ctx.tick(); const owner = chain.pop()!, p = w.polynomial(ctx, owner.ring, codec);
    codec = w.mappedCodec(ctx, p, (value: unknown) => {owner.assert(ctx, value as AlgebraicElement<unknown>); return (value as AlgebraicElement<unknown>).representative;},
      representative => {const out = owner.make(ctx, representative);
        demand(owner.ring.equal(ctx, out.representative, representative), 'invalid-input', 'unreduced algebraic value'); return out;});
  }
  return codec as w.EvidenceCodec<E>;
}
export function algebraicNormCodec<E>(ctx: ExecutionContext, owner: AlgebraicField<E>, variable: string,
  bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicNorm<E>> {
  const parts = (outer: PolynomialRing<E>, ring: PolynomialRing<Polynomial<E>, PolynomialDomain<E>>) =>
    w.prsEvidence(ctx, w.polynomial(ctx, ring, w.polynomial(ctx, outer, algebraicCoefficientCodec(ctx, owner.parent, bounds))),
      w.polynomial(ctx, outer, algebraicCoefficientCodec(ctx, owner.parent, bounds)));
  return stackCodec(ctx, (direction, value) => {
    if (direction === 'encode') {const norm = value as AlgebraicNorm<E>; return {children: [codecChild(parts(norm.outer, norm.ring), norm.proof)], finish: values => values[0]};}
    const outer = new PolynomialRing(owner.parent, variable), ring = new PolynomialRing(new PolynomialDomain(outer), owner.ring.variable);
    ctx.allocate(3); return {children: [codecChild(parts(outer, ring), value)], finish: values => Object.freeze({outer, ring, proof: values[0]})};
  });
}
/** Explicit nested v2 record; original Brown payloads still use their original verifier. */
export function algebraicFactorNormCodec<E>(ctx: ExecutionContext, owner: AlgebraicField<E>, inputRing: PolynomialRing<AlgebraicElement<E>>, bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicFactorNorm<E>> {
  const original = algebraicNormCodec(ctx, owner, inputRing.variable, bounds);
  function compact(ring: AlgebraicNorm<E>['ring'], scalar: PolynomialRing<E>) {
    return w.structure(ctx, {format: w.literal(ctx, 'number-field-polynomial-norm-v2'), evidence: numberFieldPolynomialNormEvidenceCodec(ctx, owner, inputRing, ring, scalar, bounds)});
  }
  return {encode(value) {
    if (value.format !== 'number-field-polynomial-norm-v2') return original.encode(value);
    const scalar = value.evidence.resultant.method === 'complete-specialization' ? value.evidence.resultant.scalarRing : new PolynomialRing(owner.parent, owner.ring.variable);
    return compact(value.ring, scalar).encode(value);
  }, decode(data) {
    demand(data !== null && typeof data === 'object', 'invalid-input', 'factor norm record');
    if (!Object.hasOwn(data, 'format')) return original.decode(data);
    const outer = new PolynomialRing(owner.parent, inputRing.variable), ring = new PolynomialRing(new PolynomialDomain(outer), owner.ring.variable), scalar = new PolynomialRing(owner.parent, owner.ring.variable);
    const value = compact(ring, scalar).decode(data); ctx.allocate(4); return Object.freeze({...value, outer, ring});
  }};
}
export function algebraicFactorizationCodec<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicFactorization<E>> {
  const element = algebraicCoefficientCodec(ctx, ring.domain, bounds), p = w.polynomial(ctx, ring, element);
  const zero = w.structure(ctx, {kind: w.literal(ctx, 'zero'), input: p});
  const common = {kind: w.literal(ctx, 'factorization'), input: p, unit: element,
    factors: w.list(ctx, w.structure(ctx, {polynomial: p, multiplicity: normalizationInteger(ctx)}))};
  const linear = w.structure(ctx, {...common, route: w.literal(ctx, 'linear')});
  function route(v: unknown) { demand(v !== null && typeof v === 'object', 'invalid-input', 'factor codec record');
    const d = Object.getOwnPropertyDescriptor(v, 'route'); demand(d !== undefined && 'value' in d, 'invalid-input', 'factor codec route'); return d.value; }
  if (!isAlgebraicField(ring.domain)) {
    const base = w.structure(ctx, {...common, route: w.literal(ctx, 'base'), proof: recursiveFactorizationEvidenceCodec(ctx, ring, bounds)});
    return choiceCodec<AlgebraicFactorization<E>>(ctx, (_direction, value) => {
      if (normalizationKind(value) === 'zero') return zero;
      const selected = route(value); if (selected === 'linear') return linear;
      demand(selected === 'base', 'verification-failed', 'base factor codec'); return base;
    });
  }
  const owner: AlgebraicField<unknown> = ring.domain, r = ring as unknown as PolynomialRing<AlgebraicElement<unknown>>;
  const c = algebraicCoefficientCodec(ctx, owner, bounds), poly = w.polynomial(ctx, r, c);
  const components: w.EvidenceCodec<AlgebraicFactorComponent<unknown>> = stackCodec(ctx, (direction, value) => {
    if (direction === 'encode') {
      const v = value as AlgebraicFactorComponent<unknown>;
      const np = w.polynomial(ctx, v.norm.outer, algebraicCoefficientCodec(ctx, owner.parent, bounds));
      const codec = w.structure(ctx, {shift: normalizationInteger(ctx), shifted: poly, norm: algebraicFactorNormCodec(ctx, owner, r, bounds),
        squareFreeNorm: w.bezout(ctx, np), parent: algebraicFactorizationCodec(ctx, v.norm.outer, bounds), gcds: w.list(ctx, w.bezout(ctx, poly))});
      return {children: [codecChild(codec, v)], finish: values => values[0]};
    }
      const raw = w.record(ctx, value, ['shift', 'shifted', 'norm', 'squareFreeNorm', 'parent', 'gcds']);
      const norm = algebraicFactorNormCodec(ctx, owner, r, bounds).decode(raw.norm), np = w.polynomial(ctx, norm.outer, algebraicCoefficientCodec(ctx, owner.parent, bounds));
      return {children: [codecChild(normalizationInteger(ctx), raw.shift), codecChild(poly, raw.shifted), codecChild(w.bezout(ctx, np), raw.squareFreeNorm),
        codecChild(algebraicFactorizationCodec(ctx, norm.outer, bounds), raw.parent), codecChild(w.list(ctx, w.bezout(ctx, poly)), raw.gcds)],
      finish: values => Object.freeze({shift: values[0], shifted: values[1], norm, squareFreeNorm: values[2], parent: values[3], gcds: values[4]})};
  });
  const alg = w.structure(ctx, {...common, route: w.literal(ctx, 'algebraic'), squareFree: factorSquareFreeCodec(ctx, ring, element), components: w.list(ctx, components)});
  return choiceCodec<AlgebraicFactorization<E>>(ctx, (_direction, value) => {
    if (normalizationKind(value) === 'zero') return zero;
    const selected = route(value); if (selected === 'linear') return linear;
    demand(selected === 'algebraic', 'verification-failed', 'algebraic factor codec'); return alg;
  });
}
export function algebraicConstructionCodec<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, bounds: DifferentialBounds): w.EvidenceCodec<AlgebraicConstruction<E>> {
  const scalar = algebraicCoefficientCodec(ctx, ring.domain, bounds), p = w.polynomial(ctx, ring, scalar);
  return w.structure(ctx, {relation: p, monic: p, normalization: scalar, factorization: algebraicFactorizationCodec(ctx, ring, bounds), separable: w.bezout(ctx, p)});
}
/** Complete expected construction snapshots, bound to supplied owners. */
export function encodeAlgebraicSnapshot<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds): unknown {
  ctx.allocate(1); const chain: AlgebraicField<unknown>[] = []; let owner = field as ExactField<unknown>;
  while (isAlgebraicField(owner)) {ctx.tick(); ctx.allocate(1); chain.push(owner); owner = owner.parent;}
  const base = factorCoefficientDomain(ctx, owner);
  let value: unknown = Object.freeze({kind: base.height === 0 ? 'rational' : 'rational-function', variable: base.fraction?.ring.variable ?? null});
  while (chain.length) {
    ctx.tick(); const next = chain.pop()!; ctx.allocate(3);
    value = Object.freeze({kind: 'algebraic', parent: value, construction: algebraicConstructionCodec(ctx, next.ring, bounds).encode(next.construction)});
  }
  return value;
}
/** The original hierarchical snapshot shape, emitted through codec frames
 * directly into an enclosing graph. Decode retains the original full checks. */
export function algebraicSnapshotCodec<E>(ctx:ExecutionContext,field:ExactField<E>,bounds:DifferentialBounds):w.EvidenceCodec<ExactField<E>>{
  ctx.allocate(2);const chain:AlgebraicField<unknown>[]=[];let owner=field as ExactField<unknown>;
  while(isAlgebraicField(owner)){ctx.tick();ctx.allocate(1);chain.push(owner);owner=owner.parent;}
  const base=factorCoefficientDomain(ctx, owner);
  let codec:w.EvidenceCodec<ExactField<unknown>>=w.mappedCodec(ctx,w.structure(ctx,{kind:w.literal(ctx,base.height===0?'rational':'rational-function'),
    variable:{encode:()=>base.fraction?.ring.variable??null,decode:value=>value}}),
    value=>{demand(value===owner,'domain-mismatch','snapshot base owner');return {kind:base.height===0?'rational' as const:'rational-function' as const,variable:base.fraction?.ring.variable??null};},()=>owner);
  while(chain.length){
    const next=chain.pop()!,parent=codec,construction=algebraicConstructionCodec(ctx,next.ring,bounds);
    codec=stackCodec(ctx,(_direction,value)=>{
      demand(value===next,'domain-mismatch','snapshot construction owner');
      return {children:[codecChild(w.literal(ctx,'algebraic'),'algebraic'),codecChild(parent,next.parent),codecChild(construction,next.construction)],
        finish:values=>Object.freeze({kind:values[0],parent:values[1],construction:values[2]})};
    });
  }
  const root=codec;
  return stackCodec(ctx,(direction,value)=>direction==='encode'?{children:[codecChild(root,value)],finish:values=>values[0]}
    :{children:[],finish(){verifyAlgebraicSnapshot(ctx,field,value,bounds);return field;}});
}
export function encodeAlgebraicSnapshotGraphWithin<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds, graph: ReturnType<typeof recursiveArtifactGraphWriterWithin>): number {
  ctx.allocate(1); const chain: AlgebraicField<unknown>[] = []; let owner = field as ExactField<unknown>;
  while (isAlgebraicField(owner)) {ctx.tick(); ctx.allocate(1); chain.push(owner); owner = owner.parent;}
  const base = factorCoefficientDomain(ctx, owner);
  let value = graph.record([['kind', graph.atom(base.height === 0 ? 'rational' : 'rational-function')], ['variable', graph.atom(base.fraction?.ring.variable ?? null)]]);
  while (chain.length) {
    ctx.tick(); const next = chain.pop()!, construction = encodeStackCodecGraph(algebraicConstructionCodec(ctx, next.ring, bounds), next.construction, graph);
    value = graph.record([['kind', graph.atom('algebraic')], ['parent', value], ['construction', construction]]);
  }
  return value;
}
export function verifyAlgebraicSnapshot<E>(ctx: ExecutionContext, field: ExactField<E>, data: unknown, bounds: DifferentialBounds): void {
  algebraicHeight(ctx, field, bounds);
  ctx.allocate(1); const chain: {field: AlgebraicField<unknown>; construction: unknown}[] = []; let owner = field as ExactField<unknown>, value = data;
  while (isAlgebraicField(owner)) {
    ctx.tick(); const raw = w.record(ctx, value, ['kind', 'parent', 'construction']); demand(raw.kind === 'algebraic', 'domain-mismatch', 'algebraic snapshot kind');
    ctx.allocate(3); chain.push({field: owner, construction: raw.construction}); owner = owner.parent; value = raw.parent;
  }
  const raw = w.record(ctx, value, ['kind', 'variable']), expected = factorCoefficientDomain(ctx, owner);
  demand(raw.kind === (expected.height === 0 ? 'rational' : 'rational-function') && raw.variable === (expected.fraction?.ring.variable ?? null),
    'domain-mismatch', 'expected algebraic base construction');
  while (chain.length) {
    ctx.tick(); const next = chain.pop()!, proof = algebraicConstructionCodec(ctx, next.field.ring, bounds).decode(next.construction);
    verifyAlgebraicConstructionWithin(ctx, next.field.ring, next.field.construction.relation, proof, bounds);
  }
}
export type AlgebraicValueCodecFactory = <E>(field: ExactField<E>) => w.EvidenceCodec<E>;
export function algebraicDerivativeCodec<E>(ctx: ExecutionContext, field: ExactField<E>, bounds: DifferentialBounds, values: AlgebraicValueCodecFactory = owner => algebraicCoefficientCodec(ctx, owner, bounds)): w.EvidenceCodec<AlgebraicDerivative<E>> {
  ctx.allocate(1); const chain: AlgebraicField<unknown>[] = []; let base = field as ExactField<unknown>;
  while (isAlgebraicField(base)) {ctx.tick(); ctx.allocate(1); chain.push(base); base = base.parent;}
  const scalar = values(base); let codec: w.EvidenceCodec<AlgebraicDerivative<unknown>> = w.structure(ctx, {kind: w.literal(ctx, 'base'), input: scalar, derivative: scalar});
  while (chain.length) {
  ctx.tick(); const owner = chain.pop()!, child = codec, element = values(owner), c = element;
  const rule: w.EvidenceCodec<AlgebraicGeneratorDerivative<unknown>> = w.structure(ctx, {coefficients: w.list(ctx, child), separant: c, inverse: c,
    bezout: w.bezout(ctx, w.polynomial(ctx, owner.ring, values(owner.parent))), derivative: c});
  const algebraic = w.structure(ctx, {kind: w.literal(ctx, 'algebraic'), input: element, derivative: element, rule, coefficients: w.list(ctx, child)});
  const embedded = w.structure(ctx, {kind: w.literal(ctx, 'embedded'), input: element, derivative: element, coefficient: w.optional(child)});
  codec = choiceCodec(ctx, (_direction, value) => {
    const kind = normalizationKind(value); demand(kind !== 'base', 'verification-failed', 'algebraic derivative codec');
    return (kind === 'embedded' ? embedded : algebraic) as w.EvidenceCodec<AlgebraicDerivative<unknown>>;
  });
  }
  return codec as w.EvidenceCodec<AlgebraicDerivative<E>>;
}
function artifact(ctx: ExecutionContext, bounds: DifferentialBounds, data: unknown, tag: string) {
  inspectExactArtifact(ctx, bounds, data);
  demand(data !== null && typeof data === 'object', 'invalid-input', 'algebraic artifact');
  const version = Object.getOwnPropertyDescriptor(data, 'version')?.value;
  const raw = w.record(ctx, data, version === 2 ? ['tag', 'version', 'payload'] : ['tag', 'version', 'construction', 'evidence', 'conditions']);
  demand(raw.tag === tag && (version === 1 || version === 2), 'invalid-input', 'algebraic artifact tag/version');
  return version === 2 ? w.record(ctx, unpackRecursiveArtifactGraph(ctx, raw.payload, bounds), ['construction', 'evidence', 'conditions']) : raw;
}
export function algebraicConditionsCodec<E>(ctx: ExecutionContext, owner: ExactField<E>, bounds: DifferentialBounds, value = algebraicCoefficientCodec(ctx, owner, bounds)) {
  return w.list(ctx, w.structure(ctx, {kind: w.literal(ctx, 'denominator', 'nonzero'), path: normalizationText(ctx), value}));
}
function sources<E>(owner: ExactField<E>, values: readonly {value: E; path: string; nonzero?: boolean}[]): readonly AlgebraicConditionSource[] {
  return values.map(v => ({...v, field: owner as ExactField<unknown>}));
}
function requirements<E>(ctx: ExecutionContext, owner: ExactField<E>, values: readonly AlgebraicConditionSource[]) {
  return [...algebraicConstructionSources(ctx, owner), ...values];
}
function checkConditions<E>(ctx: ExecutionContext, owner: ExactField<E>, values: readonly AlgebraicConditionSource[], data: unknown, bounds: DifferentialBounds) {
  verifyAlgebraicConditions(ctx, owner, requirements(ctx, owner, values), algebraicConditionsCodec(ctx, owner, bounds).decode(data), bounds);
}
function factorSources<E>(ring: PolynomialRing<E>, proof: AlgebraicFactorization<E>) {
  const out = sources(ring.domain, proof.input.coefficients.map((value, i) => ({value, path: `input.coefficient.${i}`})));
  return proof.kind === 'zero' ? out : [...out, ...proof.factors.flatMap((f, j) => sources(ring.domain,
    f.polynomial.coefficients.map((value, i) => ({value, path: `factor.${j}.coefficient.${i}`}))))];
}
function derivativeSources<E>(ctx: ExecutionContext, owner: ExactField<E>, input: E, target: E) {
  const out = [...sources(owner, [{value: input, path: 'input'}, {value: target, path: 'derivative'}])];
  for (let f: ExactField<unknown> = owner as ExactField<unknown>; isAlgebraicField(f); f = f.parent) {
    out.push({field: f, value: f.make(ctx, f.ring.derivative(ctx, f.modulus)), path: `derivation.${f.height}.separant`, nonzero: true});
  }
  return out;
}
function envelope<E, P>(ctx: ExecutionContext, bounds: DifferentialBounds, tag: string, owner: ExactField<E>, codec: w.EvidenceCodec<P>, proof: P, sources: readonly AlgebraicConditionSource[]): unknown {
  const graph = recursiveArtifactGraphWriterWithin(ctx), construction = encodeAlgebraicSnapshotGraphWithin(ctx, owner, bounds, graph), evidence = encodeStackCodecGraph(codec, proof, graph);
  const values = algebraicConditions(ctx, owner, requirements(ctx, owner, sources), bounds), conditions = encodeStackCodecGraph(algebraicConditionsCodec(ctx, owner, bounds), values, graph);
  const payload = graph.finish(graph.record([['construction', construction], ['evidence', evidence], ['conditions', conditions]]));
  ctx.allocate(3); const data = Object.freeze({tag, version: 2, payload}); inspectExactArtifact(ctx, bounds, data); return data;
}
export function encodeAlgebraicExtension<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, relation: Polynomial<E>, owner: AlgebraicField<E>, bounds: DifferentialBounds) {
  return ctx.operation(() => {
    demand(owner.ring === ring, 'domain-mismatch', 'extension codec ring'); verifyAlgebraicChainWithin(ctx, owner, bounds);
    verifyAlgebraicConstructionWithin(ctx, ring, relation, owner.construction, bounds);
    const values = [...sources(ring.domain, relation.coefficients.map((value, i) => ({value, path: `relation.coefficient.${i}`}))),
      ...sources(ring.domain, [{value: owner.construction.normalization, path: 'relation.leading', nonzero: true}])];
    return envelope(ctx, bounds, 'algebraic-field-construction', ring.domain, algebraicConstructionCodec(ctx, ring, bounds), owner.construction, values);
  });
}
export function decodeAlgebraicExtension<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, relation: Polynomial<E>, data: unknown, bounds: DifferentialBounds) {
  return ctx.operation(() => {
    const raw = artifact(ctx, bounds, data, 'algebraic-field-construction'); verifyAlgebraicSnapshot(ctx, ring.domain, raw.construction, bounds);
    const proof = algebraicConstructionCodec(ctx, ring, bounds).decode(raw.evidence);
    checkConditions(ctx, ring.domain, [...sources(ring.domain, relation.coefficients.map((value, i) => ({value, path: `relation.coefficient.${i}`}))),
      ...sources(ring.domain, [{value: proof.normalization, path: 'relation.leading', nonzero: true}])], raw.conditions, bounds);
    return AlgebraicField.fromEvidence(ctx, ring, relation, proof, bounds);
  });
}
export function encodeAlgebraicValue<E>(ctx: ExecutionContext, owner: ExactField<E>, value: E, bounds: DifferentialBounds) {
  return ctx.operation(() => { verifyAlgebraicChainWithin(ctx, owner, bounds); return envelope(ctx, bounds, 'algebraic-field-value',
    owner, algebraicCoefficientCodec(ctx, owner, bounds), value, sources(owner, [{value, path: 'value'}])); });
}
export function decodeAlgebraicValue<E>(ctx: ExecutionContext, owner: ExactField<E>, data: unknown, bounds: DifferentialBounds): E {
  return ctx.operation(() => { const raw = artifact(ctx, bounds, data, 'algebraic-field-value'); verifyAlgebraicSnapshot(ctx, owner, raw.construction, bounds);
    const value = algebraicCoefficientCodec(ctx, owner, bounds).decode(raw.evidence);
    checkConditions(ctx, owner, sources(owner, [{value, path: 'value'}]), raw.conditions, bounds); return value; });
}
export function encodeAlgebraicPolynomialFactorization<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, input: Polynomial<E>, proof: AlgebraicFactorization<E>, bounds: DifferentialBounds) {
  return ctx.operation(() => { verifyAlgebraicChainWithin(ctx, ring.domain, bounds); verifyAlgebraicFactorizationWithin(ctx, ring, input, proof, bounds);
    return envelope(ctx, bounds, 'algebraic-polynomial-factorization', ring.domain, algebraicFactorizationCodec(ctx, ring, bounds), proof, factorSources(ring, proof)); });
}
export function decodeAlgebraicPolynomialFactorization<E>(ctx: ExecutionContext, ring: PolynomialRing<E>, input: Polynomial<E>, data: unknown, bounds: DifferentialBounds) {
  return ctx.operation(() => { const raw = artifact(ctx, bounds, data, 'algebraic-polynomial-factorization'); verifyAlgebraicSnapshot(ctx, ring.domain, raw.construction, bounds);
    const proof = algebraicFactorizationCodec(ctx, ring, bounds).decode(raw.evidence); verifyAlgebraicFactorizationWithin(ctx, ring, input, proof, bounds);
    checkConditions(ctx, ring.domain, factorSources(ring, proof), raw.conditions, bounds); return proof; });
}
export function encodeAlgebraicDerivative<E>(ctx: ExecutionContext, field: ExactField<E>, input: E, target: E, proof: AlgebraicDerivative<E>, bounds: DifferentialBounds) {
  return ctx.operation(() => { verifyAlgebraicChainWithin(ctx, field, bounds); verifyAlgebraicDerivativeWithin(ctx, field, input, proof, bounds);
    demand(field.equal(ctx, target, proof.derivative), 'verification-failed', 'derivative codec target');
    return envelope(ctx, bounds, 'algebraic-derivative', field, algebraicDerivativeCodec(ctx, field, bounds), proof, derivativeSources(ctx, field, input, target)); });
}
export function decodeAlgebraicDerivative<E>(ctx: ExecutionContext, field: ExactField<E>, input: E, target: E, data: unknown, bounds: DifferentialBounds) {
  return ctx.operation(() => { const raw = artifact(ctx, bounds, data, 'algebraic-derivative'); verifyAlgebraicSnapshot(ctx, field, raw.construction, bounds);
    const proof = algebraicDerivativeCodec(ctx, field, bounds).decode(raw.evidence); verifyAlgebraicDerivativeWithin(ctx, field, input, proof, bounds);
    demand(field.equal(ctx, target, proof.derivative), 'verification-failed', 'derivative codec target');
    checkConditions(ctx, field, derivativeSources(ctx, field, input, target), raw.conditions, bounds); return proof; });
}
