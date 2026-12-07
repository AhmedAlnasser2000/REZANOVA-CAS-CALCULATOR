// PORT3 G3b2 differential vectors: runs the frozen TypeScript kernel's recursive RDE parts and writes the results in the
// flat canonical form, which crates/rezanova-integration/tests/vectors_g3b2a.rs reproduces in Rust byte for byte. From
// the repository root (the third argument lists the operations to keep):
//   node_modules/.bin/vite-node tools/integration-port/vectors-g3b2.ts crates/rezanova-integration/tests/vectors/g3b2a.tsv crates/rezanova-integration/tests/vectors/g3b2a.tsv norm,den,eq
// The vectors carry their own inputs (owner's choice, 2026-12-07): given a .tsv, the exporter re-runs TypeScript on the
// flat inputs of its lines. The inputs were first built from a .jsonl capture of these procedures' calls in PORT3's 46
// kernel test files (temporary hooks, TypeScript's nested text; kept outside git), plus generated reductions with
// positive normal and special resonances (`generated` below). Certified towers are rebuilt by
// TypeScript's own admission (see vectors-g3b1.ts). Every case runs in g3b2-cases.ts's own process; a case that prints
// nothing for 3 minutes (the owner's ceiling) is stopped and written as `stop:ceiling`.
// Elements, polynomials and towers are written as in vectors-g3b1.ts; lists of polynomials are `;`-separated. One case
// per line, tab-separated: the operation, the height, the level tags, arguments and rules, a, the forcing f_j, then:
// - norm (weak normalization) => the primes of a's denominator (`prime|order|positive resonance`), the gauge g,
//   a − g′/g and the g·f_j;
// - den (the universal denominator) => the primes (`prime|n or s|a's order|the f_j's orders|bound|positive
//   resonance|special exponent@actual`) and the denominator U;
// - eq (the polynomial equation), with U => the common denominator, A, B and the C_j.
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { G3b1Level } from './g3b1-cases';
import type { G3b2Case } from './g3b2-cases';

const [source, out, opList] = process.argv.slice(2);
if (!source || !out || !opList) throw new Error('usage: vectors-g3b2.ts <g3b2x.tsv | capture.jsonl> <g3b2x.tsv> <op,op,…>');
const ops = new Set(opList.split(','));
const cases: G3b2Case[] = [];
/** Generated RDE reductions (nested text): simple poles at t and t + 1 over Q(x)(log x) with residues r·Dp, so that
 * r resonates when it is a positive integer; constant and fractional coefficients over Q(x)(e^x), whose special pole
 * at θ resonates; and a height-3 tower Q(x)(log x)(e^x). */
function generated(): G3b2Case[] {
  const out: G3b2Case[] = [], x = '{0|1}/{1}', log: G3b1Level[] = [{ tag: 'log', arg: x }], exp: G3b1Level[] = [{ tag: 'exp', arg: x }];
  const all = (h: number, levels: G3b1Level[], a: string, forcing: string[], u: string) => {
    for (const op of ['norm', 'den', 'eq'] as const) out.push({ op, h, levels, a, forcing, ...(op === 'eq' ? { u } : {}) });
  };
  for (const r of ['1', '2', '3', '-1', '1/2']) {
    all(2, log, `{{${r}}/{0|1}}/{0|1}`, ['1', '{1}/{0|0|1}', '{0|1}/{1}'], '(0;0;1)');
    all(2, log, `{{${r}}/{0|1}|${x}}/{1|1}`, ['{1}/{1|1}', x], '(1;1)');
  }
  for (const a of ['2', '-2', '3', '{3|2}/{1|1}', '{1|2}/{1}']) all(2, exp, a, ['1', '{1}/{0|1}', '{0|0|1}/{1}'], '(0;1)');
  for (const a of ['2', '{{2}/{0|1}}/{0|1}']) all(3, [...log, { tag: 'exp', arg: `{${x}}/{1}` }], a, ['1', '{1}/{0|1}'], '(0;1)');
  return out;
}
if (source.endsWith('.jsonl')) {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const d = JSON.parse(line);
    if (ops.has(d.op)) cases.push(d as G3b2Case);
  }
  cases.push(...generated().filter(k => ops.has(k.op)));
} else {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const f = line.split('\t'), arrow = f.indexOf('=>'), op = f[0] as G3b2Case['op'], inputs = f.slice(1, arrow);
    if (arrow < 0 || f[arrow + 1] === 'stop:ceiling') throw new Error(`no inputs to re-run: ${line.slice(0, 80)}`);
    const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
    const tags = items(inputs[1], ',') as G3b1Level['tag'][], args = items(inputs[2], ';');
    const k: G3b2Case = { op, flat: true, h: Number(inputs[0]), levels: tags.map((tag, i) => ({ tag, arg: args[i] })), a: inputs[4], forcing: items(inputs[5], ';') };
    if (op === 'eq') k.u = inputs[6];
    cases.push(k);
  }
}

const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
const runner = path.join(path.dirname(new URL(import.meta.url).pathname), 'g3b2-cases.ts');
const dir = mkdtempSync(path.join(tmpdir(), 'vectors-g3b2-')), file = path.join(dir, 'cases.json');
writeFileSync(file, JSON.stringify(cases));
const lines: string[] = [];
let ceilings = 0;
async function runFrom(start: number): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G3B2_CASES: '1' } });
    let buffer = '', stopped = false;
    let timer = setTimeout(stop, CEILING_MS);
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
    child.on('close', code => {
      clearTimeout(timer);
      if (stopped) {
        const k = cases[lines.length];
        console.log(`TypeScript reached the ceiling on case ${lines.length}: ${k.op} ${k.h}`);
        lines.push(`${k.op}\t=>\tstop:ceiling`); ceilings++; resolve();
      } else if (code === 0 && lines.length === cases.length) resolve();
      else reject(new Error(`g3b2-cases.ts exited with ${code} after ${lines.length} of ${cases.length} cases`));
    });
  });
  if (lines.length < cases.length) await runFrom(lines.length);
}
await runFrom(0);
rmSync(dir, { recursive: true });
// A call TypeScript refused before its inputs could be rebuilt carries no inputs to replay; it is left out. Captured
// cases can coincide once printed canonically; the first of each is kept.
const replayable = lines.filter(l => !/^[a-z]+\t=>\terror:/.test(l));
if (replayable.length < lines.length) console.log(`${lines.length - replayable.length} refused calls without inputs left out`);
const unique = [...new Set(replayable)];
writeFileSync(out, `${unique.join('\n')}\n`);
const count = (op: string) => unique.filter(l => l.startsWith(`${op}\t`)).length;
console.log(`${unique.length} vectors written to ${out}: ${[...ops].map(op => `${count(op)} ${op}`).join(', ')}; ${ceilings} at the ceiling`);
