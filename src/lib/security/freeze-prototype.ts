// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.2): the built-in object every object
 * inherits from (`Object.prototype`) is frozen, on the web and in the desktop app.
 *
 * **The attack it stops:** prototype pollution. Hostile data that reaches a careless merge
 * (`target[key][inner] = value` with the key `__proto__`) plants a property on that object, and from then on
 * every object in the page seems to have it. After the freeze nothing can be added, replaced or removed there.
 *
 * **Why not a plain `Object.freeze`** (which is all Tauri's `freezePrototype` setting does): JavaScript then also
 * refuses `mine.toString = …` on any object that merely inherits `toString`, and the number library inside
 * Compute Engine does exactly that at start-up, so the app would not start. Each method is therefore first turned
 * into a getter and setter: reading gives the same function as before, and assigning through an object of your
 * own gives that object an ordinary property of its own. Assigning on the built-in object itself still throws.
 *
 * **The legitimate use it blocks:** code that adds its own property to `Object.prototype` (an old polyfill, a
 * plug-in doing so on purpose). None of ours does. Recorded as a known limit for embedding (EMBED gate).
 */
export function freezeObjectPrototype(target: object = Object.prototype): void {
  if (Object.isFrozen(target)) return;
  const define = Object.defineProperty;
  for (const key of Reflect.ownKeys(target)) {
    const descriptor = Object.getOwnPropertyDescriptor(target, key);
    // `__proto__` is a getter and setter already; anything not configurable cannot be changed anyway.
    if (!descriptor || !('value' in descriptor) || !descriptor.configurable) continue;
    const inherited: unknown = descriptor.value;
    define(target, key, {
      get: () => inherited,
      set(this: unknown, value: unknown) {
        // A number or a string has no properties of its own to set.
        if (Object(this) !== this) return;
        // On the built-in object itself this throws: it is frozen, and so is this very property.
        define(this as object, key, { value, writable: true, enumerable: true, configurable: true });
      },
      enumerable: descriptor.enumerable,
      configurable: false,
    });
  }
  Object.freeze(target);
}
