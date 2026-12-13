// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G11 vectors: TypeScript's own answers for the differential and its pole coverage, the connection and Hermite's
// reduction, the reduction at infinity and to simple poles, exactness, residues (direct, covered, split, related),
// trace-log and native primitives with their derivatives, the genus-zero route and exactness on rational
// presentations, from three sources (no TypeScript runs here): G0's capture (G11 is gate 10 there, the old numbering),
// the G11 referee (TypeScript answering the captured calls kept only as "large" and the outside reviews' cases, once
// each) and TypeScript's recorded solves of G0's 47 saved problems (G4's recording, gate 10).
// Parity compares results, not TypeScript's steps (owner, 2026-12-12): each vector keeps an answer's results only
// (divisors and residues by place, values, kinds, polynomials, conditions); a field part is kept whole and compared up
// to a constant by Rust; sets of places are sorted.
// crates/rezanova-integration/tests/vectors_port4_g11.rs replays them in Rust. From the repository root:
//   node tools/integration-port/vectors-port4-g11.mjs .task_tmp/port4-g0/capture/by-gate/G10.jsonl \
//     .task_tmp/port4-g11/referee .task_tmp/port4-g4/record/out crates/rezanova-integration/tests/vectors [full dir]
// writes port4-g11.jsonl (capture and referee) and port4-g11r.jsonl (recorded solves), distinct lines only. Values,
// fields, curves and places are normalized as at G10 (vectors-port4-g10.mjs). A refusal of TypeScript's proof-size
// bounds, or of a value from another field instance (an object-identity check), is counted and left out. Any answer above 16 KB is kept as {digest, bytes} (FNV-1a 64 of its JSON text).
import { createHash } from 'node:crypto';
import { closeSync, existsSync, openSync, readFileSync, readSync, readdirSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

const [captured, refereeDir, recordDir, outDir, fullDir] = process.argv.slice(2);
if (!outDir) throw new Error('usage: vectors-port4-g11.mjs <G10.jsonl> <referee dir> <record dir> <out dir> [full dir]');

// ---- Resolution (as G9's tool). ----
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
const mat = (m) => m.map(vals);
function tower(f) {
  const c = chain(f);
  return { base: c.base, levels: c.fields.map((g) => ({ v: g.ring.variable, rel: val(g.construction.relation) })) };
}
const owner = (curve) => curve.__curve ?? curve.owner;
const curveTower = (curve) => tower(owner(curve));
const chartOf = (f) => (isFrac(f) ? { nf: tower(f.ring.domain), var: f.ring.variable } : { nf: tower(f.domain), var: f.variable });
const str = (n) => String(n);

// ---- G9's records, reused. ----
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
const factorization = (f) => (f.kind === 'zero' ? { kind: 'zero' }
  : { kind: f.kind, route: f.route, unit: val(f.unit), factors: f.factors.map((x) => [val(x.polynomial), str(x.multiplicity)]) });
const conditions = (cs) => cs.map((c) => ({ kind: c.kind, path: c.path, value: val(c.value) }));
const space = (h) => ({
  steps: h.steps.map((s) => ({ target: s.target, relation: vals(s.relation), factors: vals(s.factors) })),
  reduced: mat(h.reduced), transformation: mat(h.transformation), weights: h.weights, leadingInverse: inverse(h.leadingInverse),
  indices: h.indices.map((i) => [i.row, i.power]), basis: mat(h.basis),
});
const residueAlgebra = (r) => ({
  base: tower(r.base), multiplication: r.multiplication.map((m) => m.map(vals)), seed: str(r.seed), primitive: vals(r.primitive),
  powers: r.powers.map(vals), inverse: inverse(r.inverse), relation: val(r.relation), factorization: factorization(r.factorization),
});

// ---- G10's records. ----
function solution(s) {
  const out = { reduced: mat(s.reduced), rank: s.rank, pivots: s.pivots, kind: s.kind };
  if (s.kind === 'consistent') { out.particular = vals(s.particular); out.nullspace = mat(s.nullspace); }
  return out;
}
const product = (p) => ({ left: ideal(p.left), right: ideal(p.right), result: ideal(p.result) });
const idealInverse = (r) => ({ preimage: { rows: lattice(r.preimage.rows), result: lattice(r.preimage.result) }, result: ideal(r.result), product: product(r.product) });
const power = (p) => ({
  input: ideal(p.input), exponent: str(p.exponent), unit: ideal(p.unit), inverse: p.inverse ? idealInverse(p.inverse) : null,
  steps: p.steps.map((s) => ({ multiply: s.multiply ? product(s.multiply) : null, square: s.square ? product(s.square) : null })),
  result: ideal(p.result),
});
const polynomialOrder = (o) => ({ input: val(o.input), prime: val(o.prime), quotients: vals(o.quotients), final: val(o.final), coprime: bezout(o.coprime) });
// A place by its name; in full only inside its decomposition.
const spec = (p) => ({ infinity: p.order.infinity, prime: val(p.prime), index: p.index });
const place = (p) => ({
  ...spec(p), algebra: residueAlgebra(p.algebra), residue: tower(p.residue), kernel: solution(p.kernel), ideal: ideal(p.ideal),
  ramification: str(p.ramification), residueDegree: str(p.residueDegree), degree: str(p.degree),
});
const decomposition = (d) => ({
  infinity: d.infinity, input: val(d.input), normalization: val(d.normalization), prime: val(d.prime), algebra: residueAlgebra(d.algebra),
  places: d.places.map(place), unit: ideal(d.unit), products: d.products.map(product), principal: ideal(d.principal),
});
const valuation = (v) => ({
  place: spec(v.place), input: val(v.input), coordinates: vals(v.coordinates), denominators: denominators(v.denominators),
  integral: vals(v.integral), norm: inverse(v.norm), normOrder: polynomialOrder(v.normOrder), denominatorOrder: polynomialOrder(v.denominatorOrder),
  unit: ideal(v.unit), powers: v.powers.map(product), integralOrder: str(v.integralOrder), value: str(v.value),
});
const entries = (es) => es.map((e) => ({ place: spec(e.place), coefficient: str(e.coefficient) }));
const divisor = (d) => ({ input: entries(d.input), entries: entries(d.entries), degree: str(d.degree) });
const principal = (p) => ({
  input: val(p.input),
  normalization: { coordinates: vals(p.normalization.coordinates), denominators: denominators(p.normalization.denominators), integral: vals(p.normalization.integral), norm: inverse(p.normalization.norm) },
  denominatorFactors: factorization(p.denominatorFactors), normFactors: factorization(p.normFactors),
  finite: p.finite.map(decomposition), infinity: decomposition(p.infinity), valuations: p.valuations.map(valuation),
  divisor: divisor(p.divisor), conditions: conditions(p.conditions),
});
const divisorLattice = (l) => ({
  infinity: l.infinity, unit: ideal(l.unit), components: l.components.map((c) => ({ index: c.index, power: power(c.power), product: product(c.product) })),
  ideal: ideal(l.ideal), lattice: lattice(l.lattice),
});
const rr = (r) => ({
  divisor: divisor(r.divisor), finite: divisorLattice(r.finite), infinity: divisorLattice(r.infinity), hess: space(r.hess),
  inverse: inverse(r.inverse), basis: vals(r.basis), dimension: r.dimension, conditions: conditions(r.conditions),
});
const projection = (p) => ({ primitive: val(p.primitive), coordinates: vals(p.coordinates), constantCoordinates: vals(p.constantCoordinates), projectionIndex: p.projectionIndex });
const rrPrincipality = (p) => ({ kind: p.kind, negative: divisor(p.negative), space: rr(p.space), witness: p.kind === 'principal' ? val(p.witness) : null });
const localParameter = (p) => ({ index: p.index, value: val(p.value), valuation: valuation(p.valuation) });
const slots = (ss) => ss.map((s) => [s.row, s.power]);
const expansion = (e) => ({
  place: spec(e.place), input: val(e.input), precision: str(e.precision), regular: e.regular ? valuation(e.regular) : null,
  parameter: localParameter(e.parameter), power: power(e.power), slots: slots(e.slots), lifts: vals(e.lifts), digitInverse: inverse(e.digitInverse),
  denominators: denominators(e.denominators), denominatorOrder: polynomialOrder(e.denominatorOrder), extended: power(e.extended),
  extendedSlots: slots(e.extendedSlots), elimination: solution(e.elimination), coefficients: vals(e.coefficients), digits: vals(e.digits),
  lift: val(e.lift), error: e.error ? valuation(e.error) : null,
});
const canonical = (g) => ({
  finiteFactors: factorization(g.finiteFactors), finite: g.finite.map(decomposition), infinity: decomposition(g.infinity),
  canonical: divisor(g.canonical), genus: str(g.genus),
});
const geometry = (g) => ({ ...canonical(g), zero: divisor(g.zero), globalFunctions: rr(g.globalFunctions) });
// Finite fields: an element of F_q as its polynomial's coefficients over F_p; a fraction as {n, d}.
const fq = (v) => v.polynomial.coefficients.map((c) => str(c.value));
const fqFrac = (v) => ({ n: v.numerator.coefficients.map(fq), d: v.denominator.coefficients.map(fq) });
const fqRows = (m) => m.map((row) => row.map(fqFrac));
const numberReduction = (x) => ({
  p: str(x.prime.characteristic), index: x.index, scale: str(x.scale), integral: x.integral.map(str), residue: x.residue.modulus.coefficients.map((c) => str(c.value)),
});
const goodReduction = (r) => ({
  geometry: geometry(r.geometry), number: numberReduction(r.number), genus: str(r.curve.genus),
  finite: fqRows(r.curve.finite.lattice.basis), infinity: fqRows(r.curve.infinity.lattice.basis),
  toFinite: fqRows(r.model.toFinite), toInfinity: fqRows(r.model.toInfinity),
});
const integralModel = (m) => ({ indices: m.indices, correspondence: inverse(m.correspondence), ideal: fqRows(m.ideal.lattice.basis) });

// The hyperelliptic routes: Mumford pairs, balanced divisors and Pell decisions in G5's shapes (vectors-port4-g5.mjs).
const or = (p) => (p === null ? null : val(p));
const pair = (x) => ({ u: val(x.u), v: val(x.v), q: val(x.normQuotient) });
const bez5 = (b) => ({ g: val(b.gcd), s: val(b.s), t: val(b.t) });
const comp = (x) => ({ left: pair(x.left), right: pair(x.right), common: bez5(x.common), opposite: bez5(x.opposite), lq: val(x.leftQuotient), rq: val(x.rightQuotient), result: pair(x.result) });
const reductions = (rs) => rs.map((r) => ({ input: pair(r.input), result: pair(r.result) }));
const cadd = (a) => ({ composition: comp(a.composition), reductions: reductions(a.reductions), result: pair(a.result) });
const cmul = (m) => ({ input: pair(m.input), coefficient: str(m.coefficient), base: pair(m.base), steps: m.steps.map((x) => ({ double: cadd(x.double), add: x.add ? cadd(x.add) : null })), result: pair(m.result) });
const bdiv = (d) => ({ pair: pair(d.pair), n: str(d.n) });
const flip = (f) => ({ method: f.method, input: pair(f.input), interpolation: val(f.interpolation), q: val(f.normQuotient), result: pair(f.result), plus: str(f.plus), minus: str(f.minus) });
const bnorm = (n) => ({ input: pair(n.input), n: str(n.n), ordinary: n.ordinary.map(flip), infinity: n.infinity.map(flip), result: bdiv(n.result) });
const badd = (a) => ({ composition: comp(a.composition), normalization: bnorm(a.normalization), result: bdiv(a.result) });
const binv = (x) => ({ input: bdiv(x.input), normalization: bnorm(x.normalization), result: bdiv(x.result) });
const bmul = (m) => ({ input: bdiv(m.input), coefficient: str(m.coefficient), inverse: m.inverse ? binv(m.inverse) : null, steps: m.steps.map((x) => ({ double: badd(x.double), add: x.add ? badd(x.add) : null })), result: bdiv(m.result) });
const pellDecision = (x) => ({
  maximumDegree: str(x.maximumDegree), squareFree: bez5(x.squareFree), polynomialPart: val(x.polynomialPart),
  steps: x.steps.map((st) => ({
    offset: val(st.offset), denominator: val(st.denominator), division: { q: val(st.division.quotient), r: val(st.division.remainder) },
    nextOffset: val(st.nextOffset), nextDenominator: val(st.nextDenominator), numerator: or(st.numerator), convergentDenominator: or(st.convergentDenominator), norm: or(st.norm),
  })),
  kind: x.kind, numerator: or(x.numerator), denominator: or(x.denominator), norm: or(x.norm), leastDegree: x.leastDegree === null ? null : str(x.leastDegree),
});
const witness = (fs) => fs.map((f) => [val(f.value), str(f.exponent)]);
const cantorTransport = (t) => ({
  place: spec(t.place), kind: t.kind, yResidue: or(t.yResidue), initial: pair(t.initial), reductions: reductions(t.reductions), pair: pair(t.pair),
  principalFactor: or(t.principalFactor),
});
const cantorClass = (x) => ({
  divisor: divisor(x.divisor), terms: x.terms.map((t) => ({ transport: cantorTransport(t.transport), multiple: cmul(t.multiple) })),
  additions: x.additions.map(cadd), pair: pair(x.pair), factors: witness(x.factors), conditions: conditions(x.conditions),
});
const balancedModel = (m) => ({ genus: m.domain.genus, plus: val(m.domain.plus), minus: val(m.domain.minus), infinityRemainder: val(m.domain.infinityRemainder), squareFree: bez5(m.domain.squareFree) });
const balancedTransport = (t) => ({
  place: spec(t.place), kind: t.kind, yResidue: or(t.yResidue), normalization: bnorm(t.normalization), result: bdiv(t.result), principalFactor: or(t.principalFactor),
});
const balancedClass = (x) => ({
  divisor: divisor(x.divisor), terms: x.terms.map((t) => ({ transport: balancedTransport(t.transport), multiple: bmul(t.multiple) })),
  additions: x.additions.map(badd), result: bdiv(x.result), factors: witness(x.factors), conditions: conditions(x.conditions),
});
const decision = (f) => (p) => ({ kind: p.kind, reduction: p.reduction ? f(p.reduction) : null });
const pellUnit = (u) => ({ pell: pellDecision(u.pell), argument: val(u.argument), conjugate: val(u.conjugate), inverse: val(u.inverse), norm: val(u.norm), conditions: conditions(u.conditions) });
const infinityPrincipality = (p) => ({
  infinity: { positive: spec(p.infinity.positive), negative: spec(p.infinity.negative), scaledY: val(p.infinity.scaledY), positiveResidue: val(p.infinity.positiveResidue), negativeResidue: val(p.infinity.negativeResidue) },
  coefficient: str(p.coefficient), pell: pellDecision(p.pell), unit: p.unit ? pellUnit(p.unit) : null, kind: p.kind, reason: p.reason, factors: witness(p.factors),
});

// ---- G11's results. ----
const byText = (a, b) => { const x = JSON.stringify(a), y = JSON.stringify(b); return x < y ? -1 : x > y ? 1 : 0; };
const sources = (ss) => ss.map((s) => ({ path: s.path, nonzero: Boolean(s.nonzero), value: val(s.value) }));
const residueEntries = (es) => es.filter((e) => e.minimal).map((e) => ({ place: spec(e.place), value: val(e.value), minimal: vals(e.minimal.polynomial.coefficients) })).sort(byText);
const residueData = (r) => ({ entries: residueEntries(r.entries), polynomial: val(r.lcm.common) });
const differential = (d) => ({ divisor: d.divisor ? divisor(d.divisor) : null, conditions: conditions(d.conditions) });
const coverage = (p) => ({ entries: p.entries.map((e) => ({ place: spec(e.place), order: e.order === null ? null : str(e.order) })), conditions: conditions(p.conditions) });
const connection = (c) => ({ e: val(c.denominators.common), matrix: c.matrix.map(vals) });
const hermiteResult = (h) => ({ steps: h.steps.map((s) => ({ v: val(s.v), m: str(s.ell + 1n) })), field: val(h.fieldPart), remainder: val(h.remainder), conditions: conditions(h.conditions) });
const infinityResult = (p) => (p.kind === 'reduced' ? { kind: p.kind, primitive: val(p.primitive), remainder: val(p.remainder) } : { kind: p.kind });
const reductionResult = (p) => (p.kind === 'simple-poles'
  ? { kind: p.kind, field: val(p.fieldPart), remainder: val(p.remainder), residues: residueData(p.residues) }
  : { kind: p.kind, field: val(p.hermite.fieldPart) });
const exactResult = (p) => ({ kind: p.kind, primitive: p.kind === 'primitive' ? val(p.primitive) : null });
const quotientSpec = (q) => changeSpec(q.change);
const traceTerm = (t) => ({ change: quotientSpec(t.quotient), weight: val(t.weight), unit: val(t.unit), factors: t.factors.map((f) => ({ value: val(f.value), exponent: str(f.exponent), norm: f.norm === undefined ? null : val(f.norm) })) });
const primitiveResult = (p) => ({ field: val(p.fieldPart), terms: p.terms.map(traceTerm), conditions: conditions(p.conditions) });
const splitResult = (p) => ({
  identity: p.quotient === null, constants: tower(p.splitting.target), roots: vals(p.splitting.roots),
  entries: p.residues.entries.map((e, i) => (e.minimal ? { place: spec(e.place), value: val(e.value), index: p.indices[i] } : null)).filter(Boolean).sort(byText),
});
const relationsResult = (p) => ({ rank: p.basisIndices.length, basis: vals(p.basis), denominator: str(p.denominator), divisors: p.divisors.map((d) => entries(d.entries).sort(byText)) });
const parameterResult = (p) => (p === null ? null : { place: spec(p.points.places[p.point]), parameter: val(p.parameter), x: val(p.xImage), basis: vals(p.basisImages) });
const constantParameterResult = (p) => (p === null ? null : { kind: p.kind });
const candidateResult = (p) => (p === null ? null : { kind: p.kind, field: val(p.primitive.fieldPart) });
const rationalExactResult = (p) => (p === null ? null : { kind: p.kind, primitive: p.kind === 'primitive' ? val(p.primitive) : null });

// ---- One call to one vector. ----
const KIND = {
  'algebraic-differential:algebraicIntegrationConditionSources': 'sources',
  'algebraic-differential:certifyAlgebraicDifferentialWithin': 'differential',
  'algebraic-differential:certifyAlgebraicDifferential': 'differential',
  'algebraic-pole-coverage:certifyAlgebraicPoleCoverageWithin': 'coverage',
  'algebraic-pole-coverage:certifyAlgebraicPoleCoverage': 'coverage',
  'algebraic-hermite:constructAlgebraicConnectionWithin': 'connection',
  'algebraic-hermite:reduceAlgebraicHermiteWithin': 'hermite',
  'algebraic-hermite:reduceAlgebraicHermite': 'hermite',
  'algebraic-infinity-reduction:reduceAlgebraicInfinityWithin': 'infinity',
  'algebraic-infinity-reduction:reduceAlgebraicInfinity': 'infinity',
  'algebraic-differential-reduction:reduceAlgebraicDifferentialWithin': 'reduction',
  'algebraic-differential-reduction:reduceAlgebraicDifferential': 'reduction',
  'algebraic-exact-differential:solveAlgebraicExactDifferentialWithin': 'exact',
  'algebraic-exact-differential:solveAlgebraicExactDifferential': 'exact',
  'algebraic-differential-residues:algebraicDifferentialResiduesWithin': 'residues',
  'algebraic-differential-residues:algebraicDifferentialResidues': 'residues',
  'algebraic-covered-residues:constructAlgebraicCoveredResiduesWithin': 'covered',
  'algebraic-covered-residues:constructAlgebraicCoveredResidues': 'covered',
  'algebraic-residue-splitting:splitAlgebraicResiduesWithin': 'split',
  'algebraic-residue-relations:combineAlgebraicResiduesWithin': 'relations',
  'algebraic-primitive:constructAlgebraicPrimitiveWithin': 'primitive',
  'algebraic-primitive:constructAlgebraicPrimitive': 'primitive',
  'algebraic-primitive:assembleAlgebraicPrimitiveWithin': 'assemble',
  'algebraic-primitive:differentiateAlgebraicPrimitiveWithin': 'derivative',
  'genus-zero-parameter:tryGenusZeroParameterWithin': 'parameter',
  'genus-zero-parameter:tryGenusZeroParameter': 'parameter',
  'genus-zero-constant-extension:tryGenusZeroConstantParameterWithin': 'constant-parameter',
  'genus-zero-constant-extension:tryGenusZeroConstantParameter': 'constant-parameter',
  'genus-zero-integration:tryProduceGenusZeroCandidateWithin': 'candidate',
  'genus-zero-integration:tryProduceGenusZeroCandidate': 'candidate',
  'rational-curve-exact-differential:trySolveRationalCurveExactDifferentialWithin': 'rational-exact',
  'rational-curve-exact-differential:trySolveRationalCurveExactDifferential': 'rational-exact',
};
const TRAILING = new Set(['withAlgebraicPrimitiveArithmeticWithin']);
// Base changes by identity within one recorded problem (as G9's tool).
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
// C′'s own variable is not captured either: an answer that shows it (a decomposition's residue algebra) names it.
function capturedChange(curve, name = 'gamma') {
  const t = curveTower(curve), [g, h] = t.levels;
  if (t.levels.length !== 2 || g.v !== 'gamma' || h.v !== 'theta') return null;
  if (!g.rel.every((c) => c.n.length <= 1 && c.d.length === 1 && c.d[0] === '1')) return null;
  if (!h.rel.every((c) => c.length <= 1)) return null;
  const constants = { base: 'Q', levels: [{ v: name, rel: g.rel.map((c) => c.n[0] ?? '0') }] };
  const source = { base: 'Qx', levels: [{ v: 'y', rel: h.rel.map((c) => c[0] ?? { n: [], d: ['1'] }) }] };
  return { tower: source, constants, embedding: { kind: g.rel.length === 2 ? 'identity' : 'extension', basis: [] } };
}
// The curve a call works on: a tower, or a base change Rust rebuilds; null when neither can be named.
function curveOn(a1, name) {
  const ch = changeOf(a1) ?? changeOf(a1?.curve);
  if (!ch && a1 && !a1.__curve && a1.owner && !a1.constants && !a1.coordinates?.constants) return null;
  const captured = a1?.__curve && a1.kind === 'constant-base-change' ? capturedChange(a1, name) : undefined;
  if (captured === null) return null;
  return ch ? { change: changeSpec(ch) } : captured ? { change: captured } : { tower: curveTower(a1) };
}
function vector(fn, args, out) {
  if (TRAILING.has(fn.split(':')[1])) return null;
  const k = KIND[fn] ?? (/:(verify|assert|reconstruct)/.test(fn) ? 'verifier' : null);
  if (!k) return null;
  const ctx = args.find((a) => a?.__ctx)?.__ctx;
  const v = { k, limits: ctx ? [Number(ctx.work), Number(ctx.allocation)] : null };
  if (k === 'verifier') return { ...v, fn };
  const err = out.err && !Array.isArray(out.err) ? [out.err.code ?? out.err.name, out.err.reason] : out.err;
  if (err && /differential bound/.test(err[1])) return { k: 'bounds' };
  // TypeScript's object-identity refusal of a value from another field instance: values carry no owner in Rust.
  if (err && err[0] === 'domain-mismatch' && err[1] === 'rational function field') return { k: 'ownership' };
  const ok = (f) => (err ? { err } : out.rich ? { rich: out.rich } : { ok: out.ok === null ? null : f(out.ok) });
  const [a1, a2, a3] = args.filter((a) => !a?.__ctx);
  // relations(split): the split's source curve and input; derivative(curve, primitive).
  const curveArg = k === 'relations' ? a1.source : a1;
  const on = curveOn(curveArg);
  if (!on) return { ...v, k: 'changed', fn };
  switch (k) {
    case 'sources': return { ...v, ...on, input: val(a2), returned: (a3 ?? []).map(val), out: ok(sources) };
    case 'differential': return { ...v, ...on, input: val(a2), out: ok(differential) };
    case 'coverage': return { ...v, ...on, input: val(a2), out: ok(coverage) };
    case 'connection': return { ...v, ...on, out: ok(connection) };
    case 'hermite': return { ...v, ...on, input: val(a2), out: ok(hermiteResult) };
    case 'infinity': return { ...v, ...on, input: val(a2), out: ok(infinityResult) };
    case 'reduction': return { ...v, ...on, input: val(a2), out: ok(reductionResult) };
    case 'exact': return { ...v, ...on, input: val(a2), out: ok(exactResult) };
    case 'residues': return { ...v, ...on, input: val(a2), out: ok(residueData) };
    case 'covered': return { ...v, ...on, input: val(a2), out: ok(residueData) };
    case 'split': return { ...v, ...on, input: val(a2), out: ok(splitResult) };
    case 'relations': return { ...v, ...on, input: val(a1.input), out: ok(relationsResult) };
    case 'primitive': return { ...v, ...on, field: val(a2), terms: a3.map((t) => ({ change: quotientSpec(t.quotient), weight: val(t.weight), unit: val(t.unit), factors: t.factors.map((f) => ({ value: val(f.value), exponent: str(f.exponent), norm: null })) })), out: ok(primitiveResult) };
    case 'assemble': return { ...v, ...on, field: val(a2), terms: a3.map(traceTerm), out: ok(primitiveResult) };
    case 'derivative': return { ...v, ...on, field: val(a2.fieldPart), terms: a2.terms.map(traceTerm), out: ok((d) => ({ derivative: val(d.derivative) })) };
    case 'parameter': return { ...v, ...on, out: ok(parameterResult) };
    case 'constant-parameter': return { ...v, ...on, out: ok(constantParameterResult) };
    case 'candidate': return { ...v, ...on, input: val(a2), out: ok(candidateResult) };
    case 'rational-exact': return { ...v, ...on, input: val(a2), out: ok(rationalExactResult) };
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
  if (text.length <= 16384) return vec;
  const digest = fnv(text);
  if (fullDir) writeFileSync(`${fullDir}/${digest}.json`, text);
  return { ...vec, out: { ok: { digest, bytes: Buffer.byteLength(text, 'utf8') } } };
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
const lines = { g11: new Map(), g11r: new Map() };
const counts = {};
const count = (key) => { counts[key] = (counts[key] ?? 0) + 1; };
function keep(which, raw, src) {
  if (raw?.k === 'bounds' || raw?.k === 'ownership') { count(`${which}:${raw.k}:${src}`); return; }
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
  if (r.out.rich) { count(`g11:rich:capture:${r.fn}`); continue; }
  attempt('g11', 'capture', () => { const value = fromCapture(r.fields); return vector(r.fn, r.args.map(value), r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out); });
}
// Each referee run: cases<suffix>.jsonl answered in answers<suffix>.jsonl (the main run, then the outside review's cases).
const runs = existsSync(refereeDir) ? readdirSync(refereeDir).map((f) => /^cases(.*)\.jsonl$/.exec(f)?.[1]).filter((x) => x !== undefined) : [];
for (const suffix of runs.sort()) {
  if (!existsSync(`${refereeDir}/answers${suffix}.jsonl`)) continue;
  const cases = readFileSync(`${refereeDir}/cases${suffix}.jsonl`, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));
  const answered = new Set();
  for (const l of linesOf(`${refereeDir}/answers${suffix}.jsonl`)) {
    const a = JSON.parse(l), c = cases[a.i];
    answered.add(a.i);
    attempt('g11', 'referee', () => {
      // A captured call TypeScript did not finish under the ceiling keeps the capture's own arguments (as G9's curves).
      if (!a.a && a.stop && !c.fn.startsWith('g11:')) {
        const vec = vector(c.fn, c.args.map(fromCapture(c.fields)), { err: ['resource-limit', a.stop] });
        return vec && { ...vec, case: c.name };
      }
      if (!a.a) { count(a.stop ? 'g11:stopped-plan:referee' : 'g11:unanswered-plan:referee'); return null; }
      const value = fromGraph(a.t);
      const vec = vector(a.fn, a.a.map(value), a.out.ok !== undefined ? { ok: value(a.out.ok) } : a.out);
      return vec && { ...vec, case: c.name };
    });
  }
  cases.forEach((_, i) => { if (!answered.has(i)) count('g11:unanswered:referee'); });
}
const files = readdirSync(recordDir).filter((f) => f.endsWith('.jsonl.gz')).sort((a, b) => parseInt(a.split('-')[1]) - parseInt(b.split('-')[1]));
for (const name of files) {
  const table = new Map();
  const value = fromGraph(table);
  for (const l of gunzipSync(readFileSync(`${recordDir}/${name}`)).toString('utf8').split('\n').filter(Boolean)) {
    const r = JSON.parse(l);
    if (r.o) { for (const [id, node] of r.o) table.set(id, node); continue; }
    if (r.gate !== 10) continue;
    attempt('g11r', 'record', () => {
      const args = r.a.map(value);
      const out = r.out.ok !== undefined ? { ok: value(r.out.ok) } : r.out;
      for (const a of args) register(a);
      register(out.ok);
      return vector(r.fn, args, out);
    });
  }
}
for (const which of ['g11', 'g11r']) writeFileSync(`${outDir}/port4-${which}.jsonl`, [...lines[which].values()].join('\n') + '\n');
console.log(JSON.stringify(counts, null, 1));
console.log('g11', lines.g11.size, 'g11r', lines.g11r.size);
