// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G7 differential vectors: TypeScript's own answers for Cantor's and the balanced arithmetic, the bounded Pell
// solver and the class orders over finite fields, from two sources (no TypeScript runs here): G0's capture of the
// frozen kernel's tests (answers kept there) and the G7 referee (TypeScript answering once each case built from the
// kernel's tests and further curves over F_p and its extensions, with every proof object, its steps included, its
// function factors, and for the orders the bound, the annihilating multiple and the prime exclusions).
// crates/rezanova-integration/tests/vectors_port4_g7.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g7.mjs .task_tmp/port4-g0/capture/by-gate/G6.jsonl \
//     .task_tmp/port4-g7/referee crates/rezanova-integration/tests/vectors
// (G0 numbered this gate G6.) Writes port4-g7.jsonl, one JSON object per line, distinct lines only:
// - k: the call (cantordomain, cantorpair, cantoradd, cantormultiple, cantororder, balanceddomain, balanceddivisor,
//   balancedadd, balancedinverse, balancedmultiple, balancedorder, pell, pellfield), or adapter (TypeScript's closure
//   table over a polynomial ring, which Rust's generic arithmetic replaces; not replayed);
// - tower: [{p}, {v, m}, …], each modulus as element indices of its parent; values are TypeScript's element indices;
//   a polynomial is an array of values, constant first; var is the polynomial variable;
// - the curve is y² = h; root names ∞⁺ of a balanced model; a Cantor pair is [u, v], a balanced divisor [u, v, n];
//   e is a multiple's coefficient or Pell's degree bound;
// - limits: [work, allocation]; out: {ok: …} or {err: [code, reason]} (shapes as in port4-g5.jsonl; an order is
//   {bound, order, multiple, functions, factors, exclusions}).
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';

const [captured, refereeDir, outDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g7.mjs <G6.jsonl> <referee dir> <out dir>');

const KIND = {
  'positive-cantor:constructPositiveCantorDomain': 'cantordomain',
  'positive-balanced-cantor:constructPositiveBalancedDomain': 'balanceddomain',
  'positive-cantor:positiveCantorArithmetic': 'adapter',
  'positive-pell:solvePositivePell': 'pell',
  'positive-pell:solvePositivePellWithin': 'pell',
  'positive-pell:verifyPositivePellField': 'pellfield',
};

// Finite-field values of the capture as element indices, and towers bottom first.
function decoder(fields) {
  const size = (i) => {
    const f = fields[i];
    if (f.k === 'Fp') return BigInt(f.p);
    if (f.k === 'Fq') return size(f.p) ** BigInt(f.m.c.length - 1);
    throw new Error(`not a finite field: ${f.k}`);
  };
  const index = (node) => {
    if (node.$fp !== undefined) return BigInt(node.v);
    if (node.$fq !== undefined) {
      const q = size(fields[node.$fq].p);
      let n = 0n;
      for (let i = node.p.c.length - 1; i >= 0; i--) n = n * q + index(node.p.c[i]);
      return n;
    }
    throw new Error(`not a field element: ${JSON.stringify(node).slice(0, 80)}`);
  };
  const poly = (node) => node.c.map((x) => index(x).toString());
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
  return { index, poly, tower };
}

function fromCapture(r) {
  const k = KIND[r.fn];
  if (!k) return null;
  const ctx = r.args.find((a) => a?.$ctx)?.$ctx;
  const limits = ctx ? [Number(ctx.work), Number(ctx.allocation)] : null;
  if (k === 'adapter') return { k, fn: r.fn, limits };
  const d = decoder(r.fields);
  const err = r.out.err && [r.out.err.code ?? r.out.err.name, r.out.err.reason];
  if (k === 'pellfield') return { k, tower: d.tower(r.args[1].$f), limits, out: err ? { err } : { ok: null } };
  const ringIndex = r.args[2].$f;
  const v = { k, tower: d.tower(r.args[1].$f), var: r.fields[ringIndex].v, h: d.poly(r.args[3]), limits };
  if (k === 'balanceddomain') v.root = d.index(r.args[4]).toString();
  if (k === 'pell') v.e = r.args[4].$n;
  if (err) return { ...v, out: { err } };
  const o = r.out.ok.$o;
  const bez = (b) => ({ g: d.poly(b.$o.gcd), s: d.poly(b.$o.s), t: d.poly(b.$o.t) });
  if (k === 'pell') {
    const or = (p) => (p === null ? null : d.poly(p));
    const steps = o.steps.map(({ $o: s }) => ({
      offset: d.poly(s.offset), denominator: d.poly(s.denominator), division: { q: d.poly(s.division.$o.quotient), r: d.poly(s.division.$o.remainder) },
      nextOffset: d.poly(s.nextOffset), nextDenominator: d.poly(s.nextDenominator), numerator: or(s.numerator), convergentDenominator: or(s.convergentDenominator), norm: or(s.norm),
    }));
    return { ...v, out: { ok: {
      maximumDegree: o.maximumDegree.$n, squareFree: bez(o.squareFree), polynomialPart: d.poly(o.polynomialPart), steps, kind: o.kind,
      numerator: or(o.numerator), denominator: or(o.denominator), norm: o.norm === null ? null : d.index(o.norm).toString(), leastDegree: o.leastDegree === null ? null : o.leastDegree.$n,
    } } };
  }
  const ok = k === 'cantordomain'
    ? { genus: o.genus, squareFree: bez(o.squareFree) }
    : { genus: o.genus, plus: d.poly(o.plus), minus: d.poly(o.minus), infinityRemainder: d.poly(o.infinityRemainder), squareFree: bez(o.squareFree) };
  return { ...v, out: { ok } };
}

const lines = new Map();
const counts = {};
function keep(vec, source) {
  if (!vec) return;
  const text = JSON.stringify(vec);
  const key = createHash('sha1').update(text).digest('base64');
  if (!lines.has(key)) lines.set(key, text);
  counts[`${vec.k}:${source}`] = (counts[`${vec.k}:${source}`] ?? 0) + 1;
}
for (const l of readFileSync(captured, 'utf8').split('\n').filter(Boolean)) keep(fromCapture(JSON.parse(l)), 'capture');
const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
const answers = new Map(readFileSync(`${refereeDir}/answers.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)).map((a) => [a.i, a]));
cases.forEach((c, i) => {
  const a = answers.get(i);
  if (!a) throw new Error(`referee case ${i} has no answer`);
  const { k, tower, var: x, h, ...rest } = c;
  keep({ k, tower, var: x, h, ...rest, limits: [20000000000, 1000000000000], out: a.out ?? { err: ['resource-limit', a.stop] } }, 'referee');
});
writeFileSync(`${outDir}/port4-g7.jsonl`, [...lines.values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g7', lines.size);
