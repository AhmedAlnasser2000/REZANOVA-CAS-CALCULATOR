// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { demand, type ExecutionContext } from './execution';
import type { DifferentialElement as E } from './differential-field';
import { recursiveConditions, certifiedTowerConditionSources, type RecursiveConditionSource } from './recursive-conditions';
import { recursiveConstructionArgument } from './recursive-differential-admission';
import type { TranscendentalDomain } from './transcendental-domain';
import type { FirstLevelCondition } from './first-level-rational-conditions';
import type { TranscendentalPrimitive } from './transcendental-primitive';
import {classifyRestrictions} from './restriction-classification';
import {verifyOrderedRestrictions,type OrderedRestrictions,type RestrictionSequence} from './ordered-restrictions';
import type {DifferentialField} from './differential-field';
export type TranscendentalCondition = FirstLevelCondition;
export type TranscendentalConditions=OrderedRestrictions<TranscendentalCondition>;
export function transcendentalConditions(ctx: ExecutionContext, d: TranscendentalDomain, input: E, primitive?: TranscendentalPrimitive): RestrictionSequence<TranscendentalCondition> {
  const construction = certifiedTowerConditionSources(ctx, d.view); ctx.allocate(construction.length + 1);
  const sources: RecursiveConditionSource[] = [...construction, {path: 'input', value: input}];
  for (let v = d.view; v.parent; v = v.parent) {
    if (v.proof.kind === 'first-level' && v.proof.admission.kind === 'exponential') {
      ctx.allocate(v.proof.admission.arguments.length);
      for (let i = 0; i < v.proof.admission.arguments.length; i++) sources.push({path: `construction.${v.owner.height}.alias.${i}`, value: v.proof.admission.arguments[i]});
    }
    const a = v.proof.kind === 'first-level' ? v.proof.admission.argument : v.proof.kind === 'recursive' ? recursiveConstructionArgument(v.proof.admission.construction) : null;
    if (v.monomial === 'primitive' && a?.kind === 'fraction') for (const side of ['numerator', 'denominator'] as const) {
      ctx.allocate(4); sources.push({path: `construction.${v.owner.height}.argument.${side}`, value: a.owner.make(ctx, a.value[side].coefficients), nonzero: true});
    }
  }
  if (primitive) {
    demand(primitive.domain === d, 'domain-mismatch', 'primitive condition owner'); ctx.allocate(primitive.terms.length + 1);
    sources.push({path: 'primitive.field', value: primitive.fieldPart});
    for (let i = 0; i < primitive.terms.length; i++) {
      const t = primitive.terms[i]; ctx.allocate(t.argument.coefficients.length + 1);
      for (let j = 0; j < t.argument.coefficients.length; j++) sources.push({path: `primitive.log.${i}.argument.${j}`, value: t.argument.coefficients[j]});
      sources.push({path: `primitive.log.${i}.norm`, value: t.norm, nonzero: true});
    }
  }
  return classifyRestrictions(ctx,d.field,recursiveConditions(ctx,d.field,sources),'native');
}
export function verifyTranscendentalRestrictionSequence(ctx:ExecutionContext,owner:DifferentialField,expected:TranscendentalConditions,actual:TranscendentalConditions):void{
  verifyOrderedRestrictions(ctx,expected,actual,(a,b)=>demand(a.category===b.category&&a.path===b.path&&owner.equal(ctx,a.value,b.value),
    'verification-failed','transcendental condition provenance/value'));
}
export function verifyTranscendentalConditions(ctx: ExecutionContext, d: TranscendentalDomain, input: E, primitive: TranscendentalPrimitive | undefined, supplied: TranscendentalConditions): void {
  const expected = transcendentalConditions(ctx, d, input, primitive);
  verifyTranscendentalRestrictionSequence(ctx,d.field,expected,supplied);
}
