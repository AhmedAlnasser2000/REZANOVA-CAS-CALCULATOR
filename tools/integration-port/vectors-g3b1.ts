// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G3b1 differential vectors: runs the frozen TypeScript kernel's compact rational solver, normal pole
// resonances, constant extraction, conditions, recursive logarithmic relations, membership and hyperexponential
// resonance, and writes the results in the flat canonical form, which crates/rezanova-integration/tests/vectors_g3b1.rs
// reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-g3b1.ts crates/rezanova-integration/tests/vectors/g3b1.tsv crates/rezanova-integration/tests/vectors/g3b1.tsv
// The vectors carry their own inputs (owner's choice, 2026-12-07): given a .tsv, the exporter re-runs TypeScript on the
// flat inputs of its lines. The inputs were first built from a .jsonl capture of these procedures' calls in PORT3's 46
// kernel test files (temporary hooks, TypeScript's nested text; kept outside git), plus generated cases: seeded
// rational systems up to 8×8 with wide entries and rank deficiency, and simple poles over logarithmic and exponential
// towers with integer and non-integer residues. Certified towers are rebuilt by TypeScript's own admission (structured
// for log and exp levels, recursive for levels given by their integrand). Every case runs in g3b1-cases.ts's own
// process; a case that prints nothing for 3 minutes (the owner's ceiling) is stopped and written as `stop:ceiling`.
// Elements are G3a's flat canonical form (`<terms>//<terms>`, see vectors-g3a.ts), polynomials `(e_0;e_1;…)`, rationals
// `n` or `n/d`, empty lists `-`. A tower is given by its rules for heights 2…h (`(c…);(c…)`, t′ = Σ c_i t^i), and for
// certified towers also by its level tags (`log`, `exp`, or `prim`/`hyp` given by the integrand) and arguments
// (`;`-separated). One case per line, tab-separated: the operation, the inputs, `=>`, the outputs (or `error:<code>`):
// - cls: unknowns, rows (`;`, entries `,`), right-hand sides => independent rows, pivots, the rank block's inverse,
//   the nullspace, `consistent` with the particular solution or `inconsistent` with the witness;
// - pole: height, rules, a, the prime => the valuation, the residue and Dp modulo the prime, the integer roots of the
//   indicial polynomial (`all` when it vanishes), the positive one;
// - const: height, rules, an element => its rational constant;
// - cond: height, rules, sources (`path,height,nonzero,element`, `;`-separated) => the conditions in order
//   (`d` or `l`, path, value), or `many` beyond 5000;
// - rel: height, tags, arguments, rules, inputs => the factors, the relations (`coefficients|valuations|index|powers`)
//   and the conditions;
// - mem: height, tags, arguments, rules, an element => radical, actual (`0`/`1`), the witness;
// - res: height, tags, arguments, rules, α (of the level below) => `ratio` or `relations`, the exponent, the witness,
//   actual.
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import type { G3b1Case, G3b1Level } from './g3b1-cases';

const [source, out] = process.argv.slice(2);
if (!source || !out) throw new Error('usage: vectors-g3b1.ts <g3b1.tsv | capture.jsonl> <g3b1.tsv>');
const cases: G3b1Case[] = [];

/** Seeded rational systems (xorshift): sizes up to 8×8, entries up to ~120 bits, products of thin factors for rank. */
function seededSystems(): G3b1Case[] {
  let s = 0x2545f4914f6cdd1dn;
  const next = () => { s ^= (s << 13n) & 0xffffffffffffffffn; s ^= s >> 7n; s ^= (s << 17n) & 0xffffffffffffffffn; return s; };
  const small = (b: bigint) => (next() % (2n * b + 1n)) - b;
  const out: G3b1Case[] = [];
  for (let k = 0; k < 160; k++) {
    const m = Number(next() % 9n), n = Number(next() % 9n), rank = Number(next() % BigInt(Math.min(m, n) + 1));
    const bits = [4n, 30n, 60n, 120n][k % 4], bound = 1n << bits;
    const left = Array.from({ length: m }, () => Array.from({ length: rank }, () => [small(bound), 1n + (next() % 7n)]));
    const right = Array.from({ length: rank }, () => Array.from({ length: n }, () => [small(9n), 1n + (next() % 5n)]));
    const gcd = (a: bigint, b: bigint): bigint => { a = a < 0n ? -a : a; b = b < 0n ? -b : b; while (b) [a, b] = [b, a % b]; return a; };
    const add = ([a, b]: bigint[], [c, d]: bigint[]) => { const n2 = a * d + c * b, d2 = b * d, g = gcd(n2, d2) || 1n; return [n2 / g, d2 / g]; };
    const mul = ([a, b]: bigint[], [c, d]: bigint[]) => { const n2 = a * c, d2 = b * d, g = gcd(n2, d2) || 1n; return [n2 / g, d2 / g]; };
    const text = ([a, b]: bigint[]) => (b === 1n ? `${a}` : `${a}/${b}`);
    const matrix = left.map(row => Array.from({ length: n }, (_, j) => row.reduce((acc, v, t) => add(acc, mul(v, right[t][j])), [0n, 1n])));
    let rhs = Array.from({ length: m }, () => [small(bound), 1n]);
    if (k % 3 === 0) { const v = Array.from({ length: n }, () => [small(5n), 1n]); rhs = matrix.map(row => row.reduce((acc, e, j) => add(acc, mul(e, v[j])), [0n, 1n])); }
    out.push({ op: 'cls', n, matrix: matrix.map(r => r.map(text)), rhs: rhs.map(text) });
  }
  return out;
}

/** Simple poles a = r·Dp/p (+ a polynomial) at normal primes p of Q(x)(log x) and Q(x)(e^x), in nested text. */
function structuredPoles(): G3b1Case[] {
  const out: G3b1Case[] = [];
  const x = '{0|1}/{1}', overX = (n: string) => `{${n}}/{0|1}`;
  // t = log x: t′ = 1/x. Primes t, t + 1, t^2 + x; Dp = 1/x, 1/x, 2t/x + 1.
  const log = '({1}/{0|1})';
  const neg = (r: string) => (r.startsWith('-') ? r.slice(1) : `-${r}`);
  const twice = (r: string) => { const [n, d] = r.split('/'); const t = 2n * BigInt(n); return d ? (BigInt(d) % 2n === 0n ? `${t / 2n}/${BigInt(d) / 2n}` : `${t}/${d}`) : `${t}`; };
  for (const r of ['1', '2', '3', '-2', '1/2', '-5/3', '7']) {
    out.push({ op: 'pole', h: 2, rules: log, a: `{${overX(r)}}/{0|1}`, prime: '(0;1)' });
    out.push({ op: 'pole', h: 2, rules: log, a: `{${overX(r)}|${x}}/{1|1}`, prime: '(1;1)' });
    out.push({ op: 'pole', h: 2, rules: log, a: `{${r}|${overX(twice(r))}}/{${x}|0|1}`, prime: `(${x};0;1)` });
    out.push({ op: 'pole', h: 2, rules: log, a: `{${overX(neg(r))}}/{0|1}`, prime: '(0;1)' });
  }
  // θ = e^x: θ′ = θ. Primes θ + 1, θ − x; Dp = θ, θ − 1.
  const exp = '(0;1)';
  for (const r of ['1', '3', '-1', '1/2', '4']) {
    out.push({ op: 'pole', h: 2, rules: exp, a: `{0|${r}}/{1|1}`, prime: '(1;1)' });
    out.push({ op: 'pole', h: 2, rules: exp, a: `{${neg(r)}|${r}}/{{0|-1}/{1}|1}`, prime: '({0|-1}/{1};1)' });
  }
  return out;
}

if (source.endsWith('.jsonl')) {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const d = JSON.parse(line);
    if (d.levels) d.levels = d.levels.map((l: G3b1Level) => ({ tag: l.tag, arg: l.arg }));
    cases.push(d as G3b1Case);
  }
  cases.push(...seededSystems(), ...structuredPoles());
} else {
  for (const line of readFileSync(source, 'utf8').split('\n').filter(l => l)) {
    const f = line.split('\t'), arrow = f.indexOf('=>'), op = f[0] as G3b1Case['op'], inputs = f.slice(1, arrow);
    if (arrow < 0 || f[arrow + 1] === 'stop:ceiling') throw new Error(`no inputs to re-run: ${line.slice(0, 80)}`);
    const items = (t: string, sep: string) => (t === '-' ? [] : t.split(sep));
    if (op === 'cls') {
      cases.push({ op, flat: true, n: Number(inputs[0]), matrix: items(inputs[1], ';').map(r => items(r, ',')), rhs: items(inputs[2], ',') });
      // A system with rows but no unknowns prints its rows as nothing: one empty row per right-hand side.
      const k = cases[cases.length - 1]; if (k.n === 0) k.matrix = k.rhs!.map(() => []);
      continue;
    }
    const h = Number(inputs[0]);
    if (op === 'rel' || op === 'mem' || op === 'res') {
      const tags = items(inputs[1], ',') as G3b1Level['tag'][], args = items(inputs[2], ';');
      const levels = tags.map((tag, i) => ({ tag, arg: args[i] }));
      if (op === 'rel') cases.push({ op, flat: true, h, levels, inputs: items(inputs[4], ';') });
      else cases.push({ op, flat: true, h, levels, e: inputs[4] });
      continue;
    }
    const rules = inputs[1] === '-' ? '' : inputs[1];
    if (op === 'pole') cases.push({ op, flat: true, h, rules, a: inputs[2], prime: inputs[3] });
    else if (op === 'const') cases.push({ op, flat: true, h, rules, e: inputs[2] });
    else cases.push({ op, flat: true, h, rules, sources: items(inputs[2], ';').map(s => {
      const [p, sh, nz, e] = s.split(','); return { path: p, h: Number(sh), nonzero: nz === '1', e };
    }) });
  }
}

const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
const runner = path.join(path.dirname(new URL(import.meta.url).pathname), 'g3b1-cases.ts');
const dir = mkdtempSync(path.join(tmpdir(), 'vectors-g3b1-')), file = path.join(dir, 'cases.json');
writeFileSync(file, JSON.stringify(cases));
const lines: string[] = [];
let ceilings = 0;
async function runFrom(start: number): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_G3B1_CASES: '1' } });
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
      else reject(new Error(`g3b1-cases.ts exited with ${code} after ${lines.length} of ${cases.length} cases`));
    });
  });
  if (lines.length < cases.length) await runFrom(lines.length);
}
await runFrom(0);
rmSync(dir, { recursive: true });
// A captured call TypeScript itself refused before its inputs could be rebuilt (a test of a mismatched request)
// carries no inputs to replay; it is left out. Generated and captured cases can coincide once printed canonically;
// the first of each is kept.
const replayable = lines.filter(l => !/^[a-z]+\t=>\terror:/.test(l));
if (replayable.length < lines.length) console.log(`${lines.length - replayable.length} refused calls without inputs left out`);
const unique = [...new Set(replayable)];
writeFileSync(out, `${unique.join('\n')}\n`);
const count = (op: string) => unique.filter(l => l.startsWith(`${op}\t`)).length;
console.log(`${unique.length} vectors written to ${out}: ${['cls', 'pole', 'const', 'cond', 'rel', 'mem', 'res'].map(op => `${count(op)} ${op}`).join(', ')}; ${ceilings} at the ceiling`);
