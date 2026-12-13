// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G1 differential vectors: runs the frozen TypeScript Integration kernel's factorization helpers on seeded
// inputs and writes the results as canonical text, which crates/rezanova-integration/tests/vectors_factor_g1.rs
// reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-factor-g1.ts crates/rezanova-integration/tests/vectors/factor-g1.tsv
// One case per line, tab-separated: operation, inputs, `=>`, outputs; a failure is `error:<code>`. A multivariate
// polynomial over Q is `<p.q:c|…>` in the ring's term order (`<>` for zero), an integer polynomial `[c0 c1 …]`, a
// point `a,b,…` (`-` when empty). Operations:
// - points: the first specialization points of an arity (`factorSpecializationPoints`);
// - shift: a polynomial shifted by a point, its partial degrees and its specialization at the origin;
// - divide: division by leading terms (`sparseFactorDivide`);
// - squarefree: the square-free decomposition in the outer variable (`sparseFactorSquareFree`);
// - primitive: the content, scale and integral working polynomial (`sparseFactorPrimitive`);
// - modular: in Z/m, division with remainder, `multiplyMod` and an inverse (`FactorModularRing`);
// - reconstruct: Wang's rational reconstruction (`modularRationalReconstruction`);
// - choose: for each node of `factorMultivariatePolynomial`'s tree that is not linear, the point, the shifted
//   polynomial, the prime and the modular factors that the node's proof records (TypeScript's `choose`);
// - mvfactor (G1b): the leaves of `factorMultivariatePolynomial`'s tree, in order, for every polynomial PORT3's kernel
//   tests factor (corpus-factor.json, captured from the tests) and for seeded products;
// - mvstop (G1b): a seeded product that TypeScript does not finish within 3 minutes, or stops on; Rust must factor it
//   and verify its certificate.
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { rationalField as Q } from '../../src/lib/symbolic-engine/integration/core/field';
import { rational, type Rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { MultivariateRing, type MultivariatePolynomial as P, type MultivariateTerm } from '../../src/lib/symbolic-engine/integration/core/multivariate-polynomial';
import { factorPartialDegrees, factorSpecializationPoints, shiftFactorPolynomial, sparseFactorDivide,
  specializeFactorPolynomial } from '../../src/lib/symbolic-engine/integration/core/factorization-sparse';
import { sparseFactorPrimitive, sparseFactorSquareFree } from '../../src/lib/symbolic-engine/integration/core/factorization-sparse-square-free';
import { FactorModularRing } from '../../src/lib/symbolic-engine/integration/core/factorization-modular';
import { modularRationalReconstruction } from '../../src/lib/symbolic-engine/integration/core/modular-rational-reconstruction';
import { factorMultivariatePolynomial, multivariateFactorLeaves, type FactorMultivariateTree } from '../../src/lib/symbolic-engine/integration/core/factorization-multivariate';
import { q } from './text';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors-factor-g1.ts <output file>');
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };
const ctx = () => new ExecutionContext(limits);
const c0 = ctx();
const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };

let seed = 20261204n;
const next = () => (seed = (seed * 1664525n + 1013904223n) % 4294967296n);
const small = (range: number) => Number(next() % BigInt(range));

const rings = new Map<number, MultivariateRing<Rational>>();
const ring = (arity: number) => {
  if (!rings.has(arity)) rings.set(arity, MultivariateRing.create(c0, Q, arity));
  return rings.get(arity)!;
};
const mq = (p: P<Rational>) => `<${p.terms.map(t => `${t.powers.join('.')}:${q(t.coefficient)}`).join('|')}>`;
const ints = (cs: readonly bigint[]) => `[${cs.join(' ')}]`;
const point = (p: readonly bigint[]) => p.join(',') || '-';

/** A random polynomial: `terms` terms, each exponent below `degree`, small integer (or rational) coefficients. */
function randomMv(arity: number, terms: number, degree: number, rationals = false): P<Rational> {
  const ts: MultivariateTerm<Rational>[] = [];
  for (let i = 0; i < terms; i++) {
    const n = BigInt(small(9) - 4) || 1n, d = rationals && small(3) === 0 ? BigInt(2 + small(3)) : 1n;
    ts.push({ powers: Array.from({ length: arity }, () => small(degree)), coefficient: rational(c0, n, d) });
  }
  return ring(arity).make(c0, ts);
}
/** A random integral primitive factor of outer degree 1 or 2 (a term x0^d with a scalar coefficient keeps it
 * primitive in x0). */
function randomFactor(arity: number): P<Rational> {
  const r = ring(arity), d = 1 + small(2);
  const top = r.make(c0, [{ powers: [d, ...Array(arity - 1).fill(0)], coefficient: rational(c0, BigInt(1 + small(3))) }]);
  const rest = randomMv(arity, 1 + small(3), d + (small(2) ? 1 : 0));
  const lower = r.make(c0, rest.terms.filter(t => t.powers[0] < d));
  return sparseFactorPrimitive(c0, r, r.add(c0, top, lower)).working;
}

const lines: string[] = [];

for (const [arity, count] of [[0, 1], [1, 9], [2, 60], [3, 160], [4, 120]]) {
  const c = ctx(), points: string[] = [], walk = factorSpecializationPoints(c, arity);
  for (let i = 0; i < count; i++) { const v = walk.next(); if (v.done) break; points.push(point(v.value)); }
  lines.push(['points', `${arity}`, `${count}`, '=>', points.join(';')].join('\t'));
}

for (let i = 0; i < 40; i++) {
  const arity = 2 + (i % 3), p = randomMv(arity, 1 + small(5), 4, i % 4 === 0);
  const pt = Array.from({ length: arity - 1 }, () => BigInt(small(7) - 3)), c = ctx();
  let result: string[];
  try {
    const shifted = shiftFactorPolynomial(c, ring(arity), p, pt);
    let special: string;
    try { special = ints(specializeFactorPolynomial(c, shifted)); } catch (e) { special = code(e); }
    result = [mq(shifted), factorPartialDegrees(c, shifted).join(','), special];
  } catch (e) { result = [code(e)]; }
  lines.push(['shift', `${arity}`, mq(p), point(pt), '=>', ...result].join('\t'));
}

for (let i = 0; i < 40; i++) {
  const arity = 2 + (i % 2), r = ring(arity), b = randomMv(arity, 1 + small(3), 3, i % 3 === 0);
  if (!b.terms.length) continue;
  const a = i % 2 ? r.add(c0, r.multiply(c0, b, randomMv(arity, 1 + small(3), 3)), randomMv(arity, small(3), 3)) : randomMv(arity, 1 + small(6), 4, true);
  const c = ctx();
  let result: string[];
  try { const d = sparseFactorDivide(c, r, a, b); result = [mq(d.quotient), mq(d.remainder)]; } catch (e) { result = [code(e)]; }
  lines.push(['divide', `${arity}`, mq(a), mq(b), '=>', ...result].join('\t'));
}

for (let i = 0; i < 40; i++) {
  const arity = 2 + (i % 2), r = ring(arity);
  let p = r.make(c0, [{ powers: Array(arity).fill(0), coefficient: rational(c0, BigInt(small(7) - 3) || 2n, BigInt(1 + small(3))) }]);
  for (let j = 0; j < 1 + small(3); j++) {
    const f = randomFactor(arity);
    for (let k = 0; k <= small(3); k++) p = r.multiply(c0, p, f);
  }
  if (i % 7 === 3) p = r.multiply(c0, p, r.make(c0, [{ powers: [0, 1, ...Array(arity - 2).fill(0)], coefficient: rational(c0, 1n) }, { powers: Array(arity).fill(0), coefficient: rational(c0, 1n) }]));
  const c = ctx();
  let result: string[];
  try {
    const d = sparseFactorSquareFree(c, r, p);
    result = [q(d.scalar), d.components.map(v => `${mq(v.polynomial)}^${v.multiplicity}`).join(';') || '-'];
  } catch (e) { result = [code(e)]; }
  lines.push(['squarefree', `${arity}`, mq(p), '=>', ...result].join('\t'));
}

for (let i = 0; i < 30; i++) {
  const arity = 2 + (i % 3), r = ring(arity), lower = r.lower!;
  const content = r.make(c0, randomMv(arity - 1, 1 + small(3), 3, i % 2 === 0).terms.map(t => ({ powers: [0, ...t.powers], coefficient: t.coefficient })));
  const p = i % 5 === 4 ? randomMv(arity, 1 + small(4), 3, true) : r.multiply(c0, content.terms.length ? content : r.one(c0), randomMv(arity, 1 + small(4), 3, true));
  if (!p.terms.length) continue;
  const c = ctx();
  let result: string[];
  try {
    const s = sparseFactorPrimitive(c, r, p);
    lower.assert(c, s.content.content);
    result = [mq(s.content.content), mq(s.content.primitive), q(s.scale), mq(s.working)];
  } catch (e) { result = [code(e)]; }
  lines.push(['primitive', `${arity}`, mq(p), '=>', ...result].join('\t'));
}

const moduli = [2n, 9n, 12n, 81n, 100n, 625n, 343n, 2n ** 20n, 3n ** 30n, 10007n ** 3n];
for (let i = 0; i < 40; i++) {
  const m = moduli[i % moduli.length], r = new FactorModularRing(c0, m);
  const coefficients = (n: number) => Array.from({ length: n }, () => BigInt(small(2001) - 1000) * BigInt(1 + small(50)));
  const a = coefficients(1 + small(7)), b = coefficients(1 + small(4)), f = coefficients(2 + small(4));
  const c = ctx();
  const divide = (() => { try { const d = r.divide(c, r.make(c, a), r.make(c, b)); return `${ints(d.quotient.coefficients)}\t${ints(d.remainder.coefficients)}`; } catch (e) { return code(e); } })();
  const product = (() => { try { return ints(r.multiplyMod(c, r.make(c, a), r.make(c, b), r.make(c, f)).coefficients); } catch (e) { return code(e); } })();
  const inverse = (() => { try { return `${r.inverse(c, a[0])}`; } catch (e) { return code(e); } })();
  lines.push(['modular', `${m}`, ints(a), ints(b), ints(f), '=>', divide, product, inverse].join('\t'));
}

for (let i = 0; i < 60; i++) {
  const m = i % 3 === 0 ? BigInt(2 + small(300)) : moduli[i % moduli.length] * BigInt(1 + small(1000)) + 1n;
  let residue = BigInt(small(1 << 30)) % m;
  if (i % 2 === 1) { // a fraction n/d with small parts, as its residue
    const n = BigInt(small(2001) - 1000), d = BigInt(1 + small(1000)), r = new FactorModularRing(c0, m);
    try { residue = r.times(c0, n, r.inverse(c0, d)); } catch { /* d is not a unit: keep the random residue */ }
  }
  const c = ctx();
  let result: string;
  try { const v = modularRationalReconstruction(c, residue, m); result = v === null ? 'none' : q(v); } catch (e) { result = code(e); }
  lines.push(['reconstruct', `${residue}`, `${m}`, '=>', result].join('\t'));
}

/** Every node of the tree that is not linear records TypeScript's choice for its polynomial. */
function choices(arity: number, tree: FactorMultivariateTree): string[] {
  if (tree.kind === 'linear') return [];
  const proof = tree.proof, own = ['choose', `${arity}`, mq(tree.polynomial), '=>', point(proof.points), mq(proof.shifted),
    `${proof.modular.finite.prime}`, proof.modular.finite.factors.map(f => ints(f.polynomial)).join(';')].join('\t');
  return tree.kind === 'split' ? [own, ...choices(arity, tree.left), ...choices(arity, tree.right)] : [own];
}
const crafted: [number, [number, number[]][]][] = [
  [2, [[1, [2, 0]], [-1, [0, 2]]]], // x^2 − y^2: y = 0 gives z^2
  [2, [[1, [2, 0]], [-1, [1, 1]], [-1, [1, 3]], [1, [0, 4]]]], // (x − y)(x − y^3): squares at y = 0, ±1
  [2, [[1, [2, 1]], [1, [1, 0]], [1, [0, 0]]]], // y·x^2 + x + 1: the degree drops at y = 0
  [2, [[2, [2, 0]], [1, [1, 1]], [2, [1, 0]], [2, [0, 0]]]], // 2x^2 + (y + 2)x + 2: 2 divides the leading coefficient
  [3, [[1, [2, 0, 0]], [-1, [0, 1, 1]]]], // x^2 − yz
  [3, [[1, [3, 0, 0]], [-1, [1, 2, 0]], [-1, [1, 0, 2]], [1, [0, 1, 1]]]], // x^3 − (y^2 + z^2)x + yz
  [4, [[1, [2, 0, 0, 0]], [-1, [0, 1, 1, 1]], [1, [0, 0, 0, 2]]]], // x^2 − yzw + w^2
];
const craftedPolynomial = ([arity, terms]: [number, [number, number[]][]]) =>
  ring(arity).make(c0, terms.map(([k, powers]) => ({ powers, coefficient: rational(c0, BigInt(k)) })));
let chosen = 0;
for (const [arity, terms] of crafted) {
  for (const line of choices(arity, factorMultivariatePolynomial(ctx(), ring(arity), craftedPolynomial([arity, terms])))) { lines.push(line); chosen++; }
}
for (let i = 0; chosen < 70 && i < 400; i++) {
  const arity = 2 + (i % 3 === 2 ? 1 : 0) + (i % 11 === 5 ? 1 : 0), r = ring(arity);
  let p = r.one(c0);
  for (let j = 0; j < 1 + small(3); j++) p = r.multiply(c0, p, randomFactor(arity));
  if (r.outerDegree(c0, p) < 2) continue;
  const sf = sparseFactorSquareFree(ctx(), r, p);
  if (sf.components.length !== 1 || sf.components[0].multiplicity !== 1n) continue;
  const c = ctx();
  for (const line of choices(arity, factorMultivariatePolynomial(c, r, p))) { lines.push(line); chosen++; }
}

/** `<p.q:c|…>` in a ring of the given arity. */
function parseMq(arity: number, text: string): P<Rational> {
  const inner = text.slice(1, -1);
  return ring(arity).make(c0, inner ? inner.split('|').map(term => {
    const [powers, coefficient] = term.split(':'), [n, d] = coefficient.split('/');
    return { powers: powers ? powers.split('.').map(Number) : [], coefficient: rational(c0, BigInt(n), BigInt(d ?? '1')) };
  }) : []);
}
const factorLine = (arity: number, p: P<Rational>, c = ctx()) => {
  const leaves = multivariateFactorLeaves(c, factorMultivariatePolynomial(c, ring(arity), p));
  return ['mvfactor', `${arity}`, mq(p), '=>', leaves.map(mq).join(';')].join('\t');
};
const corpus = JSON.parse(readFileSync(new URL('./corpus-factor.json', import.meta.url), 'utf8')) as {cases: {arity: number; input: string}[]};
for (const { arity, input } of corpus.cases) lines.push(factorLine(arity, parseMq(arity, input)));
// Seeded products; a product on which TypeScript stops at its resource limits is skipped (Rust may do better there,
// never worse, which the corpus records compare).
let products = 0, stopped = 0;
for (let i = 0; products < 60 && i < 600; i++) {
  const arity = 2 + (i % 4 === 3 ? 1 : 0), r = ring(arity);
  let p = r.one(c0);
  for (let j = 0; j < 2 + small(2); j++) p = r.multiply(c0, p, randomFactor(arity));
  const sf = sparseFactorSquareFree(ctx(), r, p);
  if (sf.components.length !== 1 || sf.components[0].multiplicity !== 1n) continue;
  try { lines.push(factorLine(arity, p)); products++; } catch (e) { if (code(e) !== 'error:resource-limit') throw e; stopped++; }
}
// Richer factors: every inner variable occurs, and the leading coefficient in x0 may depend on an inner variable.
function richFactor(arity: number): P<Rational> {
  const r = ring(arity), d = 1 + small(2), zero = () => Array<number>(arity).fill(0), terms: MultivariateTerm<Rational>[] = [];
  const top = zero(); top[0] = d; terms.push({ powers: top, coefficient: rational(c0, BigInt(1 + small(3))) });
  if (small(2)) { const t = zero(); t[0] = d; t[1 + small(arity - 1)] = 1; terms.push({ powers: t, coefficient: rational(c0, small(2) ? 1n : -1n) }); }
  for (let i = 1; i < arity; i++) { const t = zero(); t[0] = small(d); t[i] = 1 + small(2); terms.push({ powers: t, coefficient: rational(c0, BigInt(small(5) - 2) || 1n) }); }
  terms.push({ powers: zero(), coefficient: rational(c0, BigInt(small(7) - 3) || 1n) });
  return sparseFactorPrimitive(c0, r, r.make(c0, terms)).working;
}
// Each rich product is factored by TypeScript in its own process with a wall-clock ceiling of 3 minutes (the owner's
// rule: the referee may hang on such cases). A product it does not finish, or on which it stops at its resource
// limits, becomes an mvstop vector, which asks Rust to factor it and verify its certificate (Rust may do better where
// TypeScript stops, never worse). At most 15 such cases are kept, at most 5 of them at the ceiling, so the exporter's
// run stays bounded.
const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
const one = fileURLToPath(new URL('./factor-one.ts', import.meta.url));
let rich = 0, timeouts = 0;
for (let i = 0; rich < 40 && stopped < 15 && timeouts < 5 && i < 400; i++) {
  const arity = 2 + (i % 3), r = ring(arity);
  let p = r.one(c0);
  for (let j = 0; j < 2 + small(2); j++) p = r.multiply(c0, p, richFactor(arity));
  if (r.outerDegree(c0, p) < 2) continue;
  const run = spawnSync(viteNode, [one, `${arity}`, mq(p)], { encoding: 'utf8', timeout: CEILING_MS, killSignal: 'SIGKILL' });
  const result = run.status === 0 ? JSON.parse(run.stdout.trim().split('\n').at(-1)!) as { leaves?: string[]; skip?: boolean; error?: string } : null;
  if (result?.skip) continue;
  if (result?.leaves) { lines.push(['mvfactor', `${arity}`, mq(p), '=>', result.leaves.join(';')].join('\t')); rich++; continue; }
  if (result === null && run.signal === null && run.error === undefined) throw new Error(`factor-one failed: ${run.stderr}`);
  if (result?.error !== undefined && result.error !== 'resource-limit') throw new Error(`factor-one: ${result.error}`);
  if (result === null) timeouts++;
  console.log(`TypeScript stops on a rich product (${result === null ? `ceiling of ${CEILING_MS / 1000} s` : result.error})`);
  lines.push(['mvstop', `${arity}`, mq(p), '=>', 'typescript-stops'].join('\t')); stopped++;
}
// Stress cases irreducible over Q but not absolutely irreducible: (x + y + z)^4 + 1 splits modulo every prime, as
// x^4 + 1 does, and x^2 − 2(y + z)^2 splits over Q(√2). Factored by TypeScript under the same ceiling.
const sum = (arity: number) => ring(arity).make(c0, Array.from({ length: arity }, (_, i) => {
  const powers = Array<number>(arity).fill(0); powers[i] = 1; return { powers, coefficient: rational(c0, 1n) };
}));
const fourth = (arity: number) => { const r = ring(arity), v = sum(arity); let out = r.one(c0); for (let k = 0; k < 4; k++) out = r.multiply(c0, out, v); return r.add(c0, out, r.one(c0)); };
const stress: [number, P<Rational>][] = [
  [3, fourth(3)],
  [3, ring(3).multiply(c0, fourth(3), craftedPolynomial([3, [[1, [1, 0, 0]], [-1, [0, 1, 1]], [1, [0, 0, 0]]]]))],
  [4, fourth(4)],
  [3, craftedPolynomial([3, [[1, [2, 0, 0]], [-2, [0, 2, 0]], [-4, [0, 1, 1]], [-2, [0, 0, 2]]]])],
  [3, ring(3).multiply(c0, craftedPolynomial([3, [[1, [2, 0, 0]], [-2, [0, 2, 0]], [-4, [0, 1, 1]], [-2, [0, 0, 2]]]]),
    craftedPolynomial([3, [[1, [1, 0, 0]], [1, [0, 1, 0]], [-1, [0, 0, 1]]]]))],
];
for (const [arity, p] of stress) {
  const run = spawnSync(viteNode, [one, `${arity}`, mq(p)], { encoding: 'utf8', timeout: CEILING_MS, killSignal: 'SIGKILL' });
  const result = run.status === 0 ? JSON.parse(run.stdout.trim().split('\n').at(-1)!) as { leaves?: string[]; error?: string } : null;
  if (result?.leaves) { lines.push(['mvfactor', `${arity}`, mq(p), '=>', result.leaves.join(';')].join('\t')); continue; }
  if (result === null && run.signal === null && run.error === undefined) throw new Error(`factor-one failed: ${run.stderr}`);
  if (result?.error !== undefined && result.error !== 'resource-limit') throw new Error(`factor-one: ${result.error}`);
  console.log(`TypeScript stops on a stress case (${result === null ? `ceiling of ${CEILING_MS / 1000} s` : result.error})`);
  lines.push(['mvstop', `${arity}`, mq(p), '=>', 'typescript-stops'].join('\t')); stopped++;
}
console.log(`mvfactor: ${corpus.cases.length} captured, ${products} + ${rich} seeded products, ${stress.length} stress cases, ${stopped} where TypeScript stops (${timeouts} at the ceiling)`);

writeFileSync(out, `${lines.join('\n')}\n`);
console.log(`${lines.length} vectors written to ${out}`);
