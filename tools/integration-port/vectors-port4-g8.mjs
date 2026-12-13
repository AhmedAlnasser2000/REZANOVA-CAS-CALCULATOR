// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G8 differential vectors: TypeScript's own answers for function fields over Q(x) (integral models, orders,
// Round 2 closures, constant spaces and fields, conditions, powers, Hermite forms), from three sources (no TypeScript
// runs here): G0's capture of the frozen kernel's tests (G8 is gate 7 there, the old numbering), the G8 referee
// (TypeScript answering once each captured input G0 kept only as "rich", and harder curves), and TypeScript's
// recorded solves of G0's 47 saved problems (G4's recording, gate 7). crates/rezanova-integration/tests/
// vectors_port4_g8.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g8.mjs .task_tmp/port4-g0/capture/by-gate/G7.jsonl \
//     .task_tmp/port4-g8/referee .task_tmp/port4-g4/record/out crates/rezanova-integration/tests/vectors
//     [full dir]
// writes port4-g8.jsonl (capture and referee) and port4-g8r.jsonl (recorded solves). One JSON object per line,
// distinct lines only; towers and values as in port4-g4.jsonl; a referee vector also names its case. Records keep what G8's parity compares (owner
// decisions, 2026-12-11): Hermite forms step for step; linear solves by reduced form, rank, pivots and solution (not
// TypeScript's row operations); inverses by matrix and inverse (not their per-column solves); factorizations by route,
// unit and factors; fields by their relations; a descent's multivariate values as coefficient lists in x. Every
// certification, and any other answer above 64 KB, is kept as {digest, bytes}: the FNV-1a 64 hash and length of its
// JSON text (as tests/records.rs pins full results), the text itself written to <full dir>/<digest>.json when given.
// Referee cases named in <referee dir>/excluded.json are left out: a case where TypeScript stopped at its ceiling and
// Rust spends the case's whole work budget before stopping too compares nothing and would cost every replay that time
// (G8's report gives each one with its measurements).
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [captured, refereeDir, recordDir, outDir, fullDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g8.mjs <G7.jsonl> <referee dir> <record dir> <out dir>');

// ---- Resolution: every source becomes plain objects shaped like TypeScript's own. ----
const Q = Object.freeze({ __kind: 'Q' });
function fromCapture(fields) {
  const made = [];
  const field = (i) => {
    if (made[i]) return made[i];
    const d = fields[i];
    let f;
    switch (d.k) {
      case 'Q': f = Q; break;
      case 'poly': f = { __kind: 'PolynomialRing', domain: field(d.d), variable: d.v }; break;
      case 'polydom': f = { __kind: 'PolynomialDomain', ring: field(d.r) }; break;
      case 'frac': f = { __kind: 'RationalFunctionField', ring: field(d.r) }; break;
      case 'alg': f = { __kind: 'AlgebraicField', parent: field(d.p), ring: field(d.r) }; made[i] = f; f.construction = { relation: value(d.rel) }; return f;
      default: f = { __kind: `field:${d.k}` };
    }
    made[i] = f;
    return f;
  };
  const value = (v) => {
    if (v === null || typeof v !== 'object') return v;
    if (Array.isArray(v)) return v.map(value);
    if (v.$q) return { __q: v.$q };
    if (v.$n !== undefined) return BigInt(v.$n);
    if (v.$f !== undefined) return field(v.$f);
    if (v.$p !== undefined) return { ring: field(v.$p), coefficients: v.c.map(value) };
    if (v.$mp !== undefined) return { ring: field(v.$mp), terms: v.t.map(([powers, c]) => ({ powers, coefficient: value(c) })) };
    if (v.$rf !== undefined) return { field: field(v.$rf), numerator: value(v.n), denominator: value(v.d) };
    if (v.$a !== undefined) return { owner: field(v.$a), representative: value(v.r) };
    if (v.$ctx) return { __ctx: v.$ctx };
    if (v.$o) return Object.fromEntries(Object.entries(v.$o).map(([k, x]) => [k, value(x)]));
    if (v.$u) return undefined;
    return { __unknown: JSON.stringify(v).slice(0, 60) };
  };
  return value;
}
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

// ---- Towers and values. ----
const isQ = (f) => f?.__kind === 'Q';
const isQx = (f) => f?.__kind === 'RationalFunctionField' && isQ(f.ring?.domain);
const isAlg = (f) => f?.__kind === 'AlgebraicField';
function chain(f) {
  const list = [];
  while (isAlg(f)) { list.unshift(f); f = f.parent; }
  if (!isQ(f) && !isQx(f)) throw new Error(`base ${f?.__kind}`);
  return { base: isQ(f) ? 'Q' : 'Qx', fields: list };
}
const height = (f) => (isAlg(f) ? height(f.parent) + 1 : 0);
const rationalText = (q) => (q.__q[1] === '1' ? q.__q[0] : `${q.__q[0]}/${q.__q[1]}`);
function value(v, f) {
  if (isQ(f)) return rationalText(v);
  if (isQx(f)) return { n: v.numerator.coefficients.map(rationalText), d: v.denominator.coefficients.map(rationalText) };
  if (isAlg(f)) return v.representative.coefficients.map((c) => value(c, f.parent));
  throw new Error(`value over ${f?.__kind}`);
}
const poly = (p, f) => p.coefficients.map((c) => value(c, f));
const qpoly = (p) => poly(p, Q);
function tower(f) {
  const c = chain(f);
  return { base: c.base, levels: c.fields.map((g) => ({ v: g.ring.variable, rel: poly(g.construction.relation, g.parent) })) };
}
const ints = (xs) => xs.map((x) => String(x));
const values = (xs, f) => xs.map((x) => value(x, f));
const mat = (m, f) => m.map((row) => values(row, f));
const qmat = (m) => m.map((row) => row.map(qpoly));
// A univariate multivariate polynomial (arity one) as its coefficients, lowest first.
function flat(p) {
  const out = [];
  for (const t of p.terms) out[t.powers[0] ?? 0] = rationalText(t.coefficient);
  for (let i = 0; i < out.length; i++) if (out[i] === undefined) out[i] = '0';
  return out;
}

// ---- G8's records. ----
function solution(s, f) {
  const out = { reduced: mat(s.reduced, f), rank: s.rank, pivots: s.pivots, kind: s.kind };
  if (s.kind === 'consistent') { out.particular = values(s.particular, f); out.nullspace = mat(s.nullspace, f); }
  return out;
}
const inverse = (m, f) => ({ matrix: mat(m.matrix, f), inverse: mat(m.inverse, f) });
function hermite(h, f) {
  const P = (p) => poly(p, f);
  return {
    input: h.input.map((r) => r.map(P)), columns: h.columns,
    operations: h.operations.map((op) => (op.kind === 'swap' ? { kind: 'swap', target: op.target, source: op.source }
      : op.kind === 'add' ? { kind: 'add', target: op.target, source: op.source, factor: P(op.factor) }
        : { kind: 'scale', target: op.target, factor: value(op.factor, f) })),
    reduced: h.reduced.map((r) => r.map(P)), transformation: h.transformation.map((r) => r.map(P)), pivots: h.pivots,
  };
}
const bezout = (b) => ({ gcd: qpoly(b.gcd), s: qpoly(b.s), t: qpoly(b.t) });
const denominators = (d) => ({
  denominators: d.denominators.map(qpoly),
  steps: d.steps.map((s) => ({ gcd: bezout(s.gcd), previousQuotient: qpoly(s.previousQuotient), denominatorQuotient: qpoly(s.denominatorQuotient), next: qpoly(s.next) })),
  common: qpoly(d.common),
});
function model(m) {
  const base = m.field.parent;
  return { infinity: m.infinity, field: tower(m.field), transformed: poly(m.transformed, base), denominators: denominators(m.denominators) };
}
function order(o, base) {
  return {
    basis: mat(o.basis, base), inverse: inverse(o.inverse, base), multiplication: o.multiplication.map(qmat), traces: o.traces.map(qpoly),
    traceMatrix: qmat(o.traceMatrix), traceInverse: inverse(o.traceInverse, base), discriminant: qpoly(o.discriminant),
  };
}
const factorization = (f) => (f.kind === 'zero' ? { kind: 'zero' }
  : { kind: f.kind, route: f.route, unit: rationalText(f.unit), factors: f.factors.map((x) => [qpoly(x.polynomial), String(x.multiplicity)]) });
function idealizer(i, base) {
  return {
    prime: qpoly(i.prime), residue: tower(i.residue), traceKernel: solution(i.traceKernel, i.residue), radical: hermite(i.radical, Q),
    radicalInverse: inverse(i.radicalInverse, base), denominators: denominators(i.denominators), constraints: hermite(i.constraints, Q),
    constraintInverse: inverse(i.constraintInverse, base), basis: mat(i.basis, base),
  };
}
function closure(c, m) {
  const base = m.field.parent;
  return {
    initial: order(c.initial, base),
    rounds: c.rounds.map((r) => ({ factors: factorization(r.factors), attempts: r.attempts.map((a) => ({ idealizer: idealizer(a.idealizer, base), order: order(a.order, base), inclusion: inverse(a.inclusion, base) })) })),
    final: order(c.final, base),
  };
}
function space(s, aux) {
  const base = aux.parent;
  return {
    finiteInverse: inverse(s.finiteInverse, base), transition: inverse(s.transition, base), degrees: s.degrees,
    denominators: s.denominators.map(denominators), elimination: solution(s.elimination, Q), vectors: s.vectors.map((v) => v.map(qpoly)),
    basis: values(s.basis, aux),
  };
}
function descent(d) {
  return {
    rows: d.rows.map((r) => ({
      values: r.values.map((x) => ({ n: flat(x.numerator), d: flat(x.denominator) })), denominator: flat(r.denominator),
      quotients: r.quotients.map(flat), cleared: r.cleared.map(flat), support: r.support.map((p) => p[0] ?? 0),
    })),
    system: { columns: d.system.columns, matrix: d.system.matrix.map((row) => row.map(rationalText)), rhs: d.system.rhs.map(rationalText) },
  };
}
const conditions = (cs, owner) => cs.map((c) => ({ kind: c.kind, path: c.path, value: value(c.value, owner) }));
function certification(r, owner) {
  const aux = r.presentation.auxiliary, base = aux.parent;
  return {
    parent: r.parent ? certification(r.parent, owner.parent) : null,
    presentation: {
      auxiliary: tower(aux), combination: ints(r.presentation.combination), primitive: value(r.presentation.primitive, owner),
      powers: values(r.presentation.powers, owner), basis: inverse(r.presentation.basis, base),
      generatorCoordinates: r.presentation.generatorCoordinates.map((g) => values(g, base)),
    },
    finite: model(r.finite), infinity: model(r.infinity),
    finiteClosure: closure(r.finiteClosure, r.finite), infinityClosure: closure(r.infinityClosure, r.infinity),
    space: space(r.space, aux), basis: values(r.basis, owner),
    derivatives: r.derivatives.map((d) => ({ kind: d.kind, derivative: value(d.derivative, owner) })),
    combination: ints(r.combination), primitive: value(r.primitive, owner), powers: values(r.powers, owner),
    rank: solution(r.rank, base), coordinates: inverse(r.coordinates, base),
    relation: { descent: descent(r.relation.descent), elimination: solution(r.relation.elimination, Q) },
    numberField: tower(r.numberField), parentCoordinates: values(r.parentCoordinates, r.numberField),
    conditions: conditions(r.conditions, owner),
  };
}
const source = (s) => ({ level: height(s.field), value: value(s.value, s.field), path: s.path, nonzero: Boolean(s.nonzero) });

// ---- One call to one vector. ----
const KIND = {
  'polynomial-module:polynomialModuleHermite': 'hermite',
  'algebraic-order:polynomialScalar': 'scalar',
  'algebraic-integral-model:reciprocalScalar': 'reciprocal',
  'algebraic-integral-model:polynomialDenominators': 'denominators',
  'algebraic-integral-model:algebraicIntegralModelWithin': 'model',
  'algebraic-conditions:algebraicConstructionSources': 'sources',
  'algebraic-conditions:algebraicConditions': 'conditions',
  'algebraic-function-power:algebraicFunctionPower': 'power',
  'algebraic-constant-field:certifyAlgebraicConstantField': 'certify',
  'algebraic-constant-field:certifyAlgebraicConstantFieldWithin': 'certify',
  'algebraic-order:modelBase': 'accessor',
};
function vector(fn, args, out) {
  const k = KIND[fn] ?? (/:(verify|assert)/.test(fn) ? 'verifier' : null);
  if (!k) return null;
  const ctx = args.find((a) => a?.__ctx)?.__ctx;
  const v = { k, limits: ctx ? [Number(ctx.work), Number(ctx.allocation)] : null };
  if (k === 'verifier' || k === 'accessor') return { ...v, fn };
  const err = out.err && !Array.isArray(out.err) ? [out.err.code ?? out.err.name, out.err.reason] : out.err;
  const ok = (f) => (err ? { err } : out.rich ? { rich: out.rich } : { ok: f(out.ok) });
  const [a1, a2, a3] = args.filter((a) => !a?.__ctx);
  switch (k) {
    case 'hermite': {
      const f = a1.domain;
      return { ...v, tower: tower(f), input: a2.map((r) => r.map((p) => poly(p, f))), columns: a3, out: ok((r) => hermite(r, f)) };
    }
    case 'scalar':
      return { ...v, v: value(a2, a1), out: ok(qpoly) };
    case 'reciprocal':
      return { ...v, v: value(a2, a2.field), out: ok((r) => value(r, a1)) };
    case 'denominators':
      return { ...v, input: a2.map(qpoly), out: ok(denominators) };
    case 'model':
      return { ...v, tower: tower(a1), infinity: a2, out: ok(model) };
    case 'sources':
      return { ...v, tower: tower(a1), out: ok((r) => r.map(source)) };
    case 'conditions':
      return { ...v, tower: tower(a1), sources: a2.map(source), out: ok((r) => conditions(r, a1)) };
    case 'power':
      return { ...v, tower: tower(a1), v: value(a2, a1), e: String(a3), out: ok((r) => value(r, a1)) };
    case 'certify':
      return { ...v, tower: tower(a1), out: ok((r) => certification(r, a1)) };
    default:
      return null;
  }
}

// ---- Digests of large answers. ----
const MASK = (1n << 64n) - 1n;
function fnv(text) {
  let h = 0xcbf29ce484222325n;
  for (const b of Buffer.from(text, 'utf8')) { h ^= BigInt(b); h = (h * 0x100000001b3n) & MASK; }
  return h.toString(16).padStart(16, '0');
}
function digested(vec) {
  if (!vec?.out?.ok) return vec;
  const text = JSON.stringify(vec.out.ok);
  if (vec.k !== 'certify' && text.length <= 65536) return vec;
  const digest = fnv(text);
  if (fullDir) writeFileSync(`${fullDir}/${digest}.json`, text);
  return { ...vec, out: { ok: { digest, bytes: Buffer.byteLength(text, 'utf8') } } };
}

// ---- The three sources. ----
const lines = { g8: new Map(), g8r: new Map() };
const counts = {};
const count = (key) => { counts[key] = (counts[key] ?? 0) + 1; };
function keep(which, raw, src) {
  const vec = digested(raw);
  if (!vec) return;
  const text = JSON.stringify(vec);
  const key = createHash('sha1').update(text).digest('base64');
  if (!lines[which].has(key)) lines[which].set(key, text);
  count(`${which}:${vec.k}:${src}`);
}
function attempt(which, src, f) {
  try { keep(which, f(), src); } catch (e) { count(`${which}:failed:${src}:${e.message.slice(0, 50)}`); }
}
for (const l of readFileSync(captured, 'utf8').split('\n').filter(Boolean)) {
  const r = JSON.parse(l);
  if (r.out.rich) { count(`g8:rich:capture:${r.fn}`); continue; }
  attempt('g8', 'capture', () => { const val = fromCapture(r.fields); return vector(r.fn, r.args.map(val), r.out.ok !== undefined ? { ok: val(r.out.ok) } : r.out); });
}
if (existsSync(`${refereeDir}/cases.jsonl`) && existsSync(`${refereeDir}/answers.jsonl`)) {
  const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const answers = new Map(readFileSync(`${refereeDir}/answers.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)).map((a) => [a.i, a]));
  const excluded = new Set(existsSync(`${refereeDir}/excluded.json`) ? JSON.parse(readFileSync(`${refereeDir}/excluded.json`, 'utf8')) : []);
  cases.forEach((c, i) => {
    if (excluded.has(c.name)) { count('g8:excluded:referee'); return; }
    const a = answers.get(i);
    if (!a) { count('g8:unanswered:referee'); return; }
    attempt('g8', 'referee', () => {
      const args = c.args.map(fromCapture(c.fields));
      const out = a.out?.ok ? { ok: fromGraph(a.t)(a.out.ok) } : a.out ?? { err: ['resource-limit', a.stop] };
      const vec = vector(c.fn, args, out);
      return vec && { ...vec, case: c.name };
    });
  });
}
const files = readdirSync(recordDir).filter((f) => f.endsWith('.jsonl.gz')).sort((a, b) => parseInt(a.split('-')[1]) - parseInt(b.split('-')[1]));
for (const name of files) {
  const table = new Map();
  for (const l of gunzipSync(readFileSync(`${recordDir}/${name}`)).toString('utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(l);
    if (r.o) { for (const [id, node] of r.o) table.set(id, node); continue; }
    if (r.gate !== 7) continue;
    attempt('g8r', 'record', () => { const val = fromGraph(table); return vector(r.fn, r.a.map(val), r.out.ok !== undefined ? { ok: val(r.out.ok) } : r.out); });
  }
}
for (const which of ['g8', 'g8r']) writeFileSync(`${outDir}/port4-${which}.jsonl`, [...lines[which].values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g8', lines.g8.size, 'g8r', lines.g8r.size);
