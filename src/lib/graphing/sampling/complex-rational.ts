// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  coprimeFactors, exactGraphPolynomial, gIsZero, gNeg, polyAdd, polyMul,
  type GraphExactPolynomial, type GraphPolynomialPower,
} from './complex-polynomial';
import { polynomialRoots, substituteParameters, type GraphComplexRoot } from './complex-roots';

// Every zero and pole of a quotient of polynomials in z, once each, with how often it counts. The formula is written
// as exact factors that share no root and repeat none, so the count is a factor's power and never a guess from digits
// that look alike. A root without a closed form is a number with a disc that is proved to hold it and no other.

export type GraphRationalPoint = {
  root: GraphComplexRoot;
  /** How often it counts: positive for a zero, negative for a pole. */
  order: number;
  /** The true point lies within this distance; 0 when `root.parts` gives it exactly. Null when that is not proved. */
  radius: number | null;
  /** The point is proved to lie on the real axis. */
  real: boolean;
};

const one = exactGraphPolynomial(1)!;
const isZero = (poly: GraphExactPolynomial) => poly.length === 1 && gIsZero(poly[0]!);

function multiplied(product: readonly GraphPolynomialPower[]): GraphExactPolynomial | null {
  let out: GraphExactPolynomial | null = one;
  for (const { poly, power } of product) for (let count = 0; count < power; count += 1) { out = out && polyMul(out, poly); if (!out) return null; }
  return out;
}

/** The formula as a product of polynomials with positive and negative powers, or null when it is not one. */
function rationalFactors(node: unknown): GraphPolynomialPower[] | null {
  if (Array.isArray(node)) {
    const [head, ...operands] = node as [string, ...unknown[]];
    const inner = () => { const list = operands.map(rationalFactors); return list.every((entry) => entry !== null) ? list : null; };
    if (head === 'Multiply') return inner()?.flat() ?? null;
    if (head === 'Negate' && operands.length === 1) { const part = rationalFactors(operands[0]); return part && [{ poly: one.map(gNeg), power: 1 }, ...part]; }
    if (head === 'Divide' && operands.length === 2) {
      const [above, below] = inner() ?? []; if (!above || !below) return null;
      return [...above, ...below.map(({ poly, power }) => ({ poly, power: -power }))];
    }
    const exponent = operands[1];
    if (head === 'Power' && typeof exponent === 'number' && Number.isInteger(exponent) && Math.abs(exponent) <= 64) {
      return rationalFactors(operands[0])?.map(({ poly, power }) => ({ poly, power: power * exponent })) ?? null;
    }
    if ((head === 'Add' || head === 'Subtract') && !exactGraphPolynomial(node)) {
      // A sum of fractions over their common denominator.
      let above: GraphExactPolynomial | null = null; let below: GraphExactPolynomial = one;
      for (const [index, factors] of (inner() ?? []).entries()) {
        const n = multiplied(factors.filter(({ power }) => power > 0));
        const d = multiplied(factors.filter(({ power }) => power < 0).map(({ poly, power }) => ({ poly, power: -power })));
        if (!n || !d) return null;
        const signed = head === 'Subtract' && index > 0 ? n.map(gNeg) : n;
        const left: GraphExactPolynomial | null = above ? polyMul(above, d) : signed; const right: GraphExactPolynomial | null = above ? polyMul(signed, below) : null;
        const both: GraphExactPolynomial | null = above ? polyMul(below, d) : d;
        if (!left || !both || (above && !right)) return null;
        above = right ? polyAdd(left, right) : left; below = both;
      }
      return above && [{ poly: above, power: 1 }, { poly: below, power: -1 }];
    }
  }
  const poly = exactGraphPolynomial(node);
  return poly && [{ poly, power: 1 }];
}

type Whole = { re: bigint; im: bigint };
const size = ({ re, im }: Whole) => re * re + im * im;

/** A double as m / 2^places, exactly. */
function dyadic(value: number, places: number): bigint {
  let [mantissa, exponent] = [value, 0];
  while (!Number.isInteger(mantissa)) { mantissa *= 2; exponent += 1; }
  return BigInt(mantissa) << BigInt(places - exponent);
}
function placesOf(value: number) { let places = 0; for (let rest = value; !Number.isInteger(rest); rest *= 2) places += 1; return places; }

/** √(a/b), rounded up. */
function rootAbove(a: bigint, b: bigint) {
  if (a === 0n) return 0;
  const shift = Math.max(0, 2 * Math.ceil((120 + b.toString(2).length - a.toString(2).length) / 2));
  const quotient = (a << BigInt(shift)) / b + 1n;
  const excess = Math.max(0, 2 * Math.ceil((quotient.toString(2).length - 1000) / 2));
  return Math.sqrt(Number((quotient >> BigInt(excess)) + 1n)) * 2 ** ((excess - shift) / 2) * (1 + 1e-15);
}

/**
 * How far the polynomial's nearest root can be from z, and p(z)/p′(z). The distance is n·|p(z)/p′(z)|: for
 * p′/p = Σ 1/(z − root), so |p′/p| is at most n over the distance to the nearest root. p and p′ are exact at the double z.
 */
function exactStep(poly: GraphExactPolynomial, z: { re: number; im: number }): { within: number; ratio: { re: number; im: number } } | null {
  if (!Number.isFinite(z.re) || !Number.isFinite(z.im)) return null;
  const common = poly.reduce((product, { re, im }) => { let out = product; for (const { d } of [re, im]) if (out % d !== 0n) out *= d; return out; }, 1n);
  const whole = poly.map(({ re, im }): Whole => ({ re: (re.n * common) / re.d, im: (im.n * common) / im.d }));
  const places = Math.max(placesOf(z.re), placesOf(z.im)); const at = { re: dyadic(z.re, places), im: dyadic(z.im, places) };
  const times = (a: Whole): Whole => ({ re: a.re * at.re - a.im * at.im, im: a.re * at.im + a.im * at.re });
  const degree = poly.length - 1;
  let value = whole[degree]!; let slope: Whole = { re: 0n, im: 0n }; let scale = 0n;
  for (let index = degree - 1; index >= 0; index -= 1) {
    scale += BigInt(places);
    const moved = times(slope); slope = { re: moved.re + value.re, im: moved.im + value.im };
    const next = times(value); value = { re: next.re + (whole[index]!.re << scale), im: next.im + (whole[index]!.im << scale) };
  }
  // value = p(z)·2^(places·n), slope = p′(z)·2^(places·(n − 1)).
  const steep = size(slope); if (steep === 0n) return null;
  const part = (n: bigint) => { const within = rootAbove(n * n, (steep * steep) << BigInt(2 * places)); return n < 0n ? -within : within; };
  return {
    within: rootAbove(BigInt(degree * degree) * size(value), steep << BigInt(2 * places)),
    ratio: { re: part(value.re * slope.re + value.im * slope.im), im: part(value.im * slope.re - value.re * slope.im) },
  };
}

/** The roots of a polynomial without repeated roots, each with its disc. */
function separateRoots(poly: GraphExactPolynomial): Array<Omit<GraphRationalPoint, 'order'>> {
  // A disc round a point of the real axis that holds one root of a real polynomial holds its conjugate too: the root is real.
  const real = poly.every(({ im }) => im.n === 0n);
  const placed = (z: { re: number; im: number }) => (real && Math.abs(z.im) < 1e-9 * Math.max(1, Math.abs(z.re)) ? { re: z.re, im: 0 } : z);
  const found = polynomialRoots(poly).map((root) => ({ root: root.parts ? root : { ...root, ...placed(root) }, radius: root.parts ? 0 : Number.POSITIVE_INFINITY }));
  // As many discs as roots, none touching another: each holds exactly one.
  const apart = () => found.every(({ root, radius }, at) => found.every((other, index) => index >= at
    || Math.hypot(other.root.re - root.re, other.root.im - root.im) * (1 - 1e-12) > other.radius + radius));
  // Aberth's steps with p/p′ from exact values, until the discs are apart and shrink no more.
  for (let sweep = 0, moving = true; moving && sweep < 100; sweep += 1) {
    const settled = apart(); moving = !settled;
    for (const entry of found) {
      const { root } = entry; const step = root.parts ? null : exactStep(poly, root); if (!step) continue;
      const sum = { re: 0, im: 0 };
      for (const other of found) if (other !== entry) {
        const [re, im] = [root.re - other.root.re, root.im - other.root.im]; const size = re * re + im * im;
        sum.re += re / size; sum.im -= im / size;
      }
      const { ratio } = step; const [re, im] = [1 - (ratio.re * sum.re - ratio.im * sum.im), -(ratio.re * sum.im + ratio.im * sum.re)]; const size = re * re + im * im;
      const next = placed({ re: root.re - (ratio.re * re + ratio.im * im) / size, im: root.im - (ratio.im * re - ratio.re * im) / size });
      const closer = Number.isFinite(next.re) && Number.isFinite(next.im) ? exactStep(poly, next) : null;
      entry.radius = step.within;
      if (!closer || (settled && closer.within >= step.within)) continue;
      entry.root = { ...root, ...next }; entry.radius = closer.within;
      moving ||= closer.within < step.within / 2;
    }
  }
  const proved = apart();
  return found.map(({ root, radius }) => ({ root, radius: proved ? radius : null, real: real && proved && root.im === 0 }));
}

/** All zeros and poles of a quotient of polynomials in z, or null when the formula is not one (or is 0 everywhere). */
export function graphRationalPoints(mathJson: unknown, parameters: Readonly<Record<string, number>>): GraphRationalPoint[] | null {
  const product = rationalFactors(substituteParameters(mathJson, parameters));
  if (!product || product.some(({ poly }) => isZero(poly))) return null;
  return coprimeFactors(product).flatMap(({ poly, power }) => separateRoots(poly).map((entry) => ({ ...entry, order: power })));
}
