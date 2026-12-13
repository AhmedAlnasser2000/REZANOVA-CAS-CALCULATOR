// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT4 G3 recorded vectors: TypeScript's own answers for G3's entry points that take proof objects (orders,
// maximality, models, Hess's spaces, ideals, places, divisors, valuations, Riemann–Roch, classes and divisor
// orders), recorded while TypeScript solved G0's 47 saved problems once each (`.task_tmp/port4-g3/record/`, one
// process per problem, 180 s ceiling). crates/rezanova-integration/tests/vectors_port4_g3r.rs replays them in Rust.
// From the repository root:
//   node tools/integration-port/vectors-port4-g3r.mjs .task_tmp/port4-g3/record/out \
//     crates/rezanova-integration/tests/vectors/port4-g3r.jsonl
// One JSON object per line, distinct lines only:
//   k       the entry point;
//   tower   the constant field, prime first, as in vectors-port4-g3.mjs;
//   curve   {rel, finite, infinity, genus}: the relation's coefficients (fractions {n, d} of index polynomials in x)
//           and, when the call has a curve, both orders' lattice rows (fractions in x, resp. in u = 1/x);
//   a, b, c the call's other inputs (lattices {n, input, inf}, orders, places {inf, prime, index}, divisors
//           [{place, coefficient}], ideals {inf, input, order} with their order's lattice rows, class
//           representatives {finite, infinity, degree, input, anchor, witness}, values [fractions], integers as
//           decimal strings);
//   out     {ok: TypeScript's answer} or {err: [code, reason]}.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';

const [dir, output] = process.argv.slice(2);
if (!dir || !output) throw new Error('usage: vectors-port4-g3r.mjs <record/out> <out.jsonl>');

const KIND = new Map([
  ['reduced-curve:constructReducedCurveOrder', 'order'],
  ['reduced-normality:certifyReducedOrderMaximality', 'maximality'],
  ['reduced-model:constructReducedCurveModel', 'model'],
  ['positive-hess:solvePositiveHessSpace', 'hess'],
  ['reduced-ideal:constructReducedIdeal', 'ideal'],
  ['reduced-ideal:multiplyReducedIdeals', 'multiply'],
  ['reduced-ideal:invertReducedIdeal', 'invert'],
  ['reduced-ideal:powerReducedIdeal', 'power'],
  ['reduced-place:decomposeReducedPlaces', 'places'],
  ['reduced-divisor:constructReducedDivisor', 'divisor'],
  ['reduced-divisor:reducedValuation', 'valuation'],
  ['reduced-riemann-roch:solveReducedRiemannRoch', 'rr'],
  ['reduced-class:reduceFiniteDivisorClass', 'reduce'],
  ['reduced-class:addFiniteDivisorClasses', 'add'],
  ['reduced-class-equality:decideReducedClassEquality', 'equality'],
  ['reduced-divisor-order:decideReducedDivisorOrder', 'divorder'],
]);

function decoder(fields) {
  const sizes = new Map();
  const size = (i) => {
    if (sizes.has(i)) return sizes.get(i);
    const f = fields[i];
    const s = f.k === 'Fp' ? BigInt(f.p) : size(f.p) ** BigInt(f.m.c.length - 1);
    sizes.set(i, s);
    return s;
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
  const value = (node) => {
    if (node === null || typeof node !== 'object') return node;
    if (Array.isArray(node)) return node.map(value);
    if (node.$pf !== undefined) return { n: poly(node.n), d: poly(node.d) };
    if (node.$p !== undefined) return poly(node);
    if (node.$fp !== undefined || node.$fq !== undefined) return index(node).toString();
    if (node.$n !== undefined) return node.$n;
    if (node.$rc !== undefined) return node.c.map(value);
    if (node.$lat !== undefined) return { n: node.n, inf: fields[fields[node.$lat].r].v !== xVariable(), input: value(node.input) };
    if (node.$ord !== undefined) return { inf: node.$ord, lat: value(node.lat) };
    if (node.$ideal !== undefined) return { inf: node.$ideal, input: value(node.lat.input), order: value(node.order.input) };
    if (node.$place !== undefined) return { inf: node.$place, prime: poly(node.prime), index: node.index };
    if (node.$div !== undefined) return node.$div.map((e) => ({ place: value(e.place), coefficient: value(e.coefficient) }));
    if (node.$class !== undefined) return { finite: value(node.finite), infinity: value(node.infinity), degree: value(node.degree), input: value(node.input), anchor: value(node.anchor), witness: value(node.witness) };
    if (node.$view !== undefined) return 'curve';
    if (node.$f !== undefined) return { f: node.$f };
    if (node.$o !== undefined) return Object.fromEntries(Object.entries(node.$o).map(([k, v]) => [k, value(v)]));
    if (node.$u !== undefined) return null;
    if (node.place !== undefined && node.coefficient !== undefined) return { place: value(node.place), coefficient: value(node.coefficient) };
    return Object.fromEntries(Object.entries(node).map(([k, v]) => [k, value(v)]));
  };
  const poly = (node) => node.c.map(value);
  const algebraIndex = fields.findIndex((f) => f.k === 'rca');
  const algebra = algebraIndex < 0 ? null : fields[algebraIndex];
  const xVariable = () => (algebra ? fields[fields[algebra.s].r].v : 'x');
  const tower = (i) => {
    const levels = [];
    let f = fields[i];
    while (f.k === 'Fq') {
      levels.push({ v: fields[f.r].v, m: poly(f.m) });
      f = fields[f.p];
    }
    levels.push({ p: f.p });
    return levels.reverse();
  };
  return { value, poly, tower, algebra };
}

const lines = new Set();
const counts = new Map();
for (const name of readdirSync(dir).filter((n) => n.endsWith('.jsonl')).sort()) {
  for (const line of readFileSync(`${dir}/${name}`, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    const r = JSON.parse(line);
    const k = KIND.get(r.fn);
    if (!k) continue;
    const d = decoder(r.fields);
    const args = r.args.slice(1);
    const view = args.find((a) => a && a.$view !== undefined);
    let tower, curve;
    if (d.algebra) {
      tower = d.tower(d.algebra.c);
      curve = { rel: d.value(d.algebra.rel) };
      if (view) Object.assign(curve, { finite: d.value(view.finite.lat.input), infinity: d.value(view.infinity.lat.input), genus: view.genus.$n });
    } else {
      const lat = args.find((a) => a && a.$lat !== undefined);
      tower = d.tower(r.fields[r.fields[lat.$lat].r].f);
    }
    const inputs = args.filter((a) => !(a && (a.$view !== undefined || (a.$f !== undefined && r.fields[a.$f].k === 'rca'))));
    const v = { k, tower, curve, a: d.value(inputs[0]), b: d.value(inputs[1]), c: d.value(inputs[2]) };
    // TypeScript's rejected reduction is its own error class; Rust names it by the code `rejected-reduction`.
    const err = r.out.err && [r.out.err[0] === 'RejectedAlgebraicReduction' ? 'rejected-reduction' : r.out.err[0], r.out.err[1]];
    v.out = err ? { err } : { ok: d.value(r.out.ok) };
    const text = JSON.stringify(v);
    if (lines.has(text)) continue;
    lines.add(text);
    counts.set(k, (counts.get(k) ?? 0) + 1);
  }
}
writeFileSync(output, [...lines].join('\n') + '\n');
console.log(`${lines.size} vectors`, Object.fromEntries(counts));
