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
//   `residue:none` for a zero residual.
import { readFileSync, writeFileSync } from 'node:fs';
import { ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { normalizeExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization';
import { ExponentialRationalDomain } from '../../src/lib/symbolic-engine/integration/core/exponential-rational-domain';
import { differentialHermite } from '../../src/lib/symbolic-engine/integration/core/exponential-rational-hermite';
import { exponentialResidues } from '../../src/lib/symbolic-engine/integration/core/exponential-rational-residue';
import { residueLogTerms } from '../../src/lib/symbolic-engine/integration/core/exponential-rational-decision';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { constructExecutionInput } from '../../src/lib/calculus/new-integration/execution-input';
import { loweredHead } from './lowered-text';
import { pfz, pqx, px, qxte, sfq } from './text';

const out = process.argv[2];
if (!out) throw new Error('usage: vectors-exp-g2.ts <exp-g2.tsv>');
const corpus = JSON.parse(readFileSync(new URL('./corpus-exponential.json', import.meta.url), 'utf8')) as {cases: {name: string; source: string}[]};
const limits = { work: 1e15, integerBits: 65536, degree: 1e6, allocation: 1e15 };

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
    const d = new ExponentialRationalDomain(ctx, execution.owner, INTEGRATION_BOUNDS);
    const hermite = differentialHermite(ctx, d, execution.input);
    const fields = [`P:${hermite.power}`, `G:${qxte(hermite.fieldPart)}`, `L:${qxte(hermite.laurent)}`, `R:${qxte(hermite.residual)}`];
    if (execution.owner.isZero(ctx, hermite.residual)) fields.push('residue:none');
    else {
      const residue = exponentialResidues(ctx, d, hermite.residual);
      const terms = residueLogTerms(ctx, residue).map(t => [px(t.modulus), px(t.weight), pfz(t.argument), qxte(t.norm)].join('#'));
      fields.push(`M:${pqx(residue.monic)}`, `N:${residue.nonconstant ?? '-'}`, `Q:${residue.decomposition ? sfq(residue.decomposition) : '-'}`,
        `T:${terms.join(';') || '-'}`);
    }
    return [...head, ...fields].join('\t');
  });
  if (line === undefined) other++; else lines.push(line);
}
writeFileSync(out, `${lines.join('\n')}\n`);
console.log(`${lines.length} vectors written to ${out}; ${other} corpus case(s) are not one exponential family`);
