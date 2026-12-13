// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Exact request indexing for repeated complete subsidiary problems. These
 * keys are private operation-local control, never serialized proof authority. */
import {demand,type ExecutionContext} from './execution';
import type {DifferentialElement as E,DifferentialBounds,DifferentialField} from './differential-field';
import type {CertifiedTowerView} from './recursive-certified-tower';
import {differentialProofBounds} from './differential-proof-bounds';
import {differentialCoefficientOrder} from './differential-coefficient-order';
import {immutableExactEvidenceWithin} from './owned-validation';
interface ValueKey {readonly id:number;readonly token:object}
interface Scope{
  next:number;readonly values:WeakMap<object,ValueKey>;readonly owners:WeakMap<object,Map<string,{value:E;key:ValueKey}>>;
  readonly requests:WeakMap<object,Map<object,Map<string,object>>>;
}
const scopes=new WeakMap<object,Scope>();
function scopeWithin(ctx:ExecutionContext):Scope{
  const token=ctx.operationToken;demand(token!==undefined,'invalid-input','subsidiary request indexing requires enclosing operation');
  let scope=scopes.get(token);if(!scope){ctx.allocate(8);scope={next:0,values:new WeakMap(),owners:new WeakMap(),requests:new WeakMap()};
    scopes.set(token,scope);ctx.onOperationEnd(()=>scopes.delete(token));}return scope;
}
function valueKey(ctx:ExecutionContext,scope:Scope,owner:DifferentialField,input:E):ValueKey{
  owner.assert(ctx,input);const old=scope.values.get(input);if(old){ctx.tick();return old;}
  for(const value of differentialCoefficientOrder(ctx,owner,input)){
    if(scope.values.has(value))continue;let signature:string;
    if(value.kind==='scalar'){
      const n=ctx.integer(value.value.numerator),d=ctx.integer(value.value.denominator),size=BigInt(n)+BigInt(d)+4n;
      if(size>BigInt(Number.MAX_SAFE_INTEGER)||size>BigInt(ctx.limits.allocation))ctx.exhaust('subsidiary integer-key allocation');ctx.allocate(Number(size));
      signature=`${value.value.numerator}/${value.value.denominator}`;
    }else{
      const n=value.value.numerator.coefficients,d=value.value.denominator.coefficients;ctx.allocate((n.length+d.length)*20+20);
      signature=JSON.stringify([n.map(c=>scope.values.get(c)!.id),d.map(c=>scope.values.get(c)!.id)]);
    }
    ctx.allocate(signature.length+1);let entries=scope.owners.get(value.owner);
    if(!entries){ctx.allocate(3);entries=new Map();scope.owners.set(value.owner,entries);}
    const previous=entries.get(signature);let key:ValueKey;
    if(previous){demand(value.owner.equal(ctx,value,previous.value),'verification-failed','exact subsidiary value-key reconstruction');key=previous.key;}
    else{
      demand(Number.isSafeInteger(scope.next),'invalid-input','subsidiary value index');ctx.allocate(signature.length+6);
      key=Object.freeze({id:scope.next++,token:Object.freeze({})});entries.set(signature,{value,key});
    }
    ctx.allocate(2);scope.values.set(value,key);
  }return scope.values.get(input)!;
}
export function recursiveProcedureKey(ctx:ExecutionContext,view:CertifiedTowerView,values:readonly E[],bounds:DifferentialBounds):object{
  const scope=scopeWithin(ctx),bound=differentialProofBounds(ctx,bounds);ctx.allocate(values.length*20+3);
  const ids=values.map(v=>valueKey(ctx,scope,view.owner,v).id),signature=JSON.stringify(ids);ctx.allocate(signature.length+1);
  let requests=scope.requests.get(view);if(!requests){ctx.allocate(3);requests=new Map();scope.requests.set(view,requests);}
  let table=requests.get(bound);if(!table){ctx.allocate(3);table=new Map();requests.set(bound,table);}
  let key=table.get(signature);if(!key){ctx.allocate(signature.length+3);key=Object.freeze({});table.set(signature,key);}return key;
}
/** Callers keep separate instances for each complete mathematical procedure.
 * Failed or partial results never call retain. No operation can reuse another
 * operation's result, and retained storage is cumulatively charged. */
export class RecursiveProcedureResults<T>{
  #scopes=new WeakMap<object,WeakMap<object,T>>();
  get(ctx:ExecutionContext,key:object):T|undefined{ctx.tick();return ctx.operationToken?this.#scopes.get(ctx.operationToken)?.get(key):undefined;}
  retain(ctx:ExecutionContext,key:object,result:T):void{
    const token=ctx.operationToken;demand(token!==undefined&&Object.isFrozen(result),'invalid-input','immutable complete subsidiary result');
    let scope=this.#scopes.get(token);if(!scope){ctx.allocate(3);scope=new WeakMap();this.#scopes.set(token,scope);ctx.onOperationEnd(()=>this.#scopes.delete(token));}
    ctx.allocate(3);scope.set(key,result);
  }
}
/** Only explicit complete verifier continuations register entries here. The
 * same immutable-retention criterion used by recursive decision outputs checks
 * containers; native classes are already checked by that complete verifier. */
export class RecursiveProcedureVerified{
  #scopes=new WeakMap<object,{proofs:WeakMap<object,WeakSet<object>>;immutable:WeakSet<object>}>();
  contains(ctx:ExecutionContext,key:object,proof:object):boolean{
    ctx.tick();return !!ctx.operationToken&&!!this.#scopes.get(ctx.operationToken)?.proofs.get(key)?.has(proof);
  }
  retain(ctx:ExecutionContext,key:object,proof:object):void{
    const token=ctx.operationToken;demand(token!==undefined,'invalid-input','verification reuse requires enclosing operation');
    let scope=this.#scopes.get(token);if(!scope){ctx.allocate(5);scope={proofs:new WeakMap(),immutable:new WeakSet()};
      this.#scopes.set(token,scope);ctx.onOperationEnd(()=>this.#scopes.delete(token));}
    if(!immutableExactEvidenceWithin(ctx,proof,scope.immutable))return;
    let proofs=scope.proofs.get(key);if(!proofs){ctx.allocate(3);proofs=new WeakSet();scope.proofs.set(key,proofs);}ctx.allocate(1);proofs.add(proof);
  }
}
