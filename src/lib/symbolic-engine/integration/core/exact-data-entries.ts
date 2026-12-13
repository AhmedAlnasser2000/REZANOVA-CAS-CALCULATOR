// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {demand, type ExecutionContext} from './execution';

/** Incremental own-data enumeration. Never invokes an untrusted accessor or
 * allocates all keys before the enclosing traversal has charged its children. */
export function* exactDataEntries(ctx: ExecutionContext, value: object): Generator<readonly [string, unknown]> {
  const array = Array.isArray(value), prototype = Object.getPrototypeOf(value);
  demand(prototype === (array ? Array.prototype : Object.prototype) || !array && prototype === null,
    'invalid-input', 'artifact prototype');
  let count = 0;
  for (const key in value) {
    ctx.tick(); demand(Object.hasOwn(value, key), 'invalid-input', 'inherited artifact property');
    const descriptor = Object.getOwnPropertyDescriptor(value, key)!;
    demand('value' in descriptor && descriptor.enumerable === true, 'invalid-input', 'artifact accessor');
    if (array) demand(key === String(count), 'invalid-input', 'noncanonical artifact array');
    ctx.allocate(2); count++; yield [key, descriptor.value];
  }
  ctx.allocate(count + 1);
  demand(Reflect.ownKeys(value).length === count + (array ? 1 : 0), 'invalid-input', 'hidden artifact properties');
  if (array) demand(count === value.length, 'invalid-input', 'sparse artifact array');
}
