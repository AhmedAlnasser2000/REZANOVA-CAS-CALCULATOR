// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Exact finite text state for the existing full-path classification rules. */
import {demand,type ExecutionContext} from './execution';
import type {DifferentialField} from './differential-field';
import type {RecursiveCondition} from './recursive-conditions';
import type {FirstLevelCondition} from './first-level-rational-conditions';
import {mapRestrictions,type OrderedRestrictions,type RestrictionSequence} from './ordered-restrictions';
interface State {readonly head:string;readonly tail:string;readonly norm:boolean;readonly coefficient:boolean}
const construction='construction.',patterns=['.norm','.numerator.','.denominator.'],tailSize=Math.max(...patterns.map(p=>p.length))-1;
const initial:State=Object.freeze({head:'',tail:'',norm:false,coefficient:false});
function advance(ctx:ExecutionContext,state:State,text:string):State{
  ctx.allocate(state.tail.length+text.length+construction.length+tailSize+5);ctx.tick(text.length+1);
  const joined=state.tail+text;
  return Object.freeze({head:(state.head+text).slice(0,construction.length),tail:joined.slice(-tailSize),
    norm:state.norm||joined.includes(patterns[0]),coefficient:state.coefficient||joined.includes(patterns[1])||joined.includes(patterns[2])});
}
function key(state:State):string{return JSON.stringify([state.head,state.tail,state.norm,state.coefficient]);}
export function classifyRestrictions(ctx:ExecutionContext,owner:DifferentialField,entries:OrderedRestrictions<RecursiveCondition|FirstLevelCondition>,
  mode:'native'|'subsidiary'):RestrictionSequence<FirstLevelCondition>{
  return mapRestrictions(ctx,entries,initial,key,(state,text)=>advance(ctx,state,text),(entry,state)=>{
    const end=advance(ctx,state,entry.path);let category:FirstLevelCondition['category'];
    if('category' in entry)category=entry.category;
    else if(end.head===construction)category='construction';
    else if(mode==='subsidiary')category='coefficient-denominator';
    else if(end.norm&&entry.kind==='logarithm-argument')category='log-norm';
    else category=end.coefficient?'coefficient-denominator':'outer-denominator';
    const value=owner.embed(ctx,entry.value);demand(!owner.isZero(ctx,value),'verification-failed','zero evaluation restriction');
    ctx.allocate(4);return Object.freeze({category,path:entry.path,value});
  });
}
/** Parent categories have already been fixed before their paths are prefixed.
 * Embedding cannot reclassify them, so one constant mapping state suffices. */
export function embedClassifiedRestrictions(ctx:ExecutionContext,owner:DifferentialField,entries:OrderedRestrictions<FirstLevelCondition>):RestrictionSequence<FirstLevelCondition>{
  return mapRestrictions(ctx,entries,0,()=>'',state=>state,entry=>{
    const value=owner.embed(ctx,entry.value);demand(!owner.isZero(ctx,value),'verification-failed','zero evaluation restriction');
    ctx.allocate(4);return Object.freeze({category:entry.category,path:entry.path,value});
  });
}
