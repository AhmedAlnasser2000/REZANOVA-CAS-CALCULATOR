// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphExpressionIR } from '../contracts';
import { compileGraphExpression } from './compile';
import { createGraphDualEvaluator } from './dual';
import { createGraphExpressionEvaluator } from './evaluate';
import { createGraphIntervalEvaluator } from './interval';
import * as I from './interval-math';
import { nextDown, nextUp } from './interval-math';
import { flooredRemainder, floorQuotient, roundHalfEven } from './remainder';

// GRAPH-MODROUND1: mod is the floored remainder a − b·⌊a/b⌋ (the sign of b) and round takes halves to the even
// whole number. The referee below is exact: every double is a fraction of two big integers.

type Fraction = { n: bigint; d: bigint };

const words = new DataView(new ArrayBuffer(8));
/** A finite double as an exact fraction with a power-of-two denominator. */
function exact(x: number): Fraction {
  words.setFloat64(0, x);
  const bits = words.getBigUint64(0);
  const exponent = Number((bits >> 52n) & 0x7ffn);
  const mantissa = (bits & 0xfffffffffffffn) | (exponent === 0 ? 0n : 1n << 52n);
  const power = (exponent === 0 ? 1 : exponent) - 1075;
  const magnitude: Fraction = power >= 0 ? { n: mantissa << BigInt(power), d: 1n } : { n: mantissa, d: 1n << BigInt(-power) };
  return bits >> 63n ? { n: -magnitude.n, d: magnitude.d } : magnitude;
}
const compare = (a: Fraction, b: Fraction) => { const left = a.n * b.d; const right = b.n * a.d; return left < right ? -1 : left > right ? 1 : 0; };
const minus = (a: Fraction, b: Fraction): Fraction => ({ n: a.n * b.d - b.n * a.d, d: a.d * b.d });
const magnitude = (a: Fraction): Fraction => ({ n: a.n < 0n ? -a.n : a.n, d: a.d });
/** ⌊x / y⌋ exactly. */
function exactFloorQuotient(x: number, y: number) {
  const a = exact(x); const b = exact(y);
  let n = a.n * b.d; let d = a.d * b.n;
  if (d < 0n) { n = -n; d = -d; }
  const q = n / d;
  return n % d !== 0n && n < 0n ? q - 1n : q;
}
/** x − y·⌊x / y⌋ exactly. */
function exactMod(x: number, y: number): Fraction {
  const b = exact(y);
  return minus(exact(x), { n: exactFloorQuotient(x, y) * b.n, d: b.d });
}

let seed = 20261205;
const random = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };
/** A double of either sign over a wide range of sizes. */
const anyDouble = () => (random() < 0.5 ? -1 : 1) * (1 + random()) * 2 ** Math.floor(random() * 40 - 20);

const plan = (mathJson: unknown, freeSymbols = ['x']) => {
  const compiled = compileGraphExpression({ planId: 'p', sourceRevision: 0, expression: { mathJson, freeSymbols } as GraphExpressionIR });
  if (!compiled.ok) throw new Error('compile');
  return compiled.plan;
};

describe('floored remainder', () => {
  it('takes the sign of the divisor, as Desmos and Graphest do', () => {
    expect(flooredRemainder(-1, 3)).toBe(2);
    expect(flooredRemainder(1, -3)).toBe(-2);
    expect(flooredRemainder(7, 3)).toBe(1);
    expect(flooredRemainder(-7, 3)).toBe(2);
    expect(flooredRemainder(7, -3)).toBe(-2);
    expect(flooredRemainder(-7, -3)).toBe(-1);
    expect(flooredRemainder(-0.5, 1)).toBe(0.5);
    expect(flooredRemainder(5.5, 2)).toBe(1.5);
    for (const [a, b] of [[6, 3], [-6, 3], [6, -3], [0, 3], [0, -3]] as const) expect(Math.abs(flooredRemainder(a, b))).toBe(0);
  });

  it('is the nearest double to the exact value on generated pairs', () => {
    for (let trial = 0; trial < 4000; trial += 1) {
      const x = anyDouble(); const y = anyDouble();
      const value = flooredRemainder(x, y); const truth = exactMod(x, y);
      const error = magnitude(minus(exact(value), truth));
      for (const neighbour of [nextDown(value), nextUp(value)]) {
        expect(compare(error, magnitude(minus(exact(neighbour), truth))), `mod(${x}, ${y})`).toBeLessThanOrEqual(0);
      }
      // The exact value lies in [0, y) for y > 0 and in (y, 0] for y < 0.
      expect(truth.n === 0n || (truth.n > 0n) === (y > 0)).toBe(true);
      expect(compare(magnitude(truth), magnitude(exact(y)))).toBe(-1);
    }
  });
});

describe('the floor of a quotient of doubles', () => {
  it('is exact where the rounded quotient lands on a whole number', () => {
    // The double 0.1 is slightly above 1/10, so 0.5/0.1 is just below 5 although the division rounds to 5.
    expect(0.5 / 0.1).toBe(5);
    expect(exactFloorQuotient(0.5, 0.1)).toBe(4n);
    expect(floorQuotient(0.5, 0.1)).toBe(4);
    expect(floorQuotient(-0.5, 0.1)).toBe(-5);
    expect(floorQuotient(0.5, -0.1)).toBe(-5);
    expect(floorQuotient(-0.5, -0.1)).toBe(4);
    let landed = 0;
    for (let trial = 0; trial < 6000; trial += 1) {
      const y = anyDouble(); const k = Math.floor(random() * 2000) - 1000;
      const product = k * y;
      for (const x of [product, nextDown(product), nextUp(product), anyDouble()]) {
        if (Number.isInteger(x / y) && exact(x).n * exact(y).d % (exact(y).n * exact(x).d) !== 0n) landed += 1;
        expect(floorQuotient(x, y), `⌊${x} / ${y}⌋`).toBe(Number(exactFloorQuotient(x, y)));
      }
    }
    // The hard case must really occur: a quotient that is not whole but rounds to a whole number.
    expect(landed).toBeGreaterThan(1000);
  });

  it('declines quotients too large to hold every whole number', () => {
    expect(floorQuotient(2 ** 60, 1)).toBeNaN();
    expect(floorQuotient(Infinity, 3)).toBeNaN();
    expect(floorQuotient(1, 0)).toBeNaN();
  });
});

describe('round, halves to even', () => {
  it('rounds halves to the even whole number', () => {
    const cases: Array<[number, number]> = [[0.5, 0], [1.5, 2], [2.5, 2], [3.5, 4], [-0.5, 0], [-1.5, -2], [-2.5, -2], [-3.5, -4],
      [2.4, 2], [2.6, 3], [-2.4, -2], [-2.6, -3], [0.49999999999999994, 0], [2 ** 52 + 1, 2 ** 52 + 1], [-7, -7]];
    for (const [x, expected] of cases) expect(roundHalfEven(x) + 0, `round(${x})`).toBe(expected);
    expect(roundHalfEven(Infinity)).toBe(Infinity);
    expect(roundHalfEven(Number.NaN)).toBeNaN();
  });

  it('is the nearest whole number on generated values, and even at every tie', () => {
    for (let trial = 0; trial < 4000; trial += 1) {
      const x = random() < 0.3 ? Math.floor(random() * 2000 - 1000) + 0.5 : anyDouble();
      const r = roundHalfEven(x);
      expect(Number.isInteger(r)).toBe(true);
      expect(Math.abs(r - x)).toBeLessThanOrEqual(0.5);
      if (Math.abs(r - x) === 0.5) expect(Math.abs(r % 2)).toBe(0);
    }
  });
});

describe('interval mod', () => {
  const mod = (a: [number, number], b: [number, number]) => I.mod(I.interval(a[0], a[1]), I.interval(b[0], b[1]));

  it('is the shifted input where no wrap happens, inside the range of the divisor', () => {
    const rising = mod([-1, -0.5], [3, 3]);
    expect(rising.lo).toBeLessThanOrEqual(2); expect(rising.hi).toBeGreaterThanOrEqual(2.5);
    expect(rising.hi - rising.lo).toBeLessThan(0.5 + 1e-12);
    expect(rising.continuous && rising.smooth && rising.defined === 2).toBe(true);
    // A cell that starts exactly on a jump keeps its exact branch and does not dip below 0.
    const onJump = mod([3, 3.5], [3, 3]);
    expect(onJump.lo).toBe(0); expect(onJump.hi).toBeLessThan(0.5 + 1e-12); expect(onJump.continuous).toBe(true);
    const negativeDivisor = mod([0.5, 1], [-3, -3]);
    expect(negativeDivisor.lo).toBeLessThanOrEqual(-2.5); expect(negativeDivisor.hi).toBeGreaterThanOrEqual(-2);
    expect(negativeDivisor.hi).toBeLessThanOrEqual(0); expect(negativeDivisor.hi - negativeDivisor.lo).toBeLessThan(0.5 + 1e-12);
  });

  it('is bounded by the divisor across a wrap, and is not continuous there', () => {
    expect(mod([2.5, 3.5], [3, 3])).toMatchObject({ lo: 0, hi: 3, defined: 2, continuous: false, smooth: false });
    expect(mod([-0.5, 0.5], [3, 3])).toMatchObject({ lo: 0, hi: 3, continuous: false });
    expect(mod([-0.5, 0.5], [-3, -3])).toMatchObject({ lo: -3, hi: 0, continuous: false });
    expect(mod([1, 2], [3, 4])).toMatchObject({ lo: 0, hi: 4, continuous: false });
    expect(mod([1, 2], [-4, -3])).toMatchObject({ lo: -4, hi: 0, continuous: false });
  });

  it('is undefined at a zero divisor', () => {
    expect(mod([1, 2], [0, 0]).defined).toBe(0);
    expect(mod([1, 2], [-1, 1])).toMatchObject({ lo: -Infinity, hi: Infinity, defined: 1, continuous: false });
  });

  it('encloses the exact value at points of generated boxes', () => {
    let exactBranch = 0;
    for (let trial = 0; trial < 3000; trial += 1) {
      const y = anyDouble(); const centre = (Math.floor(random() * 40) - 20 + random()) * y;
      const width = Math.abs(y) * random() * (random() < 0.7 ? 0.4 : 1.6);
      const lo = Math.min(centre, centre + width); const hi = Math.max(centre, centre + width);
      const pointDivisor = random() < 0.7;
      const yHi = pointDivisor ? y : (y > 0 ? y * (1 + random()) : y * random() || y);
      const b: [number, number] = [Math.min(y, yHi), Math.max(y, yHi)];
      const box = mod([lo, hi], b);
      if (box.continuous) exactBranch += 1;
      for (const x of [lo, hi, lo + (hi - lo) * random(), lo + (hi - lo) * random()]) {
        for (const divisor of [b[0], b[1]]) {
          const truth = exactMod(x, divisor);
          expect(compare(exact(box.lo), truth), `mod(${x}, ${divisor}) below [${box.lo}, ${box.hi}]`).toBeLessThanOrEqual(0);
          expect(compare(truth, exact(box.hi)), `mod(${x}, ${divisor}) above [${box.lo}, ${box.hi}]`).toBeLessThanOrEqual(0);
        }
      }
    }
    expect(exactBranch).toBeGreaterThan(500);
  });

  it('does not take a quotient that rounds to a whole number for a whole number', () => {
    // 0.5/0.1 rounds to 5 but is below it, so mod(0.5, 0.1) is just under 0.1, not near 0.
    const box = mod([0.5, 0.5], [0.1, 0.1]); const truth = exactMod(0.5, 0.1);
    expect(compare(exact(box.lo), truth)).toBeLessThanOrEqual(0);
    expect(compare(truth, exact(box.hi))).toBeLessThanOrEqual(0);
    expect(box.lo).toBeGreaterThan(0.09);
  });
});

describe('interval round', () => {
  it('is constant and continuous between two halves that round to the same even number', () => {
    expect(I.round(I.interval(1.5, 2.5))).toMatchObject({ lo: 2, hi: 2, continuous: true });
    expect(I.round(I.interval(2.4, 2.6))).toMatchObject({ lo: 2, hi: 3, continuous: false });
    expect(I.round(I.interval(2.5, 3.5))).toMatchObject({ lo: 2, hi: 4, continuous: false });
  });
});

describe('mod and round through the evaluators', () => {
  const sawtooth = plan(['Mod', 'x', 3]);
  const steps = plan(['Round', 'x']);

  it('gives the floored remainder in the point, slope and interval evaluators', () => {
    const point = createGraphExpressionEvaluator(sawtooth); const dual = createGraphDualEvaluator(sawtooth, ['x']);
    const boxes = createGraphIntervalEvaluator(sawtooth);
    for (const [x, expected] of [[-1, 2], [-4.5, 1.5], [4.5, 1.5], [-3, 0], [2.75, 2.75]] as const) {
      const value = point.evaluate({ x });
      expect(value.status === 'finite' && Math.abs(value.value - expected) < 1e-12, `mod(${x}, 3)`).toBe(true);
      const slope = dual.evaluate({ x });
      expect(slope.status === 'finite' && Math.abs(slope.value - expected) < 1e-12 && slope.gradient[0] === 1, `slope at ${x}`).toBe(true);
    }
    const box = boxes.evaluate({ x: { lo: -1, hi: -0.5 } });
    expect(box.defined).toBe(2);
    expect(box.lo).toBeLessThanOrEqual(2); expect(box.hi).toBeGreaterThanOrEqual(2.5);
    expect(box.lo).toBeGreaterThan(1.99); expect(box.hi).toBeLessThan(2.51);
    expect(point.evaluate({ x: 1 }).status).toBe('finite');
    expect(createGraphExpressionEvaluator(plan(['Mod', 3, 'x'])).evaluate({ x: 0 }).status).not.toBe('finite');
  });

  it('rounds halves to even in the point, slope and interval evaluators', () => {
    const point = createGraphExpressionEvaluator(steps); const dual = createGraphDualEvaluator(steps, ['x']);
    const boxes = createGraphIntervalEvaluator(steps);
    for (const [x, expected] of [[0.5, 0], [1.5, 2], [2.5, 2], [-2.5, -2], [-1.5, -2], [2.6, 3]] as const) {
      const value = point.evaluate({ x });
      expect(value.status === 'finite' && value.value + 0 === expected, `round(${x})`).toBe(true);
      const slope = dual.evaluate({ x });
      expect(slope.status === 'finite' && slope.value + 0 === expected && slope.gradient[0] === 0, `slope at ${x}`).toBe(true);
    }
    const box = boxes.evaluate({ x: { lo: 1.5, hi: 2.5 } });
    expect(box).toMatchObject({ lo: 2, hi: 2, defined: 2 });
  });
});
