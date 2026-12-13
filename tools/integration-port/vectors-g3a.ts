// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G3a differential vectors: runs the frozen TypeScript kernel's tower arithmetic (sums, products, polynomial GCDs
// over a tower field, derivatives) and writes the results in the flat canonical form, which
// crates/rezanova-integration/tests/vectors_g3a.rs reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-g3a.ts crates/rezanova-integration/tests/vectors/g3a.tsv crates/rezanova-integration/tests/vectors/g3a.tsv
// The vectors carry their own inputs (owner's choice, 2026-12-07): given a .tsv, the exporter re-runs TypeScript on the
// flat inputs of its lines and rewrites the outputs. The inputs were first built from a .json corpus of the tower
// operations PORT3's 46 kernel test files perform, captured in TypeScript's nested text by temporary hooks (2.3 MB, kept
// outside git because nested text expands shared constants), plus structured towers built here (chains of logarithms,
// of exponentials of x^j, and both alternating, up to height 20); that path remains for building a new corpus. Every case
// runs in tower-cases.ts's own process; a case that prints nothing for 3 minutes (the owner's ceiling) is stopped and
// written as `stop:ceiling`, and the run resumes after it.
// An element of the field of height h (Q is 0, Q(x) is 1) is `<terms>//<terms>`: its reduced numerator and denominator
// over Z, coprime, the denominator's leading coefficient positive; a term is `e_1.e_2…:c` with the exponents outermost
// first (the top generator … x) and the terms in descending lexicographic order. TypeScript's nested text would expand
// shared constants exponentially in the height. A polynomial over the field is `(e_0;e_1;…)`, lowest first.
// One case per line, tab-separated: the operation, the height, the inputs, `=>`, the output:
// - mul, add: two elements => their product or sum;
// - gcd: two polynomials => their monic GCD (TypeScript's `polynomialGcd`);
// - der: the rules of heights 2…h (`;`-separated polynomials t′ = Σ c_i t^i over the level below) and an element =>
//   its derivative;
// - sys: the number of unknowns, the rows (`;`-separated, entries `,`-separated) and the right-hand sides => the
//   constant solutions (TypeScript's `descendCoefficientSystem` and `solveLinearSystem`): `consistent`, the particular
//   solution and the nullspace (`;`-separated), or `inconsistent`;
// - fac: a polynomial => its unit and its monic factors with multiplicities in TypeScript's order
//   (`factorRecursivePolynomial`; factors `(…)^m`, `&`-separated), or `zero`.
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { TowerCase } from './tower-cases';

const [source, out] = process.argv.slice(2);
if (!source || !out) throw new Error('usage: vectors-g3a.ts <g3a.tsv | corpus.json> <g3a.tsv>');
const cases: TowerCase[] = [];
if (source.endsWith('.json')) {
  cases.push(...(JSON.parse(readFileSync(source, 'utf8')) as {cases: TowerCase[]}).cases);
  for (const kind of ['log', 'exp', 'mixed'] as const) for (const h of [2, 3, 4, 6, 8, 12, 16, 20]) cases.push({ op: 'chain', h, kind });
} else {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const f = line.split('\t'), arrow = f.indexOf('=>'), [op, h] = [f[0] as TowerCase['op'], Number(f[1])], inputs = f.slice(2, arrow);
    if (arrow < 0 || f[arrow + 1] === 'stop:ceiling') throw new Error(`no inputs to re-run: ${line.slice(0, 80)}`);
    const blank = (t: string) => (t === '-' ? '' : t);
    if (op === 'der') cases.push({ op, h, rules: inputs[0], e: inputs[1], flat: true });
    else if (op === 'sys') cases.push({ op, h, columns: Number(inputs[0]), matrix: blank(inputs[1]), rhs: blank(inputs[2]), flat: true });
    else if (op === 'fac') cases.push({ op, h, a: inputs[0], flat: true });
    else cases.push({ op, h, a: inputs[0], b: inputs[1], flat: true });
  }
}

const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
const runner = path.join(path.dirname(new URL(import.meta.url).pathname), 'tower-cases.ts');
const dir = mkdtempSync(path.join(tmpdir(), 'vectors-g3a-')), file = path.join(dir, 'cases.json');
writeFileSync(file, JSON.stringify(cases));
const lines: string[] = [];
let ceilings = 0;
async function runFrom(start: number): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_TOWER_CASES: '1' } });
    let buffer = '', stopped = false;
    let timer = setTimeout(stop, CEILING_MS);
    function stop() { stopped = true; child.kill('SIGKILL'); }
    child.stdout.on('data', (chunk: Buffer) => {
      buffer += chunk.toString('utf8');
      let cut;
      while ((cut = buffer.indexOf('\n')) >= 0) {
        lines.push(buffer.slice(0, cut)); buffer = buffer.slice(cut + 1);
        if (lines.length % 500 === 0) console.error(`${lines.length} of ${cases.length} cases`);
        clearTimeout(timer); timer = setTimeout(stop, CEILING_MS);
      }
    });
    child.on('close', code => {
      clearTimeout(timer);
      if (stopped) {
        const k = cases[lines.length];
        console.log(`TypeScript reached the ceiling on case ${lines.length}: ${k.op} ${k.h}`);
        lines.push(`${k.op === 'chain' ? 'der' : k.op}\t${k.h}\t=>\tstop:ceiling`); ceilings++; resolve();
      } else if (code === 0 && lines.length === cases.length) resolve();
      else reject(new Error(`tower-cases.ts exited with ${code} after ${lines.length} of ${cases.length} cases`));
    });
  });
  if (lines.length < cases.length) await runFrom(lines.length);
}
await runFrom(0);
rmSync(dir, { recursive: true });
writeFileSync(out, `${lines.join('\n')}\n`);
const count = (op: string) => lines.filter(l => l.startsWith(`${op}\t`)).length;
console.log(`${lines.length} vectors written to ${out}: ${count('mul')} products, ${count('add')} sums, ${count('gcd')} GCDs, ${count('der')} derivatives, ${count('sys')} systems, ${count('fac')} factorizations; ${ceilings} at the ceiling`);
