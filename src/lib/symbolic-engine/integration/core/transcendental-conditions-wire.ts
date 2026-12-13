// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {ExecutionContext} from './execution';
import type {TranscendentalDomain} from './transcendental-domain';
import {differentialValueCodec} from './first-level-rational-primitive-codecs';
import {normalizationText} from './exponential-normalization-wire-values';
import {orderedRestrictionsCodec} from './ordered-restrictions-wire';
import {ancestorDifferentialValueCodec} from './differential-ancestor-wire';
import type {TranscendentalCondition} from './transcendental-conditions';
import type {DifferentialElement as E} from './differential-field';
import * as w from './decision-wire-algebra';
export function transcendentalConditionsCodec(ctx:ExecutionContext,d:TranscendentalDomain){
  const entry=(value:w.EvidenceCodec<E>):w.EvidenceCodec<TranscendentalCondition>=>w.structure(ctx,{
    category:w.literal(ctx,'construction','outer-denominator','coefficient-denominator','log-norm'),path:normalizationText(ctx),value});
  return orderedRestrictionsCodec(ctx,entry(differentialValueCodec(ctx,d.field)),entry(ancestorDifferentialValueCodec(ctx,d.field)));
}
