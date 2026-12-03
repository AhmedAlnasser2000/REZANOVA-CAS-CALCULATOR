// PORT1 G1 differential vectors: runs the frozen TypeScript Integration kernel on seeded inputs and writes each
// result as canonical text, which crates/rezanova-integration/tests/vectors.rs prints the same way from Rust and
// compares byte for byte. Run from the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors.ts crates/rezanova-integration/tests/vectors/g1.tsv
// Text forms: a rational is `n` or `n/d`; a polynomial is `[c0 c1 …]` (low to high, `[]` for zero), nested for
// polynomials over Q[t]. One case per line: operation, inputs, `=>`, outputs, separated by tabs.
import { writeFileSync } from 'node:fs';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { rationalField as Q, type ExactIntegralDomain } from '../../src/lib/symbolic-engine/integration/core/field';
import { rational, type Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { PolynomialRing, type Polynomial } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import { PolynomialDomain } from '../../src/lib/symbolic-engine/integration/core/polynomial-domain';
import { pseudoDivide } from '../../src/lib/symbolic-engine/integration/core/pseudo-division';
import { extendedGcd } from '../../src/lib/symbolic-engine/integration/core/polynomial-division';
import { squareFree } from '../../src/lib/symbolic-engine/integration/core/polynomial-square-free';
import { RationalFunctionField } from '../../src/lib/symbolic-engine/integration/core/rational-function';
import { subresultants, type SubresultantCertificate } from '../../src/lib/symbolic-engine/integration/core/subresultant';
import { SquareFreeQuotientAlgebra } from '../../src/lib/symbolic-engine/integration/core/quotient-algebra';
import { quotientTrace } from '../../src/lib/symbolic-engine/integration/core/quotient-trace';
import { factorRationalPolynomial } from '../../src/lib/symbolic-engine/integration/core/factorization-rational';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors.ts <output file>');
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };
const ctx = () => new ExecutionContext(limits);
const c0 = ctx();
const x = new PolynomialRing(Q, 'x'), t = new PolynomialRing(Q, 't');
const xt = new PolynomialRing(new PolynomialDomain(t), 'x');

let seed = 20261203n;
const next = () => (seed = (seed * 1664525n + 1013904223n) % 4294967296n);
const small = (range: number) => Number(next() % BigInt(range));

const q = (v: Rational) => (v.denominator === 1n ? `${v.numerator}` : `${v.numerator}/${v.denominator}`);
const px = (p: Polynomial<Rational>) => `[${p.coefficients.map(q).join(' ')}]`;
const pxt = (p: Polynomial<Polynomial<Rational>, PolynomialDomain<Rational>>) => `[${p.coefficients.map(px).join(' ')}]`;

function randomQ(degree: number, rationals: boolean): Polynomial<Rational> {
  const cs: Rational[] = [];
  for (let i = 0; i <= degree; i++) cs.push(rational(c0, BigInt(small(11) - 5), rationals && small(3) === 0 ? BigInt(1 + small(4)) : 1n));
  if (cs[degree].numerator === 0n) cs[degree] = rational(c0, 1n);
  return x.make(c0, cs);
}
const lines: string[] = [];
const emit = (op: string, inputs: string[], outputs: string[]) => lines.push([op, ...inputs, '=>', ...outputs].join('\t'));
const certificate = <E, D extends ExactIntegralDomain<E>>(s: SubresultantCertificate<E, D>, item: (p: Polynomial<E, D>) => string,
  scalar: (v: E) => string) => [
  `${s.inputDegrees[0]},${s.inputDegrees[1]}`, s.swapped ? 'swapped' : 'kept', scalar(s.resultant),
  s.steps.map(k => [k.pseudo.exponent, scalar(k.pseudo.multiplier), item(k.pseudo.quotient), item(k.pseudo.remainder),
    scalar(k.divisor), item(k.next), k.negativePrincipal === null ? '-' : scalar(k.negativePrincipal)].join(',')).join(';') || '-',
  s.indexed.map(k => [k.index, k.kind === 'ordinary' ? 'o' : 'h', k.degree, scalar(k.principal), item(k.polynomial)].join(',')).join(';') || '-',
];

// Univariate pairs over Q, half with a planted common factor so GCDs and subresultants degenerate.
for (let i = 0; i < 40; i++) {
  const shared = i % 2 ? randomQ(1 + small(2), false) : x.one(c0);
  const a = x.multiply(c0, randomQ(small(5), i % 3 === 0), shared), b = x.multiply(c0, randomQ(small(5), i % 4 === 0), shared);
  const pd = pseudoDivide(ctx(), x, a, b);
  emit('pdiv', [px(a), px(b)], [`${pd.exponent}`, q(pd.multiplier), px(pd.quotient), px(pd.remainder)]);
  const g = extendedGcd(ctx(), x, a, b);
  emit('exgcd', [px(a), px(b)], [px(g.gcd), px(g.s), px(g.t)]);
  emit('subres', [px(a), px(b)], certificate(subresultants(ctx(), x, a, b), px, q));
  const k = new RationalFunctionField(x), f = k.make(ctx(), a, b);
  emit('fraction', [px(a), px(b)], [px(f.numerator), px(f.denominator)]);
}
// Square-free decomposition and complete factorization of products with repeated and planted factors.
for (let i = 0; i < 25; i++) {
  let p = x.constant(c0, rational(c0, BigInt(1 + small(5)), BigInt(1 + small(3))));
  for (let j = 0; j < 1 + small(3); j++) p = x.multiply(c0, p, x.power(c0, randomQ(1 + small(3), false), 1 + small(3)));
  const s = squareFree(ctx(), x, p);
  emit('squarefree', [px(p)], [q(s.scalar), s.factors.map(f => `${px(f.factor)}^${f.multiplicity}`).join(' ') || '-']);
  const r = factorRationalPolynomial(ctx(), x, p);
  if (r.kind !== 'factorization') throw new Error('nonzero product');
  const factors = r.factors.map(f => `${px(f.polynomial)}^${f.multiplicity}`).sort();
  emit('factor', [px(p)], [q(r.unit), factors.join(' ')]);
}
// Traces in Q[z]/(m) for square-free monic moduli.
for (let i = 0; i < 20; i++) {
  const m = x.make(c0, [...randomQ(1 + small(4), false).coefficients.slice(0, -1), rational(c0, 1n)]);
  if (x.degree(c0, m) < 1 || x.degree(c0, extendedGcd(c0, x, m, x.derivative(c0, m)).gcd) > 0) continue;
  const algebra = new SquareFreeQuotientAlgebra(c0, x, m), v = randomQ(small(6), true);
  emit('trace', [px(m), px(v)], [q(quotientTrace(ctx(), algebra, algebra.make(c0, v)).trace)]);
}
// The LRT shape: subresultants in x of D(x) and A(x) − t·D'(x) over Q[t], plus random bivariate pairs.
const lift = (p: Polynomial<Rational>) => xt.make(c0, p.coefficients.map(c => t.constant(c0, c)));
for (let i = 0; i < 30; i++) {
  let d = randomQ(1 + small(4), false);
  if (i % 3 === 0) d = x.multiply(c0, d, d);
  const a = randomQ(small(Math.max(x.degree(c0, d), 1)), i % 2 === 0), dd = x.derivative(c0, d);
  const n = Math.max(a.coefficients.length, dd.coefficients.length), z = t.make(c0, [rational(c0, 0n), rational(c0, 1n)]);
  const residue = xt.make(c0, Array.from({ length: n }, (_, j) => t.subtract(c0,
    t.constant(c0, a.coefficients[j] ?? rational(c0, 0n)), t.scale(c0, z, dd.coefficients[j] ?? rational(c0, 0n)))));
  emit('subres-t', [pxt(lift(d)), pxt(residue)], certificate(subresultants(ctx(), xt, lift(d), residue), pxt, px));
}
for (let i = 0; i < 15; i++) {
  const random = () => xt.make(c0, Array.from({ length: 1 + small(4) }, () => t.make(c0, Array.from({ length: 1 + small(3) }, () => rational(c0, BigInt(small(7) - 3))))));
  const a = random(), b = random();
  if (xt.isZero(c0, a) || xt.isZero(c0, b)) continue;
  emit('subres-t', [pxt(a), pxt(b)], certificate(subresultants(ctx(), xt, a, b), pxt, px));
}
writeFileSync(out, `${lines.join('\n')}\n`);
console.log(`${lines.length} vectors written to ${out}`);
