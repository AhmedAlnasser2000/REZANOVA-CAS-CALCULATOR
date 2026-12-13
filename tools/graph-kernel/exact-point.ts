// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GRAPH-KERNEL1 K1, gate G7a: the value of a formula at one point, computed exactly from its MathJSON.
//
// This is the check of the tape writer. It shares nothing with it: not the compiled plan, not the tape, not the
// kernel. It walks the MathJSON itself with exact fractions and gives the number that the formula has at a point,
// in either reading. The corpus records these values, and the Rust test requires the exact referee's result on the
// written tape, at that point, to be this very number. A tape that computes anything else than its formula fails.
//
// The meaning of each operator is the one of today's evaluator (src/lib/graphing/evaluator): the floored remainder,
// halves rounded to the even whole number, 0⁰ = 1. Where a value is not a fraction (a square root that does not
// come out, π or e in the true reading) or the operator is not K1's, nothing is recorded for that point.
import { graphNodeOperands, graphNodeOperator, graphSymbolName } from '../../src/lib/graphing/parser/structure';

export type Fraction = { n: bigint; d: bigint };
/** A value, 'undefined' where the formula has none at the point, or null where this check does not apply. */
export type PointValue = Fraction | 'undefined' | null;

const gcd = (a: bigint, b: bigint): bigint => { while (b !== 0n) [a, b] = [b, a % b]; return a < 0n ? -a : a; };
function fraction(n: bigint, d: bigint): Fraction {
  if (d < 0n) [n, d] = [-n, -d];
  const g = gcd(n, d);
  return g === 0n ? { n: 0n, d: 1n } : { n: n / g, d: d / g };
}
const whole = (n: bigint): Fraction => ({ n, d: 1n });
const add = (a: Fraction, b: Fraction) => fraction(a.n * b.d + b.n * a.d, a.d * b.d);
const multiply = (a: Fraction, b: Fraction) => fraction(a.n * b.n, a.d * b.d);
const negate = (a: Fraction): Fraction => ({ n: -a.n, d: a.d });
const compare = (a: Fraction, b: Fraction) => { const left = a.n * b.d; const right = b.n * a.d; return left < right ? -1 : left > right ? 1 : 0; };
/** ⌊a⌋: BigInt division cuts toward zero, so a negative fraction goes one further. */
const floor = (a: Fraction) => (a.n >= 0n || a.n % a.d === 0n ? a.n / a.d : a.n / a.d - 1n);

/** The double as the fraction it is. */
export function fractionOfDouble(value: number): Fraction {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  const bits = view.getBigUint64(0);
  const biased = Number((bits >> 52n) & 0x7ffn);
  const low = bits & 0xfffffffffffffn;
  const significand = biased === 0 ? low : low + 0x10000000000000n;
  const power = (biased === 0 ? 1 : biased) - 1075;
  const magnitude = power >= 0 ? whole(significand * 2n ** BigInt(power)) : fraction(significand, 2n ** BigInt(-power));
  return bits >> 63n === 1n ? negate(magnitude) : magnitude;
}

/** A decimal as typed, as the fraction it is. */
function fractionOfDecimal(text: string): Fraction | null {
  const match = /^([+-]?)(\d+)(?:\.(\d+))?(?:[eE]([+-]?\d+))?$/u.exec(text);
  if (!match) return null;
  const tail = match[3] ?? '';
  const power = Number(match[4] ?? '0') - tail.length;
  const digits = BigInt(match[2] + tail);
  const value = power >= 0 ? whole(digits * 10n ** BigInt(power)) : fraction(digits, 10n ** BigInt(-power));
  return match[1] === '-' ? negate(value) : value;
}

/** √a when it is a fraction. */
function squareRoot(a: Fraction): Fraction | null {
  const root = (n: bigint) => {
    if (n < 2n) return n;
    let x = 1n << BigInt((n.toString(2).length + 1) >> 1);
    for (;;) { const next = (x + n / x) >> 1n; if (next >= x) return x; x = next; }
  };
  const [n, d] = [root(a.n), root(a.d)];
  return n * n === a.n && d * d === a.d ? { n, d } : null;
}

/**
 * Whether today's evaluator computes one exact number for this node: a number, a constant, and what negation,
 * absolute value, the steps, the sign, the minimum and the maximum make of such. (A sum or a product is rounded
 * outward there, so it is not one number.) A power is a whole power exactly when its exponent is such a node with
 * a whole value.
 */
function isPointNode(node: unknown): boolean {
  const operator = graphNodeOperator(node);
  if (!operator) {
    const symbol = graphSymbolName(node);
    return symbol === null || DOUBLE_CONSTANTS.has(symbol);
  }
  return POINT_OPERATORS.has(operator) && graphNodeOperands(node).every(isPointNode);
}
const POINT_OPERATORS = new Set(['Abs', 'Ceil', 'Floor', 'Max', 'Min', 'Negate', 'Round', 'Sign']);

const DOUBLE_CONSTANTS = new Map([['ExponentialE', Math.E], ['GoldenRatio', (1 + Math.sqrt(5)) / 2], ['Pi', Math.PI]]);

/**
 * The formula's value at a point. `values` gives each symbol's number (a double); `typescript` reads numbers and
 * constants as the doubles that TypeScript computes with, otherwise numbers are read as typed and a constant ends
 * the check.
 */
export function exactAtPoint(mathJson: unknown, values: ReadonlyMap<string, number>, typescript: boolean): PointValue {
  const at = (node: unknown): PointValue => {
    if (typeof node === 'number') return typescript ? fractionOfDouble(node) : fractionOfDecimal(String(node));
    if (node && typeof node === 'object' && !Array.isArray(node) && 'num' in node) {
      const text = (node as { num: unknown }).num;
      if (typeof text !== 'string') return null;
      return typescript ? fractionOfDouble(Number(text)) : fractionOfDecimal(text);
    }
    const operator = graphNodeOperator(node);
    if (!operator) {
      const symbol = graphSymbolName(node);
      if (symbol === null) return null;
      const constant = DOUBLE_CONSTANTS.get(symbol);
      if (constant !== undefined) return typescript ? fractionOfDouble(constant) : null;
      const value = values.get(symbol);
      return value === undefined ? null : fractionOfDouble(value);
    }
    const operands = graphNodeOperands(node);
    if (operator === 'Power') {
      // A whole power exactly where the exponent is one number for today's evaluator, and that number is whole.
      const [base, exponent] = operands;
      if (operands.length !== 2 || !isPointNode(exponent)) return null;
      const exponentValue = at(exponent);
      if (exponentValue === null || exponentValue === 'undefined' || exponentValue.d !== 1n) return null;
      const n = Number(exponentValue.n);
      if (!Number.isSafeInteger(n)) return null;
      const x = at(base);
      if (x === null || x === 'undefined') return x;
      if (n === 0) return whole(1n);
      if (x.n === 0n) return n > 0 ? whole(0n) : 'undefined';
      if (Math.abs(n) > 4096) return null;
      const power = BigInt(Math.abs(n));
      return n > 0 ? fraction(x.n ** power, x.d ** power) : fraction(x.d ** power, x.n ** power);
    }
    const args: Fraction[] = [];
    for (const operand of operands) {
      const value = at(operand);
      if (value === null || value === 'undefined') return value;
      args.push(value);
    }
    const [a, b] = args as [Fraction, Fraction];
    switch (operator) {
      case 'Add': return args.reduce(add);
      case 'Multiply': return args.reduce(multiply);
      case 'Negate': return negate(a);
      case 'Divide': case 'Rational': return b.n === 0n ? 'undefined' : fraction(a.n * b.d, a.d * b.n);
      case 'Abs': return a.n < 0n ? negate(a) : a;
      case 'Floor': return whole(floor(a));
      case 'Ceil': return whole(-floor(negate(a)));
      case 'Round': {
        // The nearest whole number, a half going to the even one.
        const down = floor(a);
        const rest = compare(add(a, whole(-down)), { n: 1n, d: 2n });
        return whole(rest > 0 || (rest === 0 && down % 2n !== 0n) ? down + 1n : down);
      }
      case 'Sign': return whole(a.n > 0n ? 1n : a.n < 0n ? -1n : 0n);
      case 'Min': return args.reduce((least, value) => (compare(value, least) < 0 ? value : least));
      case 'Max': return args.reduce((most, value) => (compare(value, most) > 0 ? value : most));
      case 'Mod': return b.n === 0n ? 'undefined' : add(a, negate(multiply(b, whole(floor(fraction(a.n * b.d, a.d * b.n))))));
      case 'Sqrt': return a.n < 0n ? 'undefined' : squareRoot(a);
      default: return null;
    }
  };
  return at(mathJson);
}

/** A point value as the corpus writes it: "numerator/denominator", "undefined", or "-" where the check does not apply. */
export function pointText(value: PointValue): string {
  if (value === null) return '-';
  return value === 'undefined' ? 'undefined' : `${value.n}/${value.d}`;
}
