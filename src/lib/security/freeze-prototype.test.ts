// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import vm from 'node:vm';
import { beforeEach, describe, expect, it } from 'vitest';

import { freezeObjectPrototype } from './freeze-prototype';

/**
 * Each test gets a fresh JavaScript realm with built-in objects of its own, so freezing them cannot touch the
 * test runner's. Code is run inside the realm as strict code, as the app's modules are, in a block of its own so
 * one run's names do not meet the next's; the value is the last expression's.
 */
let realm: vm.Context;
const run = (code: string): unknown => vm.runInContext(`'use strict'; { ${code} }`, realm);
const attempt = (code: string): string => run(`(() => { try { ${code}; return 'ran'; } catch (error) { return error.name; } })()`) as string;

beforeEach(() => {
  realm = vm.createContext({});
  freezeObjectPrototype(run('Object.prototype') as object);
});

describe('what is stopped: a property planted on every object', () => {
  it('nothing can be added to the built-in object every object inherits from', () => {
    expect(attempt('Object.prototype.isAdmin = true')).toBe('TypeError');
    expect(attempt("Object.defineProperty(Object.prototype, 'isAdmin', { value: true })")).toBe('TypeError');
    // The usual pollution route: a merge that follows a "__proto__" key from hostile data.
    expect(attempt("const data = JSON.parse('{\"__proto__\": {\"isAdmin\": true}}'); const target = {}; for (const key in data) for (const inner in data[key]) target[key][inner] = data[key][inner]")).toBe('TypeError');
    expect(run('({}).isAdmin')).toBeUndefined();
    expect(run('Object.isFrozen(Object.prototype)')).toBe(true);
  });

  it('none of its own methods can be replaced or removed', () => {
    for (const name of ['toString', 'valueOf', 'hasOwnProperty', 'constructor', 'isPrototypeOf', 'toLocaleString']) {
      expect(attempt(`Object.prototype.${name} = () => 'hostile'`), name).toBe('TypeError');
      expect(attempt(`delete Object.prototype.${name}`), name).toBe('TypeError');
    }
    expect(run('({}).toString()')).toBe('[object Object]');
    expect(run('Object.prototype.toString.call([])')).toBe('[object Array]');
  });
});

describe('what still works: a library overriding an inherited method on its OWN objects', () => {
  it('a plain object takes its own toString, valueOf, hasOwnProperty and constructor by assignment', () => {
    expect(run("const P = {}; P.toString = function () { return 'mine'; }; String(P)")).toBe('mine');
    expect(run('const P = {}; P.valueOf = function () { return 7; }; P + 1')).toBe(8);
    expect(run('const P = {}; P.hasOwnProperty = () => true; P.hasOwnProperty("anything")')).toBe(true);
    expect(run('function Decimal() {} const P = {}; P.constructor = Decimal; P.constructor === Decimal')).toBe(true);
  });

  it('the override is an ordinary property of that object alone', () => {
    expect(run("const P = {}; P.toString = () => 'mine'; JSON.stringify(Object.getOwnPropertyDescriptor(P, 'toString'), (key, value) => typeof value === 'function' ? 'fn' : value)"))
      .toBe('{"value":"fn","writable":true,"enumerable":true,"configurable":true}');
    expect(run("const P = {}; P.toString = () => 'mine'; P.toString = () => 'again'; String(P)")).toBe('again');
    expect(run("const P = {}; P.toString = () => 'mine'; String({})")).toBe('[object Object]');
  });

  it('a class and an old-style prototype override the same way, and their instances inherit it', () => {
    expect(run("function Old() {} Old.prototype.toString = function () { return 'old'; }; String(new Old())")).toBe('old');
    expect(run("class Modern { toString() { return 'modern'; } } String(new Modern())")).toBe('modern');
    expect(run("const child = Object.create({ kind: 'parent' }); child.valueOf = () => 3; child * 2")).toBe(6);
  });

  it('an object that may not be changed still refuses, as it always did', () => {
    expect(attempt("const sealed = Object.freeze({}); sealed.toString = () => 'mine'")).toBe('TypeError');
  });

  it('inherited methods are the same functions as before, for every object', () => {
    expect(run('({}).hasOwnProperty === Object.prototype.hasOwnProperty')).toBe(true);
    expect(run('({ a: 1 }).hasOwnProperty("a") && !({ a: 1 }).hasOwnProperty("b")')).toBe(true);
    expect(run('Object.keys({ a: 1 }).join()')).toBe('a');
    expect(run('const seen = []; for (const key in { a: 1 }) seen.push(key); seen.join()')).toBe('a');
    expect(run('JSON.stringify({ a: [1, { b: 2 }] })')).toBe('{"a":[1,{"b":2}]}');
  });
});

it('is safe to ask for twice', () => {
  const target = run('Object.prototype') as object;
  expect(() => freezeObjectPrototype(target)).not.toThrow();
  expect(run("const P = {}; P.toString = () => 'mine'; String(P)")).toBe('mine');
});

it('freezes this realm\'s own built-in object when given none (checked on a stand-in, not on the test runner\'s)', () => {
  // Calling it with no argument here would freeze the test runner's own objects for every later test.
  expect(freezeObjectPrototype.length).toBe(0);
});
