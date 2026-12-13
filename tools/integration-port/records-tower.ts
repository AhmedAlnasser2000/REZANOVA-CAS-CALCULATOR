// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G6: the canonical answer records of tower integrals (PORT-DESIGN1 §5; owner decisions 2026-12-09: tower
// problems stay in the tests). The frozen TypeScript kernel is the referee: for every case of corpus-tower.json it
// forms the integrand, decides it (integrateTranscendental) and verifies the decision (verifyTranscendentalDecision), in
// one operation under the app's own limits (TYPESCRIPT_INTEGRATION_LIMITS), and writes the record Rust must reproduce
// byte for byte (crates/rezanova-integration/tests/records_tower.rs, natively and in both WebAssembly builds).
//   node_modules/.bin/vite-node tools/integration-port/records-tower.ts crates/rezanova-integration/tests/vectors/records-tower.tsv [measurements.jsonl]
// A record (`rezanova-integration/tower-result`, version 1) is the verdict (`elementary`, `non-elementary`, `refused`
// with the refused level's height, or `error` with the kernel's code), then for a decision the integrand, the stage, the
// obstruction, each level's kind and obstruction from the top, the antiderivative (field part and log terms: modulus,
// weight, argument coefficients, norm) and the conditions with their categories and paths (`many` beyond 5000). The
// tower is built before the clock starts, as in G4b. Each case runs once, in its own process under the owner's 3-minute
// ceiling (owner decision, 2026-12-09: a case TypeScript cannot finish is recorded with its time and budget, never
// retried with a larger one); the optional measurements file (never committed) holds each case's time, usage and stop.
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { performance } from 'node:perf_hooks';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E, DifferentialField } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { restrictionEntries } from '../../src/lib/symbolic-engine/integration/core/ordered-restrictions';
import { integrateTranscendentalWithin, verifyTranscendentalDecisionWithin, type TranscendentalDecision } from '../../src/lib/symbolic-engine/integration/core/transcendental-decision';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { TYPESCRIPT_INTEGRATION_LIMITS } from '../../src/lib/calculus/new-integration/types';
import { flat } from './tower-cases';
import { parse, q } from './g3b1-cases';
import { certifiedByRoute, type G4Level } from './g4-cases';
import type { TowerCase } from './corpus-tower';

const CONTRACT = { contract: 'rezanova-integration/tower-result', version: 1 };
const MANY = 5000;
const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
const levelsOf = (tags: string, args: string): G4Level[] => {
  const ts = items(tags, ',') as G4Level['tag'][], as = items(args, ';');
  return ts.map((tag, i) => (tag === 'fexp' ? { tag, arg: as[i].split('&')[0], args: as[i].split('&') } : { tag, arg: as[i] }));
};

/** The integrand: flat text, or `d:y` / `d:y&u&c` for y′ / y′ + c·u′/u. */
function integrandOf(ctx: ExecutionContext, F: DifferentialField, text: string): E {
  if (!text.startsWith('d:')) return parse(ctx, F, text, true);
  const [y, u, c] = text.slice(2).split('&');
  const dy = composeDifferentialDerivative(ctx, F, parse(ctx, F, y, true)).derivative;
  if (u === undefined) return dy;
  const ue = parse(ctx, F, u, true), du = composeDifferentialDerivative(ctx, F, ue).derivative;
  return F.add(ctx, dy, F.multiply(ctx, parse(ctx, F, c, false), F.exactDivide(ctx, du, ue)));
}

/** A decision's record. */
function decided(ctx: ExecutionContext, F: DifferentialField, input: E, r: TranscendentalDecision): object {
  const levels: object[] = [];
  for (let x: TranscendentalDecision | null = r; x; x = x.parent) levels.push({ kind: x.kind, obstruction: x.obstruction?.kind ?? null });
  const conditions: object[] = [];
  let many = false;
  for (const c of restrictionEntries(ctx, r.conditions)) {
    if (conditions.length >= MANY) { many = true; break; }
    conditions.push({ category: c.category, path: c.path, value: flat(ctx, F, c.value) });
  }
  const o = r.obstruction, p = r.primitive;
  return {
    ...CONTRACT, outcome: r.kind, integrand: flat(ctx, F, input), stage: r.stage,
    obstruction: o ? { kind: o.kind, index: o.index ?? null, level: o.level } : null,
    levels,
    antiderivative: p ? {
      field: flat(ctx, F, p.fieldPart),
      logs: p.terms.map(t => ({ modulus: t.modulus.coefficients.map(q), weight: t.weight.coefficients.map(q),
        argument: t.argument.coefficients.map(c => flat(ctx, F, c)), norm: flat(ctx, F, t.norm) })),
    } : null,
    conditions: many ? 'many' : conditions,
  };
}

interface Measurement { name: string; outcome: string; code?: string; reason?: string; ms: number; work: number; allocation: number }

/** One case through the referee: its line and its measurement. */
function runCase(k: TowerCase): [string, Measurement] {
  const head = [k.name, `${k.h}`, k.tags, k.args, k.integrand, '=>'];
  const levels = levelsOf(k.tags, k.args);
  let views;
  try { views = certifiedByRoute(levels, true); } catch (e) {
    const m = e instanceof Error ? /level (\d+) not admitted/u.exec(e.message) : null;
    if (!m) throw e;
    const record = { ...CONTRACT, outcome: 'refused', level: Number(m[1]) };
    return [[...head, JSON.stringify(record)].join('\t'), { name: k.name, outcome: 'refused', ms: 0, work: 0, allocation: 0 }];
  }
  const ctx = new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS), view = views[k.h - 1];
  const started = performance.now();
  let record: object, code: string | undefined, reason: string | undefined;
  try {
    record = ctx.operation(() => {
      const input = integrandOf(ctx, view.owner, k.integrand);
      const r = integrateTranscendentalWithin(ctx, view, input, bounds);
      verifyTranscendentalDecisionWithin(ctx, view, input, r, bounds);
      return decided(ctx, view.owner, input, r);
    });
  } catch (e) {
    // A kernel stop is the kernel's code; anything else thrown is TypeScript crashing on the case.
    code = e instanceof AlgebraError ? e.code : 'crash';
    reason = e instanceof Error ? e.message : String(e);
    record = { ...CONTRACT, outcome: 'error', code };
    if (code === 'crash') process.stderr.write(`#crash ${k.name}: ${e instanceof Error ? e.message : String(e)}\n`);
  }
  const ms = performance.now() - started, outcome = (record as { outcome: string }).outcome;
  return [[...head, JSON.stringify(record)].join('\t'), { name: k.name, outcome, ...(code ? { code, reason } : {}), ms, work: Number(ctx.usage.work), allocation: Number(ctx.usage.allocation) }];
}

if (process.env.PORT3_G6_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as TowerCase[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) {
    const [line, m] = runCase(cases[i]);
    process.stdout.write(`${JSON.stringify([line, m])}\n`);
  }
} else {
  const [out, measurementsOut] = process.argv.slice(2);
  if (!out) throw new Error('usage: records-tower.ts <records-tower.tsv> [measurements.jsonl]');
  const cases = JSON.parse(readFileSync(new URL('./corpus-tower.json', import.meta.url), 'utf8')) as TowerCase[];
  const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
  const runner = new URL(import.meta.url).pathname, dir = mkdtempSync(path.join(tmpdir(), 'records-tower-')), file = path.join(dir, 'cases.json');
  writeFileSync(file, JSON.stringify(cases));
  const lines: string[] = [], measurements: Measurement[] = [];
  let ceilings = 0;
  const runFrom = async (start: number): Promise<void> => {
    await new Promise<void>((resolve, reject) => {
      const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G6_CASES: '1' } });
      let buffer = '', stopped = false, timer = setTimeout(stop, CEILING_MS);
      function stop() { stopped = true; child.kill('SIGKILL'); }
      child.stdout.on('data', (chunk: Buffer) => {
        buffer += chunk.toString('utf8');
        let cut;
        while ((cut = buffer.indexOf('\n')) >= 0) {
          const [line, m] = JSON.parse(buffer.slice(0, cut)) as [string, Measurement];
          lines.push(line); measurements.push(m); buffer = buffer.slice(cut + 1);
          if (lines.length % 20 === 0) console.error(`${lines.length} of ${cases.length} cases`);
          clearTimeout(timer); timer = setTimeout(stop, CEILING_MS);
        }
      });
      child.on('close', exit => {
        clearTimeout(timer);
        if (stopped) {
          const k = cases[lines.length];
          console.log(`TypeScript reached the ceiling on ${k.name}`);
          lines.push([k.name, `${k.h}`, k.tags, k.args, k.integrand, '=>', 'stop:ceiling'].join('\t'));
          measurements.push({ name: k.name, outcome: 'stop', code: 'ceiling', ms: CEILING_MS, work: -1, allocation: -1 });
          ceilings++; resolve();
        } else if (exit === 0 && lines.length === cases.length) resolve();
        else reject(new Error(`records-tower.ts exited with ${exit} after ${lines.length} of ${cases.length} cases`));
      });
    });
    if (lines.length < cases.length) await runFrom(lines.length);
  };
  await runFrom(0);
  rmSync(dir, { recursive: true });
  writeFileSync(out, `${lines.join('\n')}\n`);
  if (measurementsOut) writeFileSync(measurementsOut, `${measurements.map(m => JSON.stringify(m)).join('\n')}\n`);
  const count = (o: string) => measurements.filter(m => m.outcome === o).length;
  console.log(`${lines.length} tower records written to ${out}: ${count('elementary')} elementary, ${count('non-elementary')} not, ${count('refused')} refused, ${count('error')} errors (${measurements.filter(m => m.code === 'resource-limit').length} at the app's limits); ${ceilings} at the ceiling`);
}
