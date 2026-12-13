// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G3b2 and G3c differential vectors: runs the frozen TypeScript kernel's recursive RDE, its parts, limited
// integration and tower admission, and writes the results in the flat canonical form, which
// crates/rezanova-integration/tests/vectors_g3b2a.rs, vectors_g3b2b.rs and vectors_g3c.rs reproduce in Rust byte for byte. From the repository root (the third argument lists the operations):
//   node_modules/.bin/vite-node tools/integration-port/vectors-g3b2.ts crates/rezanova-integration/tests/vectors/g3b2a.tsv crates/rezanova-integration/tests/vectors/g3b2a.tsv norm,den,eq
//   node_modules/.bin/vite-node tools/integration-port/vectors-g3b2.ts crates/rezanova-integration/tests/vectors/g3b2b.tsv crates/rezanova-integration/tests/vectors/g3b2b.tsv deg,spde,hom,rde,lim,crde,clim
//   node_modules/.bin/vite-node tools/integration-port/vectors-g3b2.ts crates/rezanova-integration/tests/vectors/g3c.tsv crates/rezanova-integration/tests/vectors/g3c.tsv radm,sadm
// The vectors carry their own inputs (owner's choice, 2026-12-07): given a .tsv, the exporter re-runs TypeScript on the
// flat inputs of its lines. The inputs were first built from a .jsonl capture of these procedures' calls in PORT3's 46
// kernel test files (temporary hooks, TypeScript's nested text; kept outside git), plus generated reductions with
// positive normal and special resonances (`generated` below) and generated families (`generatedFamilies`). Certified towers are rebuilt by
// TypeScript's own admission (see vectors-g3b1.ts). Every case runs in g3b2-cases.ts's own process; a case that prints
// nothing for 3 minutes (the owner's ceiling) is stopped and written as `stop:ceiling`.
// Elements, polynomials and towers are written as in vectors-g3b1.ts; lists of polynomials are `;`-separated. One case
// per line, tab-separated: the operation, the height, the level tags, arguments and rules, then for G3b2a (`g3b2a.tsv`)
// a, the forcing f_j and:
// - norm (weak normalization) => the primes of a's denominator (`prime|order|positive resonance`), the gauge g,
//   a − g′/g and the g·f_j;
// - den (the universal denominator) => the primes (`prime|n or s|a's order|the f_j's orders|bound|positive
//   resonance|special exponent@actual`) and the denominator U;
// - eq (the polynomial equation), with U => the common denominator, A, B and the C_j;
// G3b2b (`g3b2b.tsv`), with members written `constants|value` (constants `,`-separated):
// - deg (the degree bound): A, B, the C_j => the baseline, the bound, membership (`0`/`1`, `-` when not asked), the
//   limited integration's constant (`none` without a family, `-` when not asked), the resonance (`exponent@actual`);
// - spde (the polynomial solutions): A, B, the C_j, n => the basis;
// - hom (the homogeneous family): a, the f_j => the basis;
// - rde, crde (the parametric family, by the reduced echelon form or the rank-block solver): a, b, the f_j => the
//   kind, the particular member, the directions and the conditions;
// - lim, clim (limited integration, likewise): f, the generators => the same;
// G3c (`g3c.tsv`), over the tower of height h:
// - radm, sadm (recursive and structured admission): the construction (`logarithm`, `exponential`, `primitive`,
//   `hyperexponential`) and its argument or integrand => `admitted` or `dependent`, the rate η, the invariant (`-`,
//   `a|representative`, or `m|index|factors|powers`), the structure theorem's particular solution (`-` otherwise), and
//   the conditions in the new field.
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { G3b1Level } from './g3b1-cases';
import { polys, type G3b2Case } from './g3b2-cases';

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
/** Generated families (nested text): limited integration and parametric RDEs over Q(x)(log x), Q(x)(e^x), Q(x)(log x)
 * (log log x) and Q(x)(log x)(e^x), with and without antiderivatives in the field, each by both solvers. */
function generatedFamilies(): G3b2Case[] {
  const out: G3b2Case[] = [], x = '{0|1}/{1}', x2 = `{${x}}/{1}`, overX = '{1}/{0|1}';
  const L1: G3b1Level[] = [{ tag: 'log', arg: x }], E1: G3b1Level[] = [{ tag: 'exp', arg: x }];
  const LL: G3b1Level[] = [...L1, { tag: 'log', arg: '{0|1}/{1}' }], LE: G3b1Level[] = [...L1, { tag: 'exp', arg: x2 }];
  const lim = (h: number, levels: G3b1Level[], f: string, generators: string[] = []) => {
    for (const op of ['lim', 'clim'] as const) out.push({ op, h, levels, f, generators });
  };
  const rde = (h: number, levels: G3b1Level[], a: string, b: string, forcing: string[] = []) => {
    for (const op of ['rde', 'crde'] as const) out.push({ op, h, levels, a, b, forcing });
  };
  // Over Q(x)(log x): t/x, t^2/x, t, x·t, (t^2 + 1)/x integrate; 1/(x·t) and 1/(x(t + 1)) do not, unless a generator helps.
  for (const f of [`{0|${overX}}/{1}`, `{0|0|${overX}}/{1}`, '{0|1}/{1}', `{0|${x}}/{1}`, `{${overX}|0|${overX}}/{1}`]) lim(2, L1, f);
  lim(2, L1, `{${overX}}/{0|1}`); lim(2, L1, `{${overX}}/{1|1}`); lim(2, L1, `{${overX}}/{1|1}`, [`{${overX}}/{1|1}`]);
  lim(2, L1, `{0|${overX}}/{1}`, [`{${overX}}/{1}`, `{${overX}}/{0|1}`]);
  // Over Q(x)(e^x): θ, x·θ and 1/θ integrate; θ/(θ + 1) does not.
  for (const f of ['{0|1}/{1}', `{0|${x}}/{1}`, '{1}/{0|1}', '{0|1}/{1|1}']) lim(2, E1, f);
  lim(2, E1, '{0|1}/{1|1}', ['{0|1}/{1|1}']);
  // Two levels: 1/(x·t1) = D(t2), t2/(x·t1) = D(t2^2/2), 1/(x·t1·t2) has no antiderivative; x·e^x and e^x integrate
  // over Q(x)(log x)(e^x), e^x·log x does not (it is not elementary).
  const inner = `{${overX}}/{0|1}`;
  lim(3, LL, `{${inner}}/{1}`); lim(3, LL, `{0|${inner}}/{1}`); lim(3, LL, `{${inner}}/{0|1}`);
  lim(3, LE, '{0|{{0|1}/{1}}/{1}}/{1}'); lim(3, LE, '{0|1}/{1}'); lim(3, LE, '{0|{0|1}/{1}}/{1}');
  // Parametric RDEs: y′ + y = θ, x·θ, θ/(θ + 1); y′ − y = θ (resonance); y′ + 2y = 1; over log x, y′ + y/x = t.
  rde(2, E1, '1', '{0|1}/{1}'); rde(2, E1, '1', `{0|${x}}/{1}`); rde(2, E1, '1', '{0|1}/{1|1}'); rde(2, E1, '-1', '{0|1}/{1}');
  rde(2, E1, '2', '1'); rde(2, E1, '1', '{0|1}/{1}', ['1']);
  rde(2, L1, `{${overX}}/{1}`, '{0|1}/{1}'); rde(2, L1, '0', `{${overX}}/{0|1}`); rde(2, L1, `{${overX}}/{1}`, '1', [`{${overX}}/{0|1}`]);
  rde(3, LL, '0', `{${inner}}/{1}`); rde(3, LE, '1', '{0|{{0|1}/{1}}/{1}}/{1}'); rde(3, LE, '1', '{0|{0|1}/{1}}/{1}');
  return out;
}
/** Generated admissions (nested text), by both routes where they apply: over Q(x), Q(x)(log x) and Q(x)(log x)(e^x),
 * admitted (log x, e^x, log log x, log(x·log x), exp(x + log x) below e^x) and dependent (log(x^2), e^(log x),
 * exp(2·log x), ∫ 2x, t′/t = 1/x, log(e^x), exp(x + log x) above e^x). */
function generatedAdmissions(): G3b2Case[] {
  const out: G3b2Case[] = [], x = '{0|1}/{1}', x2 = `{${x}}/{1}`, t = '{0|1}/{1}';
  const L1: G3b1Level[] = [{ tag: 'log', arg: x }], LE: G3b1Level[] = [...L1, { tag: 'exp', arg: x2 }];
  type K = NonNullable<G3b2Case['kind']>;
  const both = (h: number, levels: G3b1Level[], kind: K, arg: string) => {
    out.push({ op: 'radm', h, levels, kind, arg });
    if (kind === 'logarithm' || kind === 'exponential') out.push({ op: 'sadm', h, levels, kind, arg });
  };
  for (const [kind, arg] of [['logarithm', x], ['exponential', x], ['logarithm', '{0|0|1}/{1}'], ['exponential', '{0|0|1}/{1}'],
    ['primitive', '{1}/{0|1}'], ['primitive', '{0|2}/{1}'], ['hyperexponential', '1'], ['hyperexponential', '{1}/{0|1}'],
    ['logarithm', '{1|0|1}/{1}'], ['hyperexponential', '{0|2}/{1}']] as [K, string][]) both(1, [], kind, arg);
  // Over Q(x)(log x): log t, log(x·t), log(x^2), e^t (= x), e^(2t), e^x, e^(x + t), ∫ 1/(x t)… as a primitive.
  for (const [kind, arg] of [['logarithm', t], ['logarithm', `{0|${x}}/{1}`], ['logarithm', '{{0|0|1}/{1}}/{1}'], ['exponential', t],
    ['exponential', '{0|2}/{1}'], ['exponential', x2], ['exponential', `{${x}|1}/{1}`], ['primitive', '{{1}/{0|1}}/{0|1}'],
    ['hyperexponential', '{{1}/{0|1}}/{1}']] as [K, string][]) both(2, L1, kind, arg);
  // Over Q(x)(log x)(e^x): log θ (= x), exp(x + log x) (= x·θ), log(θ + 1).
  for (const [kind, arg] of [['logarithm', '{0|1}/{1}'], ['exponential', `{{${x}|1}/{1}}/{1}`], ['logarithm', '{1|1}/{1}']] as [K, string][]) both(3, LE, kind, arg);
  return out;
}
if (source.endsWith('.jsonl')) {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const d = JSON.parse(line);
    if (ops.has(d.op)) cases.push(d as G3b2Case);
  }
  cases.push(...[...generated(), ...generatedFamilies(), ...generatedAdmissions()].filter(k => ops.has(k.op)));
} else {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const f = line.split('\t'), arrow = f.indexOf('=>'), op = f[0] as G3b2Case['op'], inputs = f.slice(1, arrow);
    if (arrow < 0 || f[arrow + 1] === 'stop:ceiling') throw new Error(`no inputs to re-run: ${line.slice(0, 80)}`);
    const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
    const tags = items(inputs[1], ',') as G3b1Level['tag'][], args = items(inputs[2], ';');
    const k: G3b2Case = { op, flat: true, h: Number(inputs[0]), levels: tags.map((tag, i) => ({ tag, arg: args[i] })) };
    if (op === 'deg' || op === 'spde') Object.assign(k, { A: inputs[4], B: inputs[5], C: polys(inputs[6]), ...(op === 'spde' ? { n: inputs[7] } : {}) });
    else if (op === 'lim' || op === 'clim') Object.assign(k, { f: inputs[4], generators: items(inputs[5], ';') });
    else if (op === 'rde' || op === 'crde') Object.assign(k, { a: inputs[4], b: inputs[5], forcing: items(inputs[6], ';') });
    else if (op === 'radm' || op === 'sadm') Object.assign(k, { kind: inputs[4], arg: inputs[5] });
    else Object.assign(k, { a: inputs[4], forcing: items(inputs[5], ';'), ...(op === 'eq' ? { u: inputs[6] } : {}) });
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
