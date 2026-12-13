// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G5c: the tampered-copy comparison (owner decisions 2026-12-08: TypeScript tampers a path copy of its
// evidence; a seeded sample of at most 16 values per case, over all cases). For every evidence case of g5a.tsv and
// g5b.tsv, one value at a time (an element + 1, a rational + 1, an integer + 1, a flag flipped) is changed in a copy of
// TypeScript's evidence that copies only the objects on the path to it, so every other reference (owners, views,
// shared families) stays shared; TypeScript's verifier gives the verdict. A tamper is kept when the printed evidence
// changes (the value is part of the evidence both kernels hold), as the changed atoms of `evidence-text.ts`'s text.
// Rust applies the same changes to its own proof tree, its own certificates unchanged, reads it back and verifies it;
// the verdicts must agree (`harness/g5c.rs`).
//   node_modules/.bin/vite-node tools/integration-port/tamper-g5c.ts crates/rezanova-integration/tests/vectors/g5c.tsv
// Each case runs in its own process under the owner's 3-minute wall-clock ceiling per tamper (`PORT3_G5C_CASES=1`).
// `PORT3_G5C_TIMES=1` instead prints TypeScript's verification time per operation (G5c's timings).
// A line is the case (`op`, its inputs), `=>`, the verdict (`accept` or `reject:code`), then each changed atom as
// `index=text`. Tampers that change the printed shape (a count that shapes a list) are counted and left out.
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { DifferentialField } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { normalPoleResonance, verifyNormalPoleResonance } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-poles';
import { extractRecursiveConstant, verifyRecursiveConstantExtraction } from '../../src/lib/symbolic-engine/integration/core/recursive-constant-extraction';
import { solveRecursiveLogarithmicRelationsWithin, verifyRecursiveLogarithmicRelationsWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-logarithmic-relations';
import { solveRecursiveLogarithmicMembershipWithin, verifyRecursiveLogarithmicMembershipWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-logarithmic-membership';
import { solveHyperexponentialResonance, verifyHyperexponentialResonance } from '../../src/lib/symbolic-engine/integration/core/recursive-hyperexponential-resonance';
import { normalizeRecursiveRde, verifyRecursiveWeakNormalization } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-normalization';
import { boundRecursiveDenominator, verifyRecursiveDenominatorBound } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-denominator';
import { recursivePolynomialEquation, verifyRecursivePolynomialEquation } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-equation';
import { boundRecursiveDegree, verifyRecursiveDegreeBoundWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-degree';
import { solveRecursivePolynomial, verifyRecursivePolynomialSolution } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-polynomial';
import { solveRecursiveHomogeneousRdeWithin, solveRecursiveParametricRdeWithin, verifyRecursiveHomogeneousRdeWithin,
  verifyRecursiveParametricRdeWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-rde';
import { solveRecursiveLimitedIntegrationWithin, verifyRecursiveLimitedIntegrationWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-limited-integration';
import { solveCompactRecursiveParametricRdeWithin, verifyCompactRecursiveParametricRdeWithin } from '../../src/lib/symbolic-engine/integration/core/compact-recursive-rde';
import { solveCompactRecursiveLimitedIntegrationWithin, verifyCompactRecursiveLimitedIntegrationWithin } from '../../src/lib/symbolic-engine/integration/core/compact-recursive-limited';
import { certifyRecursiveDifferentialExtension, verifyRecursiveAdmissionEvidenceWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-differential-admission';
import { certifyStructuredDifferentialExtensionWithin, verifyStructuredAdmissionEvidenceWithin } from '../../src/lib/symbolic-engine/integration/core/structured-differential-admission';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { integrateTranscendentalWithin, verifyTranscendentalDecisionWithin } from '../../src/lib/symbolic-engine/integration/core/transcendental-decision';
import { chain } from './tower-cases';
import { certified, coefficients, limits, parse, ruleLists, type G3b1Level } from './g3b1-cases';
import { certifiedByRoute, type G4Level } from './g4-cases';
import { polys } from './g3b2-cases';
import { evidence } from './evidence-text';

/* eslint-disable @typescript-eslint/no-explicit-any -- evidence objects are walked and copied structurally */
type X = any;
type Key = string | number;
interface Case { op: string; inputs: string[] }
const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
const KEPT = 16, ATTEMPTS = 128;

/** The atoms of a printed tree, in order (`harness/g5a.rs`'s `show`: children apart by one space, an empty text
 * child printing nothing). */
export function atoms(s: string): string[] {
  const out: string[] = [];
  for (let i = 0; i < s.length;) {
    const ch = s[i];
    if (ch === '[' || ch === ']') { i++; continue; }
    if (ch === ' ') { i++; if (i >= s.length || s[i] === ' ' || s[i] === ']') out.push(''); continue; }
    let j = i;
    while (j < s.length && s[j] !== ' ' && s[j] !== ']' && s[j] !== '[') j++;
    out.push(s.slice(i, j)); i = j;
  }
  return out;
}

const isElement = (v: X) => v.owner instanceof DifferentialField && (v.kind === 'scalar' || v.kind === 'fraction');
const isRational = (v: X) => typeof v.numerator === 'bigint' && typeof v.denominator === 'bigint' && Object.keys(v).length === 2;
const plain = (v: object) => Array.isArray(v) || [Object.prototype, null].includes(Object.getPrototypeOf(v));

/** The field names the evidence printer reads: values under any other name are TypeScript's own evidence, which the
 * comparison leaves alone (Rust holds its own there). */
const PRINTED = new Set([...readFileSync(new URL('./evidence-text.ts', import.meta.url), 'utf8').matchAll(/\.([A-Za-z_][A-Za-z0-9_]*)/g)].map(m => m[1]));

/** Every value leaf of the evidence the printer reads (each container once), by its path; owners, views and class
 * instances (fields, rings) are not evidence. */
function leaves(root: object): Key[][] {
  const out: Key[][] = [], seen = new Set<object>(), stack: [X, Key[]][] = [[root, []]];
  while (stack.length) {
    const [v, p] = stack.pop()!;
    if (v === null || v === undefined) continue;
    if (typeof v === 'bigint' || typeof v === 'boolean' || (typeof v === 'number' && Number.isSafeInteger(v))) { out.push(p); continue; }
    if (typeof v !== 'object') continue;
    if (isElement(v) || isRational(v)) { out.push(p); continue; }
    if (!plain(v) || seen.has(v)) continue;
    seen.add(v);
    const keys = Object.keys(v).filter(k => k !== 'owner' && k !== 'view' && (Array.isArray(v) || PRINTED.has(k)));
    for (const k of keys.reverse()) stack.push([v[k], [...p, Array.isArray(v) ? Number(k) : k]]);
  }
  return out;
}

/** A copy of `o` with `key` set to `value`, as frozen as `o` was. */
function copyWith(o: X, key: Key, value: unknown): X {
  if (Array.isArray(o)) {
    const c = o.slice();
    c[key as number] = value;
    return Object.isFrozen(o) ? Object.freeze(c) : c;
  }
  const c = Object.create(Object.getPrototypeOf(o));
  for (const k of Reflect.ownKeys(o)) {
    const d = Object.getOwnPropertyDescriptor(o, k)!;
    Object.defineProperty(c, k, k === String(key) ? { ...d, value } : d);
  }
  return Object.isFrozen(o) ? Object.freeze(c) : c;
}
/** The evidence with the leaf at `p` replaced by `f(leaf)`, copying only the path to it. */
function tamperAt(o: X, p: Key[], f: (v: X) => X): X {
  return p.length === 0 ? f(o) : copyWith(o, p[0], tamperAt(o[p[0]], p.slice(1), f));
}
function bump(ctx: ExecutionContext, v: X): X {
  if (typeof v === 'bigint') return v + 1n;
  if (typeof v === 'number') return v + 1;
  if (typeof v === 'boolean') return !v;
  if (isRational(v)) return Object.freeze({ numerator: v.numerator + v.denominator, denominator: v.denominator });
  return v.owner.add(ctx, v, v.owner.fromInteger(ctx, 1n));
}

/** A seeded order (FNV-1a of the case, then mulberry32). */
function shuffled<T>(xs: T[], key: string): T[] {
  let h = 2166136261;
  for (let i = 0; i < key.length; i++) { h ^= key.charCodeAt(i); h = Math.imul(h, 16777619); }
  let s = h >>> 0;
  const next = () => { s = (s + 0x6d2b79f5) >>> 0; let t = s; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  const out = xs.slice();
  for (let i = out.length - 1; i > 0; i--) { const j = Math.floor(next() * (i + 1)); [out[i], out[j]] = [out[j], out[i]]; }
  return out;
}
const verdict = (e: unknown) => (e instanceof AlgebraError ? `reject:${e.code}` : 'reject:crash');

/** A case's evidence, how it prints, and how TypeScript verifies it. */
interface Probe { e: X; print: (e: X) => string; verify: (e: X) => void }

function probe(ctx: ExecutionContext, k: Case): Probe {
  const f = k.inputs, h = Number(f[0]), x = () => evidence(ctx);
  if (k.op === 'tdec') {
    const levels: G4Level[] = items(f[1], ',').map((tag, i) => {
      const arg = items(f[2], ';')[i];
      return tag === 'fexp' ? { tag, arg: arg.split('&')[0], args: arg.split('&') } : { tag: tag as G4Level['tag'], arg };
    });
    const view = certifiedByRoute(levels, true)[h - 1], input = parse(ctx, view.owner, f[3], true);
    return { e: integrateTranscendentalWithin(ctx, view, input, bounds), print: e => x().decision(e),
      verify: e => verifyTranscendentalDecisionWithin(ctx, view, input, e, bounds) };
  }
  if (k.op === 'pole' || k.op === 'const') {
    const fields = chain(ctx, ruleLists(f[1] === '-' ? '' : f[1]), true), F = fields[h], a = parse(ctx, F, f[2], true);
    if (k.op === 'const') return { e: extractRecursiveConstant(ctx, F, a), print: e => x().constant(e), verify: e => verifyRecursiveConstantExtraction(ctx, F, a, e) };
    const prime = F.fractions!.ring.make(ctx, coefficients(f[3]).map(t => parse(ctx, fields[h - 1], t, true)));
    return { e: normalPoleResonance(ctx, F, a, prime, bounds), print: e => x().pole(e), verify: e => verifyNormalPoleResonance(ctx, F, a, prime, e, bounds) };
  }
  const levels: G3b1Level[] = items(f[1], ',').map((tag, i) => ({ tag: tag as G3b1Level['tag'], arg: items(f[2], ';')[i] }));
  const cv = certified(levels, true), view = cv[h - 1], F = view.owner, el = (t: string) => parse(ctx, F, t, true);
  const els = (t: string) => items(t, ';').map(el);
  if (k.op === 'rel') { const v = els(f[4]); return { e: solveRecursiveLogarithmicRelationsWithin(ctx, view, v, bounds), print: e => x().relations(e), verify: e => verifyRecursiveLogarithmicRelationsWithin(ctx, view, v, e, bounds) }; }
  if (k.op === 'mem') { const v = el(f[4]); return { e: solveRecursiveLogarithmicMembershipWithin(ctx, view, v, bounds), print: e => x().membership(e), verify: e => verifyRecursiveLogarithmicMembershipWithin(ctx, view, v, e, bounds) }; }
  if (k.op === 'res') {
    const alpha = parse(ctx, view.parent!.owner, f[4], true);
    return { e: solveHyperexponentialResonance(ctx, view, alpha, bounds), print: e => x().resonance(e), verify: e => verifyHyperexponentialResonance(ctx, view, alpha, e, bounds) };
  }
  if (k.op === 'radm' || k.op === 'sadm') {
    const kind = f[4] as 'logarithm' | 'exponential' | 'primitive' | 'hyperexponential', arg = el(f[5]);
    const derivative = kind === 'logarithm' || kind === 'exponential' ? composeDifferentialDerivative(ctx, F, arg).derivative : null;
    const rate = kind === 'logarithm' ? F.exactDivide(ctx, derivative!, arg) : derivative ?? arg, hyper = kind === 'exponential' || kind === 'hyperexponential';
    const owner = DifferentialField.formal(ctx, F, `t${h}`, hyper ? [F.fromInteger(ctx, 0n), rate] : [rate], bounds);
    if (k.op === 'sadm') {
      const c = { kind: kind as 'logarithm' | 'exponential', argument: arg };
      return { e: certifyStructuredDifferentialExtensionWithin(ctx, view, owner, c, bounds).evidence, print: e => x().structuredAdmission(e),
        verify: e => verifyStructuredAdmissionEvidenceWithin(ctx, view, owner, c, e, bounds) };
    }
    const c: X = kind === 'primitive' || kind === 'hyperexponential' ? { kind, integrand: arg } : { kind, argument: arg };
    return { e: certifyRecursiveDifferentialExtension(ctx, view, owner, c, bounds).evidence, print: e => x().recursiveAdmission(e),
      verify: e => verifyRecursiveAdmissionEvidenceWithin(ctx, view, owner, c, e, bounds) };
  }
  if (k.op === 'deg' || k.op === 'spde') {
    const below = view.parent!.owner, ring = F.fractions!.ring;
    const poly = (t: string) => ring.make(ctx, coefficients(t).map(y => parse(ctx, below, y, true)));
    const A = poly(f[4]), B = poly(f[5]), C = polys(f[6]).map(poly);
    if (k.op === 'deg') return { e: boundRecursiveDegree(ctx, view, A, B, C, bounds), print: e => x().degree(e), verify: e => verifyRecursiveDegreeBoundWithin(ctx, view, A, B, C, e, bounds) };
    const n = BigInt(f[7]);
    return { e: solveRecursivePolynomial(ctx, view, A, B, C, n, bounds), print: e => x().solution(e), verify: e => verifyRecursivePolynomialSolution(ctx, view, A, B, C, n, e, bounds) };
  }
  if (k.op === 'lim' || k.op === 'clim') {
    const v = el(f[4]), g = els(f[5]);
    if (k.op === 'lim') return { e: solveRecursiveLimitedIntegrationWithin(ctx, view, v, g, bounds), print: e => x().limited(e), verify: e => verifyRecursiveLimitedIntegrationWithin(ctx, view, v, g, e, bounds) };
    return { e: solveCompactRecursiveLimitedIntegrationWithin(ctx, view, v, g, bounds), print: e => x().limited(e), verify: e => verifyCompactRecursiveLimitedIntegrationWithin(ctx, view, v, g, e, bounds) };
  }
  const a = el(f[4]);
  if (k.op === 'rde' || k.op === 'crde') {
    const b = el(f[5]), g = els(f[6]);
    if (k.op === 'rde') return { e: solveRecursiveParametricRdeWithin(ctx, view, a, b, g, bounds), print: e => x().parametric(e), verify: e => verifyRecursiveParametricRdeWithin(ctx, view, a, b, g, e, bounds) };
    return { e: solveCompactRecursiveParametricRdeWithin(ctx, view, a, b, g, bounds), print: e => x().parametric(e), verify: e => verifyCompactRecursiveParametricRdeWithin(ctx, view, a, b, g, e, bounds) };
  }
  const forcing: E[] = els(f[5]);
  if (k.op === 'hom') return { e: solveRecursiveHomogeneousRdeWithin(ctx, view, a, forcing, bounds), print: e => x().homogeneous(e), verify: e => verifyRecursiveHomogeneousRdeWithin(ctx, view, a, forcing, e, bounds) };
  if (k.op === 'norm') return { e: normalizeRecursiveRde(ctx, view, a, forcing, bounds), print: e => x().normalization(e), verify: e => verifyRecursiveWeakNormalization(ctx, view, a, forcing, e, bounds) };
  if (k.op === 'den') return { e: boundRecursiveDenominator(ctx, view, a, forcing, bounds), print: e => x().denominator(e), verify: e => verifyRecursiveDenominatorBound(ctx, view, a, forcing, e, bounds) };
  const below = view.parent!.owner, u = F.fractions!.ring.make(ctx, coefficients(f[6]).map(t => parse(ctx, below, t, true)));
  return { e: recursivePolynomialEquation(ctx, view, a, forcing, u), print: e => x().equation(e), verify: e => verifyRecursivePolynomialEquation(ctx, view, a, forcing, u, e) };
}

/** A case's tamper lines (and, on stderr, its counts and TypeScript's verification time). */
function runCase(k: Case, expected: string): string[] {
  const ctx = new ExecutionContext(limits), head = [k.op, ...k.inputs, '=>'], key = head.join('\t');
  return ctx.operation(() => {
    const p = probe(ctx, k), original = p.print(p.e);
    if (original !== expected) throw new Error(`evidence differs from the vector: ${key}`);
    const start = performance.now();
    p.verify(p.e);
    const verifyMs = performance.now() - start, before = atoms(original), out: string[] = [];
    let attempts = 0, shape = 0, hidden = 0;
    for (const at of shuffled(leaves(p.e), key)) {
      if (out.length >= KEPT || attempts >= ATTEMPTS) break;
      attempts++;
      let tampered: X, text: string;
      try { tampered = tamperAt(p.e, at, v => bump(ctx, v)); text = p.print(tampered); } catch (e) { if (process.env.PORT3_G5C_DEBUG) process.stderr.write(`#debug ${String(e)} at ${at.join('.')}\n`); hidden++; continue; }
      const after = atoms(text);
      if (after.length !== before.length) { shape++; continue; }
      const changed = before.flatMap((a, i) => (a === after[i] ? [] : [`${i}=${after[i]}`]));
      if (changed.length === 0) { if (process.env.PORT3_G5C_DEBUG) process.stderr.write(`#same at ${at.join('.')}\n`); hidden++; continue; }
      let v = 'accept';
      try { p.verify(tampered); } catch (e) { v = verdict(e); }
      out.push([...head, v, ...changed].join('\t'));
    }
    process.stderr.write(`#stat\t${k.op}\t${out.length}\t${shape}\t${hidden}\t${verifyMs.toFixed(3)}\n`);
    return out;
  });
}

/** TypeScript's verification time per operation, each case verified in an operation of its own after the one that
 * produced it (an operation remembers what its producers already verified). */
function timeCases(cases: [Case, string][]): void {
  const totals = new Map<string, [number, number]>();
  for (const [k] of cases) {
    const ctx = new ExecutionContext(limits);
    const p = ctx.operation(() => probe(ctx, k));
    const start = performance.now();
    ctx.operation(() => p.verify(p.e));
    const t = totals.get(k.op) ?? [0, 0];
    totals.set(k.op, [t[0] + 1, t[1] + performance.now() - start]);
  }
  for (const [op, [n, ms]] of totals) console.log(`${op}\t${n}\t${ms.toFixed(3)}`);
}

if (process.env.PORT3_G5C_TIMES === '1') {
  const dir0 = path.dirname(process.argv[2]), cases: [Case, string][] = [];
  for (const file of ['g5a.tsv', 'g5b.tsv']) {
    for (const line of readFileSync(path.join(dir0, file), 'utf8').split('\n').filter(l => l && !l.startsWith('#'))) {
      const fs = line.split('\t'), arrow = fs.indexOf('=>'), text = fs.slice(arrow + 1).join('\t');
      if (arrow < 0 || text.startsWith('error:') || text.startsWith('stop:')) continue;
      cases.push([{ op: fs[0], inputs: fs.slice(1, arrow) }, text]);
    }
  }
  timeCases(cases);
} else if (process.env.PORT3_G5C_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as [Case, string][];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) {
    let lines: string[];
    try { lines = runCase(cases[i][0], cases[i][1]); } catch (e) {
      process.stderr.write(`#failed\t${i}\t${e instanceof Error ? e.message : String(e)}\n`); lines = [];
    }
    process.stdout.write(`${JSON.stringify(lines)}\n`);
  }
} else {
  const out = process.argv[2], dir0 = path.dirname(out), cases: [Case, string][] = [];
  for (const file of ['g5a.tsv', 'g5b.tsv']) {
    for (const line of readFileSync(path.join(dir0, file), 'utf8').split('\n').filter(l => l && !l.startsWith('#'))) {
      const fs = line.split('\t'), arrow = fs.indexOf('=>'), text = fs.slice(arrow + 1).join('\t');
      if (arrow < 0 || text.startsWith('error:') || text.startsWith('stop:')) continue;
      cases.push([{ op: fs[0], inputs: fs.slice(1, arrow) }, text]);
    }
  }
  const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
  const runner = new URL(import.meta.url).pathname, dir = mkdtempSync(path.join(tmpdir(), 'tamper-g5c-')), file = path.join(dir, 'cases.json');
  writeFileSync(file, JSON.stringify(cases));
  const lines: string[] = [];
  let done = 0, ceilings = 0;
  const runFrom = async (start: number): Promise<void> => {
    await new Promise<void>((resolve, reject) => {
      const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G5C_CASES: '1' } });
      let buffer = '', stopped = false, timer = setTimeout(stop, CEILING_MS);
      function stop() { stopped = true; child.kill('SIGKILL'); }
      child.stdout.on('data', (chunk: Buffer) => {
        buffer += chunk.toString('utf8');
        let cut;
        while ((cut = buffer.indexOf('\n')) >= 0) {
          lines.push(...(JSON.parse(buffer.slice(0, cut)) as string[])); buffer = buffer.slice(cut + 1); done++;
          if (done % 100 === 0) console.error(`${done} of ${cases.length} cases`);
          clearTimeout(timer); timer = setTimeout(stop, CEILING_MS);
        }
      });
      child.on('close', exit => {
        clearTimeout(timer);
        if (stopped) { console.log(`TypeScript reached the ceiling on case ${done}: ${cases[done][0].op}`); done++; ceilings++; resolve(); }
        else if (exit === 0 && done === cases.length) resolve();
        else reject(new Error(`tamper-g5c.ts exited with ${exit} after ${done} of ${cases.length} cases`));
      });
    });
    if (done < cases.length) await runFrom(done);
  };
  await runFrom(0);
  rmSync(dir, { recursive: true });
  writeFileSync(out, `${lines.join('\n')}\n`);
  const accepted = lines.filter(l => l.split('\t').includes('accept')).length;
  console.log(`${lines.length} tampers of ${cases.length} cases written to ${out} (${accepted} accepted by TypeScript); ${ceilings} at the ceiling`);
}
