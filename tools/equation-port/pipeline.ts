// W0C-1: the TypeScript side of the base layers' polynomial vector, shared by the referee (referee.ts) and the
// benchmark (bench/ts.ts), so both run exactly the same pipeline.
import { QQ } from '../../src/lib/symbolic-engine/equation/core/algebra/domain';
import { factorQ } from '../../src/lib/symbolic-engine/equation/core/algebra/factor';
import { PolynomialRing } from '../../src/lib/symbolic-engine/equation/core/algebra/polynomial';
import { gcdQ } from '../../src/lib/symbolic-engine/equation/core/algebra/polynomial-gcd';
import { rational, type Rational } from '../../src/lib/symbolic-engine/equation/core/algebra/rational';
import { squareFree } from '../../src/lib/symbolic-engine/equation/core/algebra/square-free';
import { resultantQ } from '../../src/lib/symbolic-engine/equation/core/algebra/subresultant';
import { add, inverse, multiply, negate, power, scale, subtract } from '../../src/lib/symbolic-engine/equation/core/algebraic/arithmetic';
import {
  allRoots, compareReal, complexDecimal, realDecimal, realRoots, refineReal, signAtReal, type RootOf,
} from '../../src/lib/symbolic-engine/equation/core/algebraic/root-of';
import { ExecutionContext } from '../../src/lib/symbolic-engine/equation/core/execution';

export const Q = new PolynomialRing(QQ, 'x');
export const bits = (x: number) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0).toString(16).padStart(16, '0'); };

/**
 * Runs `f` recording V8's own float values by argument: Math.sin, Math.cos and Math.log2 (the base layers' guesses),
 * and Math.exp, log, tan, asin, acos, atan and pow (the systems solver's Newton guesses, W0C-1 PORT4). The Rust
 * harness replays a vector once with exactly these values (byte for byte: the port is faithful) and once with its own
 * correctly rounded ones (byte for byte, or by meaning where V8 is not correctly rounded; spec §1, §9). An entry is
 * [function, x bits, value bits], or for pow [function, x bits, y bits, value bits]. `2 ** y` cannot be intercepted;
 * V8 rounds it correctly on every vector here.
 */
const UNARY = ['sin', 'cos', 'log2', 'exp', 'log', 'tan', 'asin', 'acos', 'atan'] as const;
export function recordingFloats<T>(f: () => T): { value: T; v8: string[][] } {
  const table = new Map<string, string[]>();
  const original = Object.fromEntries([...UNARY, 'pow'].map(name => [name, Math[name as 'pow']])) as Record<string, (...a: number[]) => number>;
  for (const name of UNARY) {
    Math[name] = (x: number) => { const y = original[name](x); table.set(`${name}:${bits(x)}`, [name, bits(x), bits(y)]); return y; };
  }
  Math.pow = (x: number, y: number) => { const r = original.pow(x, y); table.set(`pow:${bits(x)}:${bits(y)}`, ['pow', bits(x), bits(y), bits(r)]); return r; };
  try {
    const value = f();
    return { value, v8: [...table.keys()].sort().map(k => table.get(k) as string[]) };
  } finally {
    Object.assign(Math, original);
  }
}
export const unbounded = () => new ExecutionContext({ work: Number.MAX_SAFE_INTEGER, allocation: Number.MAX_SAFE_INTEGER });
export const r = (v: Rational) => `${v.numerator}/${v.denominator}`;
export const ints = (c: readonly bigint[]) => c.map(String);
export const rats = (c: readonly Rational[]) => c.map(r);
export const root = (x: RootOf) => (x.kind === 'real'
  ? { kind: 'real', poly: ints(x.poly.coefficients), lo: r(x.lo), hi: r(x.hi) }
  : { kind: 'complex', poly: ints(x.poly.coefficients), re: r(x.re), im: r(x.im), radius: r(x.radius) });

/** Root arithmetic is recorded for polynomials up to this degree (the candidates' degree is its square). */
const ARITHMETIC_DEGREE = 4;

export type Op = 'add' | 'subtract' | 'multiply' | 'power' | 'negate' | 'inverse' | 'scale';
export const ARITH: Record<Op, (ctx: ExecutionContext, a: RootOf, b: RootOf) => RootOf> = {
  add: (ctx, a, b) => add(ctx, a, b), subtract: (ctx, a, b) => subtract(ctx, a, b), multiply: (ctx, a, b) => multiply(ctx, a, b),
  power: (ctx, a) => power(ctx, a, 2n), negate: (ctx, a) => negate(ctx, a), inverse: (ctx, a) => inverse(ctx, a),
  scale: (ctx, a) => scale(ctx, a, rational(ctx, 1n, 2n)),
};
/**
 * The root operations a polynomial's vector records: up to ARITHMETIC_DEGREE, each operation on the first and last of
 * its roots that TypeScript finishes within ARITHMETIC_TRIAL_WORK units (tried alone in a fresh context). Some do not
 * finish at all (spec §9), so the choice is made here and written into the vector, and Rust replays exactly it.
 */
const ARITHMETIC_TRIAL_WORK = 20_000_000;
export function arithmeticOps(coefficients: readonly bigint[]): Op[] {
  if (coefficients.length - 1 > ARITHMETIC_DEGREE) return [];
  return (Object.keys(ARITH) as Op[]).filter(op => {
    const ctx = new ExecutionContext({ work: ARITHMETIC_TRIAL_WORK, allocation: Number.MAX_SAFE_INTEGER });
    try {
      const all = allRoots(ctx, Q.make(ctx, coefficients.map(c => rational(ctx, c))));
      if (!all.length) return false;
      ARITH[op](ctx, all[0].root, all[all.length - 1].root);
      return true;
    } catch (e) {
      if (String(e).includes('stopped: work')) return false;
      if (op === 'inverse' && String(e).includes('inverse of zero')) return true;
      throw e;
    }
  });
}

export function polynomialVector(coefficients: readonly bigint[], ops: readonly Op[]) {
  const ctx = unbounded();
  const q = Q.make(ctx, coefficients.map(c => rational(ctx, c)));
  const sf = squareFree(ctx, Q, q);
  const fq = factorQ(ctx, Q, q);
  const d = Q.derivative(ctx, q);
  const g = gcdQ(ctx, Q, q, d);
  const res = resultantQ(ctx, Q, q, d);
  const real = realRoots(ctx, q).map(({ root: x, multiplicity }) => {
    const refined = refineReal(ctx, x, rational(ctx, 1n, 1n << 64n));
    return { ...root(x), m: multiplicity, refined: [r(refined.lo), r(refined.hi)], d6: realDecimal(ctx, x, 6), d12: realDecimal(ctx, x, 12),
      sign: signAtReal(ctx, d, x) };
  });
  const rr = realRoots(ctx, q).map(w => w.root);
  const cmp = rr.slice(1).map((x, i) => compareReal(ctx, rr[i], x));
  const all = allRoots(ctx, q);
  const complex = all.filter(w => w.root.kind === 'complex').map(w => {
    const [re, im] = (() => { const v = complexDecimal(ctx, w.root as Extract<RootOf, { kind: 'complex' }>, 6); return [v.re, v.im]; })();
    return { ...root(w.root), m: w.multiplicity, d6: [re, im] };
  });
  const arith: unknown[] = [];
  for (const op of ops) {
    const a = all[0].root, b = all[all.length - 1].root;
    arith.push(op === 'inverse' && a.poly.coefficients.length === 2 && a.poly.coefficients[0] === 0n ? null : root(ARITH[op](ctx, a, b)));
  }
  return {
    sf: { unit: r(sf.unit), factors: sf.factors.map(f => ({ factor: rats(f.factor.coefficients), m: f.multiplicity })) },
    factors: { unit: r(fq.unit), factors: fq.factors.map(f => ({ factor: ints(f.factor.coefficients), m: f.multiplicity })) },
    gcd: rats(g.coefficients), res: r(res), real, cmp, complex, arith,
  };
}

