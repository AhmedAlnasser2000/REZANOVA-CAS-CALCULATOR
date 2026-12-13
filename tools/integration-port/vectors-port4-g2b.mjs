// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G2b differential vectors: TypeScript's own answers, as G0's capture run recorded them from the frozen
// kernel's tests (no TypeScript runs here), for factorization over towers (`factorAlgebraicPolynomial[Within]`,
// `translatePolynomial`), norms (`produceAlgebraicFactorNormWithin`, `algebraicNormPolynomial`,
// `produceNumberFieldPolynomialNorm[Within]`), resultants (`produceNumberFieldModularResultant[Within]`,
// `produceNumberFieldPolynomialResultant[Within]`, `evaluateNumberFieldPolynomial`, `specializeNumberFieldBivariate`),
// small matrices (`invertExactMatrix`, `multiplyExactMatrices`, `transposeExactMatrix`, `equalExactMatrices`),
// derivatives (`differentiateAlgebraic[Within]`) and tower checks (`verifyAlgebraicChainWithin`, `algebraicHeight`).
// crates/rezanova-integration/tests/vectors_port4_g2b.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g2b.mjs .task_tmp/port4-g0/capture/by-gate/G2.jsonl \
//     crates/rezanova-integration/tests/vectors/port4-g2b.jsonl
// One JSON object per line, distinct lines only, with the conventions of vectors-port4-g2a.mjs (base, levels, values,
// limits, out); `k` names the call, and `skip` marks a vector replayed by kind only: `rich` (an answer the capture kept
// only by its kind), `ownership` (TypeScript's owner
// registry refused a foreign value), `bounds` (TypeScript's proof-size bounds, which Rust does not take), `other` (a
// base other than Q or Q(x)).
import { readFileSync, writeFileSync } from 'node:fs';

const [input, output] = process.argv.slice(2);
if (!input || !output) throw new Error('usage: vectors-port4-g2b.mjs <G2.jsonl> <out.jsonl>');

const WANT = new Map([
  ['algebraic-factorization:factorAlgebraicPolynomialWithin', 'factor'],
  ['algebraic-factorization:factorAlgebraicPolynomial', 'factor'],
  ['algebraic-factorization:translatePolynomial', 'translate'],
  ['algebraic-factorization:produceAlgebraicFactorNormWithin', 'norm'],
  ['algebraic-factorization:algebraicNormPolynomial', 'norm'],
  ['number-field-polynomial-norm:produceNumberFieldPolynomialNormWithin', 'norm'],
  ['number-field-polynomial-norm:produceNumberFieldPolynomialNorm', 'norm'],
  ['number-field-modular-resultant:produceNumberFieldModularResultantWithin', 'sres'],
  ['number-field-modular-resultant:produceNumberFieldModularResultant', 'sres'],
  ['number-field-polynomial-resultant:produceNumberFieldPolynomialResultantWithin', 'pres'],
  ['number-field-polynomial-resultant:produceNumberFieldPolynomialResultant', 'pres'],
  ['number-field-polynomial-resultant:evaluateNumberFieldPolynomial', 'eval'],
  ['number-field-polynomial-resultant:specializeNumberFieldBivariate', 'spec'],
  ['algebraic-matrix:invertExactMatrix', 'inv'],
  ['algebraic-matrix:multiplyExactMatrices', 'mul'],
  ['algebraic-matrix:transposeExactMatrix', 'transpose'],
  ['algebraic-matrix:equalExactMatrices', 'equal'],
  ['algebraic-derivative:differentiateAlgebraicWithin', 'deriv'],
  ['algebraic-derivative:differentiateAlgebraic', 'deriv'],
  ['algebraic-derivative:verifyAlgebraicChainWithin', 'chain'],
  ['algebraic-field:algebraicHeight', 'height'],
]);

const rationalText = (q) => (q.$q[1] === '1' ? q.$q[0] : `${q.$q[0]}/${q.$q[1]}`);
function value(node) {
  if (node.$q) return rationalText(node);
  if (node.$rf !== undefined) return { n: node.n.c.map(rationalText), d: node.d.c.map(rationalText) };
  if (node.$a !== undefined) return node.r.c.map(value);
  if (node.$p !== undefined) return node.c.map(value);
  throw new Error(`unexpected value ${JSON.stringify(node).slice(0, 80)}`);
}
const polynomial = (node) => node.c.map(value);

/** The tower of a field: base and levels, bottom first; null for a base other than Q or Q(x). */
function tower(fields, index) {
  const levels = [];
  let f = fields[index];
  while (f && f.k === 'alg') {
    levels.push({ v: fields[f.r].v, rel: polynomial(f.rel) });
    f = fields[f.p];
  }
  levels.reverse();
  if (f && f.k === 'Q') return { base: 'Q', levels };
  if (f && f.k === 'frac' && fields[f.r].k === 'poly' && fields[fields[f.r].d].k === 'Q') return { base: 'Qx', levels };
  return null;
}
/** The field under a polynomial ring (or a polynomial domain's ring). */
function domain(fields, ringIndex) {
  const ring = fields[ringIndex];
  if (ring.k === 'poly') {
    const d = fields[ring.d];
    if (d.k === 'polydom') return fields[d.r].d;
    return ring.d;
  }
  return ringIndex;
}
/** The field index of a value. */
function owner(node) {
  if (node.$q) return null;
  if (node.$rf !== undefined) return node.$rf;
  if (node.$a !== undefined) return node.$a;
  return null;
}

const error = (e) => [e.code, e.reason];
const seen = new Set();
const out = [];
const counts = {};
function emit(record) {
  const text = JSON.stringify(record);
  if (seen.has(text)) return;
  seen.add(text);
  out.push(text);
  const key = record.skip ? `${record.k}-${record.skip}` : record.k;
  counts[key] = (counts[key] ?? 0) + 1;
}

for (const line of readFileSync(input, 'utf8').trim().split('\n')) {
  const call = JSON.parse(line);
  const k = WANT.get(call.fn);
  if (!k) continue;
  const ctx = call.args.find((a) => a && a.$ctx);
  const record = { k, limits: ctx ? [ctx.$ctx.work, ctx.$ctx.allocation] : [1e15, 1e15] };
  const rest = call.args.filter((a) => !(a && (a.$ctx || a.$o)));
  const fieldArg = rest.find((a) => a && a.$f !== undefined);
  const fieldIndex = (() => {
    if (fieldArg) return ['factor', 'translate', 'sres', 'pres', 'eval', 'spec'].includes(k) ? domain(call.fields, fieldArg.$f) : fieldArg.$f;
    // transpose: the values carry their field.
    const first = rest.flat(2).find((v) => v && owner(v) !== null);
    return first ? owner(first) : 0;
  })();
  const t = call.fields.length ? tower(call.fields, fieldIndex ?? 0) : { base: 'Q', levels: [] };
  const err = call.out.err;
  if (call.out.rich !== undefined) {
    // An answer the capture kept only by its kind (it held evidence beyond plain data).
    emit({ k, skip: 'rich', out: { ok: true } });
    continue;
  }
  if (err && (err.code === 'domain-mismatch' && /ring|owner|callbacks/.test(err.reason))) {
    emit({ k, skip: 'ownership', out: { err: error(err) } });
    continue;
  }
  if (err && /differential bound/.test(err.reason)) {
    emit({ k, skip: 'bounds', out: { err: error(err) } });
    continue;
  }
  if (t === null) {
    emit({ k, skip: 'other', out: err ? { err: error(err) } : { ok: true } });
    continue;
  }
  Object.assign(record, t);
  if (fieldArg && call.fields[fieldArg.$f]?.v) record.var = call.fields[fieldArg.$f].v;
  const polys = rest.filter((a) => a && a.$p !== undefined);
  const matrices = rest.filter((a) => Array.isArray(a));
  const numbers = rest.filter((a) => typeof a === 'number');
  switch (k) {
    case 'factor':
    case 'norm':
      record.a = polynomial(polys[0]);
      break;
    case 'translate':
      record.a = polynomial(polys[0]);
      record.shift = value(rest.find((a) => a && (a.$a !== undefined || a.$q || a.$rf !== undefined)));
      break;
    case 'sres':
    case 'pres':
      record.a = polynomial(polys[0]);
      record.b = polynomial(polys[1]);
      break;
    case 'eval':
      record.a = polynomial(polys[0]);
      record.point = value(rest[rest.length - 1]);
      break;
    case 'spec':
      record.a = polynomial(polys[0]);
      record.point = rest[rest.length - 1].$n;
      break;
    case 'inv':
    case 'transpose':
      record.m = matrices[0].map((row) => row.map(value));
      if (k === 'transpose') record.columns = numbers[0];
      break;
    case 'mul':
      record.m = matrices[0].map((row) => row.map(value));
      record.n = matrices[1].map((row) => row.map(value));
      record.columns = numbers[0];
      break;
    case 'equal':
      record.m = matrices[0].map((row) => row.map(value));
      record.n = matrices[1].map((row) => row.map(value));
      break;
    case 'deriv':
      record.a = value(rest.find((a) => a && (a.$a !== undefined || a.$q || a.$rf !== undefined)));
      break;
    default:
      break;
  }
  if (err) record.out = { err: error(err) };
  else {
    const o = call.out.ok;
    const obj = o && o.$o;
    switch (k) {
      case 'factor':
        record.out = obj.kind === 'zero' ? { ok: null } : { ok: { route: obj.route, unit: value(obj.unit),
          factors: obj.factors.map((f) => [polynomial(f.$o.polynomial), f.$o.multiplicity.$n]) } };
        break;
      case 'norm': {
        const v = obj.value ?? obj.evidence?.$o.value ?? obj.proof?.$o.resultant;
        record.out = { ok: polynomial(v) };
        break;
      }
      case 'sres':
        record.out = { ok: { resultant: value(obj.resultant), method: obj.method } };
        break;
      case 'pres':
        record.out = { ok: polynomial(obj.resultant) };
        break;
      case 'translate':
      case 'spec':
        record.out = { ok: polynomial(o) };
        break;
      case 'eval':
        record.out = { ok: value(o) };
        break;
      case 'inv':
        record.out = { ok: o === null ? null : obj.inverse.map((row) => row.map(value)) };
        break;
      case 'mul':
      case 'transpose':
        record.out = { ok: o.map((row) => row.map(value)) };
        break;
      case 'equal':
      case 'height':
        record.out = { ok: o };
        break;
      case 'deriv':
        record.out = { ok: { kind: obj.kind, derivative: value(obj.derivative) } };
        break;
      default:
        record.out = { ok: true };
    }
  }
  emit(record);
}
writeFileSync(output, `${out.join('\n')}\n`);
console.log(JSON.stringify(counts));
