// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G13 vectors: TypeScript's own answers to the algebraic decision through its three entry points (the legacy
// decision and its candidate, the geometric decision, the lazy decision), from three sources (no TypeScript runs here):
// G0's capture (G13 is gate 12 there, the old numbering), the G13 referee (owner decision 3, 2026-12-12: the 32
// distinct integrals G0 kept only as "large", once each, under a 180 s ceiling) and TypeScript's recorded solves of
// G0's 47 saved problems (G4's recording, gate 12).
// Parity compares results, not TypeScript's steps (owner, 2026-12-12): each vector keeps the integrand, its curve and
// TypeScript's kind and reason, and for an elementary answer the field part, which Rust compares up to a constant (the
// log part is then fixed up to a constant too: both answers differentiate back to the integrand).
// crates/rezanova-integration/tests/vectors_port4_g13.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g13.mjs .task_tmp/port4-g0/capture/by-gate/G12.jsonl \
//     .task_tmp/port4-g13/referee .task_tmp/port4-g4/record/out crates/rezanova-integration/tests/vectors
// writes port4-g13.jsonl (capture and referee) and port4-g13r.jsonl (recorded solves), distinct lines only. Values and
// towers are normalized as at G9 (vectors-port4-g9.mjs). TypeScript's refusal of a value from another field instance (an
// object-identity check) is counted and left out.
import { createHash } from 'node:crypto';
import { closeSync, existsSync, openSync, readFileSync, readSync, readdirSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [captured, refereeDir, recordDir, outDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g13.mjs <G12.jsonl> <referee dir> <record dir> <out dir>');

// ---- Resolution (as G11's tool). ----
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
    if (v.$curve !== undefined) return { __curve: field(v.$curve), kind: v.kind };
    if (v.$p !== undefined) return { ring: field(v.$p), coefficients: v.c.map(value) };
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

// ---- Towers and values (as G9's tool). ----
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
const vals = (xs) => xs.map(val);
function tower(f) {
  const c = chain(f);
  return { base: c.base, levels: c.fields.map((g) => ({ v: g.ring.variable, rel: val(g.construction.relation) })) };
}
const owner = (curve) => curve.__curve ?? curve.owner;
const curveTower = (curve) => tower(owner(curve));

// ---- The decision's results. ----
const ENTRY = {
  'algebraic-decision:integrateAlgebraic': 'legacy',
  'algebraic-decision:integrateAlgebraicWithin': 'legacy',
  'algebraic-decision:produceAlgebraicCandidate': 'legacy',
  'algebraic-decision:produceAlgebraicCandidateWithin': 'legacy',
  'algebraic-geometric-decision:produceGeometricAlgebraicCandidate': 'geometric',
  'algebraic-geometric-decision:produceGeometricAlgebraicCandidateWithin': 'geometric',
  'algebraic-lazy-decision:produceLazyAlgebraicCandidate': 'lazy',
  'algebraic-lazy-decision:produceLazyAlgebraicCandidateWithin': 'lazy',
};
// The answer's field part: the legacy primitive's, or the native primitive's base.
const fieldPart = (p) => (p?.fieldPart !== undefined ? p.fieldPart : p?.base?.fieldPart);
const result = (d) => ({
  kind: d.kind,
  reason: d.kind === 'elementary' ? null : d.reason,
  field: d.kind === 'elementary' ? val(fieldPart(d.primitive)) : null,
});
function vector(fn, args, out) {
  const k = ENTRY[fn];
  if (!k) return null;
  const err = out.err && !Array.isArray(out.err) ? [out.err.code ?? out.err.name, out.err.reason] : out.err;
  // TypeScript's object-identity refusal of a value from another field instance: values carry no owner in Rust.
  if (err && err[0] === 'domain-mismatch' && err[1] === 'rational function field') return { k: 'ownership' };
  const [curve, input] = args.filter((a) => !a?.__ctx);
  if (curve?.kind === 'constant-base-change' || curve?.authority?.kind === 'constant-base-change') return { k: 'changed', fn };
  return {
    k, fn, tower: curveTower(curve), input: val(input),
    out: err ? { err } : out.rich ? { rich: out.rich } : { ok: result(out.ok) },
  };
}

// The lines of a file read in chunks (the referee's answers exceed one string's length in all).
function* linesOf(file) {
  const fd = openSync(file, 'r'), chunk = Buffer.alloc(1 << 26);
  let rest = Buffer.alloc(0), n;
  try {
    while ((n = readSync(fd, chunk, 0, chunk.length, null)) > 0) {
      const data = Buffer.concat([rest, chunk.subarray(0, n)]);
      let start = 0, k;
      while ((k = data.indexOf(10, start)) >= 0) { if (k > start) yield data.toString('utf8', start, k); start = k + 1; }
      rest = Buffer.from(data.subarray(start));
    }
    if (rest.length) yield rest.toString('utf8');
  } finally { closeSync(fd); }
}

// ---- The three sources. ----
const lines = { g13: new Map(), g13r: new Map() };
const counts = {};
const count = (key) => { counts[key] = (counts[key] ?? 0) + 1; };
function keep(which, vec, src) {
  if (!vec) return;
  if (vec.k === 'ownership' || vec.k === 'changed') { count(`${which}:${vec.k}:${src}`); return; }
  const text = JSON.stringify(vec);
  const key = createHash('sha1').update(text).digest('base64');
  if (!lines[which].has(key)) lines[which].set(key, text);
  count(`${which}:${vec.k}:${src}`);
}
function attempt(which, src, f) {
  try { keep(which, f(), src); } catch (e) { count(`${which}:failed:${src}:${e.message.slice(0, 60)}`); }
}
for (const l of readFileSync(captured, 'utf8').split('\n').filter(Boolean)) {
  const r = JSON.parse(l);
  if (r.out.rich) { count(`g13:rich:capture:${r.fn}`); continue; }
  attempt('g13', 'capture', () => { const value = fromCapture(r.fields); return vector(r.fn, r.args.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out); });
}
if (existsSync(`${refereeDir}/answers.jsonl`)) {
  const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const answered = new Set();
  for (const l of linesOf(`${refereeDir}/answers.jsonl`)) {
    const a = JSON.parse(l), c = cases[a.i];
    answered.add(a.i);
    attempt('g13', 'referee', () => {
      // A case TypeScript did not finish under the ceiling keeps the capture's own arguments.
      if (!a.a && a.stop) {
        const vec = vector(c.fn, c.args.map(fromCapture(c.fields)), { err: ['resource-limit', a.stop] });
        return vec && { ...vec, case: c.name };
      }
      if (!a.a) { count('g13:unanswered-rebuild:referee'); return null; }
      const value = fromGraph(a.t);
      const vec = vector(a.fn, a.a.map(value), a.out.ok !== undefined ? { ok: value(a.out.ok) } : a.out);
      return vec && { ...vec, case: c.name, ms: a.ms };
    });
  }
  cases.forEach((_, i) => { if (!answered.has(i)) count('g13:unanswered:referee'); });
}
const files = readdirSync(recordDir).filter((f) => f.endsWith('.jsonl.gz')).sort((a, b) => parseInt(a.split('-')[1]) - parseInt(b.split('-')[1]));
for (const name of files) {
  const table = new Map();
  const value = fromGraph(table);
  for (const l of gunzipSync(readFileSync(`${recordDir}/${name}`)).toString('utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(l);
    if (r.o) { for (const [id, node] of r.o) table.set(id, node); continue; }
    if (r.gate !== 12) continue;
    attempt('g13r', 'record', () => vector(r.fn, r.a.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out));
  }
}
for (const which of ['g13', 'g13r']) writeFileSync(`${outDir}/port4-${which}.jsonl`, [...lines[which].values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g13', lines.g13.size, 'g13r', lines.g13r.size);
