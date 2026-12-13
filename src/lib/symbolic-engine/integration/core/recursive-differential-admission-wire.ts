// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import { checkArtifactBounds, inspectExactArtifact } from './artifact-bounds';
import {checkDifferentialBounds,type DifferentialField,type DifferentialBounds} from './differential-field';
import { factorCoefficientDomain } from './factorization-domain';
import { normalizationInteger, normalizationKind } from './exponential-normalization-wire-values';
import { recursiveLimitedIntegrationEvidenceCodec } from './recursive-rde-wire';
import { recursiveMembershipEvidenceCodec } from './recursive-rde-wire-algebra';
import { CertifiedTowerView } from './recursive-certified-tower';
import { encodeCertifiedTowerSnapshotGraphWithin, replayCertifiedTowerSnapshot } from './recursive-tower-wire';
import { recursiveArtifactGraphWriterWithin,packRecursiveArtifactGraphBlocksWithin, unpackRecursiveArtifactGraph } from './recursive-artifact-graph';
import {hasStructuredTowerPrefixWithin,encodeStructuredTowerSnapshotGraphWithin,replayStructuredTowerSnapshotWithin} from './structured-differential-admission-wire';
import { verifyRecursiveAdmissionEvidenceWithin, verifyRecursiveDifferentialAdmissionWithin,
  type RecursiveConstruction, type RecursiveAdmissionEvidence, type RecursiveAdmissionInvariant, type RecursiveDifferentialAdmission } from './recursive-differential-admission';
import * as w from './decision-wire-algebra';
import {recursiveConditionsCodec} from './recursive-conditions-wire';
import {choiceCodec,mappedCodec,encodeStackCodecGraph} from './stack-codec';

function constructionCodec(ctx: ExecutionContext, parent: CertifiedTowerView, bounds: DifferentialBounds): w.EvidenceCodec<RecursiveConstruction> {
  checkDifferentialBounds(ctx,bounds);
  const value = factorCoefficientDomain(ctx, parent.owner).codec(ctx);
  const general = w.structure(ctx, {kind: w.literal(ctx, 'primitive', 'hyperexponential'), integrand: value}), tagged = w.structure(ctx, {kind: w.literal(ctx, 'logarithm', 'exponential'), argument: value});
  return choiceCodec<RecursiveConstruction>(ctx,(direction,data) => {
    const k = direction === 'encode' ? (data as RecursiveConstruction).kind : normalizationKind(data);
    return k === 'primitive' || k === 'hyperexponential' ? general : tagged;
  });
}
export function recursiveAdmissionEvidenceCodec(ctx: ExecutionContext, parent: CertifiedTowerView, owner: DifferentialField, bounds: DifferentialBounds): w.EvidenceCodec<RecursiveAdmissionEvidence> {
  const value = factorCoefficientDomain(ctx, parent.owner).codec(ctx), outer = factorCoefficientDomain(ctx, owner).codec(ctx);
  const c = w.structure(ctx, {rule: w.literal(ctx, 'recursive-primitive-hyperexponential-admission-v1'), construction: constructionCodec(ctx, parent, bounds),
    derivative: w.optional(w.structure(ctx, {input: value, derivative: value})), rate: value,
    primitive: w.optional(recursiveLimitedIntegrationEvidenceCodec(ctx, parent, bounds)), hyperexponential: w.optional(recursiveMembershipEvidenceCodec(ctx, parent, bounds)),
    outcome: w.literal(ctx, 'admitted', 'dependent'), conditions: recursiveConditionsCodec(ctx,owner,outer)});
  return mappedCodec(ctx,c,e => e,e => {ctx.allocate(2); return Object.freeze({...e, parent, owner});});
}
export function recursiveAdmissionInvariantCodec(ctx: ExecutionContext, parent: CertifiedTowerView, bounds: DifferentialBounds): w.EvidenceCodec<RecursiveAdmissionInvariant> {
  checkDifferentialBounds(ctx,bounds);
  const value = factorCoefficientDomain(ctx, parent.owner).codec(ctx), integer = normalizationInteger(ctx);
  const additive = w.structure(ctx, {kind: w.literal(ctx, 'additive'), representative: value, derivative: w.structure(ctx, {input: value, derivative: value})});
  const multiplicative = w.structure(ctx, {kind: w.literal(ctx, 'multiplicative'), index: integer, factors: w.list(ctx, value), powers: w.list(ctx, integer)});
  return choiceCodec<RecursiveAdmissionInvariant>(ctx,(direction,data) => {
    const k = direction === 'encode' ? (data as RecursiveAdmissionInvariant).kind : normalizationKind(data);
    demand(k === 'additive' || k === 'multiplicative', direction === 'encode' ? 'verification-failed' : 'invalid-input', 'recursive invariant kind');
    return k === 'additive' ? additive : multiplicative;
  });
}
function decisionCodec(ctx: ExecutionContext, parent: CertifiedTowerView, owner: DifferentialField, bounds: DifferentialBounds) {
  return w.structure(ctx, {kind: w.literal(ctx, 'admitted', 'dependent'), evidence: recursiveAdmissionEvidenceCodec(ctx, parent, owner, bounds), invariant: w.optional(recursiveAdmissionInvariantCodec(ctx, parent, bounds))});
}
export function encodeRecursiveDifferentialAdmission(ctx: ExecutionContext, parent: CertifiedTowerView, owner: DifferentialField, construction: RecursiveConstruction, e: RecursiveDifferentialAdmission, bounds: DifferentialBounds): unknown {
  return ctx.operation(() => {
    checkArtifactBounds(ctx, bounds); verifyRecursiveDifferentialAdmissionWithin(ctx, parent, owner, construction, e, bounds);
    const rule = w.polynomial(ctx, owner.fractions!.ring, factorCoefficientDomain(ctx, parent.owner).codec(ctx)); ctx.allocate(6);
    const writer=recursiveArtifactGraphWriterWithin(ctx),version=hasStructuredTowerPrefixWithin(ctx,parent)?3:1,
      snapshot=(version===1?encodeCertifiedTowerSnapshotGraphWithin:encodeStructuredTowerSnapshotGraphWithin)(ctx,parent,bounds,writer),
      variable=writer.atom(owner.fractions!.ring.variable),encodedRule=encodeStackCodecGraph(rule,owner.rule!,writer),decision=encodeStackCodecGraph(decisionCodec(ctx,parent,owner,bounds),e,writer),
      graph=writer.finish(writer.record([['parent',snapshot],['variable',variable],['rule',encodedRule],['decision',decision]])),
      payload=version===1?graph:packRecursiveArtifactGraphBlocksWithin(ctx,graph,bounds);
    const data = Object.freeze({tag: 'recursive-differential-admission', version, payload});
    inspectExactArtifact(ctx, bounds, data); return data;
  });
}
export function decodeRecursiveDifferentialAdmission(ctx: ExecutionContext, parent: CertifiedTowerView, owner: DifferentialField, construction: RecursiveConstruction, data: unknown, bounds: DifferentialBounds): RecursiveDifferentialAdmission {
  return ctx.operation(() => {
    checkArtifactBounds(ctx, bounds); inspectExactArtifact(ctx, bounds, data);
    const raw = w.record(ctx, data, ['tag', 'version', 'payload']);
    demand(raw.tag === 'recursive-differential-admission' && (raw.version === 1||raw.version===3), 'invalid-input', 'recursive admission tag/version');
    const expanded = w.record(ctx, unpackRecursiveArtifactGraph(ctx, raw.payload, bounds), ['parent', 'variable', 'rule', 'decision']);
    demand(expanded.variable === owner.fractions!.ring.variable, 'domain-mismatch', 'recursive admission variable');
    (raw.version===1?replayCertifiedTowerSnapshot:replayStructuredTowerSnapshotWithin)(ctx, parent, expanded.parent, bounds);
    const rule = w.polynomial(ctx, owner.fractions!.ring, factorCoefficientDomain(ctx, parent.owner).codec(ctx)).decode(expanded.rule);
    demand(owner.fractions!.ring.equal(ctx, rule, owner.rule!), 'verification-failed', 'stored complete extension derivation');
    const decoded = decisionCodec(ctx, parent, owner, bounds).decode(expanded.decision);
    verifyRecursiveAdmissionEvidenceWithin(ctx, parent, owner, construction, decoded.evidence, bounds); ctx.allocate(4);
    let e: RecursiveDifferentialAdmission;
    if (decoded.kind === 'admitted') {
      demand(decoded.invariant === null, 'verification-failed', 'extraneous admitted invariant');
      const view = CertifiedTowerView.recursive(ctx, decoded.evidence, bounds); demand(view.proof.kind === 'recursive', 'verification-failed', 'retained replay view');
      e = Object.freeze({kind: 'admitted', evidence: view.proof.admission, invariant: null, view});
    } else {
      demand(decoded.invariant !== null, 'verification-failed', 'missing dependent invariant');
      e = Object.freeze({kind: 'dependent', evidence: decoded.evidence, invariant: decoded.invariant, view: null});
    }
    verifyRecursiveDifferentialAdmissionWithin(ctx, parent, owner, construction, e, bounds); return e;
  });
}
