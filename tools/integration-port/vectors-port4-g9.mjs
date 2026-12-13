// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G9 differential vectors: TypeScript's own answers for algebraic curves over their exact constants (lattices
// over C[x], ideals, Riemann–Roch spaces by Hess's reduction, residue algebras, coefficient systems, models, base
// changes), from three sources (no TypeScript runs here): G0's capture of the frozen kernel's tests (G9 is gate 8 there,
// the old numbering), the G9 referee (TypeScript answering harder curves once each) and TypeScript's recorded solves of
// G0's 47 saved problems (G4's recording, gate 8). crates/rezanova-integration/tests/vectors_port4_g9.rs replays them in
// Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g9.mjs .task_tmp/port4-g0/capture/by-gate/G8.jsonl \
//     .task_tmp/port4-g9/referee .task_tmp/port4-g4/record/out crates/rezanova-integration/tests/vectors [full dir]
// writes port4-g9.jsonl (capture and referee) and port4-g9r.jsonl (recorded solves), distinct lines only. Values are
// normalized: a rational as its text, a fraction as {n, d} of its numerator's and denominator's coefficients, an
// algebraic element as its representative's coefficients, a polynomial as its coefficients (recursively); fields as
// towers {base, levels}; a curve by its owner's tower. Records keep what the parity compares (owner decisions, G8 and
// 2026-12-11): Hermite forms step for step; linear solves by their unique results; inverses by matrix and inverse;
// factorizations by route, unit and factors; fields by their relations. Curves and base changes, and any answer above
// 64 KB, are kept as {digest, bytes} (FNV-1a 64 of their JSON text), the text written to <full dir> when given.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [captured, refereeDir, recordDir, outDir, fullDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g9.mjs <G8.jsonl> <referee dir> <record dir> <out dir> [full dir]');

// ---- Resolution (as G8's tool), with captured curves by their owner field. ----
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

// ---- Towers and values. ----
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
// A value by its own shape: rational, fraction, algebraic element or polynomial.
function val(v) {
  if (v === null || v === undefined) return null;
  if (v.__q) return rationalText(v);
  if (v.numerator && v.denominator) return { n: v.numerator.coefficients.map(val), d: v.denominator.coefficients.map(val) };
  if (v.representative) return v.representative.coefficients.map(val);
  if (v.coefficients) return v.coefficients.map(val);
  throw new Error('value shape');
}
const vals = (xs) => xs.map(val);
const mat = (m) => m.map(vals);
function tower(f) {
  const c = chain(f);
  return { base: c.base, levels: c.fields.map((g) => ({ v: g.ring.variable, rel: val(g.construction.relation) })) };
}
// A curve's owner: a captured reference or a recorded view.
const owner = (curve) => curve.__curve ?? curve.owner;
const curveTower = (curve) => tower(owner(curve));
// The constants C of C(x) or C[x], and the variable.
const chartOf = (f) => (isFrac(f) ? { nf: tower(f.ring.domain), var: f.ring.variable } : { nf: tower(f.domain), var: f.variable });

// ---- G9's records. ----
const bezout = (b) => ({ gcd: val(b.gcd), s: val(b.s), t: val(b.t) });
const inverse = (m) => ({ matrix: mat(m.matrix), inverse: mat(m.inverse) });
const denominators = (d) => ({
  input: vals(d.input),
  steps: d.steps.map((s) => ({ gcd: bezout(s.gcd), left: val(s.left), right: val(s.right), next: val(s.next) })),
  common: val(d.common),
});
const hermite = (h) => ({
  input: h.input.map(vals), columns: h.columns,
  operations: h.operations.map((op) => (op.kind === 'swap' ? { kind: 'swap', target: op.target, source: op.source }
    : op.kind === 'add' ? { kind: 'add', target: op.target, source: op.source, factor: val(op.factor) }
      : { kind: 'scale', target: op.target, factor: val(op.factor) })),
  reduced: h.reduced.map(vals), transformation: h.transformation.map(vals), pivots: h.pivots,
});
const lattice = (l) => ({
  dimension: l.dimension, input: mat(l.input), denominators: denominators(l.denominators), hermite: hermite(l.hermite),
  basis: mat(l.basis), inverse: inverse(l.inverse),
});
const ideal = (i) => ({ infinity: i.order.infinity, lattice: lattice(i.lattice) });
const order = (o) => ({
  infinity: o.infinity, lattice: lattice(o.lattice), multiplication: o.multiplication.map((m) => m.map(vals)),
  traces: vals(o.traces), gram: mat(o.gram), traceInverse: inverse(o.traceInverse), discriminant: val(o.discriminant),
});
const curve = (c) => ({
  coordinates: { basis: vals(c.coordinates.basis), expanded: vals(c.coordinates.expanded), inverse: inverse(c.coordinates.inverse), relation: val(c.coordinates.relation) },
  finite: order(c.finite), infinity: order(c.infinity),
});
const factorization = (f) => (f.kind === 'zero' ? { kind: 'zero' }
  : { kind: f.kind, route: f.route, unit: val(f.unit), factors: f.factors.map((x) => [val(x.polynomial), String(x.multiplicity)]) });
const quadratic = (m) => ({ b: val(m.b), c: val(m.c), polynomial: val(m.polynomial), squareFree: bezout(m.squareFree), x: val(m.x), y: val(m.y), inverseGenerator: val(m.inverseGenerator) });
const models = {
  quadratic: (r) => r && { b: val(r.b), c: val(r.c), square: val(r.square) },
  basis: (r) => ({ x: val(r.x), y: val(r.y), inverseGenerator: val(r.inverseGenerator) }),
  split: (r) => r && { ...quadratic(r), halfDegree: r.halfDegree },
  ramified: (r) => r && quadratic(r),
  elliptic: (r) => r && { ...quadratic(r), square: val(r.square), leading: val(r.leading) },
  parametrization: (r) => r && {
    kind: r.kind, denominator: val(r.denominator), quotients: vals(r.quotients), cleared: vals(r.cleared), A: val(r.A), B: val(r.B),
    xImage: val(r.xImage), parameter: val(r.parameter), derivative: val(r.parameterDerivative.derivative), basisImages: vals(r.basisImages),
  },
};
const conditions = (cs) => cs.map((c) => ({ kind: c.kind, path: c.path, value: val(c.value) }));
const space = (h) => ({
  steps: h.steps.map((s) => ({ target: s.target, relation: vals(s.relation), factors: vals(s.factors) })),
  reduced: mat(h.reduced), transformation: mat(h.transformation), weights: h.weights, leadingInverse: inverse(h.leadingInverse),
  indices: h.indices.map((i) => [i.row, i.power]), basis: mat(h.basis),
});
const residueAlgebra = (r) => ({
  base: tower(r.base), multiplication: r.multiplication.map((m) => m.map(vals)), seed: String(r.seed), primitive: vals(r.primitive),
  powers: r.powers.map(vals), inverse: inverse(r.inverse), relation: val(r.relation), factorization: factorization(r.factorization),
});
const latticeInput = (l) => ({ ...chartOf(l.scalar), input: mat(l.input), n: l.dimension });

// ---- One call to one vector. ----
const KIND = {
  'algebraic-curve-lattice:constructCurveLattice': 'lattice',
  'algebraic-curve-lattice:preimageCurveLattice': 'preimage',
  'algebraic-curve-lattice:curveDenominators': 'denominators',
  'algebraic-curve-lattice:intersectCurveLattices': 'intersection',
  'algebraic-curve-coordinates:reciprocalCurveScalar': 'reciprocal',
  'algebraic-hess-lattice:curveScalarOrderAtZero': 'order-at-zero',
  'algebraic-hess-lattice:solveHessLatticeSpace': 'hess',
  'algebraic-residue-algebra:residueCurvePolynomial': 'residue',
  'algebraic-residue-algebra:constructCurveResidueAlgebra': 'residue-algebra',
  'elliptic-curve-model:evaluateEllipticPolynomial': 'evaluate',
  'algebraic-fractional-ideal:constructCurveIdeal': 'ideal',
  'algebraic-fractional-ideal:unitCurveIdeal': 'unit-ideal',
  'algebraic-fractional-ideal:multiplyCurveIdeals': 'product',
  'algebraic-fractional-ideal:invertCurveIdeal': 'inverse',
  'algebraic-fractional-ideal:equalCurveIdeals': 'equal',
  'algebraic-fractional-ideal:curveIdealContainsVector': 'contains',
  'algebraic-fractional-ideal:curveIdealPowerBasis': 'power-basis',
  'algebraic-coefficient-system:constructAlgebraicCoefficientSystem': 'coefficient-system',
  'algebraic-coefficient-system:combineAlgebraicConstantColumns': 'combine',
  'elliptic-curve-model:ellipticNativeConstantInCurveWithin': 'native-constant',
  'quadratic-curve-presentation:quadraticCurveEquationWithin': 'quadratic',
  'quadratic-curve-presentation:quadraticCurveNativeBasis': 'quadratic-basis',
  'hyperelliptic-curve-model:trySplitHyperellipticModel': 'split',
  'hyperelliptic-curve-model:trySplitHyperellipticModelWithin': 'split',
  'ramified-hyperelliptic-model:tryRamifiedHyperellipticModel': 'ramified',
  'ramified-hyperelliptic-model:tryRamifiedHyperellipticModelWithin': 'ramified',
  'elliptic-curve-model:tryEllipticCurveModel': 'elliptic',
  'elliptic-curve-model:tryEllipticCurveModelWithin': 'elliptic',
  'rational-curve-parametrization:tryRationalCurveParametrization': 'parametrization',
  'rational-curve-parametrization:tryRationalCurveParametrizationWithin': 'parametrization',
  'algebraic-global-functions:constructAlgebraicGlobalFunctions': 'global',
  'algebraic-global-functions:constructAlgebraicGlobalFunctionsWithin': 'global',
  'algebraic-global-functions:reconstructAlgebraicGlobalFunctionsWithin': 'global-reconstruct',
  'algebraic-curve:certifyAlgebraicCurve': 'curve',
  'algebraic-curve:curveOrderCoordinates': 'order-coordinates',
  'algebraic-curve:curveOrderNative': 'order-native',
  'algebraic-curve-base-change:baseChangeAlgebraicCurveWithin': 'base-change',
  'algebraic-constant-quotient:convertAlgebraicConstantValue': 'quotient-convert',
  'algebraic-constant-quotient:constantQuotientWeight': 'quotient-weight',
  'algebraic-constant-quotient:mapAlgebraicConstantBaseChangeValue': 'quotient-map',
};
// Base changes by identity within one recorded problem: a base-changed curve's coordinates and orders lead back to the
// change (its source curve, C′ and the embedding), which the replay rebuilds.
const changes = new WeakMap();
function register(x) {
  if (!x || typeof x !== 'object') return;
  if (x.authority?.kind === 'constant-base-change') register(x.authority.evidence);
  if (x.change) register(x.change);
  if (x.lift && x.embedding && x.source && x.coordinates) {
    for (const o of [x, x.coordinates, x.finite, x.infinity]) if (o && typeof o === 'object') changes.set(o, x);
  }
}
const changeOf = (a) => (a?.authority?.kind === 'constant-base-change' ? a.authority.evidence : changes.get(a));
const embedding = (e) => ({ kind: e.kind, basis: vals(e.basis) });
const changeSpec = (c) => ({ tower: curveTower(c.source), constants: tower(c.constants), embedding: embedding(c.embedding) });
// G0's capture names a base-changed curve by its owner Q(x)(gamma)(theta) only; its change was not captured. Over C = Q
// (theta's relation lies in Q(x)) the change is determined: the source Q(x)(y) with theta's relation, C' = Q(gamma), and
// the one embedding of Q. Other changes cannot be rebuilt from the capture.
function capturedChange(curve) {
  const t = curveTower(curve), [g, h] = t.levels;
  if (t.levels.length !== 2 || g.v !== 'gamma' || h.v !== 'theta') return null;
  if (!g.rel.every((c) => c.n.length <= 1 && c.d.length === 1 && c.d[0] === '1')) return null;
  if (!h.rel.every((c) => c.length <= 1)) return null;
  const constants = { base: 'Q', levels: [{ v: 'gamma', rel: g.rel.map((c) => c.n[0] ?? '0') }] };
  const source = { base: 'Qx', levels: [{ v: 'y', rel: h.rel.map((c) => c[0] ?? { n: [], d: ['1'] }) }] };
  return { tower: source, constants, embedding: { kind: g.rel.length === 2 ? 'identity' : 'extension', basis: [] } };
}
const change = (c) => ({
  constants: tower(c.constants), field: tower(c.field), relation: val(c.coordinates.relation),
  originalImages: vals(c.originalImages), basisImages: vals(c.basisImages), finite: order(c.finite), infinity: order(c.infinity),
});
const unit = (u) => (u.kind === 'unit' ? { kind: 'unit', inverse: val(u.inverse) } : { kind: u.kind });
const conversion = (r) => ({
  scalars: r.scalars.map((x) => ({ numerator: val(x.numerator), denominator: val(x.denominator), inverse: unit(x.inverse), coefficients: vals(x.coefficients) })),
  polynomial: val(r.polynomial),
});
const lattices = new Set(['lattice', 'preimage']);
function vector(fn, args, out) {
  const k = KIND[fn] ?? (/:(verify|assert|reconstruct)/.test(fn) ? 'verifier' : null);
  if (!k) return null;
  const ctx = args.find((a) => a?.__ctx)?.__ctx;
  const v = { k, limits: ctx ? [Number(ctx.work), Number(ctx.allocation)] : null };
  if (k === 'verifier') return { ...v, fn };
  const err = out.err && !Array.isArray(out.err) ? [out.err.code ?? out.err.name, out.err.reason] : out.err;
  const ok = (f) => (err ? { err } : out.rich ? { rich: out.rich } : { ok: out.ok === null ? null : f(out.ok) });
  const [a1, a2, a3, a4] = args.filter((a) => !a?.__ctx);
  if (lattices.has(k)) return { ...v, ...chartOf(a1), input: mat(a2), n: a3, out: ok(k === 'lattice' ? lattice : (p) => ({ rows: lattice(p.rows), result: lattice(p.result) })) };
  switch (k) {
    case 'denominators': return { ...v, ...chartOf(a1), input: vals(a2), out: ok(denominators) };
    case 'intersection': return { ...v, a: latticeInput(a1), b: latticeInput(a2), out: ok((r) => ({ denominators: denominators(r.denominators), kernel: hermite(r.kernel), result: lattice(r.result) })) };
    case 'reciprocal': return { ...v, ...chartOf(a1), source: chartOf(a2.field).var, v: val(a2), out: ok(val) };
    case 'order-at-zero': return { ...v, ...chartOf(a1.field), v: val(a1), out: ok((r) => r) };
    case 'hess': return { ...v, finite: latticeInput(a1), infinity: latticeInput(a2), out: ok(space) };
    case 'residue': return { ...v, base: tower(a1), p: val(a2), out: ok(val) };
    case 'evaluate': return { ...v, nf: tower(a1.ring.domain), p: val(a1), x: val(a2), out: ok(val) };
    case 'contains': return { ...v, lattice: latticeInput(a1.lattice), vector: vals(a2), out: ok((r) => r) };
    case 'equal': return { ...v, a: latticeInput(a2.lattice), b: latticeInput(a3.lattice), out: ok((r) => r) };
    case 'base-change': return { ...v, tower: curveTower(a1), constants: tower(a2), embedding: embedding(a3), out: ok(change) };
    case 'quotient-convert': return { ...v, change: changeSpec(a1.change), v: val(a2), out: ok(conversion) };
    case 'quotient-weight': return { ...v, change: changeSpec(a1.change), v: val(a2), out: ok(val) };
    case 'quotient-map': return { ...v, change: changeSpec(a1.change), v: val(a2), out: ok(val) };
    // An order alone: its tables and the coordinates of 1 (the inverse's first column).
    case 'residue-algebra': return {
      ...v, ...chartOf(a1.lattice.scalar), infinity: a1.infinity, n: a1.lattice.dimension,
      multiplication: a1.multiplication.map((m) => m.map(vals)), one: vals(a1.lattice.inverse.inverse.map((row) => row[0])),
      prime: val(a2), out: ok(residueAlgebra),
    };
    default: break;
  }
  if (k === 'curve') return { ...v, tower: tower(a1), out: ok(curve) };
  const ch = changeOf(a1) ?? changeOf(a1?.curve);
  if (!ch && a1 && !a1.__curve && a1.owner && !a1.constants && !a1.coordinates?.constants) return { ...v, k: 'changed', fn };
  const captured = a1?.__curve && a1.kind === 'constant-base-change' ? capturedChange(a1) : undefined;
  if (captured === null) return { ...v, k: 'changed', fn };
  const t = curveTower(a1);
  const on = ch ? { change: changeSpec(ch) } : captured ? { change: captured } : { tower: t };
  switch (k) {
    case 'ideal': return { ...v, ...on, infinity: a2, input: mat(a3), out: ok(ideal) };
    case 'unit-ideal': return { ...v, ...on, infinity: a2, out: ok(ideal) };
    case 'product': return { ...v, ...on, infinity: a2.order.infinity, a: mat(a2.lattice.input), b: mat(a3.lattice.input), out: ok((r) => ideal(r.result)) };
    case 'inverse': return { ...v, ...on, infinity: a2.order.infinity, a: mat(a2.lattice.input), out: ok((r) => ({ preimage: { rows: lattice(r.preimage.rows), result: lattice(r.preimage.result) }, result: ideal(r.result), product: ideal(r.product.result) })) };
    case 'power-basis': return { ...v, ...on, infinity: a2.order.infinity, a: mat(a2.lattice.input), out: ok(mat) };
    case 'order-coordinates': return { ...v, ...on, infinity: a2.infinity, value: val(a3), out: ok(vals) };
    case 'order-native': return { ...v, ...on, infinity: a2.infinity, vector: vals(a3), out: ok(val) };
    case 'coefficient-system': return { ...v, ...on, target: val(a2), columns: vals(a3), out: ok((r) => ({ denominators: denominators(r.denominators), degree: r.degree, system: { rows: r.system.rows, columns: r.system.columns, matrix: mat(r.system.matrix), rhs: vals(r.system.rhs) } })) };
    case 'combine': return { ...v, ...on, coefficients: vals(a2), columns: vals(a3), out: ok(val) };
    case 'native-constant': return { ...v, ...on, v: val(a2), out: ok(val) };
    case 'quadratic': return { ...v, ...on, out: ok(models.quadratic) };
    case 'quadratic-basis': return { ...v, ...on, b: val(a2), out: ok(models.basis) };
    case 'split': case 'ramified': case 'elliptic': case 'parametrization': return { ...v, ...on, out: ok(models[k]) };
    case 'global': return { ...v, ...on, out: ok((r) => ({ rule: r.rule, dimension: r.dimension, basis: vals(r.basis), conditions: conditions(r.conditions) })) };
    case 'global-reconstruct': return { ...v, ...on, basis: vals(a2), conditions: a3.length, out: ok((r) => ({ basis: vals(r.basis) })) };
    default: return null;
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
  if (vec.k !== 'curve' && text.length <= 65536) return vec;
  const digest = fnv(text);
  if (fullDir) writeFileSync(`${fullDir}/${digest}.json`, text);
  return { ...vec, out: { ok: { digest, bytes: Buffer.byteLength(text, 'utf8') } } };
}

// ---- The three sources. ----
const lines = { g9: new Map(), g9r: new Map() };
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
  try { keep(which, f(), src); } catch (e) { count(`${which}:failed:${src}:${e.message.slice(0, 60)}`); }
}
for (const l of readFileSync(captured, 'utf8').split('\n').filter(Boolean)) {
  const r = JSON.parse(l);
  if (r.out.rich) { count(`g9:rich:capture:${r.fn}`); continue; }
  attempt('g9', 'capture', () => { const value = fromCapture(r.fields); return vector(r.fn, r.args.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out); });
}
if (existsSync(`${refereeDir}/cases.jsonl`) && existsSync(`${refereeDir}/answers.jsonl`)) {
  const cases = readFileSync(`${refereeDir}/cases.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const answers = new Map(readFileSync(`${refereeDir}/answers.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)).map((a) => [a.i, a]));
  const excluded = new Set(existsSync(`${refereeDir}/excluded.json`) ? JSON.parse(readFileSync(`${refereeDir}/excluded.json`, 'utf8')) : []);
  cases.forEach((c, i) => {
    if (excluded.has(c.name)) { count('g9:excluded:referee'); return; }
    const a = answers.get(i);
    if (!a) { count('g9:unanswered:referee'); return; }
    attempt('g9', 'referee', () => {
      // The referee records the real call's arguments; a curve case stopped before answering keeps the case's own.
      let fn = a.fn, args, out;
      if (a.a) {
        const value = fromGraph(a.t);
        args = a.a.map(value);
        out = a.out.ok !== undefined ? { ok: value(a.out.ok) } : a.out;
      } else if (c.fn === 'g9:curve') {
        fn = 'algebraic-curve:certifyAlgebraicCurve';
        args = c.args.map(fromCapture(c.fields));
        out = { err: ['resource-limit', a.stop ?? a.rebuild] };
      } else {
        count('g9:unanswered-plan:referee');
        return null;
      }
      const vec = vector(fn, args, out);
      return vec && { ...vec, case: c.name };
    });
  });
}
const files = readdirSync(recordDir).filter((f) => f.endsWith('.jsonl.gz')).sort((a, b) => parseInt(a.split('-')[1]) - parseInt(b.split('-')[1]));
for (const name of files) {
  const table = new Map();
  const value = fromGraph(table);
  for (const l of gunzipSync(readFileSync(`${recordDir}/${name}`)).toString('utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(l);
    if (r.o) { for (const [id, node] of r.o) table.set(id, node); continue; }
    if (r.gate !== 8) continue;
    attempt('g9r', 'record', () => {
      const args = r.a.map(value);
      const out = r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out;
      for (const a of args) register(a);
      register(out.ok);
      return vector(r.fn, args, out);
    });
  }
}
for (const which of ['g9', 'g9r']) writeFileSync(`${outDir}/port4-${which}.jsonl`, [...lines[which].values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g9', lines.g9.size, 'g9r', lines.g9r.size);
