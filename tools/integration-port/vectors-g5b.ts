// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G5b: TypeScript's evidence for the transcendental decisions of g4b.tsv (every level from the top: Hermite's
// parts and field-part derivative, the residues, the remainder with its logarithms' derivative, the polynomial or
// Laurent reduction with each subsidiary family's evidence, the embedding, the antiderivative and its derivative, the
// obstruction), in the canonical text of `evidence-text.ts`, which Rust's must reproduce byte for byte
// (`harness/g5b.rs`).
//   node_modules/.bin/vite-node tools/integration-port/vectors-g5b.ts crates/rezanova-integration/tests/vectors/g5b.tsv
// Each case runs in its own process under the owner's 3-minute wall-clock ceiling (`PORT3_G5B_CASES=1`).
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { integrateTranscendentalWithin } from '../../src/lib/symbolic-engine/integration/core/transcendental-decision';
import { INTEGRATION_BOUNDS as bounds } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { code, limits, parse } from './g3b1-cases';
import { certifiedByRoute, type G4Level } from './g4-cases';
import { evidence } from './evidence-text';

interface G5bCase { inputs: string[] }
const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
const levelsOf = (tags: string, args: string): G4Level[] => {
  const ts = items(tags, ',') as G4Level['tag'][], as = items(args, ';');
  return ts.map((tag, i) => (tag === 'fexp' ? { tag, arg: as[i].split('&')[0], args: as[i].split('&') } : { tag, arg: as[i] }));
};

/** One decision's evidence line. */
function runCase(k: G5bCase): string {
  const ctx = new ExecutionContext(limits), f = k.inputs;
  let out: string;
  try {
    out = ctx.operation(() => {
      const h = Number(f[0]), cv = certifiedByRoute(levelsOf(f[1], f[2]), true), view = cv[h - 1];
      return evidence(ctx).decision(integrateTranscendentalWithin(ctx, view, parse(ctx, view.owner, f[3], true), bounds));
    });
  } catch (e) { out = code(e); }
  return ['tdec', ...f, '=>', out].join('\t');
}

if (process.env.PORT3_G5B_CASES === '1') {
  const cases = JSON.parse(readFileSync(process.argv[2], 'utf8')) as G5bCase[];
  for (let i = Number(process.argv[3] ?? '0'); i < cases.length; i++) process.stdout.write(`${runCase(cases[i])}\n`);
} else {
  const out = process.argv[2], cases: G5bCase[] = [];
  for (const line of readFileSync(path.join(path.dirname(out), 'g4b.tsv'), 'utf8').split('\n').filter(l => l)) {
    const fs = line.split('\t'), arrow = fs.indexOf('=>');
    if (arrow < 0 || fs[0] !== 'tdec' || fs[arrow + 1] === 'stop:ceiling') continue;
    cases.push({ inputs: fs.slice(1, arrow) });
  }
  const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
  const runner = new URL(import.meta.url).pathname, dir = mkdtempSync(path.join(tmpdir(), 'vectors-g5b-')), file = path.join(dir, 'cases.json');
  writeFileSync(file, JSON.stringify(cases));
  const lines: string[] = [];
  let ceilings = 0;
  const runFrom = async (start: number): Promise<void> => {
    await new Promise<void>((resolve, reject) => {
      const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G5B_CASES: '1' } });
      let buffer = '', stopped = false, timer = setTimeout(stop, CEILING_MS);
      function stop() { stopped = true; child.kill('SIGKILL'); }
      child.stdout.on('data', (chunk: Buffer) => {
        buffer += chunk.toString('utf8');
        let cut;
        while ((cut = buffer.indexOf('\n')) >= 0) {
          lines.push(buffer.slice(0, cut)); buffer = buffer.slice(cut + 1);
          clearTimeout(timer); timer = setTimeout(stop, CEILING_MS);
        }
      });
      child.on('close', exit => {
        clearTimeout(timer);
        if (stopped) {
          console.log(`TypeScript reached the ceiling on case ${lines.length}`);
          lines.push(['tdec', ...cases[lines.length].inputs, '=>', 'stop:ceiling'].join('\t')); ceilings++; resolve();
        } else if (exit === 0 && lines.length === cases.length) resolve();
        else reject(new Error(`vectors-g5b.ts exited with ${exit} after ${lines.length} of ${cases.length} cases`));
      });
    });
    if (lines.length < cases.length) await runFrom(lines.length);
  };
  await runFrom(0);
  rmSync(dir, { recursive: true });
  writeFileSync(out, `${lines.join('\n')}\n`);
  console.log(`${lines.length} vectors written to ${out}; ${ceilings} at the ceiling`);
}
