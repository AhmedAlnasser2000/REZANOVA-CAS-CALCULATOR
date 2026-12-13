// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
// W2e: the classic polynomial-system families of the stress suite (docs/architecture/equation/w2-spec.md §8.2,
// decision 58), generated from their definitions so every case can be regenerated and checked.
//
//   node tools/equation-benchmark/families.mjs                 prints each system's rows, one JSON line per system
//   node tools/equation-benchmark/families.mjs --singular DIR  writes one Singular program per system into DIR
//   node tools/equation-benchmark/families.mjs --msolve DIR    writes one msolve input file per system into DIR
//   node tools/equation-benchmark/families.mjs --suite         writes benchmarks/equation/w2e-stress.jsonl (decisions
//                                                               62–64; then `requests.ts --suite` reads it as the page)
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
//
// The application systems (decision 58, user: equations only from MIT listings or papers the user brings) are
// transcribed from PolynomialTestSystems.jl (MIT, © 2018 Sascha Timme), with their original papers cited below; decimal
// coefficients are exact decimals (0.7 = 7/10). The unknowns are renamed to the page's letters in their listed order.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

/** Unknowns, in the page's reading: single letters, never e or i. */
export const LETTERS = ['x', 'y', 'z', 'w', 'v', 'u', 't', 's', 'r', 'q', 'p', 'n', 'm', 'k', 'h', 'g', 'c', 'b', 'a'];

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

/**
 * A polynomial from text: + − * / ^, parentheses, decimal numbers (with an exponent) and names; a number followed by a
 * name multiplies (`30.0sigmaB`). `names` maps each source name to its index; division only by a number.
 */
export function parse(text, names) {
  const n = Object.keys(names).length;
  const tokens = text.match(/\d+\.?\d*(?:[eE][-+]?\d+)?|[A-Za-z][A-Za-z0-9_]*|[-+*/^()]/g);
  if (tokens.join('') !== text.replace(/\s+/g, '')) throw new Error(`unreadable: ${text}`);
  let i = 0;
  const peek = () => tokens[i];
  const decimal = t => {
    const [mant, exp = '0'] = t.toLowerCase().split('e');
    const [whole, frac = ''] = mant.split('.');
    const e = Number(exp) - frac.length;
    const digits = BigInt(whole + frac);
    return e >= 0 ? q(digits * 10n ** BigInt(e)) : q(digits, 10n ** BigInt(-e));
  };
  const atom = () => {
    const t = tokens[i++];
    if (t === '(') { const v = sumOf(); if (tokens[i++] !== ')') throw new Error(`a missing ) in ${text}`); return v; }
    if (/^\d/.test(t)) {
      const c = Poly.constant(n, decimal(t));
      return peek() && /^[A-Za-z(]/.test(peek()) ? c.mul(power()) : c;
    }
    if (!(t in names)) throw new Error(`an unknown name ${t}`);
    return variable(n, names[t]);
  };
  const power = () => {
    let b = atom();
    if (peek() === '^') {
      i++;
      const e = Number(tokens[i++]);
      let r = Poly.constant(n, q(1));
      for (let k = 0; k < e; k++) r = r.mul(b);
      b = r;
    }
    return b;
  };
  const unary = () => (peek() === '-' ? (i++, unary().scale(q(-1))) : peek() === '+' ? (i++, unary()) : power());
  const product = () => {
    let v = unary();
    while (peek() === '*' || peek() === '/') {
      const op = tokens[i++];
      const r = unary();
      if (op === '*') v = v.mul(r);
      else {
        const c = r.terms.get(new Array(n).fill(0).join(','));
        if (r.terms.size !== 1 || !c) throw new Error(`a division by a non-constant in ${text}`);
        v = v.scale(q(c[1], c[0]));
      }
    }
    return v;
  };
  const sumOf = () => {
    let v = product();
    while (peek() === '+' || peek() === '-') v = tokens[i++] === '+' ? v.add(product()) : v.add(product().scale(q(-1)));
    return v;
  };
  const v = sumOf();
  if (i !== tokens.length) throw new Error(`trailing input in ${text}`);
  return v;
}

/**
 * The application systems (PolynomialTestSystems.jl, MIT), with their original papers and the listing's counts
 * (complex, real) where it gives them. Each system's names are its listing's unknowns, in order.
 */
export const APPLICATIONS = {
  boon: {
    source: 'S. Boon, sci.math.num-analysis (1992); Van Hentenryck, McAllester and Kapur, SIAM J. Numer. Anal. 34 (1997) 797–827',
    listed: { complex: 8, real: 8 },
    names: ['s1', 'g1', 's2', 'g2', 'C1', 'C2'],
    equations: ['s1^2+g1^2-1', 's2^2+g2^2-1', 'C1*g1^3+C2*g2^3-1.2', 'C1*s1^3+C2*s2^3-1.2',
      'C1*g1^2*s1+C2*g2^2*s2-0.7', 'C1*g1*s1^2+C2*g2*s2^2-0.7'],
  },
  heart: {
    source: 'Nelsen and Hodgkin, IEEE Trans. Biomed. Eng. 28 (1981) 817–823; Morgan and Sommese, Appl. Math. Comput. 29 (1989) 123–160',
    listed: { complex: 4, real: 2 },
    names: ['a', 'b', 'c', 'd', 't', 'u', 'v', 'w'],
    equations: ['a+b-0.63254', 'c+d+1.34534', 't*a+u*b-v*c-w*d+0.8365348', 'v*a+w*b+t*c+u*d-1.7345334',
      'a*t^2-a*v^2-2*c*t*v+b*u^2-b*w^2-2*d*u*w-1.352352', 'c*t^2-c*v^2+2*a*t*v+d*u^2-d*w^2+2*b*u*w+0.843453',
      'a*t^3-3*a*t*v^2+c*v^3-3*c*v*t^2+b*u^3-3*b*u*w^2+d*w^3-3*d*w*u^2+0.9563453',
      'c*t^3-3*c*t*v^2-a*v^3+3*a*v*t^2+d*u^3-3*d*u*w^2-b*w^3+3*b*w*u^2-1.2342523'],
  },
  ipp: {
    source: 'Morgan and Sommese, Appl. Math. Comput. 24 (1987) 115–138 (the six-revolute-joint problem)',
    listed: { complex: 32, real: 10 },
    names: ['x1', 'x2', 'x3', 'x4', 'x5', 'x6', 'x7', 'x8'],
    equations: ['x1^2+x2^2-1', 'x3^2+x4^2-1', 'x5^2+x6^2-1', 'x7^2+x8^2-1',
      '(-2.4915068E-01*x1*x3+1.6091354E+00*x1*x4+2.7942343E-01*x2*x3+1.4348016E+00*x2*x4)+(4.0026384E-01*x5*x8-8.0052768E-01*x6*x7+7.4052388E-02*x1-8.3050031E-02*x2)-(3.8615961E-01*x3-7.5526603E-01*x4+5.0420168E-01*x5-1.0916287E+00*x6+4.0026384E-01*x8)+4.920729E-02',
      '(1.2501635E-01*x1*x3-6.8660736E-01*x1*x4-1.1922812E-01*x2*x3-7.1994047E-01*x2*x4)-(4.3241927E-01*x5*x7-8.6483855E-01*x6*x8-3.715727E-02*x1+3.5436896E-02*x2)+8.5383482E-02*x3-3.9251967E-02*x5-4.3241927E-01*x7+1.387301E-02',
      '(-6.3555007E-01*x1*x3-1.1571992E-01*x1*x4-6.6640448E-01*x2*x3)+(1.1036211E-01*x2*x4+2.9070203E-01*x5*x7+1.2587767E+00*x5*x8)-(6.2938836E-01*x6*x7+5.8140406E-01*x6*x8+1.9594662E-01*x1)-(1.2280342E+00*x2-7.9034221E-02*x4+2.6387877E-02*x5)-5.713143E-02*x6-1.1628081E+00*x7+1.2587767E+00*x8+2.162575E+00',
      '(1.4894773E+00*x1*x3+2.3062341E-01*x1*x4+1.3281073E+00*x2*x3)-(2.5864503E-01*x2*x4+1.165172E+00*x5*x7-2.6908494E-01*x5*x8)+(5.3816987E-01*x6*x7+5.8258598E-01*x6*x8-2.0816985E-01*x1)+(2.686832E+00*x2-6.9910317E-01*x3+3.5744413E-01*x4)+1.2499117E+00*x5+1.467736E+00*x6+1.165172E+00*x7+1.10763397E+00*x8-6.9686809E-01'],
  },
  d1: {
    source: 'Hong and Stahl, Computing 53 (1995) 322–335 (benchmark D1)',
    listed: { complex: 48, real: 16 },
    names: ['x1', 'x2', 'x3', 'x4', 'x5', 'x6', 'x7', 'x8', 'x9', 'x10', 'x11', 'x12'],
    equations: ['x1^2+x2^2-1', 'x3^2+x4^2-1', 'x5^2+x6^2-1', 'x7^2+x8^2-1', 'x9^2+x10^2-1', 'x11^2+x12^2-1',
      '3*x3+2*x5+x7-3.9701', '3*x1*x4+2*x1*x6+x1*x8-1.7172', '3*x2*x4+2*x2*x6+x2*x8-4.0616',
      'x3*x9+x5*x9+x7*x9-1.9791', 'x2*x4*x9+x2*x6*x9+x2*x8*x9+x1*x10-1.9115',
      '-x3*x10*x11-x5*x10*x11-x7*x10*x11+x4*x12+x6*x12+x8*x12-0.4077'],
  },
  bacillus: {
    source: 'Narula, Kuchina, Lee, Fujita and Süel, PLoS Comput. Biol. 12 (2016) e1005267 (B. subtilis σB stress response)',
    listed: { complex: 44 },
    names: ['w', 'w2', 'w2v', 'v', 'w2v2', 'vP', 'sigmaB', 'w2sigmaB', 'vPp', 'phos'],
    equations: [
      '(-1*0.7*w+-2*3600.0*(w^2/2)+2*18.0*w2)*(0.2+sigmaB)+4.0*0.4*(1+30.0sigmaB)',
      '-1*0.7*w2+3600.0*(w^2/2)+-1*18.0*w2+-1*3600.0*w2*v+18.0w2v+36.0w2v+-1*3600.0*w2*sigmaB+18.0w2sigmaB',
      '-1*0.7*w2v+3600.0*w2*v+-1*18.0*w2v+-1*3600.0*w2v*v+18.0w2v2+-1*36.0*w2v+36.0w2v2+1800.0*w2sigmaB*v+-1*1800.0*w2v*sigmaB',
      '(-1*0.7*v+-1*3600.0*w2*v+18.0w2v+-1*3600.0*w2v*v+18.0w2v2+-1*1800.0*w2sigmaB*v+1800.0*w2v*sigmaB+180.0vPp)*(0.2+sigmaB)+4.5*0.4*(1+30.0sigmaB)',
      '-1*0.7*w2v2+3600.0*w2v*v+-1*18.0*w2v2+-1*36.0*w2v2',
      '-1*0.7*vP+36.0w2v+36.0w2v2+-1*3600.0*vP*phos+18.0vPp',
      '(-1*0.7*sigmaB+-1*3600.0*w2*sigmaB+18.0w2sigmaB+1800.0*w2sigmaB*v+-1*1800.0*w2v*sigmaB)*(0.2+sigmaB)+0.4*(1+30.0sigmaB)',
      '-1*0.7*w2sigmaB+3600.0*w2*sigmaB+-1*18.0*w2sigmaB+-1*1800.0*w2sigmaB*v+1800.0*w2v*sigmaB',
      '-1*0.7*vPp+3600.0*vP*phos+-1*18.0*vPp+-1*180.0*vPp',
      '(phos+vPp)-2.0'],
  },
};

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
  for (const [id, a] of Object.entries(APPLICATIONS)) {
    const index = Object.fromEntries(a.names.map((x, k) => [x, k]));
    out.push({ id, family: 'application', n: a.names.length, names: LETTERS.slice(0, a.names.length),
      polys: a.equations.map(e => parse(e, index)), source: a.source, listed: a.listed });
  }
  return out;
}

/**
 * Each system's counts (complex, real): msolve and Singular agree on every complex count, and on every real count
 * Singular finished (`.memory/sessions/2026-12/2026-12-12/2026-12-12__w2e-polynomial-systems/baseline.md`), with the
 * published count where one exists. Cyclic-4 is positive-dimensional.
 */
export const REFERENCES = {
  'katsura-3': [8, 6], 'katsura-4': [16, 12], 'katsura-5': [32, 16], 'katsura-6': [64, 32], 'katsura-7': [128, 44],
  'katsura-8': [256, 84], 'cyclic-5': [70, 10], 'cyclic-6': [156, 24], 'cyclic-7': [924, 56], 'eco-5': [8, 4],
  'eco-6': [16, 4], 'eco-7': [32, 8], 'eco-8': [64, 8], 'noon-3': [21, 7], 'noon-4': [73, 15], 'noon-5': [233, 11],
  'reimer-3': [12, 4], 'reimer-4': [36, 8], 'reimer-5': [144, 24], 'chandra-4': [8, 8], 'chandra-5': [16, 16],
  'chandra-6': [32, 32], 'chandra-7': [64, 64], boon: [8, 8], heart: [4, 2], ipp: [64, 10], d1: [48, 16],
  bacillus: [44, 12],
};
/** Where each count is published (decision 59); the rest are the tools' agreed counts. */
const PUBLISHED = {
  katsura: '2ⁿ complex: Katsura et al. 1987; msolve (ISSAC 2021) Table 1 for n = 9–14; PHC (ACM TOMS 1999) Table VII: katsura5 = 32',
  cyclic: 'PHC Table VI: 70, 156, 924 for n = 5, 6, 7 (Björck and Fröberg 1991; Backelin and Fröberg 1991); Cyclic-4 is positive-dimensional',
  eco: 'PHC Table VI: 8, 16, 32, 64 for n = 5–8 (Morgan 1987)',
  noon: 'PHC Table VII: 21, 73, 233 for n = 3–5 (Noonburg 1989)',
  reimer: 'PHC Table VII: 144 for n = 5 (Traverso 1993); n = 3, 4 by the tools only',
  chandra: 'mixed volume 2ⁿ⁻¹ (PolynomialTestSystems.jl); the counts by the tools',
  application: 'PolynomialTestSystems.jl (MIT) and PHC Tables VI–VII; ipp: the published 32 (complex) and 48 are for the mechanism\'s exact data, its real count 10 is the reference (decision 63)',
};
/** The complex twins (decision 64): the smallest member of each family and the applications that finish. */
export const TWINS = ['katsura-4', 'cyclic-5', 'eco-6', 'noon-3', 'reimer-3', 'chandra-4', 'boon', 'heart'];

/** The suite's cases: every system over ℝ, the twins over ℂ too. */
export function suite() {
  const out = [];
  const add = (s, domain) => {
    const ref = REFERENCES[s.id];
    out.push({
      id: `w2e-${s.id}${domain === 'complex' ? '-c' : ''}`,
      rows: s.polys.map(p => latexRow(p, s.names)),
      domain,
      targets: s.names,
      family: s.family,
      ...(ref ? { count: { complex: ref[0], real: ref[1] } } : { positiveDimensional: true }),
      source: s.source
        ? `${s.source}; listed in PolynomialTestSystems.jl (MIT)${s.id === 'ipp'
          ? '. The listing\'s 32 complex and PHC\'s 48 are for the mechanism\'s exact data; with the listing\'s 8-digit coefficients the system has 64 (msolve, Singular), and the published real count 10 is the reference (decision 63)'
          : ''}`
        : PUBLISHED[s.family],
    });
  };
  const all = systems();
  for (const s of all) add(s, 'real');
  for (const id of TWINS) add(all.find(s => s.id === id), 'complex');
  return out;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const [mode, dir] = process.argv.slice(2);
  if (mode === '--suite') {
    const file = path.join(path.dirname(new URL(import.meta.url).pathname), '../../benchmarks/equation/w2e-stress.jsonl');
    const cases = suite();
    writeFileSync(file, cases.map(c => JSON.stringify(c)).join('\n') + '\n');
    process.stdout.write(`w2e stress suite: ${cases.length} cases written\n`);
    process.exit(0);
  }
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
