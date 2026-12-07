// One batch of corpus cases for tools/equation-port/harvest.mjs (which kills a case at 60 s): each run prints a start
// line and appends the polynomials it found (corpus-polynomials.ts) to the output file.
import { appendFileSync, readFileSync } from 'node:fs';
import { autoTargets, equationRows, parseRow } from '../../src/lib/new-equation/testing/latex-rows';
import { DEFAULT_EQUATION_LIMITS } from '../../src/lib/new-equation/types';
import { decideEquation } from '../../src/lib/symbolic-engine/equation/core/decide';
import { ExecutionContext } from '../../src/lib/symbolic-engine/equation/core/execution';
import { ExpressionStore } from '../../src/lib/symbolic-engine/equation/core/representation/expression';
import { projectEquationOutcome } from '../../src/lib/symbolic-engine/equation/result';
import { lowerEquation } from '../../src/lib/symbolic-engine/equation/service/input';
import { answerPolynomials, rowPolynomials } from './corpus-polynomials';

type Case = { id: string; latex: string; targets?: string[]; domains?: ('real' | 'complex')[] };
const [casesFile, fromArg, toArg, outFile, firstDomain] = process.argv.slice(2);
const all = (JSON.parse(readFileSync(casesFile, 'utf8')) as { cases: Case[] }).cases;
const from = Number(fromArg), to = Math.min(Number(toArg), all.length);
for (let i = from; i < to; i++) {
  for (const domain of ['real', 'complex'] as const) {
    if (i === from && firstDomain === 'complex' && domain === 'real') continue;
    if (all[i].domains && !all[i].domains?.includes(domain)) continue;
    process.stdout.write(`${JSON.stringify({ i, domain, event: 'start' })}\n`);
    const found = new Set<string>();
    try {
      const row = parseRow(all[i].latex);
      if (row.kind !== 'error') {
        const ctx = new ExecutionContext({ ...DEFAULT_EQUATION_LIMITS });
        const store = new ExpressionStore(ctx);
        const targets = all[i].targets ?? autoTargets([row]);
        const { problem } = lowerEquation(store, { ...equationRows([all[i].latex]), targets, domain, limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 });
        rowPolynomials(problem, found);
        const outcome = decideEquation(problem);
        if (outcome.kind === 'solved' || outcome.kind === 'empty') answerPolynomials(store, projectEquationOutcome(problem, outcome).canonicalResult, found);
      }
    } catch { /* a refused or failed run contributes what it found */ }
    appendFileSync(outFile, `${JSON.stringify({ i, id: all[i].id, domain, polynomials: [...found] })}\n`);
  }
}
process.stdout.write(`${JSON.stringify({ event: 'done' })}\n`);
