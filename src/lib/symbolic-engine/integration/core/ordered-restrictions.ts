// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Ordered provenance only. Shared relative paths avoid expanding inherited
 * coefficient occurrences; these nodes never grant mathematical authority. */
import {demand,type ExecutionContext} from './execution';
import {runRecursiveExecution,resumeRecursive,type RecursiveExecution} from './recursive-execution';

export interface RestrictionPath {readonly path:string}
export type RestrictionNode<C extends RestrictionPath> = Readonly<
  | {kind:'empty'}
  | {kind:'entry';entry:C}
  | {kind:'concat';parts:readonly RestrictionNode<C>[]}
  | {kind:'prefix';prefix:string;child:RestrictionNode<C>}
>;
export interface RestrictionSequence<C extends RestrictionPath> {
  readonly tag:'ordered-evaluation-restrictions';readonly version:1;readonly root:RestrictionNode<C>;
}
export type OrderedRestrictions<C extends RestrictionPath> = readonly C[]|RestrictionSequence<C>;
export function emptyRestrictions<C extends RestrictionPath>(ctx:ExecutionContext):RestrictionNode<C>{
  ctx.allocate(2);return Object.freeze({kind:'empty'});
}
export function restrictionEntry<C extends RestrictionPath>(ctx:ExecutionContext,entry:C):RestrictionNode<C>{
  ctx.allocate(3);return Object.freeze({kind:'entry',entry});
}
export function concatenateRestrictions<C extends RestrictionPath>(ctx:ExecutionContext,parts:readonly RestrictionNode<C>[]):RestrictionNode<C>{
  ctx.allocate(parts.length+3);const retained:RestrictionNode<C>[]=[];
  for(const part of parts){ctx.tick();if(part.kind!=='empty')retained.push(part);}
  return retained.length===0?emptyRestrictions(ctx):retained.length===1?retained[0]:Object.freeze({kind:'concat',parts:Object.freeze(retained)});
}
export function prefixRestrictions<C extends RestrictionPath>(ctx:ExecutionContext,prefix:string,child:RestrictionNode<C>):RestrictionNode<C>{
  ctx.allocate(prefix.length+4);return prefix===''||child.kind==='empty'?child:Object.freeze({kind:'prefix',prefix,child});
}
export function restrictionSequence<C extends RestrictionPath>(ctx:ExecutionContext,root:RestrictionNode<C>):RestrictionSequence<C>{
  ctx.allocate(4);return Object.freeze({tag:'ordered-evaluation-restrictions',version:1,root});
}
function record(ctx:ExecutionContext,value:unknown,keys:readonly string[]):Record<string,unknown>{
  ctx.allocate(keys.length);demand(value!==null&&typeof value==='object'&&!Array.isArray(value)
    &&(Object.getPrototypeOf(value)===Object.prototype||Object.getPrototypeOf(value)===null),'verification-failed','restriction record');
  demand(Reflect.ownKeys(value).length===keys.length,'verification-failed','restriction record coverage');
  for(const key of keys){ctx.tick();const d=Object.getOwnPropertyDescriptor(value,key);
    demand(d!==undefined&&'value' in d&&d.enumerable===true,'verification-failed','restriction record accessor/coverage');}
  return value as Record<string,unknown>;
}
function nodeKind(ctx:ExecutionContext,value:RestrictionNode<RestrictionPath>):RestrictionNode<RestrictionPath>['kind']{
  demand(value!==null&&typeof value==='object','verification-failed','restriction node');
  const descriptor=Object.getOwnPropertyDescriptor(value,'kind');
  demand(descriptor!==undefined&&'value' in descriptor,'verification-failed','restriction kind accessor');
  const kind=descriptor.value;
  if(kind==='empty')record(ctx,value,['kind']);
  else if(kind==='entry')record(ctx,value,['kind','entry']);
  else if(kind==='prefix'){
    const raw=record(ctx,value,['kind','prefix','child']);demand(typeof raw.prefix==='string','verification-failed','restriction prefix');
  }else{
    demand(kind==='concat','verification-failed','restriction kind');const raw=record(ctx,value,['kind','parts']);
    demand(Array.isArray(raw.parts),'verification-failed','restriction parts');ctx.allocate(raw.parts.length);
    demand(Reflect.ownKeys(raw.parts).length===raw.parts.length+1,'verification-failed','restriction part coverage');
    for(let i=0;i<raw.parts.length;i++){ctx.tick();const d=Object.getOwnPropertyDescriptor(raw.parts,i);
      demand(d!==undefined&&'value' in d&&d.enumerable===true,'verification-failed','restriction part accessor');}
  }
  return kind;
}
export function restrictionRoot<C extends RestrictionPath>(ctx:ExecutionContext,value:OrderedRestrictions<C>):RestrictionNode<C>{
  if(Array.isArray(value)){
    ctx.allocate(value.length);const entries:RestrictionNode<C>[]=[];
    demand(Reflect.ownKeys(value).length===value.length+1,'verification-failed','legacy restriction array keys');
    for(let i=0;i<value.length;i++){ctx.tick();const d=Object.getOwnPropertyDescriptor(value,i);
      demand(d!==undefined&&'value' in d,'verification-failed','legacy restriction array coverage');entries.push(restrictionEntry(ctx,d.value));}
    return concatenateRestrictions(ctx,entries);
  }
  const raw=record(ctx,value,['tag','version','root']);
  demand(raw.tag==='ordered-evaluation-restrictions'&&raw.version===1,'verification-failed','restriction sequence tag/version');
  return raw.root as RestrictionNode<C>;
}
/** Explicit streaming expansion. Consumers pay for every requested occurrence. */
export function* restrictionEntries<C extends RestrictionPath>(ctx:ExecutionContext,value:OrderedRestrictions<C>):Generator<C>{
  const root=restrictionRoot(ctx,value);ctx.allocate(3);const pending=[{node:root,prefix:'',leave:false}],active=new Set<object>();
  while(pending.length){
    ctx.tick();const {node,prefix,leave}=pending.pop()!;
    if(leave){active.delete(node);continue;}
    nodeKind(ctx,node);demand(!active.has(node),'verification-failed','cyclic restriction sequence');
    if(node.kind==='entry'){
      demand(node.entry!==null&&typeof node.entry==='object','verification-failed','restriction entry');
      const descriptor=Object.getOwnPropertyDescriptor(node.entry,'path');
      demand(descriptor!==undefined&&'value' in descriptor&&typeof descriptor.value==='string','verification-failed','restriction entry path accessor');
      const path=prefix+node.entry.path;ctx.allocate(path.length+3);yield Object.freeze({...node.entry,path});
    }else if(node.kind!=='empty'){
      ctx.allocate(4);active.add(node);pending.push({node,prefix,leave:true});
      if(node.kind==='prefix'){const path=prefix+node.prefix;ctx.allocate(path.length+3);pending.push({node:node.child,prefix:path,leave:false});}
      else{ctx.allocate(node.parts.length*3);for(let i=node.parts.length-1;i>=0;i--)pending.push({node:node.parts[i],prefix,leave:false});}
    }
  }
}
/** Materialization is a separate, explicitly bounded request, never a decision
 * prerequisite or a ceiling on the supported number of logical restrictions. */
export function materializeRestrictions<C extends RestrictionPath>(ctx:ExecutionContext,value:OrderedRestrictions<C>,maximumEntries:number):readonly C[]{
  demand(Number.isSafeInteger(maximumEntries)&&maximumEntries>=0,'invalid-input','restriction expansion bound');const out:C[]=[];
  for(const entry of restrictionEntries(ctx,value)){
    if(out.length>=maximumEntries||out.length===0xffff_ffff)ctx.exhaust('restriction expansion');ctx.allocate(1);out.push(entry);
  }
  return Object.freeze(out);
}
export function someRestriction<C extends RestrictionPath>(ctx:ExecutionContext,value:OrderedRestrictions<C>,predicate:(entry:C)=>boolean):boolean{
  for(const entry of restrictionEntries(ctx,value))if(predicate(entry))return true;return false;
}
/** A caller supplies its exact finite path state. No callback or state is saved
 * in evidence; the result consists only of ordinary checked sequence nodes. */
export function mapRestrictions<A extends RestrictionPath,B extends RestrictionPath,S>(ctx:ExecutionContext,value:OrderedRestrictions<A>,initial:S,
  key:(state:S)=>string,advance:(state:S,prefix:string)=>S,map:(entry:A,state:S)=>B):RestrictionSequence<B>{
  const completed=new Map<object,Map<string,RestrictionNode<B>>>(),active=new Set<object>();ctx.allocate(4);
  function* visit(node:RestrictionNode<A>,state:S):RecursiveExecution<RestrictionNode<B>>{
    ctx.tick();const identity=key(state);ctx.allocate(identity.length);const known=completed.get(node)?.get(identity);if(known)return known;
    nodeKind(ctx,node);demand(!active.has(node),'verification-failed','cyclic restriction mapping');ctx.allocate(1);active.add(node);
    let result:RestrictionNode<B>;
    if(node.kind==='empty')result=emptyRestrictions(ctx);
    else if(node.kind==='entry')result=restrictionEntry(ctx,map(node.entry,state));
    else if(node.kind==='prefix'){
      const child=yield* resumeRecursive(visit(node.child,advance(state,node.prefix)));result=prefixRestrictions(ctx,node.prefix,child);
    }else{
      ctx.allocate(node.parts.length);const parts:RestrictionNode<B>[]=[];
      for(const part of node.parts)parts.push(yield* resumeRecursive(visit(part,state)));result=concatenateRestrictions(ctx,parts);
    }
    let cache=completed.get(node);if(!cache){ctx.allocate(2);cache=new Map();completed.set(node,cache);}ctx.allocate(2);cache.set(identity,result);active.delete(node);return result;
  }
  return restrictionSequence(ctx,runRecursiveExecution(ctx,visit(restrictionRoot(ctx,value),initial)));
}
/** Exact canonical structural comparison is linear in visited node pairs. The
 * legacy branch compares the original ordered entries through streaming. */
export function verifyOrderedRestrictions<C extends RestrictionPath>(ctx:ExecutionContext,expected:OrderedRestrictions<C>,actual:OrderedRestrictions<C>,check:(a:C,b:C)=>void,checkedExpectedIdentity=false):void{
  if(Array.isArray(expected)||Array.isArray(actual)){
    const a=restrictionEntries(ctx,expected),b=restrictionEntries(ctx,actual);
    for(;;){ctx.tick();const left=a.next(),right=b.next();demand(left.done===right.done,'verification-failed','restriction provenance coverage');
      if(left.done)return;check(left.value,right.value!);}
  }
  ctx.allocate(4);const pending:[RestrictionNode<C>,RestrictionNode<C>][]=[[restrictionRoot(ctx,expected),restrictionRoot(ctx,actual)]];
  const seen=new Map<object,Set<object>>();
  while(pending.length){
    ctx.tick();const [a,b]=pending.pop()!;if(seen.get(a)?.has(b))continue;
    // Opt-in only after the caller independently constructs and checks its
    // expected immutable tree. Identity then proves complete path/entry equality.
    if(checkedExpectedIdentity&&a===b){demand(Object.isFrozen(a),'verification-failed','mutable expected restriction identity');continue;}
    demand(nodeKind(ctx,a)===nodeKind(ctx,b),'verification-failed','restriction sequence structure/order');
    let pairs=seen.get(a);if(!pairs){ctx.allocate(2);pairs=new Set();seen.set(a,pairs);}ctx.allocate(1);pairs.add(b);
    if(a.kind==='entry'){demand(b.kind==='entry','verification-failed','restriction entry coverage');check(a.entry,b.entry);}
    else if(a.kind==='prefix'){
      demand(b.kind==='prefix'&&a.prefix===b.prefix,'verification-failed','restriction relative path');ctx.allocate(2);pending.push([a.child,b.child]);
    }else if(a.kind==='concat'){
      demand(b.kind==='concat'&&a.parts.length===b.parts.length,'verification-failed','restriction concatenation coverage');
      ctx.allocate(a.parts.length*2);for(let i=a.parts.length-1;i>=0;i--)pending.push([a.parts[i],b.parts[i]]);
    }
  }
}
