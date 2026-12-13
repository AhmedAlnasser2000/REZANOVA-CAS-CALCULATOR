// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G12 vectors: TypeScript's own answers for divisor specialization at a good reduction and for torsion (the
// general route and the ramified, balanced, infinity, elliptic and genus-one routes), from two sources (no TypeScript
// runs here): TypeScript's recorded solves of G0's 47 saved problems (G4's recording; G12 is gate 11 there, the old
// numbering; G0's capture has no G12 calls) and the G12 referee (owner decision 4, 2026-12-12: one torsion and one
// non-torsion case per route, each run once under a 180 s ceiling).
// Parity compares results, not TypeScript's steps (owner, 2026-12-12): a specialization by its special divisor, a
// torsion decision by torsion or not and the order; TypeScript's witness is kept as factors [value, exponent] and
// compared by its divisor (Rust checks Σ e·div g = N·D; owner decision 5). A referee case TypeScript did not finish
// keeps the plan's inputs and a resource-limit failure.
// crates/rezanova-integration/tests/vectors_port4_g12.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g12.mjs .task_tmp/port4-g4/record/out .task_tmp/port4-g12/referee \
//     crates/rezanova-integration/tests/vectors
// writes port4-g12r.jsonl (recorded solves) and port4-g12.jsonl (referee), distinct lines only. Values, towers and
// places are normalized as at G10 (vectors-port4-g10.mjs).
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [recordDir, refereeDir, outDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g12.mjs <record dir> <referee dir> <out dir>');

// ---- Resolution of an object graph (as G9's tool). ----
function fromGraph(table) {
  const done = new Map();
  const value = (v) => {
    if (v === null || typeof v !== 'object') return v;
    if (Array.isArray(v)) return v.map(value);
    if (v.$n !== undefined) return BigInt(v.$n);
    if (v.$u) return undefined;
    if (v.$sym !== undefined) return { __sym: v.$sym };
    if (v.$fn !== undefined) return { __fn: v.$fn };
    if (v.$r === undefined) return { __unknown: JSON.stringify(v).slice(0, 60) };
    if (done.has(v.$r)) return done.get(v.$r);
    const n = table instanceof Map ? table.get(v.$r) : table[v.$r];
    if (n.q) { const q = { __q: n.q }; done.set(v.$r, q); return q; }
    if (n.a) { const a = []; done.set(v.$r, a); for (const x of n.a) a.push(value(x)); return a; }
    if (n.ctx) return { __ctx: n.ctx };
    const o = {};
    done.set(v.$r, o);
    if (n.c) o.__class = n.c;
    for (const [k, x] of Object.entries(n.o ?? {})) o[k] = value(x);
    if (o.identity?.__sym === 'Q') o.__kind = 'Q';
    else if (n.c) o.__kind = n.c;
    return o;
  };
  return value;
}

// ---- Towers, values and places (as G10's tool). ----
const isQ = (f) => f?.__kind === 'Q';
const isFrac = (f) => f?.__kind === 'RationalFunctionField';
const isQx = (f) => isFrac(f) && isQ(f.ring?.domain);
const isAlg = (f) => f?.__kind === 'AlgebraicField';
function chain(f) {
  const list = [];
  while (isAlg(f)) { list.unshift(f); f = f.parent; }
  if (!isQ(f) && !isQx(f)) throw new Error(`base ${f?.__kind}`);
  return { base: isQ(f) ? 'Q' : 'Qx', fields: list };
}
const rationalText = (q) => (q.__q[1] === '1' ? q.__q[0] : `${q.__q[0]}/${q.__q[1]}`);
function val(v) {
  if (v === null || v === undefined) return null;
  if (v.__q) return rationalText(v);
  if (v.numerator && v.denominator) return { n: v.numerator.coefficients.map(val), d: v.denominator.coefficients.map(val) };
  if (v.representative) return v.representative.coefficients.map(val);
  if (v.coefficients) return v.coefficients.map(val);
  throw new Error('value shape');
}
function tower(f) {
  const c = chain(f);
  return { base: c.base, levels: c.fields.map((g) => ({ v: g.ring.variable, rel: val(g.construction.relation) })) };
}
const str = (n) => String(n);
// A place by its name (G10).
const spec = (p) => ({ infinity: p.order.infinity, prime: val(p.prime), index: p.index });
const entries = (es) => es.map((e) => ({ place: spec(e.place), coefficient: str(e.coefficient) }));
// A reduced place: its prime over F_q (each coefficient its polynomial's coefficients over F_p) and its index.
const fq = (v) => v.polynomial.coefficients.map((c) => str(c.value));
const reducedSpec = (p) => ({ infinity: p.order.infinity, prime: p.prime.coefficients.map(fq), index: p.index });
const reducedDivisor = (d) => ({
  entries: d.entries.map((e) => ({ place: reducedSpec(e.place), coefficient: str(e.coefficient) })),
  degree: str(d.degree),
});
// The curve a call works on: G12's recorded and referee curves are all native (their own constants).
function curveOn(curve) {
  if (curve.authority && curve.authority.kind !== 'native') return null;
  return { tower: tower(curve.owner) };
}

// ---- Results. ----
const witness = (factors) => (factors ? factors.map((f) => [val(f.value), str(f.exponent)]) : null);
function torsionResult(t, factors) {
  if (t === null) return null;
  return { kind: t.kind, order: t.order === null || t.order === undefined ? null : str(t.order), witness: t.kind === 'torsion' ? witness(factors) : null };
}
// The general route's witness: RR principality's single function (exponent 1).
const generalFactors = (t) => (t.kind === 'torsion' && t.principal?.kind === 'principal' ? [{ value: t.principal.witness, exponent: 1n }] : null);

const ROUTE = {
  'algebraic-divisor-torsion:decideAlgebraicDivisorTorsionWithin': 'general',
  'ramified-divisor-torsion:tryDecideRamifiedDivisorTorsionWithin': 'ramified',
  'balanced-divisor-torsion:tryDecideBalancedDivisorTorsionWithin': 'balanced',
  'hyperelliptic-infinity-torsion:tryDecideHyperellipticInfinityTorsionWithin': 'infinity',
  'elliptic-divisor-torsion:tryDecideEllipticDivisorTorsionWithin': 'elliptic',
  'genus-one-dispatch:tryDecideGeneralGenusOneTorsionWithin': 'genus-one',
};
const SPECIALIZE = 'algebraic-divisor-specialization:specializeAlgebraicDivisorWithin';
function vector(fn, args, out, factors) {
  const ctx = args.find((a) => a?.__ctx)?.__ctx;
  const v = { limits: ctx ? [Number(ctx.work), Number(ctx.allocation)] : null };
  if (/:(verify|assert|reconstruct)/.test(fn)) return { k: 'verifier', fn };
  const err = out.err && !Array.isArray(out.err) ? [out.err.code ?? out.err.name, out.err.reason] : out.err;
  const ok = (f) => (err ? { err } : { ok: out.ok === null ? null : f(out.ok) });
  const [a1, a2, a3] = args.filter((a) => !a?.__ctx);
  if (fn === SPECIALIZE) {
    const on = curveOn(a1.source);
    if (!on) return { k: 'changed', fn };
    return {
      k: 'specialize', ...v, ...on, reduction: { p: str(a1.number.prime.characteristic), index: a1.number.index },
      divisor: entries(a2.input), out: ok((s) => ({ divisor: reducedDivisor(s.divisor) })),
    };
  }
  const route = ROUTE[fn];
  if (!route) return null;
  const on = curveOn(a1);
  if (!on) return { k: 'changed', fn };
  const ws = route === 'general' ? (t) => generalFactors(t) : () => factors;
  return { k: 'torsion', route, ...v, ...on, divisor: entries(a2.input), out: ok((t) => torsionResult(t, ws(t))) };
}

// A referee plan's inputs, for a case TypeScript did not finish: the tower from its relation, places by prime and
// index (or the first of degree one).
function planVector(c, stop) {
  const rel = c.relation.map((cs) => {
    let n = cs.map(str);
    while (n.length && n[n.length - 1] === '0') n = n.slice(0, -1);
    return { n, d: ['1'] };
  });
  // A constant of C (here Q) as its representative's coefficients: zero is empty.
  const constant = (n) => (n === 0 ? [] : [str(n)]);
  const divisor = c.divisor.map((e) => ({ place: { infinity: e.inf, prime: e.prime.map(constant), index: e.pick }, coefficient: str(e.c) }));
  return { k: 'torsion', route: c.route, limits: null, tower: { base: 'Qx', levels: [{ v: 'y', rel }] }, divisor, out: { err: ['resource-limit', stop] } };
}

// ---- The two sources. ----
const lines = { g12: new Map(), g12r: new Map() };
const counts = {};
const count = (key) => { counts[key] = (counts[key] ?? 0) + 1; };
function keep(which, vec, src) {
  if (!vec) return;
  const text = JSON.stringify(vec);
  const key = createHash('sha1').update(text).digest('base64');
  if (!lines[which].has(key)) lines[which].set(key, text);
  count(`${which}:${vec.k}:${src}`);
}
function attempt(which, src, f) {
  try { keep(which, f(), src); } catch (e) { count(`${which}:failed:${src}:${e.message.slice(0, 60)}`); }
}
const files = readdirSync(recordDir).filter((f) => f.endsWith('.jsonl.gz')).sort((a, b) => parseInt(a.split('-')[1]) - parseInt(b.split('-')[1]));
for (const name of files) {
  const table = new Map();
  const value = fromGraph(table);
  for (const l of gunzipSync(readFileSync(`${recordDir}/${name}`)).toString('utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(l);
    if (r.o) { for (const [id, node] of r.o) table.set(id, node); continue; }
    if (r.gate !== 11) continue;
    attempt('g12r', 'record', () => vector(r.fn, r.a.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out, null));
  }
}
if (existsSync(`${refereeDir}/answers.jsonl`)) {
  const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const answered = new Set();
  for (const l of readFileSync(`${refereeDir}/answers.jsonl`, 'utf8').split('\n').filter(Boolean)) {
    const a = JSON.parse(l), c = cases[a.i];
    answered.add(a.i);
    attempt('g12', 'referee', () => {
      if (a.stop) return { ...planVector(c, a.stop), case: c.name };
      if (!a.a) { count('g12:unanswered-plan:referee'); return null; }
      const value = fromGraph(a.t);
      const factors = a.factors === undefined ? null : value(a.factors);
      const vec = vector(a.fn, a.a.map(value), a.out.ok !== undefined ? { ok: value(a.out.ok) } : a.out, factors);
      return vec && { ...vec, case: c.name };
    });
  }
  cases.forEach((_, i) => { if (!answered.has(i)) count('g12:unanswered:referee'); });
}
for (const which of ['g12', 'g12r']) writeFileSync(`${outDir}/port4-${which}.jsonl`, [...lines[which].values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g12', lines.g12.size, 'g12r', lines.g12r.size);
