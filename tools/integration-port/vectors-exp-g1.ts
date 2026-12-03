// PORT2 G1 differential vectors: runs the frozen TypeScript Integration kernel on tools/integration-port/corpus-exponential.json
// (lowering, exponential normalization, admission of Q(x)(t), the execution input and its derivative) and on seeded
// field elements, and writes the results as canonical text (text.ts), which
// crates/rezanova-integration/tests/vectors_exp_g1.rs reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-exp-g1.ts crates/rezanova-integration/tests/vectors
// Writes two files there:
// - exp-g1.tsv, one corpus case per line, tab-separated: name; variable; the lowered nodes (`;`-separated, as in g2.tsv);
//   the root; the supplied restrictions; `=>`; then `error:<code>` if normalization fails, or
//   the basis scales, basis and coordinates; the restrictions; the root's value; the classification; the admission of
//   all exponential arguments; and, for an exponential classification, the app's admission, the integrand in Q(x)(t)
//   and its derivative.
// - exp-laws.tsv, seeded elements a and b of Q(x)(t) (degree at most 1 in t) for several arguments: a + b, a·b, a/b,
//   D(a) and D(b); and
//   admissions of argument batches.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { DifferentialField, type DifferentialElement as E } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import { buildExponential, type ExponentialAdmission } from '../../src/lib/symbolic-engine/integration/core/differential-admission';
import { composeDifferentialDerivative } from '../../src/lib/symbolic-engine/integration/core/differential-derivative';
import type { ExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization-types';
import { normalizeExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization';
import { toRationalPrimitiveInput } from '../../src/lib/symbolic-engine/integration/core/exponential-sum-bridge';
import type { QRationalFunction } from '../../src/lib/symbolic-engine/integration/core/formal-primitive';
import type { Polynomial } from '../../src/lib/symbolic-engine/integration/core/polynomial';
import { rational } from '../../src/lib/symbolic-engine/integration/core/rational';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { constructExecutionInput } from '../../src/lib/calculus/new-integration/execution-input';
import { mvf, pqe, px, qe, qxe, qxte } from './text';

const dir = process.argv[2];
if (!dir) throw new Error('usage: vectors-exp-g1.ts <output folder>');
const corpus = JSON.parse(readFileSync(new URL('./corpus-exponential.json', import.meta.url), 'utf8')) as {cases: {name: string; source: string}[]};
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };
const fraction = (f: QRationalFunction) => `${px(f.numerator)}/${px(f.denominator)}`;
const word = (s: string) => { if (/[\s,;=|]/u.test(s)) throw new Error(`unexpected separator in ${JSON.stringify(s)}`); return s; };
const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };
const list = (items: string[], sep: string) => items.join(sep) || '-';

/** The admission record: obstruction, argument, derivative, a's denominator square-free, conditions, exponents. */
function admissionText(a: ExponentialAdmission): string[] {
  const sf = `${qe(a.denominator.scalar)}*${a.denominator.factors.map(f => `${pqe(f.factor)}^${f.multiplicity}`).join('*')}`;
  return [a.obstruction, qxe(a.argument), qxe(a.derivative.derivative), sf, list(a.conditions.map(pqe), ';'), a.exponents.join(',')];
}
/** buildExponential on a batch of arguments of Q(x). */
function admit(ctx: ExecutionContext, base: DifferentialField, args: E[]): string {
  if (args.length === 0) return 'admit:none';
  try {
    const r = buildExponential(ctx, base, 't', args, INTEGRATION_BOUNDS);
    if (r.status === 'unsupported') return `admit:unsupported:${r.reason}`;
    if (r.field === base) return 'admit:base';
    return `admit:${admissionText(r.field.admission as ExponentialAdmission).join(':')}`;
  } catch (e) { return `admit:${code(e)}`; }
}

const lines: string[] = [];
let skipped = 0;
for (const c of corpus.cases) {
  const ctx = new ExecutionContext(limits);
  let lowered;
  try { lowered = lowerExponentialIntegral(ctx, c.source); } catch { skipped++; continue; }
  const {variable, base, native, input} = lowered;
  const atom = (v: E) => fraction(toRationalPrimitiveInput(ctx, base, native, v));
  const nodes: string[] = [], args: E[] = [];
  const binary = {add: 'add', subtract: 'sub', multiply: 'mul', divide: 'div'} as const;
  // The same visiting order as normalizationNodes: children first, left before right.
  const visit = (e: ExponentialExpression): number => {
    switch (e.kind) {
      case 'rational': nodes.push(`q:${atom(e.value)}`); break;
      case 'exponential': args.push(e.value); nodes.push(`exp:${atom(e.value)}`); break;
      case 'negate': { const v = visit(e.value); nodes.push(`neg:${v}`); break; }
      case 'power': { const v = visit(e.value); nodes.push(`pow:${v},${e.exponent}`); break; }
      default: { const l = visit(e.left), r = visit(e.right); nodes.push(`${binary[e.kind]}:${l},${r}`); }
    }
    return nodes.length - 1;
  };
  const root = visit(input.expression);
  const supplied = input.restrictions.map(r => `${visit(r.expression)}:${word(r.provenance)}`);
  const head = [c.name.replace(/\t/gu, ' '), word(variable), nodes.join(';'), `${root}`, supplied.join(';') || '-', '=>'];
  let normalization;
  try { normalization = normalizeExponentialExpression(ctx, base, input, INTEGRATION_BOUNDS); }
  catch (e) { lines.push([...head, code(e)].join('\t')); continue; }
  const b = normalization.basis, k = normalization.classification;
  const fields = [
    `S:${b.scales.join(',')}`,
    `B:${b.basis.map(qxe).join('|')}`,
    `C:${list(b.coordinates.map(cs => cs.join('.')), '|')}`,
    list(normalization.restrictions.map(r => `${r.node},${r.kind},${word(r.provenance)},${mvf(r.value)}`), ';'),
    mvf(normalization.steps[root].value),
    k.kind === 'rational' ? `rational:${qxe(k.value)}`
      : k.kind === 'unsupported' ? `unsupported:${k.reason}`
        : `exponential:${qxe(k.argument)}:${k.numerator.map(t => `${t.power}@${qxe(t.coefficient)}`).join(',')}:${k.denominator.map(t => `${t.power}@${qxe(t.coefficient)}`).join(',')}`,
    admit(ctx, base, args),
  ];
  if (k.kind === 'exponential') {
    const execution = constructExecutionInput(ctx, base, native, k);
    if (execution.kind !== 'exponential') throw new Error(`${c.name}: not exponential`);
    const field = execution.owner;
    fields.push(admissionText(field.admission as ExponentialAdmission).join(':'), qxte(execution.input),
      qxte(composeDifferentialDerivative(ctx, field, execution.input).derivative));
  }
  lines.push([...head, ...fields].join('\t'));
}
writeFileSync(path.join(dir, 'exp-g1.tsv'), `${lines.join('\n')}\n`);

// Field laws on seeded elements, and admissions of argument batches.
const ctx = new ExecutionContext(limits);
const laws = ctx.operation(() => {
  const qf = DifferentialField.rationals(ctx, INTEGRATION_BOUNDS), base = DifferentialField.rationalFunctions(ctx, qf, 'x', INTEGRATION_BOUNDS);
  const poly = (cs: number[]): Polynomial<E> => base.fractions!.ring.make(ctx, cs.map(v => qf.scalar(ctx, rational(ctx, BigInt(v)))));
  const qx = (n: number[], d: number[]) => base.fraction(ctx, base.fractions!.make(ctx, poly(n), poly(d)));
  let seed = 20261205; const next = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed; };
  const small = () => (next() % 7) - 3;
  const randomQx = () => {
    const n = Array.from({length: 1 + next() % 2}, small), d = Array.from({length: 1 + next() % 2}, small);
    if (!d.some(v => v !== 0)) d[0] = 1;
    if (d[d.length - 1] === 0) d[d.length - 1] = 1;
    return qx(n, d);
  };
  const out: string[] = [];
  const argumentsList: [string, E][] = [['x', qx([0, 1], [1])], ['2x', qx([0, 2], [1])], ['-x', qx([0, -1], [1])], ['x^2', qx([0, 0, 1], [1])],
    ['1/x', qx([1], [0, 1])], ['x/(x+1)', qx([0, 1], [1, 1])], ['x^2+x', qx([0, 1, 1], [1])], ['(x-1)/(x+1)^2', qx([-1, 1], [1, 2, 1])]];
  for (const [name, argument] of argumentsList) {
    const r = buildExponential(ctx, base, 't', [argument], INTEGRATION_BOUNDS);
    if (r.status !== 'supported' || r.field === base) throw new Error(`${name}: not admitted`);
    const f = r.field, t = r.aliases[0];
    const element = () => {
      const side = (degree: number) => {
        let s = f.fromInteger(ctx, 0n);
        for (let i = 0; i <= degree; i++) {
          let m = f.embed(ctx, randomQx());
          for (let j = 0; j < i; j++) m = f.multiply(ctx, m, t);
          s = f.add(ctx, s, m);
        }
        return s;
      };
      const d = side(next() % 2);
      return f.exactDivide(ctx, side(next() % 2), f.isZero(ctx, d) ? f.fromInteger(ctx, 1n) : d);
    };
    for (let i = 0; i < 3; i++) {
      const a = element(), b = element(), D = (v: E) => composeDifferentialDerivative(ctx, f, v).derivative;
      out.push(['field', `${name}#${i}`, qxe(argument), qxte(a), qxte(b), qxte(f.add(ctx, a, b)), qxte(f.multiply(ctx, a, b)),
        f.isZero(ctx, b) ? '-' : qxte(f.exactDivide(ctx, a, b)), qxte(D(a)), qxte(D(b))].join('\t'));
    }
  }
  const batches: [string, E[]][] = [
    ['x,2x', [qx([0, 1], [1]), qx([0, 2], [1])]], ['2x,3x', [qx([0, 2], [1]), qx([0, 3], [1])]], ['x/2,x/3', [qx([0, 1], [2]), qx([0, 1], [3])]],
    ['-2x,4x', [qx([0, -2], [1]), qx([0, 4], [1])]], ['x,x^2', [qx([0, 1], [1]), qx([0, 0, 1], [1])]], ['x,1', [qx([0, 1], [1]), qx([1], [1])]],
    ['0,x', [qx([], [1]), qx([0, 1], [1])]], ['0', [qx([], [1])]], ['1/x,-2/x', [qx([1], [0, 1]), qx([-2], [0, 1])]],
    ['(x^2+1)/(x-1)^3', [qx([1, 0, 1], [-1, 3, -3, 1])]]];
  for (const [name, args] of batches) out.push(['admit', name, args.map(qxe).join('|'), admit(ctx, base, args)].join('\t'));
  return out;
});
writeFileSync(path.join(dir, 'exp-laws.tsv'), `${laws.join('\n')}\n`);
console.log(`${lines.length} corpus vectors and ${laws.length} law vectors written to ${dir}; ${skipped} corpus case(s) the lowering rejects were skipped`);
