// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G4 differential vectors: TypeScript's own answers for number-field presentations, embeddings and splitting,
// from three sources (no TypeScript runs here): G0's capture of the frozen kernel's tests (answers kept there), the
// G4 referee (TypeScript answering once each captured input whose answer G0 kept only as "rich"), and TypeScript
// solving G0's 47 saved problems once with every gate boundary of G4–G12 recorded. crates/rezanova-integration/tests/
// vectors_port4_g4.rs and vectors_port4_g4r.rs replay them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g4.mjs .task_tmp/port4-g0/capture/by-gate/G4.jsonl \
//     .task_tmp/port4-g4/referee .task_tmp/port4-g4/record/out crates/rezanova-integration/tests/vectors
// writes port4-g4.jsonl (capture and referee) and port4-g4r.jsonl (recorded solves). One JSON object per line,
// distinct lines only:
// - k: the call (coords, present, qxpresent, split, relative, relcoords, minpoly, reductions, reduceconst,
//   reducerational, integral, rowunit, invariants, presvalue, primcoords), or verifier / codec (TypeScript's own
//   checks and its saved-evidence codec: Rust's are its own, G14);
// - a tower is {base: Q | Qx, levels: [{v, rel}]}, bottom first; a value at height 0 is "n/d" over Q or {n, d} (rational
//   coefficients) over Q(x), above it the array of its representative's coefficients one height below; a polynomial
//   is an array of values; an embedding is {kind, basis, parent};
// - limits: [work, allocation]; out: {ok: …} or {err: [code, reason]}.
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [captured, refereeDir, recordDir, outDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g4.mjs <G4.jsonl> <referee dir> <record dir> <out dir>');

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
      case 'Fp': f = { __kind: 'PositivePrimeField', characteristic: BigInt(d.p) }; break;
      case 'ppoly': f = { __kind: 'PositivePolynomialRing', field: field(d.f), variable: d.v }; break;
      case 'Fq': f = { __kind: 'PositiveFiniteExtension', parent: field(d.p), ring: field(d.r) }; made[i] = f; f.modulus = value(d.m); return f;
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
    if (v.$rf !== undefined) return { field: field(v.$rf), numerator: value(v.n), denominator: value(v.d) };
    if (v.$a !== undefined) return { owner: field(v.$a), representative: value(v.r) };
    if (v.$fp !== undefined) return { owner: field(v.$fp), value: BigInt(v.v) };
    if (v.$fq !== undefined) return { owner: field(v.$fq), polynomial: value(v.p) };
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

// ---- Towers and values in the simple format. ----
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
function tower(f) {
  const c = chain(f);
  return { base: c.base, levels: c.fields.map((g) => ({ v: g.ring.variable, rel: poly(g.construction.relation, g.parent) })) };
}
function embedding(e) {
  if (e === null) return null;
  return { kind: e.kind, basis: (e.basis ?? []).map((b) => value(b, e.target)), parent: embedding(e.parent) };
}
const ints = (xs) => xs.map((x) => String(x));
const matrix = (m) => m.map((row) => row.map(rationalText));
const qxMatrix = (m, f) => m.map((row) => row.map((v) => value(v, f)));
const fp = (v) => String(v.value ?? v);
const fpoly = (p) => p.coefficients.map(fp);

// ---- One call to one vector. ----
const KIND = {
  'number-field-coordinates:numberFieldCoordinatesWithin': 'coords',
  'algebraic-presentation:algebraicCoordinates': 'coords',
  'number-field-presentation:constructNumberFieldPresentationWithin': 'present',
  'algebraic-presentation:algebraicPrimitivePresentationWithin': 'qxpresent',
  'number-field-splitting:splitNumberFieldPolynomialWithin': 'split',
  'relative-number-field:constructRelativeNumberFieldWithin': 'relative',
  'relative-number-field:relativeNumberFieldCoordinates': 'relcoords',
  'constant-minimal-polynomial:constantMinimalPolynomialWithin': 'minpoly',
  'algebraic-number-reduction:constructAlgebraicNumberReductions': 'reductions',
  'algebraic-number-reduction:reduceAlgebraicConstant': 'reduceconst',
  'algebraic-number-reduction:reduceRationalConstant': 'reducerational',
  'algebraic-number-reduction:integralConstantPresentation': 'integral',
  'number-field-row-content:numberFieldRowUnit': 'rowunit',
  'algebraic-invariants:algebraicInvariants': 'invariants',
  'algebraic-invariants:algebraicInvariantsWithin': 'invariants',
  'algebraic-presentation:presentationValue': 'presvalue',
  'algebraic-presentation:primitiveCoordinates': 'primcoords',
  'algebraic-normalized-value:algebraicNormalizedValueCodec': 'codec',
};
function presentation(p, owner) {
  const f = p.field ?? p.auxiliary;
  return {
    combination: ints(p.combination), primitive: value(p.primitive, owner), powers: p.powers.map((v) => value(v, owner)),
    inverse: isQ(f.parent) ? matrix((p.inverse ?? p.basis).inverse) : qxMatrix(p.basis.inverse, f.parent),
    relation: poly(f.construction.relation, f.parent),
  };
}
function vector(fn, args, out) {
  const k = KIND[fn] ?? (/:(verify|assert)/.test(fn) ? 'verifier' : null);
  if (!k) return null;
  const ctx = args.find((a) => a?.__ctx)?.__ctx;
  const v = { k, limits: ctx ? [Number(ctx.work), Number(ctx.allocation)] : null };
  if (k === 'verifier' || k === 'codec') return { ...v, fn };
  const err = out.err && !Array.isArray(out.err) ? [out.err.code ?? out.err.name, out.err.reason] : out.err;
  const ok = (f) => (err ? { err } : out.rich ? { rich: out.rich } : { ok: f(out.ok) });
  const [a1, a2, a3] = args.filter((a) => !a?.__ctx);
  switch (k) {
    case 'coords': {
      const owner = a1;
      return { ...v, tower: tower(owner), out: ok((r) => ({ basis: r.basis.map((b) => value(b, owner)), generators: r.generators.map((g) => value(g, owner)) })) };
    }
    case 'present':
      return { ...v, tower: tower(a1), out: ok((r) => ({ ...presentation(r, a1), embedding: embedding(r.embedding) })) };
    case 'qxpresent': {
      const owner = a1.owner;
      return { ...v, tower: tower(owner), out: ok((r) => ({ ...presentation(r, owner), generators: r.generatorCoordinates.map((g) => g.map((x) => value(x, r.auxiliary.parent))) })) };
    }
    case 'split': {
      const source = a1.domain;
      return { ...v, tower: tower(source), var: a1.variable, input: poly(a2, source), out: ok((r) => ({
        steps: r.steps.map((s) => {
          const f = s.input.ring.domain;
          return {
            input: poly(s.input, f), unit: value(s.factorization.unit, f),
            factors: s.factorization.factors.map((x) => [poly(x.polynomial, f), String(x.multiplicity)]),
            selected: s.selected,
            extension: s.extension ? poly(s.extension.construction.relation, f) : null,
            presentation: s.presentation ? presentation(s.presentation, s.extension) : null,
          };
        }),
        target: poly(r.target.construction.relation, Q), embedding: embedding(r.embedding), roots: r.roots.map((x) => value(x, r.target)),
      })) };
    }
    case 'relative':
      return { ...v, s: tower(a1), t: tower(a2), e: embedding(a3), out: ok((r) => ({
        degree: r.degree, powers: r.powers.map((x) => value(x, r.target)), inverse: matrix(r.inverse.inverse), relation: poly(r.relation, r.source),
      })) };
    case 'relcoords':
      return { ...v, s: tower(a1.source), t: tower(a1.target), e: embedding(a1.embedding), v: value(a2, a1.target), out: ok((r) => r.map((x) => value(x, a1.source))) };
    case 'minpoly':
      return { ...v, tower: tower(a2), hs: height(a1), input: value(a3, a2), out: ok((r) => ({ powers: r.powers.map((x) => value(x, a2)), polynomial: poly(r.polynomial, a1) })) };
    case 'reductions':
      return { ...v, tower: tower(a1), p: String(a2), out: ok((r) => r.map((x) => ({
        scale: String(x.scale), integral: ints(x.integral), factors: x.factors.factors.map((f) => [fpoly(f.polynomial), String(f.multiplicity)]),
        index: x.index, residue: fpoly(x.residue.modulus),
      }))) };
    case 'reduceconst':
      return { ...v, tower: tower(a1.source), p: String(a1.prime.characteristic), index: a1.index, v: value(a2, a1.source), out: ok((r) => fpoly(r.polynomial)) };
    case 'reducerational':
      return { ...v, p: String(a1.characteristic), q: rationalText(a2), out: ok((r) => fp(r)) };
    case 'integral':
      return { ...v, tower: tower(a1), out: ok((r) => ({ scale: String(r.scale), integral: ints(r.integral) })) };
    case 'rowunit': {
      const f = a1.domain;
      return { ...v, tower: tower(f), row: a2.map((p) => poly(p, f)), out: ok((r) => (r === null ? null : value(r, f))) };
    }
    case 'invariants': {
      const owner = a1;
      return { ...v, tower: tower(owner), v: value(a2, owner), out: ok((r) => ({ trace: value(r.trace, owner.parent), norm: value(r.norm.proof.resultant.coefficients[0] ?? { __q: ['0', '1'] }, owner.parent) })) };
    }
    // The proof is given (TypeScript's presentation, or G7's transport of a parent's presentation to a linear level).
    case 'presvalue':
      return { ...v, tower: tower(a1.owner), proof: presentation(a2, a1.owner), v: value(a3, a2.auxiliary), out: ok((r) => value(r, a1.owner)) };
    case 'primcoords':
      return { ...v, tower: tower(a1.owner), proof: presentation(a2, a1.owner), v: value(a3, a1.owner), out: ok((r) => r.map((x) => value(x, a1.base))) };
    default:
      return null;
  }
}

// ---- The three sources. ----
const lines = { g4: new Map(), g4r: new Map() };
const counts = {};
function keep(which, vec, source) {
  if (!vec) return;
  const text = JSON.stringify(vec);
  const key = createHash('sha1').update(text).digest('base64');
  if (!lines[which].has(key)) lines[which].set(key, text);
  counts[`${which}:${vec.k}:${source}`] = (counts[`${which}:${vec.k}:${source}`] ?? 0) + 1;
}
function attempt(which, source, f) {
  try { keep(which, f(), source); } catch (e) { counts[`${which}:failed:${source}:${e.message.slice(0, 50)}`] = (counts[`${which}:failed:${source}:${e.message.slice(0, 50)}`] ?? 0) + 1; }
}
const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
const answers = new Map(readFileSync(`${refereeDir}/answers.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)).map((a) => [a.i, a]));
for (const l of readFileSync(captured, 'utf8').split('\n').filter(Boolean)) {
  const r = JSON.parse(l);
  if (r.out.rich) continue;
  attempt('g4', 'capture', () => { const value = fromCapture(r.fields); return vector(r.fn, r.args.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out); });
}
cases.forEach((c, i) => {
  const a = answers.get(i);
  attempt('g4', 'referee', () => {
    const args = c.args.map(fromCapture(c.fields));
    const out = a.out?.ok ? { ok: fromGraph(a.t)(a.out.ok) } : a.out ?? { err: ['resource-limit', a.stop] };
    return vector(c.fn, args, out);
  });
});
const files = readdirSync(recordDir).filter((f) => f.endsWith('.jsonl.gz')).sort((a, b) => parseInt(a.split('-')[1]) - parseInt(b.split('-')[1]));
for (const name of files) {
  const table = new Map();
  for (const l of gunzipSync(readFileSync(`${recordDir}/${name}`)).toString('utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(l);
    if (r.o) { for (const [id, node] of r.o) table.set(id, node); continue; }
    if (r.gate !== 4) continue;
    attempt('g4r', 'record', () => { const value = fromGraph(table); return vector(r.fn, r.a.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out); });
  }
}
for (const which of ['g4', 'g4r']) writeFileSync(`${outDir}/port4-${which}.jsonl`, [...lines[which].values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g4', lines.g4.size, 'g4r', lines.g4r.size);
