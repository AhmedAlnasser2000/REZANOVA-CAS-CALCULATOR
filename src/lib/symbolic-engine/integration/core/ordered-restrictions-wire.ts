// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand,type ExecutionContext} from './execution';
import type {OrderedRestrictions,RestrictionNode,RestrictionPath} from './ordered-restrictions';
import {choiceCodec,deferredCodec} from './stack-codec';
import {normalizationKind,normalizationText} from './exponential-normalization-wire-values';
import * as w from './decision-wire-algebra';

/** The original list codec is retained intact. The explicit nested tag versions
 * compressed provenance independently of the enclosing decision's math rule. */
export function orderedRestrictionsCodec<C extends RestrictionPath>(ctx:ExecutionContext,entry:w.EvidenceCodec<C>,compressedEntry: w.EvidenceCodec<C>=entry):w.EvidenceCodec<OrderedRestrictions<C>>{
  const legacy=w.list(ctx,entry);
  const child=deferredCodec(ctx,()=>node),empty=w.structure(ctx,{kind:w.literal(ctx,'empty')});
  const leaf=w.structure(ctx,{kind:w.literal(ctx,'entry'),entry:compressedEntry});
  const prefix=w.structure(ctx,{kind:w.literal(ctx,'prefix'),prefix:normalizationText(ctx),child});
  const concat=w.structure(ctx,{kind:w.literal(ctx,'concat'),parts:w.list(ctx,child)});
  const node:w.EvidenceCodec<RestrictionNode<C>>=choiceCodec<RestrictionNode<C>>(ctx,(_direction,value)=>{
    const kind=normalizationKind(value);if(kind==='empty')return empty;if(kind==='entry')return leaf;if(kind==='prefix')return prefix;
    demand(kind==='concat','invalid-input','restriction node kind');return concat;
  });
  const sequence=w.structure(ctx,{tag:w.literal(ctx,'ordered-evaluation-restrictions'),version:w.literal(ctx,1),root:node});
  return choiceCodec<OrderedRestrictions<C>>(ctx,(_direction,value)=>Array.isArray(value)?legacy:sequence);
}
