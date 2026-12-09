// W0C-1 PORT1: the base layers' parity vectors (docs/architecture/equation/w0c1-port-spec.md §5, §8). The frozen
// TypeScript engine (the referee) computes each vector; Rust must reproduce the expected text byte for byte
// (crates/rezanova-equation/tests/vectors.rs natively, tools/equation-port/wasm-parity.mjs in WebAssembly).
//   vite-node tools/equation-port/referee.ts
// Reads tools/equation-port/polynomials.txt (harvest.mjs) and writes crates/rezanova-equation/tests/vectors/base.tsv,
// one vector per line: name, operation, input JSON, expected JSON (tab-separated). Integers are decimal strings,
// rationals "n/d", floats their IEEE bits in hex. Each vector runs in a fresh unbounded context, in one sequence of
// calls the Rust harness repeats (so the refinement cache answers alike).
import { readFileSync, writeFileSync } from 'node:fs';
import { iextgcd, iroot, perfectPower } from '../../src/lib/symbolic-engine/equation/core/algebra/integer';
import { determinant, solveLinear, type LinearSolution } from '../../src/lib/symbolic-engine/equation/core/algebra/linear';
import { rationalReconstruct } from '../../src/lib/symbolic-engine/equation/core/algebra/modular';
import { type Polynomial } from '../../src/lib/symbolic-engine/equation/core/algebra/polynomial';
import { extendedGcdQ } from '../../src/lib/symbolic-engine/equation/core/algebra/polynomial-gcd';
import { rational, type Rational } from '../../src/lib/symbolic-engine/equation/core/algebra/rational';
import { cyclotomic, eulerPhi } from '../../src/lib/symbolic-engine/equation/core/algebraic/cyclotomic';
import { Q, bits, recordingFloats, unbounded, r, ints, rats, arithmeticOps, polynomialVector } from './pipeline';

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
