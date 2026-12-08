// W0C-1 PORT2a: the polynomial decision's outcome vectors (docs/architecture/equation/w0c1-port-spec.md §11). The
// frozen TypeScript engine (the referee) decides and verifies every corpus run that reaches decidePolynomialProblem;
// Rust must reproduce each written outcome byte for byte (crates/rezanova-equation/tests/vectors.rs natively,
// tools/equation-port/wasm-parity.mjs in WebAssembly).
//   vite-node tools/equation-port/outcomes.ts
// Writes crates/rezanova-equation/tests/vectors/polynomial.tsv, one vector per line: name (`case/domain`), `decide`,
// input JSON ({ rows, targets, domain, v8 }) and expected JSON ({ outcome, verified }), tab-separated. `v8` holds V8's
// own Math.sin, cos and log2 values used by the run's guesses (complex root isolation), as in PORT1's vectors.
import { writeFileSync } from 'node:fs';
import { decide, polynomialRuns } from './decisions';
import { recordingFloats } from './pipeline';

const lines: string[] = [];
const kinds = new Map<string, number>();
for (const run of polynomialRuns()) {
  const { value, v8 } = recordingFloats(() => decide(run));
  if (value.verified !== 'ok') throw new Error(`${run.name}: the referee's own outcome does not verify (${value.verified})`);
  const kind = (value.outcome as { kind: string; set?: { kind: string } }).set?.kind ?? (value.outcome as { kind: string }).kind;
  kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
  const text = [run.name, 'decide', JSON.stringify({ rows: run.rows, targets: run.targets, domain: run.domain, v8 }), JSON.stringify(value)];
  for (const t of text) if (/[\t\n]/u.test(t)) throw new Error(`a tab or newline in ${run.name}`);
  lines.push(text.join('\t'));
}
writeFileSync('crates/rezanova-equation/tests/vectors/polynomial.tsv', `${lines.join('\n')}\n`);
console.log(`outcomes: ${lines.length} runs (${[...kinds].sort().map(([k, n]) => `${n} ${k}`).join(', ')})`);
