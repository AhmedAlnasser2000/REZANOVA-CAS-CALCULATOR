// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { presentIntegrationMath } from './integration';
import type { SerializableMathJson } from '../../../types/calculator';
const num = (n: string): SerializableMathJson => ({num: n});

// Exact values of a rational expression in x, as reduced BigInt fractions (INTEGRATION-TS-REMOVAL: the identity check
// used to go through the TypeScript kernel's rational functions). Two rational functions of degree below 12 that agree
// at 12 points where both are defined are equal.
type Q = [bigint, bigint];
const gcd = (a: bigint, b: bigint): bigint => (b === 0n ? (a < 0n ? -a : a) : gcd(b, a % b));
const q = (n: bigint, d: bigint): Q => { if (d === 0n) throw new Error('a pole'); const g = gcd(n, d) || 1n, s = d < 0n ? -1n : 1n; return [s * n / g, s * d / g]; };
const add = (a: Q, b: Q) => q(a[0] * b[1] + b[0] * a[1], a[1] * b[1]);
const mul = (a: Q, b: Q) => q(a[0] * b[0], a[1] * b[1]);
const div = (a: Q, b: Q) => q(a[0] * b[1], a[1] * b[0]);
function value(tree: SerializableMathJson, x: Q): Q {
  if (typeof tree === 'number') return q(BigInt(tree), 1n);
  if (tree === 'x') return x;
  if (!Array.isArray(tree)) {
    const n = (tree as {num?: string}).num;
    if (typeof n === 'string' && /^-?\d+$/.test(n)) return q(BigInt(n), 1n);
    throw new Error(`an unexpected leaf ${JSON.stringify(tree)}`);
  }
  const [head, ...args] = tree as [string, ...SerializableMathJson[]];
  const v = (t: SerializableMathJson) => value(t, x);
  switch (head) {
    case 'Add': return args.map(v).reduce(add, q(0n, 1n));
    case 'Multiply': return args.map(v).reduce(mul, q(1n, 1n));
    case 'Subtract': return add(v(args[0]), mul(q(-1n, 1n), v(args[1])));
    case 'Negate': return mul(q(-1n, 1n), v(args[0]));
    case 'Divide': return div(v(args[0]), v(args[1]));
    case 'Rational': return div(v(args[0]), v(args[1]));
    case 'Power': {
      const e = v(args[1]); if (e[1] !== 1n || e[0] < 0n) throw new Error('a non-natural exponent');
      let out = q(1n, 1n); for (let i = 0n; i < e[0]; i++) out = mul(out, v(args[0])); return out;
    }
    default: throw new Error(`an unexpected head ${head}`);
  }
}
const samePoints = (a: SerializableMathJson, b: SerializableMathJson): boolean => {
  let checked = 0;
  for (let k = -7n; checked < 12 && k <= 40n; k++) {
    const x = q(2n * k + 1n, 3n);
    let va: Q, vb: Q;
    try { va = value(a, x); vb = value(b, x); } catch (e) { if (String(e).includes('a pole')) continue; throw e; }
    if (va[0] !== vb[0] || va[1] !== vb[1]) return false;
    checked++;
  }
  return checked === 12;
};
it('removes structural clutter, sorts polynomial powers, preserves subscripts and exact digits', () => {
  const p = presentIntegrationMath(['Add', 2, ['Multiply', 12, 'a_1'], ['Multiply', 0, 'y'], ['Multiply', 1, ['Power', 'y', 4]]], ['y', 'a_1']);
  expect(p.latex).toBe('y^{4}+12\\cdot a_{1}+2');
  expect(presentIntegrationMath(num('-900719925474099312345')).latex).toBe('-900\\,719\\,925\\,474\\,099\\,312\\,345');
  expect(presentIntegrationMath(['Add', 'x', ['Add', -2, ['Multiply', -3, 'a']]], ['x', 'a']).latex).toBe('x-3\\cdot a-2');
  expect(presentIntegrationMath(['Add', 'x', ['Multiply', -1, ['Power', 'x', 2]]], ['x']).latex).toBe('-x^{2}+x');
  expect(presentIntegrationMath(['Divide', ['Divide', 1, 3], ['Add', 1, 'x']], ['x']).latex).toBe('\\frac{\\frac{1}{3}}{x+1}');
});
it('preserves exact rational identities through signed nesting and seeded trees without mutating operands', () => {
  const fixtures: SerializableMathJson[] = [
    ['Add', 'x', ['Negate', ['Add', 'x', 2]]], ['Multiply', -2, ['Negate', ['Add', 'x', 1]]],
    ['Divide', ['Negate', ['Add', 'x', 1]], -3], ['Power', ['Negate', ['Add', 'x', 1]], 3],
    ['Power', ['Multiply', -1, 'x'], 2], ['Negate', ['Negate', ['Add', 'x', 3]]],
  ];
  let seed = 173;
  for (let i = 0; i < 30; i++) {seed = (seed * 16807) % 2147483647; fixtures.push(['Add', ['Multiply', (seed % 19) - 9, ['Power', 'x', i % 5]], ['Negate', ['Add', 'x', i]], 0]);}
  for (const tree of fixtures) {
    const before = JSON.stringify(tree), p = presentIntegrationMath(tree, ['x']);
    expect(samePoints(tree, JSON.parse(p.key) as SerializableMathJson)).toBe(true);
    expect(JSON.stringify(tree)).toBe(before);
  }
});
it('bounds input and generated notation and never evaluates unknown constants', () => {
  expect(() => presentIntegrationMath(['Add', 1, 'x'], ['x'], {maxNodes: 1})).toThrow();
  expect(() => presentIntegrationMath(num('123456789'.repeat(7)), [], {maxBytes: 75})).toThrow();
  expect(presentIntegrationMath(['Add', 1, -1]).nonzeroConstant).toBe(false);
  expect(presentIntegrationMath(['Divide', -2, 3]).nonzeroConstant).toBe(true);
  expect(() => presentIntegrationMath(['Sin', 'x'])).toThrow();
});
