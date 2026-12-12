// SPDX-License-Identifier: MIT
// W2e: the classic polynomial-system families of the stress suite (docs/architecture/equation/w2-spec.md §8.2,
// decision 58), generated from their definitions so every case can be regenerated and checked.
//
//   node tools/equation-benchmark/families.mjs                 prints each system's rows, one JSON line per system
//   node tools/equation-benchmark/families.mjs --singular DIR  writes one Singular program per system into DIR
//   node tools/equation-benchmark/families.mjs --msolve DIR    writes one msolve input file per system into DIR
//
// The definitions (with their original papers):
// - Katsura-n: Katsura, Fukuda, Inawashiro, Fujiki and Gebauer, Cell Biophysics 11 (1987) 309–319; n + 1 unknowns
//   u_0..u_n, u_0 + 2·Σ u_i = 1 and Σ_{l=−n..n} u_|l|·u_|m−l| = u_m for m = 0..n−1.
// - Cyclic-n: Björck and Fröberg, J. Symbolic Comput. 12 (1991) 329–336; the elementary cyclic sums of 1..n−1
//   consecutive unknowns vanish and the product of all n is 1.
// - Eco-n: Morgan, "Solving polynomial systems using continuation" (1987); x_n·(x_k + Σ_{i=1..n−k−1} x_i·x_{i+k}) = k for
//   k = 1..n−1, and x_1 + … + x_{n−1} + 1 = 0.
// - Noon-n: Noonburg, a neural network model (1989); x_i·(10·Σ_{j≠i} x_j² − 11) + 10 = 0 for i = 1..n.
// - Reimer-n: the PoSSo test suite; Σ_{i=1..n} (−1)^{i+1}·2·x_i^j = 1 for j = 2..n+1.
// - Chandra-n: Chandrasekhar's H-equation discretized (Gonzalez-Vega 1995; Moré 1990), c = 0.51234 = 25617/50000;
//   2n·h_i − c·h_i·(1 + Σ_{j=1..n−1} i/(i+j)·h_j) − 2n = 0 for i = 1..n.
// The same definitions are in PolynomialTestSystems.jl (MIT) and match msolve's own test inputs.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

/** Unknowns, in the page's reading: single letters, never e or i. */
export const LETTERS = ['x', 'y', 'z', 'w', 'v', 'u', 't', 's', 'r', 'q', 'p'];

const gcd = (a, b) => { a = a < 0n ? -a : a; b = b < 0n ? -b : b; while (b) [a, b] = [b, a % b]; return a; };
/** A rational as [numerator, denominator] in lowest terms, denominator positive. */
export const q = (n, d = 1n) => {
  n = BigInt(n); d = BigInt(d);
  if (d < 0n) { n = -n; d = -d; }
  const g = gcd(n, d) || 1n;
  return [n / g, d / g];
};
const qadd = (a, b) => q(a[0] * b[1] + b[0] * a[1], a[1] * b[1]);
const qmul = (a, b) => q(a[0] * b[0], a[1] * b[1]);

/** A polynomial: a map from exponent vectors (joined by ",") to rationals. */
export class Poly {
  constructor(n) { this.n = n; this.terms = new Map(); }
  static constant(n, c) { const p = new Poly(n); return p.add(p.monomial([], c)); }
  monomial(vars, c = q(1)) {
    const e = new Array(this.n).fill(0);
    for (const v of vars) e[v] += 1;
    const p = new Poly(this.n);
    if (c[0] !== 0n) p.terms.set(e.join(','), c);
    return p;
  }
  add(o) {
    const p = new Poly(this.n);
    for (const [k, c] of this.terms) p.terms.set(k, c);
    for (const [k, c] of o.terms) {
      const s = p.terms.has(k) ? qadd(p.terms.get(k), c) : c;
      if (s[0] === 0n) p.terms.delete(k); else p.terms.set(k, s);
    }
    return p;
  }
  scale(c) {
    const p = new Poly(this.n);
    if (c[0] !== 0n) for (const [k, v] of this.terms) p.terms.set(k, qmul(v, c));
    return p;
  }
  mul(o) {
    let p = new Poly(this.n);
    for (const [ka, ca] of this.terms) for (const [kb, cb] of o.terms) {
      const e = ka.split(',').map((x, i) => Number(x) + Number(kb.split(',')[i]));
      const m = new Poly(this.n);
      m.terms.set(e.join(','), qmul(ca, cb));
      p = p.add(m);
    }
    return p;
  }
  /** Terms in graded lexicographic order, the highest first. */
  sorted() {
    const deg = k => k.split(',').reduce((s, x) => s + Number(x), 0);
    return [...this.terms].sort(([a], [b]) => {
      const d = deg(b) - deg(a);
      if (d) return d;
      const ea = a.split(',').map(Number), eb = b.split(',').map(Number);
      for (let i = 0; i < ea.length; i++) if (ea[i] !== eb[i]) return eb[i] - ea[i];
      return 0;
    });
  }
}

const sum = (n, ps) => ps.reduce((a, b) => a.add(b), new Poly(n));
const variable = (n, i) => new Poly(n).monomial([i]);

function katsura(n) {
  const m = n + 1;
  const u = i => variable(m, Math.abs(i));
  const eqs = [];
  for (let k = 0; k < n; k++) {
    const terms = [];
    for (let l = -n; l <= n; l++) if (Math.abs(k - l) <= n) terms.push(u(l).mul(u(k - l)));
    eqs.push(sum(m, terms).add(u(k).scale(q(-1))));
  }
  eqs.push(sum(m, [u(0), ...Array.from({ length: n }, (_, i) => u(i + 1).scale(q(2)))]).add(Poly.constant(m, q(-1))));
  return eqs;
}

function cyclic(n) {
  const eqs = [];
  for (let len = 1; len < n; len++) {
    const terms = [];
    for (let j = 0; j < n; j++) {
      let p = Poly.constant(n, q(1));
      for (let k = 0; k < len; k++) p = p.mul(variable(n, (j + k) % n));
      terms.push(p);
    }
    eqs.push(sum(n, terms));
  }
  let all = Poly.constant(n, q(1));
  for (let j = 0; j < n; j++) all = all.mul(variable(n, j));
  eqs.push(all.add(Poly.constant(n, q(-1))));
  return eqs;
}

function eco(n) {
  const x = i => variable(n, i - 1);
  const eqs = [];
  for (let k = 1; k <= n - 1; k++) {
    let inner = x(k);
    for (let i = 1; i <= n - k - 1; i++) inner = inner.add(x(i).mul(x(i + k)));
    eqs.push(x(n).mul(inner).add(Poly.constant(n, q(-k))));
  }
  eqs.push(sum(n, Array.from({ length: n - 1 }, (_, i) => x(i + 1))).add(Poly.constant(n, q(1))));
  return eqs;
}

function noon(n) {
  const eqs = [];
  for (let i = 0; i < n; i++) {
    let s = Poly.constant(n, q(-11));
    for (let j = 0; j < n; j++) if (j !== i) s = s.add(variable(n, j).mul(variable(n, j)).scale(q(10)));
    eqs.push(variable(n, i).mul(s).add(Poly.constant(n, q(10))));
  }
  return eqs;
}

function reimer(n) {
  const eqs = [];
  for (let j = 2; j <= n + 1; j++) {
    let p = Poly.constant(n, q(-1));
    for (let i = 0; i < n; i++) {
      let m = Poly.constant(n, q(i % 2 === 0 ? 2 : -2));
      for (let k = 0; k < j; k++) m = m.mul(variable(n, i));
      p = p.add(m);
    }
    eqs.push(p);
  }
  return eqs;
}

const CHANDRA_C = q(25617, 50000);
function chandra(n) {
  const h = i => variable(n, i - 1);
  const eqs = [];
  for (let i = 1; i <= n; i++) {
    let inner = Poly.constant(n, q(1));
    for (let j = 1; j <= n - 1; j++) inner = inner.add(h(j).scale(q(i, i + j)));
    eqs.push(h(i).scale(q(2 * n)).add(h(i).mul(inner).scale(qmul(CHANDRA_C, q(-1)))).add(Poly.constant(n, q(-2 * n))));
  }
  return eqs;
}

/** Each family with its unknown count and the n of the suite (decision 58; rising past today's stops). */
export const FAMILIES = {
  katsura: { make: katsura, unknowns: n => n + 1, sizes: [3, 4, 5, 6, 7, 8] },
  cyclic: { make: cyclic, unknowns: n => n, sizes: [4, 5, 6, 7] },
  eco: { make: eco, unknowns: n => n, sizes: [5, 6, 7, 8] },
  noon: { make: noon, unknowns: n => n, sizes: [3, 4, 5] },
  reimer: { make: reimer, unknowns: n => n, sizes: [3, 4, 5] },
  chandra: { make: chandra, unknowns: n => n, sizes: [4, 5, 6, 7] },
};

const coef = (c, style) => {
  const [n, d] = c;
  if (d === 1n) return `${n}`;
  return style === 'latex' ? `\\frac{${n < 0n ? -n : n}}{${d}}` : `${n}/${d}`;
};

/** The page's LaTeX for p = 0, with the constant moved right. */
export function latexRow(p, names) {
  const parts = [];
  let constant = q(0);
  for (const [k, c] of p.sorted()) {
    const e = k.split(',').map(Number);
    if (e.every(x => x === 0)) { constant = c; continue; }
    const mono = e.map((x, i) => (x === 0 ? '' : x === 1 ? names[i] : `${names[i]}^${x > 9 ? `{${x}}` : x}`)).join('');
    const neg = c[0] < 0n;
    const mag = [neg ? -c[0] : c[0], c[1]];
    const lead = mag[0] === 1n && mag[1] === 1n ? '' : coef(mag, 'latex');
    parts.push(`${parts.length === 0 ? (neg ? '-' : '') : neg ? '-' : '+'}${lead}${mono}`);
  }
  const right = q(-constant[0], constant[1]);
  const rhs = right[1] === 1n ? `${right[0]}` : `${right[0] < 0n ? '-' : ''}\\frac{${right[0] < 0n ? -right[0] : right[0]}}{${right[1]}}`;
  return `${parts.join('')}=${rhs}`;
}

/** Plain text (Singular, msolve): `2*x*y-1`. */
export function plain(p, names) {
  const parts = [];
  for (const [k, c] of p.sorted()) {
    const e = k.split(',').map(Number);
    const factors = e.flatMap((x, i) => (x === 0 ? [] : [x === 1 ? names[i] : `${names[i]}^${x}`]));
    const neg = c[0] < 0n;
    const mag = coef([neg ? -c[0] : c[0], c[1]], 'plain');
    const body = factors.length === 0 ? mag : mag === '1' ? factors.join('*') : `${mag}*${factors.join('*')}`;
    parts.push(`${parts.length === 0 ? (neg ? '-' : '') : neg ? '-' : '+'}${body}`);
  }
  return parts.join('') || '0';
}

/** Every system of the suite: id, family, n, unknown names, polynomials. */
export function systems() {
  const out = [];
  for (const [family, f] of Object.entries(FAMILIES)) for (const n of f.sizes) {
    const names = LETTERS.slice(0, f.unknowns(n));
    if (names.length < f.unknowns(n)) throw new Error(`${family}-${n}: too many unknowns`);
    out.push({ id: `${family}-${n}`, family, n, names, polys: f.make(n) });
  }
  return out;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const [mode, dir] = process.argv.slice(2);
  for (const s of systems()) {
    if (mode === '--singular' || mode === '--msolve') {
      mkdirSync(dir, { recursive: true });
      const polys = s.polys.map(p => plain(p, s.names));
      const text = mode === '--singular'
        ? `LIB "rootsmr.lib";\nring R = 0, (${s.names.join(',')}), dp;\noption(redSB);\nideal I = ${polys.join(',\n  ')};\nideal G = std(I);\nprint("dim " + string(dim(G)));\nif (dim(G) == 0) {\n  print("vdim " + string(vdim(G)));\n  print("real " + string(nrRootsDeterm(G)));\n}\nquit;\n`
        : `${s.names.join(',')}\n0\n${polys.join(',\n')}\n`;
      writeFileSync(path.join(dir, `${s.id}.${mode === '--singular' ? 'sing' : 'ms'}`), text);
    } else {
      process.stdout.write(JSON.stringify({ id: s.id, names: s.names, rows: s.polys.map(p => latexRow(p, s.names)) }) + '\n');
    }
  }
}
