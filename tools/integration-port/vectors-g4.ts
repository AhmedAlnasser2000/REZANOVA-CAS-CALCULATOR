// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G4 differential vectors: runs the frozen TypeScript kernel's transcendental decision and its pieces, and writes
// the results in the flat canonical form, which crates/rezanova-integration/tests/vectors_g4a.rs and vectors_g4b.rs
// reproduce in Rust byte for byte. From the repository root (the third argument lists the operations):
//   node_modules/.bin/vite-node tools/integration-port/vectors-g4.ts crates/rezanova-integration/tests/vectors/g4a.tsv crates/rezanova-integration/tests/vectors/g4a.tsv tres,tpoly,tlaur,tcond,tembed,hypd
//   node_modules/.bin/vite-node tools/integration-port/vectors-g4.ts crates/rezanova-integration/tests/vectors/g4b.tsv crates/rezanova-integration/tests/vectors/g4b.tsv tdec
// The vectors carry their own inputs (owner's choice, 2026-12-07): given a .tsv, the exporter re-runs TypeScript on the
// flat inputs of its lines. The inputs were first built from a .jsonl capture of these procedures' calls in PORT3's 46
// kernel test files (temporary hooks, TypeScript's nested text; kept outside git), plus generated cases (`generated`).
// Every case runs in g4-cases.ts's own process; a case that prints nothing for 3 minutes (the owner's ceiling) is
// stopped and written as `stop:ceiling`.
// Elements and rationals are written as in vectors-g3b1.ts. A tower is its level tags (`flog`, `fexp`: first-level;
// `slog`, `sexp`: structured; `rlog`, `rexp`, `prim`, `hyp`: recursive) and arguments (`;`-separated, a first-level
// exponential's batch `&`-separated). A log term is `modulus~weight~argument coefficients~norm` (moduli and weights as
// rational coefficient lists, arguments `;`-separated), terms `&`-separated. One case per line, tab-separated:
// - tres (residues): height, tags, arguments, a residual => the nonconstant coefficient's index, the descended
//   resultant coefficients, the log terms;
// - tpoly (polynomial reduction), tlaur (Laurent reduction): height, tags, arguments, an element => the failure, the
//   step degrees (powers for tlaur), the field part, the remainder one level down;
// - tcond (conditions): height, tags, arguments, the input, the antiderivative's field part and terms (`-` for none)
//   => the conditions in order (`category,path,value`), or `many` beyond 5000;
// - tembed (the bridge): height, tags, arguments, the antiderivative one level down (field part and terms) => the field
//   part and the log terms at this level;
// - hypd (the hyperexponential decision): b, r in Q(x) => the kind, y, and the alias's exponent;
// - tdec (the decision, G4b's `g4b.tsv`): height, tags, arguments, f => elementary or not, the stage, the obstruction
//   (`kind@index@level`), each level's kind and obstruction down the parent chain, the antiderivative's field part and
//   log terms, and the conditions (`many` beyond 5000).
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { G4Case, G4Level, G4Primitive } from './g4-cases';

const [source, out, opList] = process.argv.slice(2);
if (!source || !out || !opList) throw new Error('usage: vectors-g4.ts <g4x.tsv | capture.jsonl> <g4x.tsv> <op,op,…>');
const ops = new Set(opList.split(','));
const cases: G4Case[] = [];

/** Generated cases (nested text): hyperexponential integrals, and pieces over first-level towers. */
function generated(): G4Case[] {
  const out: G4Case[] = [], x = '{0|1}/{1}', overX = '{1}/{0|1}';
  for (const [b, r] of [[x, x], [overX, x], ['{0|2}/{1}', '{0|0|1}/{1}'], ['1', '{0|0|1}/{1}'], ['3', '{0|0|1}/{1}'], ['{1|0|1}/{1}', x],
    ['{1}/{1|1}', x], [x, overX], ['1', '3'], ['{0|0|1}/{1}', '{0|-1}/{1}']]) out.push({ op: 'hypd', b, r });
  const flog: G4Level[] = [{ tag: 'flog', arg: x }], fexp: G4Level[] = [{ tag: 'fexp', arg: x, args: [x, '{0|2}/{1}'] }];
  const t = '{0|1}/{1}', g2 = '{0|0|1}/{1}';
  // Over Q(x)(log x): residues of 1/(x·t) and 1/t; ∫ t/x, ∫ t; the conditions of 1/(x·t) with and without its answer.
  out.push({ op: 'tres', h: 2, levels: flog, e: `{${overX}}/{0|1}` }, { op: 'tres', h: 2, levels: flog, e: '{1}/{0|1}' });
  out.push({ op: 'tpoly', h: 2, levels: flog, e: `{0|${overX}}/{1}` }, { op: 'tpoly', h: 2, levels: flog, e: t });
  out.push({ op: 'tcond', h: 2, levels: flog, e: `{${overX}}/{0|1}` });
  out.push({ op: 'tcond', h: 2, levels: flog, e: `{${overX}}/{0|1}`, primitive: { field: '0', terms: [{ modulus: ['-1', '1'], weight: ['0', '1'], argument: [t] }] } });
  // Over Q(x)(e^x) built as a batch [x, 2x] (the alias t^2): the Laurent part of θ + 1/θ and its conditions.
  out.push({ op: 'tlaur', h: 2, levels: fexp, e: `{1|0|1}/{0|1}` }, { op: 'tcond', h: 2, levels: fexp, e: `{1|0|1}/{0|1}` });
  out.push({ op: 'tlaur', h: 2, levels: fexp, e: `{0|0|${x}}/{1}` }, { op: 'tcond', h: 2, levels: fexp, e: g2 });
  // Decisions (G4b) over first-level, structured and mixed towers, elementary or not.
  const L: G4Level[] = [{ tag: 'flog', arg: x }], E: G4Level[] = [{ tag: 'fexp', arg: x, args: [x] }];
  const E2: G4Level[] = [{ tag: 'sexp', arg: '{0|0|1}/{1}' }], LE: G4Level[] = [...L, { tag: 'sexp', arg: `{${x}}/{1}` }];
  const LL: G4Level[] = [...L, { tag: 'slog', arg: t }];
  for (const e of [`{0|${overX}}/{1}`, t, `{${overX}}/{0|1}`, '{1}/{0|1}', g2, `{1}/{${x}|1}`]) out.push({ op: 'tdec', h: 2, levels: L, e });
  for (const e of [`{0|${x}}/{1}`, `{0|${overX}}/{1}`, '{0|1}/{1|1}', '{1|0|1}/{0|1}', g2]) out.push({ op: 'tdec', h: 2, levels: E, e });
  for (const e of [t, '{0|{0|2}/{1}}/{1}']) out.push({ op: 'tdec', h: 2, levels: E2, e });
  for (const e of [`{{1}/{0|1}}/{1}`, `{0|{${t}}/{1}}/{1}`, t]) out.push({ op: 'tdec', h: 3, levels: LE, e });
  for (const e of [`{{${overX}}/{0|1}}/{0|1}`, t]) out.push({ op: 'tdec', h: 3, levels: LL, e });
  return out;
}

const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
function levelsOf(tags: string, args: string): G4Level[] {
  const ts = items(tags, ',') as G4Level['tag'][], as = items(args, ';');
  return ts.map((tag, i) => (tag === 'fexp' ? { tag, arg: as[i].split('&')[0], args: as[i].split('&') } : { tag, arg: as[i] }));
}
function primitiveOf(field: string, terms: string): G4Primitive {
  return { field, terms: items(terms, '&').map(t => { const [m, w, a] = t.split('~'); return { modulus: items(m, ','), weight: items(w, ','), argument: items(a, ';') }; }) };
}
if (source.endsWith('.jsonl')) {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const d = JSON.parse(line);
    if (ops.has(d.op)) cases.push(d as G4Case);
  }
  cases.push(...generated().filter(k => ops.has(k.op)));
} else {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const f = line.split('\t'), arrow = f.indexOf('=>'), op = f[0] as G4Case['op'], i = f.slice(1, arrow);
    if (arrow < 0 || f[arrow + 1] === 'stop:ceiling') throw new Error(`no inputs to re-run: ${line.slice(0, 80)}`);
    if (op === 'hypd') { cases.push({ op, flat: true, b: i[0], r: i[1] }); continue; }
    const k: G4Case = { op, flat: true, h: Number(i[0]), levels: levelsOf(i[1], i[2]) };
    if (op === 'tembed') k.primitive = primitiveOf(i[3], i[4]);
    else {
      k.e = i[3];
      if (op === 'tcond' && i[4] !== '-') k.primitive = primitiveOf(i[4], i[5]);
    }
    cases.push(k);
  }
}

const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
const runner = path.join(path.dirname(new URL(import.meta.url).pathname), 'g4-cases.ts');
const dir = mkdtempSync(path.join(tmpdir(), 'vectors-g4-')), file = path.join(dir, 'cases.json');
writeFileSync(file, JSON.stringify(cases));
const lines: string[] = [];
let ceilings = 0;
async function runFrom(start: number): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G4_CASES: '1' } });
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
        console.log(`TypeScript reached the ceiling on case ${lines.length}: ${k.op} ${k.h ?? ''}`);
        lines.push(`${k.op}\t=>\tstop:ceiling`); ceilings++; resolve();
      } else if (code === 0 && lines.length === cases.length) resolve();
      else reject(new Error(`g4-cases.ts exited with ${code} after ${lines.length} of ${cases.length} cases`));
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
