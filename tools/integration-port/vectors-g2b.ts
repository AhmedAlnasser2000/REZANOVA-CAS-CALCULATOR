// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT3 G2b differential vectors: runs the frozen TypeScript kernel's logarithmic admission (`buildLogarithm`) and
// one-level logarithmic decision (`integrateLogarithmicRational`) and writes them as canonical text (text.ts), which
// crates/rezanova-integration/tests/vectors_g2b.rs reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-g2b.ts crates/rezanova-integration/tests/vectors/g2b.tsv
// The inputs: every input PORT3's kernel tests pass (corpus-g2b.json, captured by temporary hooks), structured families
// over several arguments, and seeded cases. Every case runs in log-cases.ts's own process; a case that prints nothing
// for 3 minutes (the owner's ceiling) is stopped and written as `stop:ceiling`, and the run resumes after it.
// One case per line, tab-separated: the operation, its inputs, `=>`, then
// - logadmit (the argument a): `A:` the witness side and residue, `D:` a′, `U:` and `W:` the square-free
//   decompositions of a's numerator and denominator (`scalar*[f]^m*…`), `C:` the conditions, `T:` t′ = a′/a; or
//   `refused:<reason>`, or `error:<code>`;
// - logdecide (the argument and the integrand f ∈ Q(x)(t)): Hermite reduction `G:` (field part), `L:` (polynomial part)
//   and `R:` (residual); then, when the residual is nonzero, `M:` the monic residue resultant, `N:` the first coefficient
//   with a nonzero derivative or `-`, `Q:` the constant residues' square-free decomposition or `-`, and `T:` the log
//   terms (`modulus#weight#argument#norm`), or `residue:none`; `K:` the kind (`elementary`, or `non-elementary:` and
//   the obstruction); unless a residue is nonconstant, `D:` the residue logs' derivative, `V:` the polynomial remainder,
//   `S:` the reduction steps (`degree:leading:c|u or none:correction or -`) and `B:` the remainder in Q(x) or `-`, else
//   `remainder:none`; when elementary, `F:` the field part and `X:` every log term, else `primitive:none`; and `Z:` the
//   conditions (`category@path=value`).
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement as E, DifferentialField } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import { buildLogarithm } from '../../src/lib/symbolic-engine/integration/core/differential-admission';
import { INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { K, parseQx, type LogCase } from './log-cases';
import { qxte } from './text';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors-g2b.ts <g2b.tsv>');
const c = new ExecutionContext({ work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 });
const cases: LogCase[] = [];

// The captured corpus.
const corpus = JSON.parse(readFileSync(new URL('./corpus-g2b.json', import.meta.url), 'utf8')) as {cases: LogCase[]};
cases.push(...corpus.cases);

// Structured families: for each argument, its admission, then integrands built in its field.
const ARGUMENTS = ['[0 1]/[1]', '[0 0 1]/[1]', '[1 1]/[1]', '[-1 1]/[1 1]', '[1]/[0 1]', '[1 0 1]/[1]', '[0 2]/[1]',
  '[3]/[1]', '[]/[1]', '[1]/[0 0 1]', '[2 -3 0 1]/[1 0 1]', '[0 1 1]/[1 0 0 1]'];
const fields: {argument: string; F: DifferentialField}[] = [];
for (const argument of ARGUMENTS) {
  cases.push({ kind: 'logadmit', argument });
  let built;
  try { built = buildLogarithm(c, K, 't', parseQx(argument), INTEGRATION_BOUNDS); } catch { continue; }
  if (built.status === 'supported') fields.push({ argument, F: built.field });
}
function families(argument: string, F: DifferentialField, few: boolean) {
  const t = F.generator(c), eta = F.embed(c, F.rule!.coefficients[0]), x = F.embed(c, parseQx('[0 1]/[1]'));
  const n = (k: number) => F.fromInteger(c, BigInt(k)), qx = (s: string) => F.embed(c, parseQx(s));
  const mul = (...es: E[]) => es.reduce((a, b) => F.multiply(c, a, b)), add = (...es: E[]) => es.reduce((a, b) => F.add(c, a, b));
  const pow = (e: E, k: number) => mul(...Array<E>(k).fill(e)), div = (a: E, b: E) => F.exactDivide(c, a, b);
  const d = (e: E) => composeDifferentialDerivative(c, F, e).derivative;
  const sub = (a: E, b: E) => F.subtract(c, a, b);
  const inputs: E[] = [t, mul(eta, t), mul(eta, pow(t, 2)), mul(x, t), div(n(1), t), div(eta, t), div(eta, pow(t, 2)),
    div(eta, sub(pow(t, 2), n(1))), div(eta, add(pow(t, 2), n(1))), div(mul(eta, t), sub(pow(t, 2), n(2))),
    div(t, add(x, n(1))), qx('[1]/[0 1]'), qx('[0 1]/[1 0 1]')];
  if (!few) {
    inputs.push(pow(t, 2), pow(t, 3), mul(eta, pow(t, 3)), mul(pow(x, 2), pow(t, 2)), div(x, t), div(n(1), add(t, n(1))),
      div(eta, mul(t, add(t, n(1)))), div(pow(t, 2), add(pow(x, 2), n(1))), div(t, x),
      d(div(pow(t, 2), add(t, x))), d(div(mul(x, t), add(pow(t, 2), n(1)))), d(div(add(pow(t, 3), x), pow(sub(t, n(1)), 2))),
      add(d(div(t, add(t, x))), div(mul(eta, n(3)), add(t, n(2)))), div(mul(eta, sub(t, x)), add(pow(t, 2), x)));
  }
  for (const e of inputs) cases.push({ kind: 'logdecide', argument, input: qxte(e) });
}
fields.forEach(({argument, F}, i) => families(argument, F, i >= 4));

// Seeded cases: derivatives of random elements of Q(x)(t) (elementary by construction, with or without log terms),
// and random quotients (mostly non-elementary), over the first four arguments.
let seed = 20261205n;
const next = () => (seed = (seed * 1664525n + 1013904223n) % 4294967296n);
const small = (range: number) => Number(next() % BigInt(range));
const coefficient = () => parseQx(`[${small(7) - 3} ${small(3) - 1}]/[1]`);
for (let i = 0; i < 60; i++) {
  const { argument, F } = fields[i % 4], ring = F.fractions!.ring;
  const numerator = ring.make(c, Array.from({ length: 1 + small(3) }, () => coefficient()));
  // t + c(x), or t² + c with a constant c: TypeScript's Euclid over Q(x) grows fast past these.
  const denominator = ring.make(c, small(2) ? [coefficient(), parseQx('[1]/[1]')]
    : [parseQx(`[${small(5) - 2}]/[1]`), parseQx('[]/[1]'), parseQx('[1]/[1]')]);
  const value = F.fraction(c, F.fractions!.make(c, numerator, denominator));
  const d = (e: E) => composeDifferentialDerivative(c, F, e).derivative;
  let input: E;
  if (i % 3 === 0) input = d(value);
  else if (i % 3 === 1) {
    const s = F.add(c, F.generator(c), F.embed(c, coefficient()));
    input = F.add(c, d(value), F.multiply(c, F.fromInteger(c, BigInt(1 + small(3))), F.exactDivide(c, d(s), s)));
  } else input = value;
  cases.push({ kind: 'logdecide', argument, input: qxte(input) });
}

// Each case runs in log-cases.ts's process; the watchdog stops a case at the ceiling and resumes after it.
const CEILING_MS = 180_000, viteNode = path.join(process.cwd(), 'node_modules/.bin/vite-node');
const runner = path.join(path.dirname(new URL(import.meta.url).pathname), 'log-cases.ts');
const dir = mkdtempSync(path.join(tmpdir(), 'vectors-g2b-')), file = path.join(dir, 'cases.json');
writeFileSync(file, JSON.stringify(cases));
const lines: string[] = [];
let ceilings = 0;
function inputs(k: LogCase) { return [k.kind, k.argument, ...(k.input ? [k.input] : [])].join('\t'); }
async function runFrom(start: number): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    const child = spawn(viteNode, [runner, file, `${start}`], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, PORT3_LOG_CASES: '1' } });
    let buffer = '', stopped = false;
    let timer = setTimeout(stop, CEILING_MS);
    function stop() { stopped = true; child.kill('SIGKILL'); }
    child.stdout.on('data', (chunk: Buffer) => {
      buffer += chunk.toString('utf8');
      let cut;
      while ((cut = buffer.indexOf('\n')) >= 0) {
        lines.push(buffer.slice(0, cut)); buffer = buffer.slice(cut + 1);
        if (lines.length % 25 === 0) console.error(`${lines.length} of ${cases.length} cases`);
        clearTimeout(timer); timer = setTimeout(stop, CEILING_MS);
      }
    });
    child.on('close', code => {
      clearTimeout(timer);
      if (stopped) {
        const k = cases[lines.length];
        console.log(`TypeScript reached the ceiling on case ${lines.length}: ${inputs(k)}`);
        lines.push(`${inputs(k)}\t=>\tstop:ceiling`); ceilings++; resolve();
      } else if (code === 0 && lines.length === cases.length) resolve();
      else reject(new Error(`log-cases.ts exited with ${code} after ${lines.length} of ${cases.length} cases`));
    });
  });
  if (lines.length < cases.length) await runFrom(lines.length);
}
await runFrom(0);
rmSync(dir, { recursive: true });
writeFileSync(out, `${lines.join('\n')}\n`);
const admissions = cases.filter(k => k.kind === 'logadmit').length;
console.log(`${lines.length} vectors written to ${out} (${corpus.cases.length} captured): ${admissions} admissions, ${cases.length - admissions} decisions; ${ceilings} at the ceiling`);
