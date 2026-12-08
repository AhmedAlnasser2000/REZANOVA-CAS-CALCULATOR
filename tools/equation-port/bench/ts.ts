// W0C-1 benchmark, TypeScript side (tools/equation-port/bench/run.mjs runs it): each selected vector of a parity file
// through the frozen TypeScript engine, best of 3 timed passes after a warm-up pass. Writes `name<TAB>ms` lines.
//   vite-node tools/equation-port/bench/ts.ts <vectors.tsv> <op> <out.tsv>
import { readFileSync, writeFileSync } from 'node:fs';
import type { EquationRequest } from '../../../src/lib/new-equation/types';
import { executeEquation } from '../../../src/lib/symbolic-engine/equation/service/service';
import { decide, type Domain } from '../decisions';
import { polynomialVector, type Op } from '../pipeline';

const [file, op, out] = process.argv.slice(2);
type Runner = (input: Record<string, unknown>) => unknown;
const RUNNERS: Record<string, Runner> = {
  poly: input => polynomialVector((input.p as string[]).map(BigInt), input.ops as Op[]),
  decide: input => decide({ name: '', rows: input.rows as unknown[], targets: input.targets as string[], domain: input.domain as Domain }),
  // With a preview listener, as the worker runs it (the preview is laid out before verification).
  respond: input => executeEquation(input.request as EquationRequest, () => {}),
};
const run = RUNNERS[op];
if (!run) throw new Error(`no TypeScript runner for ${op}`);
const cases = readFileSync(file, 'utf8').split('\n').filter(l => l.split('\t')[1] === op).map(l => {
  const [name, , input] = l.split('\t');
  return { name, input: JSON.parse(input) as Record<string, unknown> };
});
const best = new Map<string, number>();
for (let pass = 0; pass < 4; pass++) {
  for (const c of cases) {
    const t0 = performance.now();
    run(c.input);
    const t = performance.now() - t0;
    if (pass > 0) best.set(c.name, Math.min(best.get(c.name) ?? Infinity, t));
  }
}
writeFileSync(out, [...best].map(([n, t]) => `${n}\t${t.toFixed(4)}`).join('\n') + '\n');
