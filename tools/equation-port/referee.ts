// W0C-1 PORT1: the base layers' parity vectors (docs/architecture/equation/w0c1-port-spec.md §5, §8). The frozen
// TypeScript engine (the referee) computes each vector; Rust must reproduce the expected text byte for byte
// (crates/rezanova-equation/tests/vectors.rs natively, tools/equation-port/wasm-parity.mjs in WebAssembly).
//   vite-node tools/equation-port/referee.ts
// Reads tools/equation-port/polynomials.txt (harvest.mjs) and writes crates/rezanova-equation/tests/vectors/base.tsv,
// one vector per line: name, operation, input JSON, expected JSON (tab-separated). Integers are decimal strings,
// rationals "n/d", floats their IEEE bits in hex. Each vector runs in a fresh unbounded context, in one sequence of
// calls the Rust harness repeats (so the refinement cache answers alike).
import { readFileSync, writeFileSync } from 'node:fs';
import { QQ } from '../../src/lib/symbolic-engine/equation/core/algebra/domain';
import { factorQ } from '../../src/lib/symbolic-engine/equation/core/algebra/factor';
import { iextgcd, iroot, perfectPower } from '../../src/lib/symbolic-engine/equation/core/algebra/integer';
import { determinant, solveLinear, type LinearSolution } from '../../src/lib/symbolic-engine/equation/core/algebra/linear';
import { rationalReconstruct } from '../../src/lib/symbolic-engine/equation/core/algebra/modular';
import { PolynomialRing, type Polynomial } from '../../src/lib/symbolic-engine/equation/core/algebra/polynomial';
import { gcdQ, extendedGcdQ } from '../../src/lib/symbolic-engine/equation/core/algebra/polynomial-gcd';
import { rational, type Rational } from '../../src/lib/symbolic-engine/equation/core/algebra/rational';
import { squareFree } from '../../src/lib/symbolic-engine/equation/core/algebra/square-free';
import { resultantQ } from '../../src/lib/symbolic-engine/equation/core/algebra/subresultant';
import { add, inverse, multiply, negate, power, scale, subtract } from '../../src/lib/symbolic-engine/equation/core/algebraic/arithmetic';
import { cyclotomic, eulerPhi } from '../../src/lib/symbolic-engine/equation/core/algebraic/cyclotomic';
import {
  allRoots, compareReal, complexDecimal, realDecimal, realRoots, refineReal, signAtReal, type RootOf,
} from '../../src/lib/symbolic-engine/equation/core/algebraic/root-of';
import { ExecutionContext } from '../../src/lib/symbolic-engine/equation/core/execution';

const Q = new PolynomialRing(QQ, 'x');
const bits = (x: number) => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0).toString(16).padStart(16, '0'); };

/**
 * Runs `f` recording V8's own Math.sin, Math.cos and Math.log2 values (by argument). The Rust harness replays a
 * polynomial vector once with exactly these values (byte for byte: the port is faithful) and once with its own
 * correctly rounded ones (byte for byte, or by meaning where V8 is not correctly rounded; spec §1, §9). `2 ** y`
 * cannot be intercepted; V8 rounds it correctly on every vector here.
 */
function recordingFloats<T>(f: () => T): { value: T; v8: [string, string, string][] } {
  const table = new Map<string, [string, string, string]>();
  const original = { sin: Math.sin, cos: Math.cos, log2: Math.log2 };
  for (const name of ['sin', 'cos', 'log2'] as const) {
    Math[name] = (x: number) => { const y = original[name](x); table.set(`${name}:${bits(x)}`, [name, bits(x), bits(y)]); return y; };
  }
  try {
    const value = f();
    return { value, v8: [...table.keys()].sort().map(k => table.get(k) as [string, string, string]) };
  } finally {
    Object.assign(Math, original);
  }
}
const unbounded = () => new ExecutionContext({ work: Number.MAX_SAFE_INTEGER, allocation: Number.MAX_SAFE_INTEGER });
const r = (v: Rational) => `${v.numerator}/${v.denominator}`;
const ints = (c: readonly bigint[]) => c.map(String);
const rats = (c: readonly Rational[]) => c.map(r);
const root = (x: RootOf) => (x.kind === 'real'
  ? { kind: 'real', poly: ints(x.poly.coefficients), lo: r(x.lo), hi: r(x.hi) }
  : { kind: 'complex', poly: ints(x.poly.coefficients), re: r(x.re), im: r(x.im), radius: r(x.radius) });

/** Root arithmetic is recorded for polynomials up to this degree (the candidates' degree is its square). */
const ARITHMETIC_DEGREE = 4;

type Op = 'add' | 'subtract' | 'multiply' | 'power' | 'negate' | 'inverse' | 'scale';
const ARITH: Record<Op, (ctx: ExecutionContext, a: RootOf, b: RootOf) => RootOf> = {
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
function arithmeticOps(coefficients: readonly bigint[]): Op[] {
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

function polynomialVector(coefficients: readonly bigint[], ops: readonly Op[]) {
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

/** A deterministic generator (mulberry32) for the seeded vectors. */
function generator(seed: number) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6d2b79f5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}
const rand = generator(20261207);
const int = (lo: number, hi: number) => lo + Math.floor(rand() * (hi - lo + 1));
const bigOf = (bits: number) => { let v = 0n; for (let i = 0; i < bits; i += 30) v = (v << 30n) | BigInt(int(0, (1 << 30) - 1)); return v >> BigInt(Math.max(0, Math.ceil(bits / 30) * 30 - bits)); };
const signed = (bits: number) => (rand() < 0.5 ? -bigOf(bits) : bigOf(bits));

const lines: string[] = [];
let last = performance.now();
const emit = (name: string, op: string, input: unknown, output: unknown) => {
  const now = performance.now();
  if (process.env.REFEREE_TIMING) process.stderr.write(`${name}\t${Math.round(now - last)} ms\n`);
  last = now;
  const text = [name, op, JSON.stringify(input), JSON.stringify(output)];
  for (const t of text) if (/[\t\n]/u.test(t)) throw new Error(`a tab or newline in ${name}`);
  lines.push(text.join('\t'));
};

// The corpus's polynomials (rows and answers).
const corpus = readFileSync('tools/equation-port/polynomials.txt', 'utf8').split('\n').filter(Boolean).map(l => l.split('\t')[1].split(',').map(BigInt));
const polynomial = (name: string, c: readonly bigint[]) => {
  const ops = arithmeticOps(c);
  const { value, v8 } = recordingFloats(() => polynomialVector(c, ops));
  emit(name, 'poly', { p: ints(c), ops, v8 }, value);
};
corpus.forEach((c, i) => polynomial(`corpus-${i}`, c));

// Seeded polynomials: products of small random factors (repeated factors included), and large coefficients.
for (let i = 0; i < 60; i++) {
  const ctx = unbounded();
  let p: Polynomial<Rational> = Q.one(ctx);
  for (let k = int(1, 3); k > 0; k--) {
    const f = Q.make(ctx, Array.from({ length: int(2, 4) }, () => rational(ctx, BigInt(int(-9, 9)))));
    if (Q.degree(ctx, f) < 1) continue;
    p = Q.power(ctx, Q.multiply(ctx, p, f), 1);
    if (rand() < 0.3) p = Q.multiply(ctx, p, f);
  }
  if (Q.degree(ctx, p) < 1) continue;
  const c = p.coefficients.map(v => v.numerator);
  polynomial(`seeded-product-${i}`, c);
}
for (let i = 0; i < 20; i++) {
  const c = Array.from({ length: int(2, 7) }, () => signed(int(40, 200)));
  if (c[c.length - 1] === 0n) c[c.length - 1] = 1n;
  polynomial(`seeded-large-${i}`, c);
}

// Integers.
for (let i = 0; i < 80; i++) {
  const ctx = unbounded(), a = signed(int(1, 600)), b = signed(int(1, 600));
  const e = iextgcd(ctx, a, b);
  emit(`iextgcd-${i}`, 'iextgcd', [String(a), String(b)], [String(e.g), String(e.s), String(e.t)]);
  const n = bigOf(int(2, 900)), k = int(1, 40);
  emit(`iroot-${i}`, 'iroot', [String(n), k], String(iroot(ctx, n, k)));
  const base = BigInt(int(2, 50)), m = n < 2n ? 2n : rand() < 0.5 ? base ** BigInt(int(2, 30)) : n;
  const pp = perfectPower(ctx, m);
  emit(`perfect-power-${i}`, 'perfect_power', String(m), [String(pp.root), pp.exponent]);
  const modulus = bigOf(int(8, 200)) + 2n, u = bigOf(int(1, 200));
  const rec = rationalReconstruct(ctx, u, modulus);
  emit(`reconstruct-${i}`, 'rational_reconstruct', [String(u), String(modulus)], rec ? r(rec) : null);
}

// Extended gcds over ℚ.
for (let i = 0; i < 30; i++) {
  const ctx = unbounded();
  const a = Q.make(ctx, Array.from({ length: int(1, 6) }, () => rational(ctx, BigInt(int(-30, 30)), BigInt(int(1, 9)))));
  const b = Q.make(ctx, Array.from({ length: int(1, 6) }, () => rational(ctx, BigInt(int(-30, 30)), BigInt(int(1, 9)))));
  if (Q.isZero(ctx, a) && Q.isZero(ctx, b)) continue;
  const e = extendedGcdQ(ctx, Q, a, b);
  emit(`egcd-${i}`, 'extended_gcd_q', [rats(a.coefficients), rats(b.coefficients)], { gcd: rats(e.gcd.coefficients), s: rats(e.s.coefficients), t: rats(e.t.coefficients) });
}

// Linear algebra.
const solution = (s: LinearSolution) => (s.kind === 'consistent'
  ? { kind: s.kind, rank: s.rank, pivots: [...s.pivots], particular: rats(s.particular), nullspace: s.nullspace.map(rats) }
  : { kind: s.kind, rank: s.rank, witness: rats(s.witness) });
for (let i = 0; i < 40; i++) {
  const ctx = unbounded(), rows = int(1, 5), cols = int(1, 5);
  const a = Array.from({ length: rows }, () => Array.from({ length: cols }, () => (rand() < 0.3 ? rational(ctx, 0n) : rational(ctx, BigInt(int(-20, 20)), BigInt(int(1, 6))))));
  if (rand() < 0.3 && rows > 1) a[rows - 1] = a[0].map(v => v);
  const b = Array.from({ length: rows }, () => rational(ctx, BigInt(int(-20, 20)), BigInt(int(1, 4))));
  emit(`linear-${i}`, 'solve_linear', { a: a.map(rats), b: rats(b) }, solution(solveLinear(ctx, a, b)));
  if (rows === cols) emit(`determinant-${i}`, 'determinant', a.map(rats), r(determinant(ctx, a)));
}

// Cyclotomic polynomials and totients.
for (const n of [1, 2, 3, 4, 5, 6, 8, 9, 12, 15, 16, 18, 20, 24, 30, 36, 42, 60, 64, 90, 105, 120, 210]) {
  const ctx = unbounded();
  emit(`cyclotomic-${n}`, 'cyclotomic', String(n), { phi: ints(cyclotomic(ctx, BigInt(n)).coefficients), totient: String(eulerPhi(ctx, BigInt(n))) });
}

// Floats: the guesses' functions, bit for bit (the arguments complex isolation produces, and random ones).
const float = (name: string, f: string, x: number, y: number) => emit(name, 'float', { f, x: bits(x) }, bits(y));
let fi = 0;
for (let n = 1; n <= 120; n++) {
  for (let k = 0; k < n; k++) {
    const theta = (2 * Math.PI * k) / n + 0.4;
    float(`float-${fi++}`, 'sin', theta, Math.sin(theta));
    float(`float-${fi++}`, 'cos', theta, Math.cos(theta));
  }
}
for (let i = 0; i < 400; i++) {
  const x = (rand() - 0.5) * 2 ** int(-30, 60);
  float(`float-${fi++}`, 'sin', x, Math.sin(x));
  float(`float-${fi++}`, 'cos', x, Math.cos(x));
  const p = rand() * 2 ** int(-60, 200);
  if (p > 0) float(`float-${fi++}`, 'log2', p, Math.log2(p));
  const y = (rand() - 0.5) * 2 ** int(-20, 11);
  float(`float-${fi++}`, 'exp2', y, 2 ** y);
}

writeFileSync('crates/rezanova-equation/tests/vectors/base.tsv', `${lines.join('\n')}\n`);
console.log(`referee: ${lines.length} vectors (${corpus.length} corpus polynomials)`);
