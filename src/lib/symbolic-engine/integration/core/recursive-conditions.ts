// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Ordered native evaluation restrictions, including every coefficient path. */
import { demand, type ExecutionContext } from './execution';
import type { DifferentialField, DifferentialElement as E } from './differential-field';
import type { CertifiedTowerView } from './recursive-certified-tower';
import { recursiveConstructionArgument } from './recursive-differential-admission';
import {differentialCoefficientOrder} from './differential-coefficient-order';
import {concatenateRestrictions,emptyRestrictions,prefixRestrictions,restrictionEntry,restrictionSequence,verifyOrderedRestrictions,
  type OrderedRestrictions,type RestrictionNode,type RestrictionSequence} from './ordered-restrictions';

export interface RecursiveCondition {
  readonly kind: 'denominator' | 'logarithm-argument';
  readonly path: string;
  readonly value: E;
}
export interface RecursiveConditionSource { readonly path: string; readonly value: E; readonly nonzero?: boolean }
export type RecursiveConditions=OrderedRestrictions<RecursiveCondition>;
const subtreesByOperation=new WeakMap<object,WeakMap<object,WeakMap<E,RestrictionNode<RecursiveCondition>>>>();
function subtreesWithin(ctx:ExecutionContext,owner:DifferentialField):WeakMap<E,RestrictionNode<RecursiveCondition>>{
  const token=ctx.operationToken!;let scopes=subtreesByOperation.get(token);
  if(!scopes){ctx.allocate(3);scopes=new WeakMap();subtreesByOperation.set(token,scopes);ctx.onOperationEnd(()=>subtreesByOperation.delete(token));}
  let subtrees=scopes.get(owner);if(!subtrees){ctx.allocate(3);subtrees=new WeakMap();scopes.set(owner,subtrees);}return subtrees;
}
export function certifiedTowerConditionSources(ctx: ExecutionContext, view: CertifiedTowerView): readonly RecursiveConditionSource[] {
  const sources: RecursiveConditionSource[] = [];
  for (let v: CertifiedTowerView | null = view; v?.parent; v = v.parent) {
    ctx.allocate(2); sources.push({path: `construction.${v.owner.height}.rate`, value: v.rate!});
    if (v.proof.kind === 'first-level') sources.push({path: `construction.${v.owner.height}.argument`, value: v.proof.admission.argument, nonzero: v.proof.admission.kind === 'logarithmic'});
    if (v.proof.kind === 'recursive') sources.push({path: `construction.${v.owner.height}.argument`, value: recursiveConstructionArgument(v.proof.admission.construction), nonzero: v.proof.admission.construction.kind === 'logarithm'});
    if (v.proof.kind === 'structured') sources.push({path: `construction.${v.owner.height}.argument`, value: v.proof.admission.construction.argument, nonzero: v.proof.admission.construction.kind === 'logarithm'});
  }
  return Object.freeze(sources);
}
export function recursiveConditions(ctx: ExecutionContext, owner: DifferentialField, sources: readonly RecursiveConditionSource[]): RestrictionSequence<RecursiveCondition> {
  if(!ctx.operationToken)return ctx.operation(()=>recursiveConditions(ctx,owner,sources));
  ctx.allocate(sources.length+2);const roots:RestrictionNode<RecursiveCondition>[]=[],subtrees=subtreesWithin(ctx,owner);
  function entry(kind:RecursiveCondition['kind'],path:string,value:E):RestrictionNode<RecursiveCondition>{
    ctx.allocate(path.length+4);return restrictionEntry(ctx,Object.freeze({kind,path,value:owner.embed(ctx,value)}));
  }
  for (const source of sources) {
    ctx.tick(); owner.embed(ctx, source.value);
    if (source.nonzero) {
      demand(!source.value.owner.isZero(ctx, source.value), 'division-by-zero', 'zero recursive construction argument');
      roots.push(entry('logarithm-argument', source.path, source.value));
    }
    for(const value of subtrees.has(source.value)?[]:differentialCoefficientOrder(ctx,source.value.owner,source.value)){
      ctx.tick();if(subtrees.has(value))continue;
      if(value.kind==='scalar'){ctx.allocate(2);subtrees.set(value,emptyRestrictions(ctx));continue;}
      const field=value.owner.fractions!,ring=field.ring,denominator=value.owner.fraction(ctx,field.make(ctx,value.value.denominator,ring.one(ctx)));
      const parts=[entry('denominator','',denominator)];
      for(const side of ['numerator','denominator'] as const)for(let i=0;i<value.value[side].coefficients.length;i++){
        const child=subtrees.get(value.value[side].coefficients[i])!;ctx.allocate(1);parts.push(prefixRestrictions(ctx,`.${side}.${i}`,child));
      }
      ctx.allocate(2);subtrees.set(value,concatenateRestrictions(ctx,parts));
    }
    roots.push(prefixRestrictions(ctx,source.path,subtrees.get(source.value)!));
  }
  return restrictionSequence(ctx,concatenateRestrictions(ctx,roots));
}
export function verifyRecursiveConditions(ctx: ExecutionContext, owner: DifferentialField, sources: readonly RecursiveConditionSource[], actual: RecursiveConditions): void {
  if(!ctx.operationToken){ctx.operation(()=>verifyRecursiveConditions(ctx,owner,sources,actual));return;}
  const expected = recursiveConditions(ctx, owner, sources);
  verifyOrderedRestrictions(ctx,expected,actual,(a,b)=>demand(a.kind===b.kind&&a.path===b.path&&owner.equal(ctx,a.value,b.value),
    'verification-failed','recursive retained restriction'),true);
}
