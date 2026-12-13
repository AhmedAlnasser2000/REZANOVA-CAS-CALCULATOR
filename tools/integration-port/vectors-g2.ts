// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT1 G2 differential vectors: runs the frozen TypeScript Integration kernel on tools/integration-port/corpus.json
// (lowering, normalization, rational candidate) and writes each result as canonical text, which
// crates/rezanova-integration/tests/vectors_g2.rs reproduces in Rust and compares byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-g2.ts crates/rezanova-integration/tests/vectors/g2.tsv
// One case per line, tab-separated: name; the integration variable; the lowered nodes (`;`-separated); the root;
// the supplied restrictions (`;`-separated); `=>`; then either
// `unsupported` (an exponential atom: PORT2), `error:<code>` from normalization, or the restrictions, the integrand
// and the candidate (`error:<code>` if it fails). The nodes are numbered in normalizationNodes' visiting order.
import { readFileSync, writeFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import type { DifferentialElement } from '../../src/lib/symbolic-engine/integration/core/differential-field';
import type { ExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization-types';
import { normalizeExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization';
import { toRationalPrimitiveInput } from '../../src/lib/symbolic-engine/integration/core/exponential-sum-bridge';
import type { QRationalFunction } from '../../src/lib/symbolic-engine/integration/core/formal-primitive';
import { produceCompactRationalCandidate } from '../../src/lib/symbolic-engine/integration/core/rational-elementary-evidence';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { constructExecutionInput } from '../../src/lib/calculus/new-integration/execution-input';
import { px, pxt } from './text';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors-g2.ts <output file>');
const corpus = JSON.parse(readFileSync(new URL('./corpus.json', import.meta.url), 'utf8')) as {cases: {name: string; source: string}[]};
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };
const fraction = (f: QRationalFunction) => `${px(f.numerator)}/${px(f.denominator)}`;
const word = (s: string) => { if (/[\s,;=]/u.test(s)) throw new Error(`unexpected separator in ${JSON.stringify(s)}`); return s; };
const code = (e: unknown) => { if (e instanceof AlgebraError) return `error:${e.code}`; throw e; };

const lines: string[] = [];
let skipped = 0;
for (const c of corpus.cases) {
  const ctx = new ExecutionContext(limits);
  let lowered;
  try { lowered = lowerExponentialIntegral(ctx, c.source); } catch { skipped++; continue; }
  const {variable, base, native, input} = lowered;
  const atom = (v: DifferentialElement) => fraction(toRationalPrimitiveInput(ctx, base, native, v));
  const nodes: string[] = [];
  let exponential = false;
  const binary = {add: 'add', subtract: 'sub', multiply: 'mul', divide: 'div'} as const;
  // The same visiting order as normalizationNodes: children first, left before right.
  const visit = (e: ExponentialExpression): number => {
    switch (e.kind) {
      case 'rational': nodes.push(`q:${atom(e.value)}`); break;
      case 'exponential': exponential = true; nodes.push(`exp:${atom(e.value)}`); break;
      case 'negate': { const v = visit(e.value); nodes.push(`neg:${v}`); break; }
      case 'power': { const v = visit(e.value); nodes.push(`pow:${v},${e.exponent}`); break; }
      default: { const l = visit(e.left), r = visit(e.right); nodes.push(`${binary[e.kind]}:${l},${r}`); }
    }
    return nodes.length - 1;
  };
  const root = visit(input.expression);
  const supplied = input.restrictions.map(r => `${visit(r.expression)}:${word(r.provenance)}`);
  const head = [c.name, word(variable), nodes.join(';'), `${root}`, supplied.join(';') || '-', '=>'];
  if (exponential) { lines.push([...head, 'unsupported'].join('\t')); continue; }
  let normalization;
  try { normalization = normalizeExponentialExpression(ctx, base, input, INTEGRATION_BOUNDS); }
  catch (e) { lines.push([...head, code(e)].join('\t')); continue; }
  // Without exponential arguments the basis holds only its constant element, so every value is a constant.
  if (normalization.basis.coordinates.length !== 0) throw new Error(`${c.name}: rational path with exponential arguments`);
  const scalar = (p: typeof normalization.restrictions[number]['value']['numerator']) => {
    if (p.terms.length > 1 || p.terms.some(t => t.powers.some(n => n !== 0))) throw new Error(`${c.name}: nonconstant normalized value`);
    return p.terms.length ? toRationalPrimitiveInput(ctx, base, native, p.terms[0].coefficient) : native.fractions.fromInteger(ctx, 0n);
  };
  const value = (v: typeof normalization.restrictions[number]['value']) => fraction(native.fractions.exactDivide(ctx, scalar(v.numerator), scalar(v.denominator)));
  const restrictions = normalization.restrictions.map(r => `${r.node},${r.kind},${word(r.provenance)},${value(r.value)}`).join(';') || '-';
  if (normalization.classification.kind !== 'rational') throw new Error(`${c.name}: not rational`);
  const execution = constructExecutionInput(ctx, base, native, normalization.classification);
  if (execution.kind !== 'rational') throw new Error(`${c.name}: not rational`);
  let candidate: string[];
  try {
    const v = produceCompactRationalCandidate(new ExecutionContext(limits), execution.owner, execution.input);
    const terms = v.primitive.terms.map(t => [px(t.modulus), px(t.weight), pxt(t.argument), px(t.norm)].join(',')).join(';') || '-';
    const conditions = [px(v.conditions.inputDenominator), px(v.conditions.rationalDenominator), ...v.conditions.logNorms.map(px)].join(';');
    candidate = [fraction(v.primitive.rationalPart), terms, conditions];
  } catch (e) { candidate = [code(e)]; }
  lines.push([...head, restrictions, fraction(execution.input), ...candidate].join('\t'));
}
writeFileSync(out, `${lines.join('\n')}\n`);
console.log(`${lines.length} vectors written to ${out}; ${skipped} corpus case(s) the lowering rejects were skipped`);
