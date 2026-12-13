// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Control for modular quotient rings, including nonunits. These objects never
 * claim field authority and are separate from characteristic-zero arithmetic. */
import {demand,type ExecutionContext} from './execution';
import type {ModularCoefficientRing,ModularCoefficientPolynomial,ModularCoefficientPolynomialRing} from './modular-coefficient-polynomial';
export interface ModularArithmeticRequest {
  readonly field:ModularCoefficientRing<unknown>;readonly kind:'zero'|'one'|'add'|'negate'|'multiply'|'inverse'|'make';readonly a?:unknown;readonly b?:unknown;
}
export type ModularArithmeticFrames<T>=Generator<ModularArithmeticRequest,T,unknown>;
type Handler=(ctx:ExecutionContext,request:ModularArithmeticRequest)=>ModularArithmeticFrames<unknown>;
const handlers=new WeakMap<object,Handler>();
export function registerModularArithmetic(field:object,handler:Handler):void{
  demand(!handlers.has(field),'domain-mismatch','duplicate modular arithmetic handler');handlers.set(field,handler);
}
export function modularRequest<E>(field:ModularCoefficientRing<E>,kind:ModularArithmeticRequest['kind'],a?:E,b?:E):ModularArithmeticRequest{
  return {field:field as ModularCoefficientRing<unknown>,kind,a,b};
}
export function runModularArithmetic<T>(ctx:ExecutionContext,request:ModularArithmeticRequest):T{
  if(!ctx.operationToken)return ctx.operation(()=>runModularArithmetic(ctx,request));
  ctx.allocate(2);const frames:ModularArithmeticFrames<unknown>[]=[];
  const enter=(task:ModularArithmeticRequest):unknown=>{
    ctx.tick();const handler=handlers.get(task.field);if(handler){ctx.allocate(6);frames.push(handler(ctx,task));return undefined;}
    const {field,kind,a,b}=task;demand(kind!=='make','domain-mismatch','unregistered modular quotient');
    return kind==='zero'?field.zero(ctx):kind==='one'?field.one(ctx):kind==='add'?field.add(ctx,a,b):kind==='negate'?field.negate(ctx,a)
      :kind==='multiply'?field.multiply(ctx,a,b):field.inverse(ctx,a);
  };
  let result=enter(request);while(frames.length){ctx.tick();const next=frames[frames.length-1].next(result);
    if(next.done){frames.pop();result=next.value;}else result=enter(next.value);}
  return result as T;
}
type P=ModularCoefficientPolynomial<unknown>;
type R=ModularCoefficientPolynomialRing<unknown>;
type Frames<T>=ModularArithmeticFrames<T>;
function* add(ctx:ExecutionContext,r:R,a:P,b:P):Frames<P>{
  const size=Math.max(a.coefficients.length,b.coefficients.length);ctx.allocate(size);const zero=yield modularRequest(r.coefficients,'zero'),cs:unknown[]=[];
  for(let i=0;i<size;i++)cs.push(yield modularRequest(r.coefficients,'add',a.coefficients[i]??zero,b.coefficients[i]??zero));return r.make(ctx,cs);
}
function* scale(ctx:ExecutionContext,r:R,a:P,c:unknown):Frames<P>{
  ctx.allocate(a.coefficients.length);const cs:unknown[]=[];for(const v of a.coefficients)cs.push(yield modularRequest(r.coefficients,'multiply',v,c));return r.make(ctx,cs);
}
function* subtract(ctx:ExecutionContext,r:R,a:P,b:P):Frames<P>{
  const one=yield modularRequest(r.coefficients,'one'),negative=yield modularRequest(r.coefficients,'negate',one);
  return yield* add(ctx,r,a,yield* scale(ctx,r,b,negative));
}
function* multiply(ctx:ExecutionContext,r:R,a:P,b:P):Frames<P>{
  if(!a.coefficients.length||!b.coefficients.length)return r.make(ctx,[]);
  const size=a.coefficients.length+b.coefficients.length-1;ctx.degree(size-1);ctx.allocate(size);
  const cs=Array<unknown>(size).fill(yield modularRequest(r.coefficients,'zero'));
  for(let i=0;i<a.coefficients.length;i++)for(let j=0;j<b.coefficients.length;j++){
    const product=yield modularRequest(r.coefficients,'multiply',a.coefficients[i],b.coefficients[j]);cs[i+j]=yield modularRequest(r.coefficients,'add',cs[i+j],product);
  }return r.make(ctx,cs);
}
function* divide(ctx:ExecutionContext,r:R,a:P,b:P):Frames<{quotient:P;remainder:P}|null>{
  demand(b.coefficients.length>0,'division-by-zero','modular coefficient polynomial');
  const inverse=yield modularRequest(r.coefficients,'inverse',b.coefficients.at(-1));if(inverse===null)return null;
  const size=Math.max(0,a.coefficients.length-b.coefficients.length+1);ctx.allocate(size+a.coefficients.length+2);
  const quotient=Array<unknown>(size).fill(yield modularRequest(r.coefficients,'zero')),rest=[...a.coefficients];
  while(rest.length>=b.coefficients.length){
    ctx.tick();const offset=rest.length-b.coefficients.length,value=yield modularRequest(r.coefficients,'multiply',rest.at(-1),inverse);quotient[offset]=value;
    for(let i=0;i<b.coefficients.length;i++){
      const product=yield modularRequest(r.coefficients,'multiply',value,b.coefficients[i]),negative=yield modularRequest(r.coefficients,'negate',product);
      rest[offset+i]=yield modularRequest(r.coefficients,'add',rest[offset+i],negative);
    }
    while(rest.length&&r.coefficients.isZero(ctx,rest.at(-1))){ctx.tick();rest.pop();}
  }
  return {quotient:r.make(ctx,quotient),remainder:r.make(ctx,rest)};
}
function* multiplyMod(ctx:ExecutionContext,r:R,a:P,b:P,modulus:P):Frames<P>{
  // A constant product needs no polynomial division. In a linear owner chain
  // this is parent descent, rather than repeatedly inverting monic units.
  if(a.coefficients.length<=1&&b.coefficients.length<=1){
    if(!a.coefficients.length||!b.coefficients.length)return r.make(ctx,[]);
    return r.make(ctx,[yield modularRequest(r.coefficients,'multiply',a.coefficients[0],b.coefficients[0])]);
  }
  const reduced=yield* divide(ctx,r,a,modulus);demand(reduced!==null,'verification-failed','monic modular reduction');let out=r.make(ctx,[]);
  for(let i=b.coefficients.length-1;i>=0;i--){
    ctx.tick();ctx.allocate(out.coefficients.length+1);const zero=yield modularRequest(r.coefficients,'zero');
    const shifted=yield* divide(ctx,r,r.make(ctx,[zero,...out.coefficients]),modulus);demand(shifted!==null,'verification-failed','monic modular shift');
    out=yield* add(ctx,r,shifted.remainder,yield* scale(ctx,r,reduced.remainder,b.coefficients[i]));
  }return out;
}
/** General quotient inverse: nonconstant gcd or a nonunit pivot returns null.
 * Polynomial degree decreases exactly as in the existing Euclidean mechanics. */
export function* modularExtensionArithmetic(ctx:ExecutionContext,r:R,modulus:P,request:ModularArithmeticRequest,
  read:(value:unknown)=>P,bind:(value:P)=>unknown):Frames<unknown>{
  let result:P;
  if(request.kind==='zero')return bind(r.make(ctx,[]));
  if(request.kind==='one')return bind(r.make(ctx,[yield modularRequest(r.coefficients,'one')]));
  if(request.kind==='make'){result=request.a as P;r.assert(ctx,result);}
  else{
    const a=read(request.a);
    if(request.kind==='inverse'){
      if(!a.coefficients.length)return null;
      if(a.coefficients.length===1){
        const inverse=yield modularRequest(r.coefficients,'inverse',a.coefficients[0]);return inverse===null?null:bind(r.make(ctx,[inverse]));
      }
      const one=yield modularRequest(r.coefficients,'one');let previous=a,current=modulus,s=r.make(ctx,[one]),ns=r.make(ctx,[]),t=ns,nt=s;
      while(current.coefficients.length){
        const division=yield* divide(ctx,r,previous,current);if(division===null)return null;
        const ss=yield* subtract(ctx,r,s,yield* multiply(ctx,r,division.quotient,ns)),tt=yield* subtract(ctx,r,t,yield* multiply(ctx,r,division.quotient,nt));
        previous=current;current=division.remainder;s=ns;ns=ss;t=nt;nt=tt;
      }
      if(previous.coefficients.length!==1)return null;
      const inverse=yield modularRequest(r.coefficients,'inverse',previous.coefficients[0]);if(inverse===null)return null;
      previous=yield* scale(ctx,r,previous,inverse);s=yield* scale(ctx,r,s,inverse);t=yield* scale(ctx,r,t,inverse);
      demand(r.coefficients.equal(ctx,previous.coefficients[0],one),'verification-failed','modular quotient monic gcd');
      // Complete independent coefficient identity, without constructing a high
      // degree polynomial solely for verification.
      const size=Math.max(previous.coefficients.length,s.coefficients.length+a.coefficients.length-1,t.coefficients.length+modulus.coefficients.length-1);
      demand(Number.isSafeInteger(size),'invalid-input','modular inverse identity dimensions');
      for(let k=0;k<size;k++){
        let value=yield modularRequest(r.coefficients,'zero');
        for(const [left,right] of [[s,a],[t,modulus]])for(let i=Math.max(0,k+1-right.coefficients.length);i<=Math.min(k,left.coefficients.length-1);i++){
          const product=yield modularRequest(r.coefficients,'multiply',left.coefficients[i],right.coefficients[k-i]);value=yield modularRequest(r.coefficients,'add',value,product);
        }
        const zero=yield modularRequest(r.coefficients,'zero');demand(r.coefficients.equal(ctx,value,previous.coefficients[k]??zero),'verification-failed','modular inverse Bezout identity');
      }
      result=s;
    }else if(request.kind==='negate'){
      ctx.allocate(a.coefficients.length);const cs:unknown[]=[];
      for(const coefficient of a.coefficients)cs.push(yield modularRequest(r.coefficients,'negate',coefficient));result=r.make(ctx,cs);
    }else result=request.kind==='add'?yield* add(ctx,r,a,read(request.b)):yield* multiplyMod(ctx,r,a,read(request.b),modulus);
  }
  if(result.coefficients.length>=modulus.coefficients.length){const division=yield* divide(ctx,r,result,modulus);demand(division!==null,'verification-failed','monic modular quotient reduction');result=division.remainder;}
  return bind(result);
}
