// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G5a: TypeScript's evidence for the inputs of the G3 vectors (g3b1.tsv's poles, constants, relations,
// memberships and resonances; g3b2a.tsv's reductions; g3b2b.tsv's recursive RDE answers; g3c.tsv's admissions), in the
// canonical text of `evidence-text.ts`, which Rust's evidence must reproduce byte for byte (`harness/g5a.rs`).
//   node_modules/.bin/vite-node tools/integration-port/vectors-g5a.ts crates/rezanova-integration/tests/vectors/g5a.tsv
// Each case runs in its own process under the owner's 3-minute wall-clock ceiling (`PORT3_G5A_CASES=1`), as the other
// exporters do. A line is `op`, the source vector's inputs unchanged, `=>`, and the evidence (or TypeScript's stop).
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { DifferentialField } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { normalPoleResonance } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-poles';
import { extractRecursiveConstant } from '../../src/lib/symbolic-engine/integration/core/recursive-constant-extraction';
import { solveRecursiveLogarithmicRelationsWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-logarithmic-relations';
import { solveRecursiveLogarithmicMembershipWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-logarithmic-membership';
import { solveHyperexponentialResonance } from '../../src/lib/symbolic-engine/integration/core/recursive-hyperexponential-resonance';
import { normalizeRecursiveRde } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-normalization';
import { boundRecursiveDenominator } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-denominator';
import { recursivePolynomialEquation } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-equation';
import { boundRecursiveDegree } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-degree';
import { solveRecursivePolynomial } from '../../src/lib/symbolic-engine/integration/core/recursive-rde-polynomial';
import { solveRecursiveHomogeneousRdeWithin, solveRecursiveParametricRdeWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-rde';
import { solveRecursiveLimitedIntegrationWithin } from '../../src/lib/symbolic-engine/integration/core/recursive-limited-integration';
import { solveCompactRecursiveParametricRdeWithin } from '../../src/lib/symbolic-engine/integration/core/compact-recursive-rde';
import { solveCompactRecursiveLimitedIntegrationWithin } from '../../src/lib/symbolic-engine/integration/core/compact-recursive-limited';
import { certifyRecursiveDifferentialExtension } from '../../src/lib/symbolic-engine/integration/core/recursive-differential-admission';
import { certifyStructuredDifferentialExtensionWithin } from '../../src/lib/symbolic-engine/integration/core/structured-differential-admission';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { chain } from './tower-cases';
import { certified, code, coefficients, limits, parse, ruleLists, type G3b1Level } from './g3b1-cases';
import { polys } from './g3b2-cases';
import { evidence } from './evidence-text';

interface G5aCase { op: string; inputs: string[] }
const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));

/** One case's evidence line. */
function runCase(k: G5aCase): string {
  const ctx = new ExecutionContext(limits), f = k.inputs;
  let out: string;
  try {
    out = ctx.operation(() => {
      const x = evidence(ctx), h = Number(f[0]);
      if (k.op === 'pole' || k.op === 'const') {
        const fields = chain(ctx, ruleLists(f[1] === '-' ? '' : f[1]), true), F = fields[h];
        if (k.op === 'const') return x.constant(extractRecursiveConstant(ctx, F, parse(ctx, F, f[2], true)));
        const prime = F.fractions!.ring.make(ctx, coefficients(f[3]).map(t => parse(ctx, fields[h - 1], t, true)));
        return x.pole(normalPoleResonance(ctx, F, parse(ctx, F, f[2], true), prime, bounds));
      }
      const levels: G3b1Level[] = items(f[1], ',').map((tag, i) => ({ tag: tag as G3b1Level['tag'], arg: items(f[2], ';')[i] }));
      const cv = certified(levels, true), view = cv[h - 1], F = view.owner, el = (t: string) => parse(ctx, F, t, true);
      const els = (t: string) => items(t, ';').map(el);
      if (k.op === 'rel') return x.relations(solveRecursiveLogarithmicRelationsWithin(ctx, view, els(f[4]), bounds));
      if (k.op === 'mem') return x.membership(solveRecursiveLogarithmicMembershipWithin(ctx, view, el(f[4]), bounds));
      if (k.op === 'res') return x.resonance(solveHyperexponentialResonance(ctx, view, parse(ctx, view.parent!.owner, f[4], true), bounds));
      if (k.op === 'radm' || k.op === 'sadm') {
        const kind = f[4] as 'logarithm' | 'exponential' | 'primitive' | 'hyperexponential', arg = el(f[5]);
        const derivative = kind === 'logarithm' || kind === 'exponential' ? composeDifferentialDerivative(ctx, F, arg).derivative : null;
        const rate = kind === 'logarithm' ? F.exactDivide(ctx, derivative!, arg) : derivative ?? arg, hyper = kind === 'exponential' || kind === 'hyperexponential';
        const owner = DifferentialField.formal(ctx, F, `t${h}`, hyper ? [F.fromInteger(ctx, 0n), rate] : [rate], bounds);
        if (k.op === 'sadm') return x.structuredAdmission(certifyStructuredDifferentialExtensionWithin(ctx, view, owner, { kind: kind as 'logarithm' | 'exponential', argument: arg }, bounds).evidence);
        const c = kind === 'primitive' || kind === 'hyperexponential' ? { kind, integrand: arg } : { kind, argument: arg };
        return x.recursiveAdmission(certifyRecursiveDifferentialExtension(ctx, view, owner, c, bounds).evidence);
      }
      if (k.op === 'deg' || k.op === 'spde') {
        const below = view.parent!.owner, ring = F.fractions!.ring;
        const poly = (t: string) => ring.make(ctx, coefficients(t).map(y => parse(ctx, below, y, true)));
        const A = poly(f[4]), B = poly(f[5]), C = polys(f[6]).map(poly);
        if (k.op === 'deg') return x.degree(boundRecursiveDegree(ctx, view, A, B, C, bounds));
        return x.solution(solveRecursivePolynomial(ctx, view, A, B, C, BigInt(f[7]), bounds));
      }
      if (k.op === 'lim') return x.limited(solveRecursiveLimitedIntegrationWithin(ctx, view, el(f[4]), els(f[5]), bounds));
      if (k.op === 'clim') return x.limited(solveCompactRecursiveLimitedIntegrationWithin(ctx, view, el(f[4]), els(f[5]), bounds));
      const a = el(f[4]);
      if (k.op === 'rde') return x.parametric(solveRecursiveParametricRdeWithin(ctx, view, a, el(f[5]), els(f[6]), bounds));
      if (k.op === 'crde') return x.parametric(solveCompactRecursiveParametricRdeWithin(ctx, view, a, el(f[5]), els(f[6]), bounds));
      const forcing: E[] = els(f[5]);
      if (k.op === 'hom') return x.homogeneous(solveRecursiveHomogeneousRdeWithin(ctx, view, a, forcing, bounds));
      if (k.op === 'norm') return x.normalization(normalizeRecursiveRde(ctx, view, a, forcing, bounds));
      if (k.op === 'den') return x.denominator(boundRecursiveDenominator(ctx, view, a, forcing, bounds));
      const below = view.parent!.owner, u = F.fractions!.ring.make(ctx, coefficients(f[6]).map(t => parse(ctx, below, t, true)));
      return x.equation(recursivePolynomialEquation(ctx, view, a, forcing, u));
    });
  } catch (e) { out = code(e); }
  return [k.op, ...f, '=>', out].join('\t');
}

if (process.env.PORT3_G5A_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as G5aCase[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
} else {
  const out = process.argv[2], dir0 = path.dirname(out), cases: G5aCase[] = [];
  const wanted: Record<string, string[]> = { 'g3b1.tsv': ['pole', 'const', 'rel', 'mem', 'res'], 'g3b2a.tsv': ['norm', 'den', 'eq'],
    'g3b2b.tsv': ['deg', 'spde', 'hom', 'rde', 'lim', 'crde', 'clim'], 'g3c.tsv': ['radm', 'sadm'] };
  for (const [file, ops] of Object.entries(wanted)) {
    for (const line of readFileSync(path.join(dir0, file), 'utf8').split('\n').filter(l => l && !l.startsWith('#'))) {
      const fs = line.split('\t'), arrow = fs.indexOf('=>');
      if (arrow < 0 || !ops.includes(fs[0]) || fs[arrow + 1] === 'stop:ceiling') continue;
      cases.push({ op: fs[0], inputs: fs.slice(1, arrow) });
    }
  }
  const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
  const runner = new URL(import.meta.url).pathname, dir = mkdtempSync(path.join(tmpdir(), 'vectors-g5a-')), file = path.join(dir, 'cases.json');
  writeFileSync(file, JSON.stringify(cases));
  const lines: string[] = [];
  let ceilings = 0;
  const runFrom = async (start: number): Promise<void> => {
    await new Promise<void>((resolve, reject) => {
      const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G5A_CASES: '1' } });
      let buffer = '', stopped = false, timer = setTimeout(stop, CEILING_MS);
      function stop() { stopped = true; child.kill('SIGKILL'); }
      child.stdout.on('data', (chunk: Buffer) => {
        buffer += chunk.toString('utf8');
        let cut;
        while ((cut = buffer.indexOf('\n')) >= 0) {
          lines.push(buffer.slice(0, cut)); buffer = buffer.slice(cut + 1);
          if (lines.length % 200 === 0) console.error(`${lines.length} of ${cases.length} cases`);
          clearTimeout(timer); timer = setTimeout(stop, CEILING_MS);
        }
      });
      child.on('close', exit => {
        clearTimeout(timer);
        if (stopped) {
          const k = cases[lines.length];
          console.log(`TypeScript reached the ceiling on case ${lines.length}: ${k.op}`);
          lines.push([k.op, ...k.inputs, '=>', 'stop:ceiling'].join('\t')); ceilings++; resolve();
        } else if (exit === 0 && lines.length === cases.length) resolve();
        else reject(new Error(`vectors-g5a.ts exited with ${exit} after ${lines.length} of ${cases.length} cases`));
      });
    });
    if (lines.length < cases.length) await runFrom(lines.length);
  };
  await runFrom(0);
  rmSync(dir, { recursive: true });
  const unique = [...new Set(lines)];
  writeFileSync(out, `${unique.join('\n')}\n`);
  const ops = [...new Set(cases.map(k => k.op))];
  console.log(`${unique.length} vectors written to ${out}: ${ops.map(op => `${unique.filter(l => l.startsWith(`${op}\t`)).length} ${op}`).join(', ')}; ${ceilings} at the ceiling`);
}
