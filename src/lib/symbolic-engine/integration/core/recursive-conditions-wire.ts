// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {ExecutionContext} from './execution';
import type {DifferentialElement as E,DifferentialField} from './differential-field';
import type {RecursiveCondition} from './recursive-conditions';
import {normalizationText} from './exponential-normalization-wire-values';
import {ancestorDifferentialValueCodec} from './differential-ancestor-wire';
import {orderedRestrictionsCodec} from './ordered-restrictions-wire';
import * as w from './decision-wire-algebra';
export function recursiveConditionsCodec(ctx:ExecutionContext,owner:DifferentialField,value:w.EvidenceCodec<E>){
  const entry=(v:w.EvidenceCodec<E>):w.EvidenceCodec<RecursiveCondition>=>w.structure(ctx,{kind:w.literal(ctx,'denominator','logarithm-argument'),path:normalizationText(ctx),value:v});
  return orderedRestrictionsCodec(ctx,entry(value),entry(ancestorDifferentialValueCodec(ctx,owner)));
}
