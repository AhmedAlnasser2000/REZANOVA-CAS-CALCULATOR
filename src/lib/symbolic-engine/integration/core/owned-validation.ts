// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';

/** Retention only, after mathematical owner/identity verification. Native
 * classes keep their own registries; their accounting internals are not proof. */
export function requireImmutableExactEvidence(ctx: ExecutionContext, proof: unknown, checkedOwners: readonly object[] = []): void {
  let owned: Set<object>|null = null; if (checkedOwners.length) {ctx.allocate(checkedOwners.length + 1); owned = new Set(checkedOwners);}
  ctx.allocate(3); const pending: unknown[] = [proof], seen = new Set<object>();
  while (pending.length) {
    ctx.tick(); const value = pending.pop(); demand(typeof value !== 'function', 'invalid-input', 'exact evidence callback');
    if (value === null || typeof value !== 'object' || owned?.has(value) || seen.has(value)) continue;
    demand(Object.isFrozen(value), 'invalid-input', 'mutable exact evidence'); ctx.allocate(1); seen.add(value);
    const proto = Object.getPrototypeOf(value); if (!Array.isArray(value) && proto !== Object.prototype && proto !== null) continue;
    const keys = Reflect.ownKeys(value); ctx.allocate(keys.length);
    for (const key of keys) {ctx.tick(); const entry = Object.getOwnPropertyDescriptor(value, key)!;
      demand('value' in entry, 'invalid-input', 'exact evidence accessor'); ctx.allocate(1); pending.push(entry.value);}
  }
}
/** Eligibility only; callers still check complete mathematics before retaining
 * a result. Frozen outer containers with mutable children never qualify. */
export function immutableExactEvidenceWithin(ctx:ExecutionContext,proof:object,known:WeakSet<object>):boolean{
  if(known.has(proof)){ctx.tick();return true;}
  type Frame={value:object;complete:boolean};ctx.allocate(3);const pending:Frame[]=[{value:proof,complete:false}],active=new WeakSet<object>();
  while(pending.length){
    ctx.tick();const {value,complete}=pending.pop()!;if(known.has(value))continue;
    if(complete){ctx.allocate(1);known.add(value);active.delete(value);continue;}
    if(!Object.isFrozen(value)||active.has(value))return false;
    const proto=Object.getPrototypeOf(value);if(!Array.isArray(value)&&proto!==Object.prototype&&proto!==null){ctx.allocate(1);known.add(value);continue;}
    const keys=Reflect.ownKeys(value);ctx.allocate(keys.length+3);active.add(value);pending.push({value,complete:true});
    for(const key of keys){
      const descriptor=Object.getOwnPropertyDescriptor(value,key)!;if(!('value' in descriptor)||typeof descriptor.value==='function')return false;
      if(descriptor.value!==null&&typeof descriptor.value==='object'){ctx.allocate(3);pending.push({value:descriptor.value,complete:false});}
    }
  }return true;
}

/** Copy mutable evidence containers after the caller has checked mathematical
 * ownership. Native immutable values/owners retain their exact identities.
 * There is no encode/decode pass and no producer is invoked. */
export function retainImmutableExactEvidence<T>(ctx: ExecutionContext, proof: T): T {
  type Frame = {value: object; keys: readonly PropertyKey[]; next: number; changed: boolean; out: object};
  ctx.allocate(4); const pending: Frame[] = [], completed = new WeakMap<object, object>(), active = new WeakSet<object>();
  const enter = (value: unknown): {ready: boolean; value?: unknown} => {
    ctx.tick(); demand(typeof value !== 'function', 'invalid-input', 'exact evidence callback');
    if (value === null || typeof value !== 'object') return {ready: true, value};
    const retained = completed.get(value); if (retained) return {ready: true, value: retained};
    demand(!active.has(value), 'invalid-input', 'cyclic exact evidence');
    const proto = Object.getPrototypeOf(value);
    if (!Array.isArray(value) && proto !== Object.prototype && proto !== null) {
      demand(Object.isFrozen(value), 'invalid-input', 'mutable exact owner'); return {ready: true, value};
    }
    const keys = Reflect.ownKeys(value); ctx.allocate(keys.length + 7);
    active.add(value); pending.push({value, keys, next: 0, changed: !Object.isFrozen(value), out: Array.isArray(value) ? [] : Object.create(proto)});
    return {ready: false};
  };
  let result = enter(proof);
  while (pending.length) {
    ctx.tick(); const frame = pending[pending.length - 1];
    if (result.ready) {
      const key = frame.keys[frame.next - 1], descriptor = Object.getOwnPropertyDescriptor(frame.value, key)!;
      if (result.value !== descriptor.value) frame.changed = true;
      // The array length descriptor is checked but reconstructed by its indices.
      if (!(Array.isArray(frame.value) && key === 'length'))
        Object.defineProperty(frame.out, key, {value: result.value, enumerable: descriptor.enumerable, configurable: true, writable: true});
    }
    if (frame.next < frame.keys.length) {
      const descriptor = Object.getOwnPropertyDescriptor(frame.value, frame.keys[frame.next++])!;
      demand('value' in descriptor, 'invalid-input', 'exact evidence accessor'); result = enter(descriptor.value); continue;
    }
    const value = frame.changed ? Object.freeze(frame.out) : frame.value; ctx.allocate(2);
    completed.set(frame.value, value); active.delete(frame.value); pending.pop(); result = {ready: true, value};
  }
  return result.value as T;
}

/** Each owner keeps this instance private and checks ownership before calling it.
 * Only immutable owned mathematical values qualify, never caller certificates.
 * Weak operation keys discard validation state when the operation ends. */
export class OwnedValidation {
  #operations = new WeakMap<object, { values: WeakSet<object>; previous:WeakSet<object>;count:number }>();
  known(ctx: ExecutionContext, value: object): boolean {
    ctx.tick(); const token = ctx.operationToken;
    if (!token || !Object.isFrozen(value)) return false;
    const entry = this.#operations.get(token);
    return entry !== undefined && (entry.values.has(value) || entry.previous.has(value));
  }
  check(ctx: ExecutionContext, value: object, validate: () => void): void {
    if (this.known(ctx, value)) return;
    validate(); // Failure cannot populate the cache.
    this.remember(ctx, value);
  }
  /** Called by the owning class only after every child frame has succeeded. */
  remember(ctx: ExecutionContext, value: object): void {
    const token = ctx.operationToken;
    if (!token || !Object.isFrozen(value)) return;
    let entry = this.#operations.get(token);
    if (!entry) {
      ctx.allocate(4); entry = { values: new WeakSet(),previous:new WeakSet(),count:0 };
      ctx.onOperationEnd(() => this.#operations.delete(token));
      this.#operations.set(token, entry);
    }
    // Keep a preceding weak generation while incrementally retiring the older
    // half. A strong FIFO would retain otherwise dead arithmetic temporaries.
    if(entry.count===4096){ctx.allocate(2);entry.previous=entry.values;entry.values=new WeakSet();entry.count=0;}
    ctx.allocate(1);entry.values.add(value);entry.count++;
  }
}
