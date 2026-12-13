// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G2a differential vectors: TypeScript's own answers, as G0's capture run recorded them from the frozen
// kernel's tests (no TypeScript runs here), for the number-field GCD (`produceNumberFieldModularGcd[Within]`), the
// rational modular GCD (`rationalModularGcd`) and the construction of algebraic extensions
// (`constructAlgebraicExtension[Within]`, `verifyAlgebraicExtension`). crates/rezanova-integration/tests/
// vectors_port4_g2a.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g2a.mjs .task_tmp/port4-g0/capture/by-gate/G2.jsonl \
//     crates/rezanova-integration/tests/vectors/port4-g2a.jsonl
// One JSON object per line, distinct lines only:
// - k: gcd (the certificate's answer), rgcd (the polynomial or null), construct (a new level), reverify (a new level
//   checked again), ownership (TypeScript's registry refused a foreign value: Rust's types rule it out), evidence
//   (TypeScript checked a certificate in its own format: Rust's evidence is its own);
// - limits: [work, allocation], the two budgets Rust keeps (TypeScript's bit and degree caps are not ported);
// - base: Q or Qx (Q(x)); levels: the tower under the ring, bottom first, each {v, rel}; var: the ring's variable;
// - a value of Q is "n/d" (or "n"), of Q(x) {n: [..], d: [..]} with rational coefficients, of a level an array of
//   values of the level below (the reduced representative); a polynomial is an array of values;
// - out: {ok: …} (gcd: {gcd, qa, qb, kind}; rgcd: a polynomial or null; construct: true) or {err: [code, reason]}.
import { readFileSync, writeFileSync } from 'node:fs';

const [input, output] = process.argv.slice(2);
if (!input || !output) throw new Error('usage: vectors-port4-g2a.mjs <G2.jsonl> <out.jsonl>');

const WANT = new Map([
  ['number-field-modular-gcd:produceNumberFieldModularGcdWithin', 'gcd'],
  ['number-field-modular-gcd:produceNumberFieldModularGcd', 'gcd'],
  ['number-field-modular-gcd:verifyNumberFieldModularGcd', 'evidence'],
  ['number-field-modular-gcd:verifyNumberFieldModularGcdWithin', 'evidence'],
  ['rational-modular-gcd:rationalModularGcd', 'rgcd'],
  ['algebraic-field:constructAlgebraicExtensionWithin', 'construct'],
  ['algebraic-field:constructAlgebraicExtension', 'construct'],
  ['algebraic-field:verifyAlgebraicExtension', 'reverify'],
]);

const rationalText = (q) => (q.$q[1] === '1' ? q.$q[0] : `${q.$q[0]}/${q.$q[1]}`);

function value(node) {
  if (node.$q) return rationalText(node);
  if (node.$rf !== undefined) return { n: node.n.c.map(rationalText), d: node.d.c.map(rationalText) };
  if (node.$a !== undefined) return node.r.c.map(value);
  throw new Error(`unexpected value ${JSON.stringify(node).slice(0, 80)}`);
}

const polynomial = (node) => node.c.map(value);

/** The tower under a field index: base and levels, bottom first; null for a base other than Q or Q(x). */
function tower(fields, index) {
  const levels = [];
  let f = fields[index];
  while (f.k === 'alg') {
    levels.push({ v: fields[f.r].v, rel: polynomial(f.rel) });
    f = fields[f.p];
  }
  levels.reverse();
  if (f.k === 'Q') return { base: 'Q', levels };
  if (f.k === 'frac') {
    const ring = fields[f.r];
    if (ring.k === 'poly' && fields[ring.d].k === 'Q') return { base: 'Qx', levels };
  }
  return null;
}

const error = (e) => [e.code, e.reason];

const lines = readFileSync(input, 'utf8').trim().split('\n');
const seen = new Set();
const out = [];
const counts = {};
for (const line of lines) {
  const call = JSON.parse(line);
  let k = WANT.get(call.fn);
  if (!k) continue;
  const ctx = call.args.find((a) => a && a.$ctx);
  const ringArg = call.args.find((a) => a && a.$f !== undefined);
  const ring = call.fields[ringArg.$f];
  const t = tower(call.fields, ring.d);
  const polys = call.args.filter((a) => a && a.$p !== undefined);
  if (polys.some((p) => p.$p !== ringArg.$f)) k = 'ownership';
  const record = { k, limits: [ctx.$ctx.work, ctx.$ctx.allocation] };
  if (t === null) {
    // A base other than Q or Q(x) (here Q(√…)(x)): TypeScript's number-field routines decline it, and Rust's have no
    // entry for it; only the outcome is kept.
    record.base = 'other';
    record.out = call.out.err ? { err: error(call.out.err) } : { ok: call.out.ok === null ? null : 'value' };
    const text = JSON.stringify(record);
    if (!seen.has(text)) {
      seen.add(text);
      out.push(text);
      counts[`${k}-other`] = (counts[`${k}-other`] ?? 0) + 1;
    }
    continue;
  }
  Object.assign(record, t);
  record.var = ring.v;
  if (k === 'gcd' || k === 'rgcd') {
    record.a = polynomial(polys[0]);
    record.b = polynomial(polys[1]);
  } else if (k === 'construct' || k === 'reverify') {
    record.rel = polynomial(polys[0]);
  }
  if (call.out.err) record.out = { err: error(call.out.err) };
  else if (k === 'gcd') {
    const o = call.out.ok.$o;
    record.out = { ok: { gcd: polynomial(o.gcd), qa: polynomial(o.quotientA), qb: polynomial(o.quotientB), kind: o.kind } };
  } else if (k === 'rgcd') record.out = { ok: call.out.ok === null ? null : polynomial(call.out.ok) };
  else record.out = { ok: true };
  const text = JSON.stringify(record);
  if (seen.has(text)) continue;
  seen.add(text);
  out.push(text);
  counts[k] = (counts[k] ?? 0) + 1;
}
writeFileSync(output, `${out.join('\n')}\n`);
console.log(JSON.stringify(counts));
