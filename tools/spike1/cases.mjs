#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// W0A-2 SPIKE1: writes benchmarks/spike1/cases.json, the fixed inputs of the speed spike (SplitMix64, fixed seed).
// Re-running it reproduces the same file byte for byte.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const out = path.join(root, 'benchmarks/spike1/cases.json');

const M64 = (1n << 64n) - 1n;
let state = 0x51ce1n;
function next64() {
  state = (state + 0x9E3779B97F4A7C15n) & M64;
  let z = state;
  z = ((z ^ (z >> 30n)) * 0xBF58476D1CE4E5B9n) & M64;
  z = ((z ^ (z >> 27n)) * 0x94D049BB133111EBn) & M64;
  return z ^ (z >> 31n);
}
const below = (n) => Number(next64() % BigInt(n));
/** A nonzero integer in [−2^bits, 2^bits]. */
function coefficient(bits) {
  for (;;) {
    const v = BigInt(below(2 ** bits * 2 + 1)) - BigInt(2 ** bits);
    if (v !== 0n) return v;
  }
}

// ---------- univariate integer polynomials (ascending BigInt arrays) ----------
function mul(a, b) {
  const out = new Array(a.length + b.length - 1).fill(0n);
  for (let i = 0; i < a.length; i++) for (let j = 0; j < b.length; j++) out[i + j] += a[i] * b[j];
  return out;
}
function randomFactor(degree, bits) {
  const c = Array.from({ length: degree + 1 }, () => (below(5) === 0 ? 0n : coefficient(bits)));
  c[0] = coefficient(bits);
  c[degree] = BigInt(1 + below(2 ** Math.min(bits, 8)));
  return c;
}
function product(count, degree, bits) {
  let p = [1n];
  for (let i = 0; i < count; i++) p = mul(p, randomFactor(degree, bits));
  return p;
}

/** Swinnerton-Dyer polynomial ∏ (x ± √p₁ ± … ± √pₖ): P(x+√p)·P(x−√p) = A² − p·B² with P(x+√p) = A + √p·B. */
function swinnertonDyer(primes) {
  let P = [0n, 1n];
  for (const p of primes) {
    const n = P.length - 1;
    const A = new Array(n + 1).fill(0n), B = new Array(n + 1).fill(0n);
    for (let k = 0; k <= n; k++) {
      // P[k]·(x + √p)^k = Σᵢ C(k,i) x^(k−i) (√p)^i
      let binom = 1n;
      for (let i = 0; i <= k; i++) {
        const term = P[k] * binom * p ** BigInt(Math.floor(i / 2));
        if (i % 2 === 0) A[k - i] += term; else B[k - i] += term;
        binom = (binom * BigInt(k - i)) / BigInt(i + 1);
      }
    }
    const A2 = mul(A, A), B2 = mul(B, B);
    P = A2.map((v, i) => v - p * (B2[i] ?? 0n));
    while (P.length > 1 && P[P.length - 1] === 0n) P.pop();
  }
  return P;
}

// ---------- multivariate integer polynomials as term lists ----------
function randomTerms(vars, degree, count, bits) {
  const seen = new Map();
  while (seen.size < count) {
    const e = Array.from({ length: vars }, () => 0);
    let left = below(degree + 1);
    for (let k = 0; k < left; k++) e[below(vars)]++;
    seen.set(e.join(','), { e, c: coefficient(bits).toString() });
  }
  return [...seen.values()];
}
/** A polynomial of exact degree `d` in its last variable, so resultants in it are generic. */
function withMainDegree(vars, d, count, bits) {
  const t = randomTerms(vars, d, count, bits);
  const e = Array.from({ length: vars }, () => 0);
  e[vars - 1] = d;
  t.push({ e, c: BigInt(1 + below(9)).toString() });
  return t;
}
/** An odd-degree univariate polynomial (it has a real root), ascending. */
function oddUnivariate(degree, bits) {
  const c = randomFactor(degree, bits);
  return c.map(String);
}

const cases = [];

// Factorization over ℚ (degrees 20, 50, 100), plus Swinnerton-Dyer stress cases outside the gate.
cases.push({ id: 'factor-small', kernel: 'factor', size: 'small', coefficients: product(4, 5, 10).map(String) });
cases.push({ id: 'factor-medium', kernel: 'factor', size: 'medium', coefficients: product(5, 10, 10).map(String) });
cases.push({ id: 'factor-heavy', kernel: 'factor', size: 'heavy', coefficients: product(4, 25, 10).map(String) });
cases.push({ id: 'factor-stress-s4', kernel: 'factor', size: 'stress', coefficients: swinnertonDyer([2n, 3n, 5n, 7n]).map(String) });
cases.push({ id: 'factor-stress-s5', kernel: 'factor', size: 'stress', coefficients: swinnertonDyer([2n, 3n, 5n, 7n, 11n]).map(String) });

// Resultants and exact signs at real algebraic points (the CAD lifting kernel). The h of the "zero" cases
// vanishes at every point (it is a multiple of the second coordinate's polynomial), so the Liouville path runs.
function cadCase(id, size, n, degree, terms, pointDegree, zero) {
  const f = withMainDegree(n, degree, terms, 6);
  const g = withMainDegree(n, degree, terms, 6);
  const coordinates = Array.from({ length: n - 1 }, () => oddUnivariate(pointDegree, 6));
  let h = randomTerms(n, degree, terms, 6);
  if (zero) {
    // h = q₂(x₂)·(x₁ + 2): zero wherever x₂ is the chosen root of q₂.
    h = [];
    coordinates[0].forEach((c, i) => {
      if (c === '0') return;
      const e1 = Array.from({ length: n }, () => 0); e1[1] = i; e1[0] = 1;
      const e0 = Array.from({ length: n }, () => 0); e0[1] = i;
      h.push({ e: e1, c }, { e: e0, c: (2n * BigInt(c)).toString() });
    });
  }
  cases.push({ id, kernel: 'cad', size, n, f, g, h, coordinates });
}
cadCase('cad-small', 'small', 2, 4, 8, 3, false);
cadCase('cad-small-zero', 'small', 2, 4, 8, 3, true);
cadCase('cad-medium', 'medium', 2, 6, 12, 7, false);
cadCase('cad-medium-zero', 'medium', 2, 4, 8, 5, true);
cadCase('cad-heavy', 'heavy', 3, 3, 10, 11, false);
cadCase('cad-heavy-zero', 'heavy', 3, 2, 8, 11, true);

// Buchberger over ℚ, grevlex.
function katsura(n) {
  // Variables u0..un; u_i = 0 for i > n.
  const vars = n + 1, unit = (i) => { const e = new Array(vars).fill(0); e[i] = 1; return e; };
  const polys = [];
  for (let m = 0; m < n; m++) {
    const terms = new Map();
    const addTerm = (e, c) => { const k = e.join(','); terms.set(k, { e, c: (BigInt(terms.get(k)?.c ?? '0') + c).toString() }); };
    for (let l = -n; l <= n; l++) {
      const a = Math.abs(l), b = Math.abs(m - l);
      if (a > n || b > n) continue;
      const e = unit(a).map((v, i) => v + unit(b)[i]);
      addTerm(e, 1n);
    }
    addTerm(unit(m), -1n);
    polys.push([...terms.values()].filter(t => t.c !== '0'));
  }
  const linear = [{ e: unit(0), c: '1' }];
  for (let i = 1; i <= n; i++) linear.push({ e: unit(i), c: '2' });
  linear.push({ e: new Array(vars).fill(0), c: '-1' });
  polys.push(linear);
  return { vars, polys };
}
function denseQuadrics(vars, count, bits) {
  const monomials = [];
  for (let i = 0; i < vars; i++) for (let j = i; j < vars; j++) { const e = new Array(vars).fill(0); e[i]++; e[j]++; monomials.push(e); }
  for (let i = 0; i < vars; i++) { const e = new Array(vars).fill(0); e[i] = 1; monomials.push(e); }
  monomials.push(new Array(vars).fill(0));
  return Array.from({ length: count }, () => monomials.map(e => ({ e, c: coefficient(bits).toString() })));
}
cases.push({ id: 'groebner-small', kernel: 'groebner', size: 'small', ...katsura(3) });
cases.push({ id: 'groebner-medium', kernel: 'groebner', size: 'medium', vars: 4, polys: denseQuadrics(4, 4, 3) });
cases.push({ id: 'groebner-heavy', kernel: 'groebner', size: 'heavy', vars: 4, polys: denseQuadrics(4, 4, 10) });

mkdirSync(path.dirname(out), { recursive: true });
writeFileSync(out, `${JSON.stringify({ version: 1, seed: '0x51ce1', cases }, null, 1)}\n`);
console.log(`Wrote ${cases.length} cases to ${path.relative(root, out)}`);
