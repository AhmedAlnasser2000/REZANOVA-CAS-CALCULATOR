// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// PORT1/PORT2 G5 parity records, shared by records.ts (corpus.json) and records-exp.ts (corpus-exponential.json): runs
// the frozen TypeScript Integration kernel (the referee) per case under the app's limits (TYPESCRIPT_INTEGRATION_LIMITS),
// in New Integration's own order (lower, normalize, produce, check, project), and writes the problem document Rust
// receives and the result record Rust must reproduce. crates/rezanova-integration/tests/records.rs and
// tools/integration-port/wasm-parity.mjs compare them natively and in both WebAssembly builds.
// One case per line, tab-separated: name; the problem (rezanova-integration/problem); the expected record (the compared
// part of rezanova-integration/result). Every answer and non-elementary record must project back into today's schema-7
// document byte for byte (projectResultRecord), which proves the record carries everything the app shows. Cases the
// lowering rejects have no problem document and are listed, not written. The optional measurements file (JSON, for the
// parity report; never committed) holds each case's TypeScript time, usage and stop reason.
import { readFileSync, writeFileSync } from 'node:fs';
import { AlgebraError, ExecutionContext } from '../../src/lib/symbolic-engine/integration/core/execution';
import { normalizeExponentialExpression } from '../../src/lib/symbolic-engine/integration/core/exponential-normalization';
import { checkCompactRationalCandidateWithin, produceCompactRationalCandidateWithin } from '../../src/lib/symbolic-engine/integration/core/rational-elementary-evidence';
import { checkCompactExponentialCandidateWithin, produceCompactExponentialCandidateWithin } from '../../src/lib/symbolic-engine/integration/core/first-level-elementary-evidence';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from '../../src/lib/calculus/new-integration/exponential-lowering';
import { constructExecutionInput } from '../../src/lib/calculus/new-integration/execution-input';
import { UnsupportedIntegral } from '../../src/lib/calculus/new-integration/lowering';
import { rationalDecisionResultWithin } from '../../src/lib/calculus/new-integration/result';
import { exponentialDecisionResultWithin } from '../../src/lib/calculus/new-integration/exponential-result';
import { exponentialResultRecord, failureRecord, problemRecord, projectResultRecord, resultRecord, unsupportedRecord, type ResultRecord } from '../../src/lib/calculus/new-integration/rust-records';
import { TYPESCRIPT_INTEGRATION_LIMITS } from '../../src/lib/calculus/new-integration/types';

const field = (s: string) => { if (/[\t\n]/u.test(s)) throw new Error(`a tab or newline in ${JSON.stringify(s)}`); return s; };
interface Measurement { name: string; outcome: string; stop?: string; ms: number; work: number; allocation: number }

/** One corpus case through the referee: undefined when the lowering rejects it. */
function refereeCase(source: string) {
  const ctx = new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS);
  // One kernel operation per case, as service.ts runs it.
  const run = ctx.operation(() => {
    let lowered;
    try { lowered = lowerExponentialIntegral(ctx, source); } catch { return undefined; }
    const problem = problemRecord(ctx, lowered);
    const started = performance.now();
    try {
      const normalization = normalizeExponentialExpression(ctx, lowered.base, lowered.input, INTEGRATION_BOUNDS);
      const execution = constructExecutionInput(ctx, lowered.base, lowered.native, normalization.classification);
      const proof = {owner: lowered.base, input: lowered.input, normalization, bounds: INTEGRATION_BOUNDS};
      if (execution.kind === 'rational') {
        const value = produceCompactRationalCandidateWithin(ctx, execution.owner, execution.input);
        const decision = checkCompactRationalCandidateWithin(ctx, execution.owner, execution.input, value);
        const ms = performance.now() - started;
        const document = rationalDecisionResultWithin(ctx, execution.owner, execution.input, decision, [], proof);
        return {problem, record: resultRecord(ctx, lowered, normalization, execution.input, decision), document, ms};
      }
      const value = produceCompactExponentialCandidateWithin(ctx, execution.owner, execution.input, INTEGRATION_BOUNDS);
      const decision = checkCompactExponentialCandidateWithin(ctx, execution.owner, execution.input, value, INTEGRATION_BOUNDS);
      const ms = performance.now() - started;
      const document = exponentialDecisionResultWithin(ctx, execution.owner, execution.input, decision, INTEGRATION_BOUNDS, proof);
      const record = exponentialResultRecord(ctx, lowered, normalization, execution.owner, execution.input, decision);
      return {problem, record, document, ms};
    } catch (e) {
      if (e instanceof UnsupportedIntegral) return {problem, record: unsupportedRecord, ms: performance.now() - started};
      const stop = e instanceof AlgebraError && e.code === 'resource-limit' ? e.reason : undefined;
      return {problem, record: failureRecord(e), ms: performance.now() - started, ...(stop ? {stop} : {})};
    }
  });
  return run === undefined ? undefined : {...run, usage: ctx.usage};
}

/** Writes the records of `corpus` (a JSON file beside this one) to `out`, and optionally the measurements. */
export function writeRecords(corpus: string, out: string, measurementsOut?: string): void {
  const cases = (JSON.parse(readFileSync(new URL(corpus, import.meta.url), 'utf8')) as {cases: {name: string; source: string}[]}).cases;
  const lines: string[] = [], measurements: Measurement[] = [], skipped: string[] = [];
  let roundTrips = 0;
  for (const c of cases) {
    const run = refereeCase(c.source);
    if (!run) { skipped.push(c.name); continue; }
    const {problem, record, ms, usage} = run;
    if ('document' in run) {
      const projected = projectResultRecord(new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS), JSON.parse(JSON.stringify(record)) as ResultRecord);
      if (JSON.stringify(projected) !== JSON.stringify(run.document)) throw new Error(`${c.name}: the record does not project back into today's document`);
      roundTrips++;
    }
    lines.push([field(c.name), JSON.stringify(problem), JSON.stringify(record)].join('\t'));
    measurements.push({name: c.name, outcome: record.outcome === 'error' ? `error:${record.error.code}` : record.outcome,
      ...('stop' in run && run.stop ? {stop: run.stop} : {}), ms, work: usage.work, allocation: usage.allocation});
  }
  writeFileSync(out, `${lines.join('\n')}\n`);
  if (measurementsOut) writeFileSync(measurementsOut, `${JSON.stringify({limits: TYPESCRIPT_INTEGRATION_LIMITS, cases: measurements}, null, 1)}\n`);
  const count = (o: string) => measurements.filter(m => m.outcome === o).length;
  const answers = count('antiderivative') + count('exponential-antiderivative');
  console.log(`${lines.length} records written to ${out}: ${answers} antiderivatives (${count('exponential-antiderivative')} exponential), ` +
    `${count('non-elementary')} non-elementary (${roundTrips} round trips byte-identical), ${count('unsupported')} unsupported, ` +
    `${measurements.length - answers - count('non-elementary') - count('unsupported')} errors (${measurements.filter(m => m.stop).length} TypeScript stops); ` +
    `${skipped.length} case(s) the lowering rejects: ${skipped.join(', ') || 'none'}`);
}
