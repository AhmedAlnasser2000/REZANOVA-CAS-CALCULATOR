// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Owned recursive modular quotients. Reduction can introduce zero divisors;
 * neither a source number field nor an invertible element makes this a field. */
import {demand,type ExecutionContext} from './execution';
import {ModularCoefficientPolynomialRing,type ModularCoefficientPolynomial,type ModularCoefficientRing} from './modular-coefficient-polynomial';
import {OwnedValidation} from './owned-validation';
import {modularExtensionArithmetic,modularRequest,registerModularArithmetic,runModularArithmetic} from './modular-arithmetic-frames';
export interface NestedResidue<E>{readonly owner:NestedModularRing<E>;readonly representative:ModularCoefficientPolynomial<E>}
const owners=new WeakSet<object>();
type Erased=NestedModularRing<unknown>;
export class NestedModularRing<E> implements ModularCoefficientRing<NestedResidue<E>>{
  readonly capability='ring' as const;
  readonly characteristic:bigint;
  readonly polynomials:ModularCoefficientPolynomialRing<E>;
  readonly modulus:ModularCoefficientPolynomial<E>;
  #values=new WeakSet<object>();#validation=new OwnedValidation();
  #units=new WeakMap<object,Map<'zero'|'one',NestedResidue<E>>>();
  constructor(ctx:ExecutionContext,polynomials:ModularCoefficientPolynomialRing<E>,modulus:ModularCoefficientPolynomial<E>){
    polynomials.assert(ctx,modulus);
    demand(modulus.coefficients.length>1&&polynomials.coefficients.equal(ctx,modulus.coefficients.at(-1)!,polynomials.coefficients.one(ctx)),
      'invalid-input','monic nested modular relation');
    ctx.allocate(8);this.characteristic=polynomials.coefficients.characteristic;this.polynomials=polynomials;this.modulus=modulus;owners.add(this);
    // A generator callback has its own `this`; bind this registered owner.
    // eslint-disable-next-line @typescript-eslint/no-this-alias
    const field=this;
    registerModularArithmetic(this,function*(c,request){
      const unit=request.kind==='zero'||request.kind==='one'?request.kind:null,token=c.operationToken!;
      let units=field.#units.get(token);
      const old=unit?units?.get(unit):undefined;if(old){field.assert(c,old);return old;}
      const result=yield* modularExtensionArithmetic(c,polynomials as ModularCoefficientPolynomialRing<unknown>,modulus as ModularCoefficientPolynomial<unknown>,request,
        value=>{field.assert(c,value as NestedResidue<E>);return (value as NestedResidue<E>).representative as ModularCoefficientPolynomial<unknown>;},
        value=>field.#bind(c,value as ModularCoefficientPolynomial<E>));
      if(unit){
        if(!units){c.allocate(3);units=new Map();field.#units.set(token,units);c.onOperationEnd(()=>field.#units.delete(token));}
        c.allocate(1);units.set(unit,result as NestedResidue<E>);
      }
      // Constant inverses are the checked parent identity under the canonical
      // embedding. Only a genuine quotient inverse needs the additional native
      // product check (the original constant branch used the same rule).
      if(request.kind==='inverse'&&result!==null&&(request.a as NestedResidue<E>).representative.coefficients.length>1){
        const product=yield modularRequest(field,'multiply',request.a as NestedResidue<E>,result as NestedResidue<E>);
        const one=yield modularRequest(field,'one');
        demand(field.equal(c,product as NestedResidue<E>,one as NestedResidue<E>),'verification-failed','nested modular inverse identity');
      }
      return result;
    });Object.freeze(this);
  }
  assert(ctx:ExecutionContext,value:NestedResidue<E>):void{
    if(!ctx.operationToken)return ctx.operation(()=>this.assert(ctx,value));
    type Frame={owner:Erased;value:NestedResidue<unknown>;done:boolean};
    ctx.allocate(3);const pending:Frame[]=[{owner:this as Erased,value:value as NestedResidue<unknown>,done:false}];
    while(pending.length){
      ctx.tick();const frame=pending.pop()!,{owner,value}=frame;
      demand(value!==null&&typeof value==='object'&&owner.#values.has(value),'domain-mismatch','owned nested modular residue');
      if(owner.#validation.known(ctx,value))continue;
      if(frame.done){owner.#validation.remember(ctx,value);continue;}
      owner.polynomials.assertStructure(ctx,value.representative);
      demand(value.representative.coefficients.length<owner.modulus.coefficients.length,'domain-mismatch','reduced modular residue');
      ctx.allocate(3);pending.push({...frame,done:true});const parent=owner.polynomials.coefficients;
      for(const coefficient of value.representative.coefficients){
        ctx.tick();if(owners.has(parent)){ctx.allocate(3);pending.push({owner:parent as Erased,value:coefficient as NestedResidue<unknown>,done:false});}
        else parent.assert(ctx,coefficient);
      }
    }
  }
  #bind(ctx:ExecutionContext,p:ModularCoefficientPolynomial<E>):NestedResidue<E>{
    this.polynomials.assert(ctx,p);demand(p.coefficients.length<this.modulus.coefficients.length,'verification-failed','reduced modular quotient result');
    ctx.allocate(2);const value=Object.freeze({owner:this,representative:p});this.#values.add(value);return value;
  }
  make(ctx:ExecutionContext,p:ModularCoefficientPolynomial<E>):NestedResidue<E>{
    this.polynomials.assert(ctx,p);return runModularArithmetic(ctx,{field:this as ModularCoefficientRing<unknown>,kind:'make',a:p});
  }
  zero(ctx:ExecutionContext):NestedResidue<E>{return runModularArithmetic(ctx,modularRequest(this,'zero'));}
  one(ctx:ExecutionContext):NestedResidue<E>{return runModularArithmetic(ctx,modularRequest(this,'one'));}
  isZero(ctx:ExecutionContext,value:NestedResidue<E>):boolean{this.assert(ctx,value);return value.representative.coefficients.length===0;}
  equal(ctx:ExecutionContext,a:NestedResidue<E>,b:NestedResidue<E>):boolean{
    if(!ctx.operationToken)return ctx.operation(()=>this.equal(ctx,a,b));
    this.assert(ctx,a);this.assert(ctx,b);ctx.allocate(3);
    const pending:{owner:Erased;a:NestedResidue<unknown>;b:NestedResidue<unknown>}[]=[{owner:this as Erased,a:a as NestedResidue<unknown>,b:b as NestedResidue<unknown>}];
    const seen=new WeakMap<object,WeakSet<object>>();
    while(pending.length){
      ctx.tick();const {owner,a,b}=pending.pop()!;if(a===b)continue;
      let matches=seen.get(a);if(matches?.has(b))continue;
      if(!matches){ctx.allocate(2);matches=new WeakSet();seen.set(a,matches);}ctx.allocate(1);matches.add(b);
      const ac=a.representative.coefficients,bc=b.representative.coefficients;if(ac.length!==bc.length)return false;
      const parent=owner.polynomials.coefficients;
      for(let i=0;i<ac.length;i++){
        if(owners.has(parent)){ctx.allocate(3);pending.push({owner:parent as Erased,a:ac[i] as NestedResidue<unknown>,b:bc[i] as NestedResidue<unknown>});}
        else if(!parent.equal(ctx,ac[i],bc[i]))return false;
      }
    }return true;
  }
  add(ctx:ExecutionContext,a:NestedResidue<E>,b:NestedResidue<E>):NestedResidue<E>{return runModularArithmetic(ctx,modularRequest(this,'add',a,b));}
  negate(ctx:ExecutionContext,a:NestedResidue<E>):NestedResidue<E>{return runModularArithmetic(ctx,modularRequest(this,'negate',a));}
  multiply(ctx:ExecutionContext,a:NestedResidue<E>,b:NestedResidue<E>):NestedResidue<E>{return runModularArithmetic(ctx,modularRequest(this,'multiply',a,b));}
  inverse(ctx:ExecutionContext,a:NestedResidue<E>):NestedResidue<E>|null{return runModularArithmetic(ctx,modularRequest(this,'inverse',a));}
}
