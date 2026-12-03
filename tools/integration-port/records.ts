// PORT1 G5 parity records: runs the frozen TypeScript Integration kernel (the referee) on tools/integration-port/corpus.json
// under the app's limits (DEFAULT_INTEGRATION_LIMITS) and writes, per case, the problem document Rust receives and the
// result record Rust must reproduce. crates/rezanova-integration/tests/records.rs and
// tools/integration-port/wasm-parity.mjs compare them natively and in both WebAssembly builds. From the repository root:
//   node_modules/.bin/vite-node tools/integration-port/records.ts crates/rezanova-integration/tests/vectors/records.tsv [measurements.json]
// One case per line, tab-separated: name; the problem (rezanova-integration/problem); the expected record (the compared
// part of rezanova-integration/result). Every antiderivative record must project back into today's schema-7 document
// byte for byte (projectResultRecord), which proves the record carries everything the app shows. Cases the lowering
// rejects have no problem document and are listed, not written. The optional measurements file (JSON, for the parity
// report; never committed) holds each case's TypeScript time, usage and stop reason.
import { readFileSync, writeFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { normalizeExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization';
import { checkCompactRationalCandidateWithin, produceCompactRationalCandidateWithin } from '../../src/lib/symbolic-engine/integration/core/rational-elementary-evidence';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { constructExecutionInput } from '../../src/lib/calculus/new-integration/execution-input';
import { rationalDecisionResultWithin } from '../../src/lib/calculus/new-integration/result';
import { failureRecord, problemRecord, projectResultRecord, resultRecord, unsupportedRecord, type ResultRecord } from '../../src/lib/calculus/new-integration/rust-records';
import { DEFAULT_INTEGRATION_LIMITS } from '../../src/lib/calculus/new-integration/types';

const [out, measurementsOut] = process.argv.slice(2);
if (!out) throw new Error('usage: records.ts <records.tsv> [measurements.json]');
const corpus = JSON.parse(readFileSync(new URL('./corpus.json', import.meta.url), 'utf8')) as {cases: {name: string; source: string}[]};
const field = (s: string) => { if (/[\t\n]/u.test(s)) throw new Error(`a tab or newline in ${JSON.stringify(s)}`); return s; };

interface Measurement { name: string; outcome: string; stop?: string; ms: number; work: number; allocation: number }
const lines: string[] = [], measurements: Measurement[] = [], skipped: string[] = [];
let roundTrips = 0;
for (const c of corpus.cases) {
  const ctx = new ExecutionContext(DEFAULT_INTEGRATION_LIMITS);
  // One kernel operation per case, as service.ts runs it: lower, then normalize, produce, check and project.
  const run = ctx.operation(() => {
    let lowered;
    try { lowered = lowerExponentialIntegral(ctx, c.source); } catch { return undefined; }
    const problem = problemRecord(ctx, lowered);
    if (problem.nodes.some(n => 'exp' in n)) return {problem, record: unsupportedRecord, ms: 0};
    const started = performance.now();
    try {
      const normalization = normalizeExponentialExpression(ctx, lowered.base, lowered.input, INTEGRATION_BOUNDS);
      const execution = constructExecutionInput(ctx, lowered.base, lowered.native, normalization.classification);
      if (execution.kind !== 'rational') throw new Error(`${c.name}: not rational`);
      const value = produceCompactRationalCandidateWithin(ctx, execution.owner, execution.input);
      const decision = checkCompactRationalCandidateWithin(ctx, execution.owner, execution.input, value);
      const ms = performance.now() - started;
      const proof = {owner: lowered.base, input: lowered.input, normalization, bounds: INTEGRATION_BOUNDS};
      const document = rationalDecisionResultWithin(ctx, execution.owner, execution.input, decision, [], proof);
      return {problem, record: resultRecord(ctx, lowered, normalization, execution.input, decision), document, ms};
    } catch (e) {
      const stop = e instanceof AlgebraError && e.code === 'resource-limit' ? e.reason : undefined;
      return {problem, record: failureRecord(e), ms: performance.now() - started, ...(stop ? {stop} : {})};
    }
  });
  if (!run) { skipped.push(c.name); continue; }
  const {problem, record, ms} = run;
  if ('document' in run) {
    const projected = projectResultRecord(new ExecutionContext(DEFAULT_INTEGRATION_LIMITS), JSON.parse(JSON.stringify(record)) as ResultRecord);
    if (JSON.stringify(projected) !== JSON.stringify(run.document)) throw new Error(`${c.name}: the record does not project back into today's document`);
    roundTrips++;
  }
  lines.push([field(c.name), JSON.stringify(problem), JSON.stringify(record)].join('\t'));
  const usage = ctx.usage;
  measurements.push({name: c.name, outcome: record.outcome === 'error' ? `error:${record.error.code}` : record.outcome,
    ...('stop' in run && run.stop ? {stop: run.stop} : {}), ms, work: usage.work, allocation: usage.allocation});
}
writeFileSync(out, `${lines.join('\n')}\n`);
if (measurementsOut) writeFileSync(measurementsOut, `${JSON.stringify({limits: DEFAULT_INTEGRATION_LIMITS, cases: measurements}, null, 1)}\n`);
const count = (o: string) => measurements.filter(m => m.outcome === o).length;
console.log(`${lines.length} records written to ${out}: ${count('antiderivative')} antiderivatives (${roundTrips} round trips byte-identical), ` +
  `${count('unsupported')} unsupported, ${measurements.length - count('antiderivative') - count('unsupported')} errors ` +
  `(${measurements.filter(m => m.stop).length} TypeScript stops); ${skipped.length} case(s) the lowering rejects: ${skipped.join(', ') || 'none'}`);
