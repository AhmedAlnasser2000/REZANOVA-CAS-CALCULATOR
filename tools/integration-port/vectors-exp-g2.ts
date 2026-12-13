// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT2 G2 differential vectors: runs the frozen TypeScript Integration kernel's exponential decision on
// tools/integration-port/corpus-exponential.json and writes its stages as canonical text (text.ts), which
// crates/rezanova-integration/tests/vectors_exp_g2.rs reproduces in Rust byte for byte. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/vectors-exp-g2.ts crates/rezanova-integration/tests/vectors/exp-g2.tsv
// One line per corpus case whose integrand is one exponential family, tab-separated: the lowered head (lowered-text.ts),
// then
// - G2a: Hermite reduction in t: `P:` the special power of t, `G:` the field part, `L:` the Laurent part, `R:` the
//   residual; then, when the residual is nonzero, `M:` the monic residue resultant (a polynomial in z over Q(x)), `N:` the
//   first coefficient with a nonzero derivative (a nonconstant residue) or `-`, `Q:` the constant residues' square-free
//   decomposition over Q or `-`, and `T:` the log terms (`modulus#weight#argument#norm`, `;`-separated) or `-`; or
//   `residue:none` for a zero residual;
// - G2b: the candidate: `K:` its kind (`elementary`, or `non-elementary:` and the obstruction); unless a residue is
//   nonconstant, `V:` the Laurent remainder (Laurent part + residual − the residue logs' derivative), `S:` its
//   rational part, `C:` its terms (`power#coefficient#argument`) and `Y:` the Risch equations solved in component order
//   (`group:exponent:denominator bound:degree bound:solution or none`), else `remainder:none`; when elementary, `F:`
//   the field part and `X:` every log term (as `T:`), else `primitive:none`; and `Z:` the conditions
//   (`category@path=value`).
import { readFileSync, writeFileSync } from 'node:fs';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { normalizeExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization';
import type { ExponentialLogTerm } from '../../src/lib/symbolic-engine/integration/core/exponential-rational-primitive';
import { produceExponentialRationalCandidateWithin, residueLogTerms } from '../../src/lib/symbolic-engine/integration/core/exponential-rational-decision';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { constructExecutionInput } from '../../src/lib/calculus/new-integration/execution-input';
import { loweredHead } from './lowered-text';
import { pfz, pqe, pqx, px, qxe, qxte, sfq } from './text';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors-exp-g2.ts <exp-g2.tsv>');
const corpus = JSON.parse(readFileSync(new URL('./corpus-exponential.json', import.meta.url), 'utf8')) as {cases: {name: string; source: string}[]};
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };

const logs = (terms: readonly ExponentialLogTerm[]) =>
  terms.map(t => [px(t.modulus), px(t.weight), pfz(t.argument), qxte(t.norm)].join('#')).join(';') || '-';

const lines: string[] = [];
let other = 0;
for (const c of corpus.cases) {
  const ctx = new ExecutionContext(limits);
  const line = ctx.operation(() => {
    let lowered;
    try { lowered = lowerExponentialIntegral(ctx, c.source); } catch { return undefined; }
    let normalization;
    try { normalization = normalizeExponentialExpression(ctx, lowered.base, lowered.input, INTEGRATION_BOUNDS); } catch { return undefined; }
    if (normalization.classification.kind !== 'exponential') return undefined;
    const execution = constructExecutionInput(ctx, lowered.base, lowered.native, normalization.classification);
    if (execution.kind !== 'exponential') throw new Error(`${c.name}: not exponential`);
    const {head} = loweredHead(ctx, c.name, lowered);
    const candidate = produceExponentialRationalCandidateWithin(ctx, execution.owner, execution.input, INTEGRATION_BOUNDS);
    const {hermite, residue} = candidate;
    const fields = [`P:${hermite.power}`, `G:${qxte(hermite.fieldPart)}`, `L:${qxte(hermite.laurent)}`, `R:${qxte(hermite.residual)}`];
    if (residue === null) fields.push('residue:none');
    else {
      fields.push(`M:${pqx(residue.monic)}`, `N:${residue.nonconstant ?? '-'}`, `Q:${residue.decomposition ? sfq(residue.decomposition) : '-'}`,
        `T:${logs(residueLogTerms(ctx, residue))}`);
    }
    fields.push(`K:${candidate.kind === 'elementary' ? 'elementary' : `non-elementary:${candidate.obstruction}`}`);
    const r = candidate.remainder;
    if (r === null) fields.push('remainder:none');
    else {
      const sum = r.sum, terms = r.request.terms.map((t, i) => `${r.powers[i]}#${qxe(t.coefficient)}#${qxe(t.argument)}`);
      const solved = sum.solved.map(s => {
        const component = sum.components[s.component], solution = s.rde.solution;
        return [component.group, component.exponent, pqe(s.rde.denominator.denominator), s.rde.degree.bound,
          solution ? qxe(solution.particular) : 'none'].join(':');
      });
      fields.push(`V:${qxte(r.remainder)}`, `S:${qxe(r.request.rationalPart)}`, `C:${terms.join(';') || '-'}`, `Y:${solved.join(';') || '-'}`);
    }
    if (candidate.primitive === null) fields.push('primitive:none');
    else fields.push(`F:${qxte(candidate.primitive.fieldPart)}`, `X:${logs(candidate.primitive.terms)}`);
    fields.push(`Z:${candidate.conditions.map(z => `${z.category}@${z.path}=${qxte(z.value)}`).join(';') || '-'}`);
    return [...head, ...fields].join('\t');
  });
  if (line === undefined) other++; else lines.push(line);
}
writeFileSync(out, `${lines.join('\n')}\n`);
console.log(`${lines.length} vectors written to ${out}; ${other} corpus case(s) are not one exponential family`);
