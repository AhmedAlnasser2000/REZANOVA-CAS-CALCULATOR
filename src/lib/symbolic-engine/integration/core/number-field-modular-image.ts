// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';
import {rationalField as Q, type ExactField} from './field';
import {isAlgebraicField, type AlgebraicElement, UnsupportedAlgebraicDomain} from './algebraic-field';
import {type Rational} from './rational';
import {FactorPrimeField} from './factorization-modular';
import {ModularCoefficientPolynomialRing, type ModularCoefficientRing} from './modular-coefficient-polynomial';
import {NumberFieldModularRing, type NumberFieldResidue} from './number-field-modular-ring';
import {runRecursiveExecution,resumeRecursive,type RecursiveExecution} from './recursive-execution';

import {NestedModularRing,type NestedResidue} from './nested-modular-ring';

/** Rational tensor coordinates use the source owner's ordered power bases.
 * This conversion never rebases or identifies independently owned fields. */
export interface NumberFieldModularDescriptor<E> {
  readonly owner: ExactField<E>;
  readonly degree: number;
  readonly dimension: number;
  readonly parent: NumberFieldModularDescriptor<unknown> | null;
  readonly relation: readonly (readonly Rational[])[];
  coordinates(ctx: ExecutionContext, value: E): readonly Rational[];
  native(ctx: ExecutionContext, coefficients: readonly Rational[]): E;
}
interface ModularDomainScope {
  readonly descriptors: WeakMap<object, NumberFieldModularDescriptor<unknown>>;
  readonly images: WeakMap<object, WeakMap<object, NumberFieldModularImage>>;
  readonly coordinates: WeakMap<object, WeakMap<object, readonly Rational[]>>;
}
const scopes = new WeakMap<object, ModularDomainScope>(), descriptors = new WeakSet<object>();
function operationDomains(ctx: ExecutionContext): ModularDomainScope | null {
  ctx.tick(); const token = ctx.operationToken; if (token === undefined) return null;
  let scope = scopes.get(token);
  if (scope === undefined) {
    ctx.allocate(6); scope = {descriptors: new WeakMap(), images: new WeakMap(), coordinates: new WeakMap()}; scopes.set(token, scope);
    ctx.onOperationEnd(() => scopes.delete(token));
  }
  return scope;
}
interface DescriptorControl {
  native(ctx:ExecutionContext,cs:readonly Rational[]):RecursiveExecution<unknown>;
  coordinates(ctx:ExecutionContext,value:unknown):RecursiveExecution<readonly Rational[]>;
}
const descriptorControls=new WeakMap<object,DescriptorControl>();
function composeDescriptor(ctx:ExecutionContext,owner:ExactField<unknown>,parent:NumberFieldModularDescriptor<unknown>|null):NumberFieldModularDescriptor<unknown>{
  const scope=operationDomains(ctx),control=parent?descriptorControls.get(parent)!:null;
  const degree = isAlgebraicField(owner) ? owner.modulus.coefficients.length - 1 : 1;
  const size=ctx.multiply(BigInt(degree),BigInt(parent?.dimension??1));
  if(size>BigInt(Number.MAX_SAFE_INTEGER)||size>BigInt(ctx.limits.allocation))ctx.exhaust('number-field tensor dimension');
  const dimension=Number(size);demand(dimension>0,'invalid-input','number-field tensor dimension');ctx.allocate(dimension+6);
  ctx.allocate(degree + 1);
  const relation = parent && isAlgebraicField(owner) ? owner.modulus.coefficients.map(c => parent.coordinates(ctx, c)) : [];
  function* native(c: ExecutionContext, cs: readonly Rational[]): RecursiveExecution<unknown> {
    demand(cs.length === dimension, 'invalid-input', 'complete number-field tensor coverage'); for (const q of cs) Q.assert(c, q);
    if (!parent) return cs[0];
    demand(isAlgebraicField(owner), 'domain-mismatch', 'registered number-field owner'); c.allocate(degree + dimension);
    const coefficients:unknown[]=[];
    for(let i=0;i<degree;i++){c.allocate(parent.dimension);coefficients.push(yield* resumeRecursive(control!.native(c,cs.slice(i*parent.dimension,(i+1)*parent.dimension))));}
    return owner.make(c,owner.ring.make(c,coefficients));
  }
  function* coordinates(c: ExecutionContext, value: unknown): RecursiveExecution<readonly Rational[]> {
    owner.assert(c, value); const scope = operationDomains(c),eligible=value!==null&&typeof value==='object'&&Object.isFrozen(value);
    const previous = eligible?scope?.coordinates.get(owner)?.get(value):undefined;
    if (previous !== undefined) {c.tick(); return previous;}
    c.allocate(dimension); const out: Rational[] = [];
    if (!parent) out.push(value as Rational);
    else {
      demand(isAlgebraicField(owner), 'domain-mismatch', 'registered number-field owner');
      const p = (value as AlgebraicElement<unknown>).representative;
      for (let i = 0; i < degree; i++) {
        const vector=yield* resumeRecursive(control!.coordinates(c,p.coefficients[i]??owner.parent.fromInteger(c,0n)));
        for(const q of vector){c.tick();out.push(q);}
      }
      const reconstructed=yield* resumeRecursive(native(c,out));
      demand(owner.equal(c, value as AlgebraicElement<unknown>, reconstructed as AlgebraicElement<unknown>), 'verification-failed', 'number-field coordinate inverse reconstruction');
    }
    const result = Object.freeze(out);
    if (scope !== null&&eligible) {
      let coordinates = scope.coordinates.get(owner);
      if (coordinates === undefined) {c.allocate(3); coordinates = new WeakMap(); scope.coordinates.set(owner, coordinates);}
      c.allocate(3); coordinates.set(value as object, result);
    }
    return result;
  }
  const descriptor = Object.freeze({owner,parent,degree,dimension,relation:Object.freeze(relation),
    coordinates:(c:ExecutionContext,value:unknown)=>runRecursiveExecution(c,coordinates(c,value)),
    native:(c:ExecutionContext,cs:readonly Rational[])=>runRecursiveExecution(c,native(c,cs))});
  ctx.allocate(3);descriptorControls.set(descriptor,{native,coordinates});
  ctx.allocate(1); descriptors.add(descriptor);
  if (scope !== null) {ctx.allocate(3); scope.descriptors.set(owner, descriptor as NumberFieldModularDescriptor<unknown>);}
  return descriptor;
}
export function numberFieldModularDescriptor<E>(ctx: ExecutionContext, owner: ExactField<E>): NumberFieldModularDescriptor<E> {
  if(!ctx.operationToken)return ctx.operation(()=>numberFieldModularDescriptor(ctx,owner));
  const scope=operationDomains(ctx)!,retained=scope.descriptors.get(owner);if(retained){ctx.tick();return retained as NumberFieldModularDescriptor<E>;}
  ctx.allocate(3);const pending:ExactField<unknown>[]=[],seen=new Set<object>();
  let current=owner as ExactField<unknown>,result:NumberFieldModularDescriptor<unknown>;
  for(;;){
    ctx.tick();const retained=scope.descriptors.get(current);if(retained){result=retained;break;}
    demand(!seen.has(current),'domain-mismatch','cyclic number-field descriptor');ctx.allocate(1);seen.add(current);
    if(current===Q){result=composeDescriptor(ctx,current,null);break;}
    if(!isAlgebraicField(current))throw new UnsupportedAlgebraicDomain('modular number-field arithmetic requires a registered extension of Q');
    ctx.allocate(1);pending.push(current);current=current.parent;
  }
  while(pending.length){ctx.tick();const field=pending.pop()!;
    demand(isAlgebraicField(field)&&field.parent===result.owner,'domain-mismatch','number-field descriptor parent');result=composeDescriptor(ctx,field,result);}
  return result as NumberFieldModularDescriptor<E>;
}

export interface NumberFieldModularImage {
  readonly coefficients: ModularCoefficientRing<unknown>;
  readonly polynomials: ModularCoefficientPolynomialRing<unknown>;
  fromCoordinates(ctx: ExecutionContext, cs: readonly Rational[]): unknown | null;
  coordinates(ctx: ExecutionContext, value: unknown): readonly bigint[];
  bind(ctx: ExecutionContext, cs: readonly bigint[]): unknown;
}
interface ImageControl {
  fromCoordinates(ctx:ExecutionContext,cs:readonly Rational[]):RecursiveExecution<unknown|null>;
  coordinates(ctx:ExecutionContext,value:unknown):RecursiveExecution<readonly bigint[]>;
  bind(ctx:ExecutionContext,cs:readonly bigint[]):RecursiveExecution<unknown>;
}
const imageControls=new WeakMap<object,ImageControl>();
function registerImage(ctx:ExecutionContext,image:NumberFieldModularImage,control?:ImageControl):NumberFieldModularImage{
  ctx.allocate(4);imageControls.set(image,control??{
    // Leaf continuations intentionally return without suspending to a parent.
    // eslint-disable-next-line require-yield
    *fromCoordinates(c,cs){return image.fromCoordinates(c,cs);},
    // eslint-disable-next-line require-yield
    *coordinates(c,value){return image.coordinates(c,value);},
    // eslint-disable-next-line require-yield
    *bind(c,cs){return image.bind(c,cs);}
  });return image;
}
/** Only denominators lost at this prime reject the conversion. Arithmetic or
 * resource failure propagates; it never triggers an uncharged alternative. */
export function numberFieldModularImage(ctx: ExecutionContext, descriptor: NumberFieldModularDescriptor<unknown>, prime: FactorPrimeField): NumberFieldModularImage | null {
  if(!ctx.operationToken)return ctx.operation(()=>numberFieldModularImage(ctx,descriptor,prime));
  prime.assert(ctx, prime.one(ctx));
  const scope=operationDomains(ctx)!,pending:NumberFieldModularDescriptor<unknown>[]=[],seen=new Set<object>();
  let current=descriptor,image:NumberFieldModularImage|null=null;ctx.allocate(3);
  for(;;){
    ctx.tick();const old=descriptors.has(current)?scope.images.get(current)?.get(prime):undefined;
    if(old){image=old;break;}
    demand(!seen.has(current),'invalid-input','cyclic modular descriptor');ctx.allocate(2);seen.add(current);pending.push(current);
    if(!current.parent)break;current=current.parent;
  }
  while(pending.length){
    const current=pending.pop()!;image=constructModularImage(ctx,current,prime,image);if(image===null)return null;
    if(descriptors.has(current)){
      let images=scope.images.get(current);if(!images){ctx.allocate(3);images=new WeakMap();scope.images.set(current,images);}
      ctx.allocate(3);images.set(prime,image);
    }
  }
  return image;
}
function constructModularImage(ctx: ExecutionContext, descriptor: NumberFieldModularDescriptor<unknown>, prime: FactorPrimeField,parent:NumberFieldModularImage|null): NumberFieldModularImage | null {
  if (!descriptor.parent) {
    const coefficients: ModularCoefficientRing<bigint> = Object.freeze({characteristic: prime.modulus,
      assert(c: ExecutionContext, value: bigint) {c.integer(value); demand(value >= 0n && value < prime.modulus, 'domain-mismatch', 'canonical prime residue');},
      zero(c: ExecutionContext) {c.tick(); return 0n;}, one(c: ExecutionContext) {c.tick(); return 1n;},
      isZero(c: ExecutionContext, a: bigint) {this.assert(c, a); return a === 0n;},
      equal(c: ExecutionContext, a: bigint, b: bigint) {this.assert(c, a); this.assert(c, b); return a === b;},
      add(c: ExecutionContext, a: bigint, b: bigint) {this.assert(c, a); this.assert(c, b); return prime.plus(c, a, b);},
      negate(c: ExecutionContext, a: bigint) {this.assert(c, a); return prime.residue(c, -a);},
      multiply(c: ExecutionContext, a: bigint, b: bigint) {this.assert(c, a); this.assert(c, b); return prime.times(c, a, b);},
      inverse(c: ExecutionContext, a: bigint) {this.assert(c, a); return a === 0n ? null : prime.inverse(c, a);}
    });
    const polynomials = new ModularCoefficientPolynomialRing(ctx, coefficients);
    return registerImage(ctx,Object.freeze({coefficients, polynomials,
      fromCoordinates(c: ExecutionContext, cs: readonly Rational[]) {
        demand(cs.length === 1, 'invalid-input', 'rational modular coordinate'); const q = cs[0]; Q.assert(c, q);
        if (prime.residue(c, q.denominator) === 0n) return null;
        return prime.times(c, prime.residue(c, q.numerator), prime.inverse(c, q.denominator));
      },
      coordinates(c: ExecutionContext, value: unknown) {coefficients.assert(c, value as bigint); c.allocate(1); return Object.freeze([value as bigint]);},
      bind(c: ExecutionContext, cs: readonly bigint[]) {demand(cs.length === 1, 'verification-failed', 'prime coordinate coverage'); coefficients.assert(c, cs[0]); return cs[0];}
    }) as NumberFieldModularImage);
  }
  demand(parent!==null,'domain-mismatch','complete modular image parent');
  const dimension=ctx.multiply(BigInt(descriptor.degree),BigInt(descriptor.parent.dimension));
  demand(descriptor.degree>0&&dimension===BigInt(descriptor.dimension),'invalid-input','modular image dimension');
  ctx.allocate(descriptor.relation.length); const relation: unknown[] = [];
  for (const cs of descriptor.relation) {const value = parent.fromCoordinates(ctx, cs); if (value === null) return null; relation.push(value);}
  if (!descriptor.parent.parent) {
    const ring = new NumberFieldModularRing(ctx, prime, prime.make(ctx, relation as bigint[]));
    const image: NumberFieldModularImage = Object.freeze({coefficients: ring, polynomials: ring.polynomials,
      fromCoordinates(c: ExecutionContext, cs: readonly Rational[]) {
        demand(cs.length === descriptor.dimension, 'invalid-input', 'modular tensor coordinate coverage'); c.allocate(cs.length); const out: bigint[] = [];
        for (const q of cs) {const a = parent.fromCoordinates(c, [q]); if (a === null) return null; out.push(a as bigint);} return ring.make(c, out);
      },
      coordinates(c: ExecutionContext, value: unknown) {
        ring.assert(c, value as NumberFieldResidue); c.allocate(descriptor.dimension);
        return Object.freeze(Array.from({length: descriptor.dimension}, (_, i) => (value as NumberFieldResidue).value.coefficients[i] ?? 0n));
      },
      bind(c: ExecutionContext, cs: readonly bigint[]) {
        demand(cs.length === descriptor.dimension, 'verification-failed', 'modular tensor coverage');
        for (const a of cs) parent.coefficients.assert(c, a); return ring.make(c, cs);
      }
    }); return registerImage(ctx,image);
  }
  const ring = new NestedModularRing(ctx, parent.polynomials, parent.polynomials.make(ctx, relation));
  const control=imageControls.get(parent)!;
  function* fromCoordinates(c:ExecutionContext,cs:readonly Rational[]):RecursiveExecution<unknown|null>{
      demand(cs.length === descriptor.dimension, 'invalid-input', 'nested modular tensor coverage'); c.allocate(descriptor.degree + descriptor.dimension); const out: unknown[] = [];
      for (let i = 0; i < descriptor.degree; i++) {
        const value = yield* resumeRecursive(control.fromCoordinates(c, cs.slice(i * descriptor.parent!.dimension, (i + 1) * descriptor.parent!.dimension)));
        if (value === null) return null; out.push(value);
      } return ring.make(c, parent!.polynomials.make(c, out));
  }
  function* coordinates(c:ExecutionContext,value:unknown):RecursiveExecution<readonly bigint[]>{
      ring.assert(c, value as NestedResidue<unknown>); c.allocate(descriptor.dimension); const cs: bigint[] = [], p = (value as NestedResidue<unknown>).representative;
      for (let i = 0; i < descriptor.degree; i++){
        const vector=yield* resumeRecursive(control.coordinates(c,p.coefficients[i]??parent!.coefficients.zero(c)));
        for(const a of vector){c.tick();cs.push(a);}
      }
      return Object.freeze(cs);
  }
  function* bind(c:ExecutionContext,cs:readonly bigint[]):RecursiveExecution<unknown>{
      demand(cs.length === descriptor.dimension, 'verification-failed', 'nested residue coordinate coverage'); c.allocate(descriptor.degree + descriptor.dimension);
      const values:unknown[]=[];for(let i=0;i<descriptor.degree;i++)values.push(yield* resumeRecursive(control.bind(c,cs.slice(i*descriptor.parent!.dimension,(i+1)*descriptor.parent!.dimension))));
      return ring.make(c,parent!.polynomials.make(c,values));
  }
  const image:NumberFieldModularImage=Object.freeze({coefficients:ring,polynomials:new ModularCoefficientPolynomialRing(ctx,ring),
    fromCoordinates:(c:ExecutionContext,cs:readonly Rational[])=>runRecursiveExecution(c,fromCoordinates(c,cs)),
    coordinates:(c:ExecutionContext,value:unknown)=>runRecursiveExecution(c,coordinates(c,value)),
    bind:(c:ExecutionContext,cs:readonly bigint[])=>runRecursiveExecution(c,bind(c,cs))});
  return registerImage(ctx,image,{fromCoordinates,coordinates,bind});
}
