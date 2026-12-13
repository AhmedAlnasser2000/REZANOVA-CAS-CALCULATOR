// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G2a differential vectors: runs the frozen TypeScript kernel's Q(x) building blocks on every input PORT3's kernel
// tests pass them (corpus-g2a.json, captured by temporary hooks) and on seeded inputs, and writes the results as canonical
// text, which crates/rezanova-integration/tests/vectors_g2a.rs reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-g2a.ts crates/rezanova-integration/tests/vectors/g2a.tsv
// One case per line, tab-separated: operation, inputs, `=>`, outputs; a failure is `error:<code>`. A rational is `n` or
// `n/d`, a polynomial `[c0 c1 …]`, an element of Q(x) `[num]/[den]`, a list of rationals `a,b,…` (`-` when empty).
// Operations:
// - introots: the positive integer roots, ascending (`positiveIntegerRoots`);
// - ratfactor: the unit and the factors with multiplicities, in order (`factorRationalPolynomial`);
// - rde: the universal denominator, the degree bound, and the solutions of y′ + a·y = b (`solveRationalRde`);
// - limited: the family of constants and antiderivatives (`solveRationalLimitedIntegration`);
// - paramrde: the universal denominator, the degree bound and the family (`solveRationalParametricRde`);
// - logrel: the factors, the radical relations and the independence nullspace
//   (`solveRationalLogarithmicDerivativeRelations`).
import { readFileSync, writeFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { DifferentialField, type DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { rationalField as Qf } from '../../src/lib/symbolic-engine/integration/core/field';
import { rational, type Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { PolynomialRing } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import { positiveIntegerRoots } from '../../src/lib/symbolic-engine/integration/core/rde-integer-roots';
import { factorRationalPolynomial } from '../../src/lib/symbolic-engine/integration/core/factorization-rational';
import { solveRationalRde } from '../../src/lib/symbolic-engine/integration/core/rational-rde';
import { solveRationalLimitedIntegration } from '../../src/lib/symbolic-engine/integration/core/rational-limited-integration';
import { solveRationalParametricRde } from '../../src/lib/symbolic-engine/integration/core/rational-parametric-rde';
import { solveRationalLogarithmicDerivativeRelations } from '../../src/lib/symbolic-engine/integration/core/rational-logarithmic-relations';
import { rdeDomain } from '../../src/lib/symbolic-engine/integration/core/rde-algebra';
import { INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { px, q, pqe, qxe } from './text';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors-g2a.ts <output file>');
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };
const ctx = () => new ExecutionContext(limits);
const c0 = ctx();
const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };
const base = DifferentialField.rationals(c0, INTEGRATION_BOUNDS);
const K = DifferentialField.rationalFunctions(c0, base, 'x', INTEGRATION_BOUNDS);
const orders = rdeDomain(c0, K).orders;
const qx = new PolynomialRing(Qf, 'x');
const list = (items: string[]) => items.join(',') || '-';
const rationals = (vs: readonly Rational[]) => list(vs.map(q));

function parseRational(text: string): Rational {
  const [n, d] = text.split('/');
  return rational(c0, BigInt(n), BigInt(d ?? '1'));
}
const parseCoefficients = (text: string) => (text.slice(1, -1).trim() ? text.slice(1, -1).trim().split(/\s+/u).map(parseRational) : []);
const scalarPoly = (ring: PolynomialRing<E>, text: string) => ring.make(c0, parseCoefficients(text).map(v => base.scalar(c0, v)));
function parseQx(text: string): E {
  const cut = text.indexOf(']/[');
  const ring = K.fractions!.ring;
  return K.fraction(c0, K.fractions!.make(c0, scalarPoly(ring, text.slice(0, cut + 1)), scalarPoly(ring, text.slice(cut + 2))));
}

const lines: string[] = [];
function emit(op: string, inputs: string[], run: () => string[]) {
  let outputs: string[];
  try { outputs = run(); } catch (e) { outputs = [code(e)]; }
  lines.push([op, ...inputs, '=>', ...outputs].join('\t'));
}
function introots(p: string) {
  emit('introots', [p], () => [list(positiveIntegerRoots(ctx(), orders, scalarPoly(orders, p)).roots.map(String))]);
}
function ratfactor(p: string) {
  emit('ratfactor', [p], () => {
    const r = factorRationalPolynomial(ctx(), qx, qx.make(c0, parseCoefficients(p)));
    if (r.kind !== 'factorization') return ['zero'];
    return [q(r.unit), r.factors.map(f => `${px(f.polynomial)}^${f.multiplicity}`).join(';') || '-'];
  });
}
function rde(a: string, b: string) {
  emit('rde', [a, b], () => {
    const r = solveRationalRde(ctx(), K, parseQx(a), parseQx(b));
    const head = [pqe(r.denominator.denominator), `${r.degree.bound}`, r.kind];
    if (!r.solution) return head;
    return [...head, qxe(r.solution.particular), r.solution.homogeneous.map(qxe).join(';') || '-'];
  });
}
function limited(f: string, generators: string[]) {
  emit('limited', [f, generators.join(';') || '-'], () => {
    const r = solveRationalLimitedIntegration(ctx(), K, parseQx(f), generators.map(parseQx));
    if (r.kind !== 'solutions') return [r.kind];
    const pair = (p: {coefficients: readonly Rational[]; primitive: E}) => `${rationals(p.coefficients)}|${qxe(p.primitive)}`;
    return [r.kind, pair(r.family.particular), r.family.directions.map(pair).join(';') || '-'];
  });
}
function paramrde(a: string, b: string, forcing: string[]) {
  emit('paramrde', [a, b, forcing.join(';') || '-'], () => {
    const r = solveRationalParametricRde(ctx(), K, parseQx(a), parseQx(b), forcing.map(parseQx));
    const head = [pqe(r.denominator.denominator), `${r.polynomial.degree.bound}`, r.kind];
    if (!r.family) return head;
    const pair = (p: {coefficients: readonly Rational[]; value: E}) => `${rationals(p.coefficients)}|${qxe(p.value)}`;
    return [...head, pair(r.family.particular), r.family.directions.map(pair).join(';') || '-'];
  });
}
function logrel(inputs: string[]) {
  emit('logrel', [inputs.join(';') || '-'], () => {
    const r = solveRationalLogarithmicDerivativeRelations(ctx(), K, inputs.map(parseQx), INTEGRATION_BOUNDS);
    const basis = r.basis.map(b => `${rationals(b.coefficients)}|${rationals(b.valuations)}|${b.index}|${list(b.powers.map(String))}`);
    const independence = r.independence.kind === 'consistent' ? r.independence.nullspace.map(rationals) : ['inconsistent'];
    return [r.factors.map(f => pqe(f.polynomial)).join(';') || '-', basis.join(';') || '-', independence.join(';') || '-'];
  });
}

// The captured corpus.
const corpus = JSON.parse(readFileSync(new URL('./corpus-g2a.json', import.meta.url), 'utf8')) as {cases: Record<string, string | string[]>[]};
for (const c of corpus.cases) {
  if (c.kind === 'introots') introots(c.p as string);
  else if (c.kind === 'ratfactor') ratfactor(c.p as string);
  else if (c.kind === 'rde') rde(c.a as string, c.b as string);
  else if (c.kind === 'limited') limited(c.f as string, c.generators as string[]);
  else if (c.kind === 'paramrde') paramrde(c.a as string, c.b as string, c.forcing as string[]);
  else if (c.kind === 'logrel') logrel(c.inputs as string[]);
}

// Seeded inputs: small integer polynomials and elements of Q(x) with planted structure.
let seed = 20261205n;
const next = () => (seed = (seed * 1664525n + 1013904223n) % 4294967296n);
const small = (range: number) => Number(next() % BigInt(range));
const poly = (degree: number) => `[${Array.from({ length: degree + 1 }, (_, i) => i === degree ? 1 + small(3) : small(9) - 4).join(' ')}]`;
const linear = (r: number) => `[${-r} 1]`;
function times(a: string, b: string) {
  return px(qx.multiply(c0, qx.make(c0, parseCoefficients(a)), qx.make(c0, parseCoefficients(b))));
}
const element = (num: string, den: string) => qxe(parseQx(`${num}/${den}`));
for (let i = 0; i < 30; i++) {
  let p = poly(small(3));
  for (let j = 0; j < 1 + small(3); j++) p = times(p, linear(small(31) - 10));
  introots(p); ratfactor(p);
}
for (let i = 0; i < 25; i++) {
  // Simple poles of a with integer residues make the resonance branch run.
  const n = small(7) - 2, a = element(`[${n} ${small(3)}]`, `[0 1]`), b = element(poly(small(3)), small(2) ? '[1]' : `[0 0 1]`);
  rde(a, b);
  const forcing = Array.from({ length: small(3) }, () => element(poly(small(2)), small(2) ? '[1]' : '[0 1]'));
  paramrde(a, b, forcing);
}
for (let i = 0; i < 25; i++) {
  const d = times(linear(small(9) - 4), small(2) ? linear(small(9) - 4) : '[1 0 1]');
  const f = element(poly(small(2)), times(d, small(2) ? '[1]' : d));
  const generators = Array.from({ length: small(4) }, () => element(poly(small(2)), small(2) ? d : linear(small(9) - 4)));
  limited(f, generators);
}
for (let i = 0; i < 25; i++) {
  const inputs = Array.from({ length: 1 + small(3) }, () => {
    const d = times(linear(small(9) - 4), small(2) ? linear(small(9) - 4) : poly(2));
    return element(small(2) ? px(qx.derivative(c0, qx.make(c0, parseCoefficients(d)))) : poly(small(2)), d);
  });
  logrel(inputs);
}

writeFileSync(out, `${lines.join('\n')}\n`);
console.log(`${lines.length} vectors written to ${out}`);
