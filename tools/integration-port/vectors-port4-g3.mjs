// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G3 differential vectors: TypeScript's own answers, as G0's capture run recorded them from the frozen
// kernel's tests (no TypeScript runs here), for curves over finite fields. crates/rezanova-integration/tests/
// vectors_port4_g3.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g3.mjs .task_tmp/port4-g0/capture/by-gate/G3.jsonl \
//     crates/rezanova-integration/tests/vectors/port4-g3.jsonl
// One JSON object per line, distinct lines only:
//   k      the call (`bezout`, `irreducibility`, `factor`, `power`, `frobenius`, `hermite`, `denominators`,
//          `lattice`, `preimage`, `local`, `reciprocal`, `order0`, `polyorder`, and the integer helpers `intfactor`,
//          `ifverify`, `isqrt`, `jbound`, `jverify`, which have no tower);
//   tower  the finite coefficient field, prime first: [{p}, {v, m}, …], each m the monic modulus over the level below
//          as element indices, low degree first;
//   frac   present when the coefficients are F_q(frac) instead (fractions {n, d} of index polynomials);
//   a, b   inputs: polynomials as arrays of element indices (decimal strings), elements as one index, integers as
//          decimal strings;
//   limits [work, allocation] of the captured call;
//   out    {ok: TypeScript's answer in the same encoding} or {err: [code, reason]} for its failure.
// A field element's index is TypeScript's (`element`/`index`: base |parent|, low digit first), which is also its
// Rust index (base p over the flat coordinates).
import { readFileSync, writeFileSync } from 'node:fs';

const [input, output] = process.argv.slice(2);
if (!input || !output) throw new Error('usage: vectors-port4-g3.mjs <G3.jsonl> <out.jsonl>');

const WANT = new Map([
  ['positive-polynomial:positiveBezout', 'bezout'],
  ['positive-extension:finiteIrreducibility', 'irreducibility'],
  ['positive-factorization:factorPositivePolynomial', 'factor'],
  ['positive-field:positivePower', 'power'],
  ['positive-extension:finiteInverseFrobenius', 'frobenius'],
  ['positive-module:positiveModuleHermite', 'hermite'],
  ['positive-lattice:positiveDenominators', 'denominators'],
  ['positive-lattice:positiveLattice', 'lattice'],
  ['positive-lattice:positivePreimage', 'preimage'],
  ['positive-local-module:normalizePositiveLocalModule', 'local'],
  ['positive-fraction:reciprocalPositiveFraction', 'reciprocal'],
  ['positive-hess:positiveFractionOrderAtZero', 'order0'],
  ['reduced-divisor:reducedPolynomialOrder', 'polyorder'],
  ['reduced-divisor-order:factorPositiveInteger', 'intfactor'],
  ['reduced-divisor-order:verifyPositiveIntegerFactors', 'ifverify'],
  ['reduced-divisor-order:ceilIntegerSquareRoot', 'isqrt'],
  ['reduced-divisor-order:finiteJacobianBound', 'jbound'],
  ['reduced-divisor-order:verifyFiniteJacobianBound', 'jverify'],
]);

function makeDecoder(fields) {
  const sizes = new Map();
  const size = (i) => {
    if (sizes.has(i)) return sizes.get(i);
    const f = fields[i];
    let s;
    if (f.k === 'Fp') s = BigInt(f.p);
    else if (f.k === 'Fq') s = size(f.p) ** BigInt(f.m.c.length - 1);
    else throw new Error(`not a finite field: ${f.k}`);
    sizes.set(i, s);
    return s;
  };
  const owner = (node) => (node.$fp !== undefined ? node.$fp : node.$fq);
  const index = (node) => {
    if (node.$fp !== undefined) return BigInt(node.v);
    if (node.$fq !== undefined) {
      const parent = fields[node.$fq].p, q = size(parent);
      let n = 0n;
      for (let i = node.p.c.length - 1; i >= 0; i--) n = n * q + index(node.p.c[i]);
      return n;
    }
    throw new Error(`not a field element: ${JSON.stringify(node).slice(0, 80)}`);
  };
  const value = (node) => (node.$pf !== undefined ? { n: poly(node.n), d: poly(node.d) } : index(node).toString());
  const poly = (node) => node.c.map(value);
  const fieldOfRing = (i) => {
    const r = fields[i];
    if (r.k !== 'ppoly') throw new Error(`not a polynomial ring: ${r.k}`);
    return r.f;
  };
  const tower = (i) => {
    const levels = [];
    let f = fields[i];
    while (f.k === 'Fq') {
      levels.push({ v: fields[f.r].v, m: poly(f.m) });
      f = fields[f.p];
    }
    if (f.k !== 'Fp') throw new Error(`unexpected base ${f.k}`);
    levels.push({ p: f.p });
    return levels.reverse();
  };
  const field = (i) => {
    const f = fields[i];
    if (f.k === 'pfrac') return { tower: tower(fieldOfRing(f.r)), frac: fields[f.r].v };
    return { tower: tower(i) };
  };
  return { size, owner, index, poly, fieldOfRing, tower, field };
}

const matrix = (d, m) => m.map((row) => row.map((x) => (x.$p !== undefined ? d.poly(x) : d.poly({ c: [x] })[0])));
const hermiteOut = (d, o) => ({
  operations: o.operations.map((op) => {
    const x = op.$o ?? op;
    if (x.kind === 'swap') return { kind: 'swap', target: x.target, source: x.source };
    if (x.kind === 'scale') return { kind: 'scale', target: x.target, factor: d.poly({ c: [x.factor] })[0] };
    return { kind: 'add', target: x.target, source: x.source, factor: x.factor.$pf !== undefined ? d.poly({ c: [x.factor] })[0] : d.poly(x.factor) };
  }),
  reduced: matrix(d, o.reduced),
  transformation: matrix(d, o.transformation),
  pivots: o.pivots,
});
const denominatorsOut = (d, o) => ({
  common: d.poly(o.common),
  steps: o.steps.map((x) => {
    const st = x.$o ?? x;
    return { ...bezout(d, st.gcd.$o), left: d.poly(st.left), right: d.poly(st.right), next: d.poly(st.next) };
  }),
});
const latticeOut = (d, o) => ({
  basis: matrix(d, o.basis),
  inverse: matrix(d, o.inverse.$o.inverse),
  common: d.poly(o.denominators.$o.common),
  hermite: hermiteOut(d, o.hermite.$o),
});
const bezout = (d, o) => ({ gcd: d.poly(o.gcd), s: d.poly(o.s), t: d.poly(o.t) });
const irreducibility = (d, o) => ({
  frobenius: o.frobenius.map(d.poly),
  exclusions: o.exclusions.map((e) => ({ index: e.$o.index, ...bezout(d, e.$o.bezout.$o) })),
});

function vector(record) {
  const kind = WANT.get(record.fn);
  const d = makeDecoder(record.fields);
  const args = record.args.slice(1);
  let out;
  if (record.out.err) out = { err: [record.out.err.code ?? record.out.err.name, record.out.err.reason ?? ''] };
  switch (kind) {
    case 'bezout': {
      const field = d.fieldOfRing(args[0].$f);
      out ??= { ok: bezout(d, record.out.ok.$o) };
      return { k: kind, ...d.field(field), a: d.poly(args[1]), b: d.poly(args[2]), out };
    }
    case 'irreducibility': {
      const field = d.fieldOfRing(args[0].$f);
      out ??= { ok: irreducibility(d, record.out.ok.$o) };
      return { k: kind, tower: d.tower(field), a: d.poly(args[1]), b: args[2].$n, out };
    }
    case 'factor': {
      const field = args[0].$f;
      if (!out) {
        const o = record.out.ok.$o;
        out = { ok: o.kind === 'zero'
          ? { zero: true }
          : {
              unit: d.index(o.unit).toString(),
              factors: o.factors.map((f) => ({
                p: d.poly(f.$o.polynomial),
                m: f.$o.multiplicity.$n ?? String(f.$o.multiplicity),
                ...irreducibility(d, f.$o.irreducibility.$o),
              })),
            } };
      }
      return { k: kind, tower: d.tower(field), a: d.poly(args[2]), out };
    }
    case 'power': {
      const field = args[0].$f;
      out ??= { ok: d.index(record.out.ok).toString() };
      return { k: kind, tower: d.tower(field), a: d.index(args[1]).toString(), b: args[2].$n, out };
    }
    case 'frobenius': {
      const field = args[0].$f;
      out ??= { ok: d.index(record.out.ok).toString() };
      return { k: kind, tower: d.tower(field), a: d.index(args[1]).toString(), out };
    }
    case 'hermite': {
      const field = d.fieldOfRing(args[0].$f);
      out ??= { ok: hermiteOut(d, record.out.ok.$o) };
      return { k: kind, ...d.field(field), a: matrix(d, args[1]), b: args[2], out };
    }
    case 'denominators': {
      const field = d.fieldOfRing(record.fields[args[0].$f].r);
      out ??= { ok: denominatorsOut(d, record.out.ok.$o) };
      return { k: kind, ...d.field(field), a: args[1].map(d.poly), out };
    }
    case 'lattice':
    case 'local': {
      const field = d.fieldOfRing(record.fields[args[0].$f].r);
      if (!out) {
        const o = record.out.ok.$o;
        out = kind === 'lattice'
          ? { ok: latticeOut(d, o) }
          : { ok: { ...hermiteOut(d, { ...o, reduced: o.basis, pivots: [] }), inverse: matrix(d, o.inverse) } };
      }
      return { k: kind, ...d.field(field), a: matrix(d, args[1]), b: kind === 'lattice' ? args[2] : args[1].length, out };
    }
    case 'preimage': {
      const field = d.fieldOfRing(record.fields[args[0].$f].r);
      out ??= { ok: { rows: latticeOut(d, record.out.ok.$o.rows.$o), result: latticeOut(d, record.out.ok.$o.result.$o) } };
      return { k: kind, ...d.field(field), a: matrix(d, args[1]), b: args[2], out };
    }
    case 'reciprocal': {
      const target = record.fields[args[0].$f];
      out ??= { ok: d.poly({ c: [record.out.ok] })[0] };
      return { k: kind, ...d.field(args[0].$f), frac: record.fields[target.r].v, a: d.poly({ c: [args[1]] })[0], out };
    }
    case 'order0': {
      const owner = args[0].$pf;
      out ??= { ok: record.out.ok === null ? null : record.out.ok };
      return { k: kind, ...d.field(owner), a: d.poly({ c: [args[0]] })[0], out };
    }
    case 'polyorder': {
      const field = d.fieldOfRing(args[0].$p);
      if (!out) {
        const o = record.out.ok.$o;
        out = { ok: { quotients: o.quotients.map(d.poly), last: d.poly(o.final), ...bezout(d, o.coprime.$o) } };
      }
      return { k: kind, ...d.field(field), a: d.poly(args[0]), b: d.poly(args[1]), out };
    }
    case 'intfactor':
    case 'isqrt':
    case 'jbound':
    case 'jverify':
    case 'ifverify': {
      const n = (x) => x.$n;
      const factors = (list) => list.map((f) => [n(f.$o.prime), n(f.$o.multiplicity)]);
      const bound = (o) => ({ size: n(o.size), genus: n(o.genus), root: n(o.root), upper: n(o.upper), step: n(o.step) });
      if (!out) {
        const ok = record.out.ok;
        out = { ok: kind === 'intfactor' ? factors(ok) : kind === 'isqrt' ? n(ok) : kind === 'jbound' ? bound(ok.$o) : null };
      }
      const a = n(args[0]);
      const b = kind === 'ifverify' ? factors(args[1]) : args[1] ? n(args[1]) : undefined;
      const c = kind === 'jverify' ? bound(args[2].$o) : undefined;
      return { k: kind, a, b, c, out };
    }
    default:
      return null;
  }
}

const lines = new Set();
const counts = new Map();
for (const line of readFileSync(input, 'utf8').split('\n')) {
  if (!line.trim()) continue;
  const record = JSON.parse(line);
  if (!WANT.has(record.fn)) continue;
  const v = vector(record);
  if (!v) continue;
  const ctx = record.args[0].$ctx;
  v.limits = [ctx.work, ctx.allocation];
  const text = JSON.stringify(v);
  if (lines.has(text)) continue;
  lines.add(text);
  counts.set(v.k, (counts.get(v.k) ?? 0) + 1);
}
writeFileSync(output, [...lines].join('\n') + '\n');
console.log(`${lines.size} vectors`, Object.fromEntries(counts));
