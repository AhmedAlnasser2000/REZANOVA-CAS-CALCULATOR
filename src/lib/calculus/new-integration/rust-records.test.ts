import { describe, expect, it } from 'vitest';
import { ExecutionContext } from '../../symbolic-engine/integration/core/execution';
import { normalizeExponentialExpression } from '../../symbolic-engine/integration/core/exponential-normalization';
import { checkCompactRationalCandidateWithin, produceCompactRationalCandidateWithin } from '../../symbolic-engine/integration/core/rational-elementary-evidence';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from './exponential-lowering';
import { constructExecutionInput } from './execution-input';
import { rationalDecisionResultWithin } from './result';
import { problemRecord, projectResultRecord, resultRecord, type ResultRecord } from './rust-records';
import { DEFAULT_INTEGRATION_LIMITS } from './types';

/** Today's rational pipeline (as service.ts runs it): the schema-7 document and the record. */
function referee(source: string) {
  const ctx = new ExecutionContext(DEFAULT_INTEGRATION_LIMITS);
  return ctx.operation(() => {
    const lowered = lowerExponentialIntegral(ctx, source);
    const normalization = normalizeExponentialExpression(ctx, lowered.base, lowered.input, INTEGRATION_BOUNDS);
    const execution = constructExecutionInput(ctx, lowered.base, lowered.native, normalization.classification);
    if (execution.kind !== 'rational') throw new Error('not rational');
    const value = produceCompactRationalCandidateWithin(ctx, execution.owner, execution.input);
    const decision = checkCompactRationalCandidateWithin(ctx, execution.owner, execution.input, value);
    const proof = {owner: lowered.base, input: lowered.input, normalization, bounds: INTEGRATION_BOUNDS};
    const document = rationalDecisionResultWithin(ctx, execution.owner, execution.input, decision, [], proof);
    return {problem: problemRecord(ctx, lowered), record: resultRecord(ctx, lowered, normalization, execution.input, decision), document};
  });
}

describe('PORT1 G5 records', () => {
  it('round-trips today\'s schema-7 documents byte for byte', () => {
    for (const source of [
      '\\int \\frac{1}{x^2+1}\\,dx', '\\int \\frac{x}{x(x^2+1)}\\,dx', '\\int \\frac{1}{x^5-x-1}\\,dx', '\\int x^2\\,dx',
      '\\int \\frac{1}{x^4+1}\\,dx', '\\int \\frac{t^3+1}{t^2-4}\\,dt', '\\int \\frac{1}{(x-1)^3}\\,dx',
    ]) {
      const {record, document} = referee(source);
      const text = JSON.stringify(record);
      const projected = projectResultRecord(new ExecutionContext(DEFAULT_INTEGRATION_LIMITS), JSON.parse(text) as ResultRecord);
      expect(JSON.stringify(projected), source).toBe(JSON.stringify(document));
    }
  });
  it('writes the problem in the kernel\'s visiting order', () => {
    const {problem, record} = referee('\\int \\frac{x}{x(x^2+1)}\\,dx');
    expect(problem).toMatchObject({contract: 'rezanova-integration/problem', version: 1, variable: 'x'});
    expect(problem.nodes[problem.root]).toHaveProperty('div');
    expect(JSON.stringify(record)).toMatch(/^\{"contract":"rezanova-integration\/result","version":1,"outcome":"antiderivative","answer":\{"variable":"x"/u);
  });
  it('refuses records that are not version 1 antiderivatives', () => {
    const ctx = new ExecutionContext(DEFAULT_INTEGRATION_LIMITS);
    expect(() => projectResultRecord(ctx, {contract: 'rezanova-integration/result', version: 1, outcome: 'unsupported'})).toThrow('invalid-input');
    const {record} = referee('\\int x\\,dx');
    expect(() => projectResultRecord(ctx, {...record, version: 2} as unknown as ResultRecord)).toThrow('invalid-input');
  });
});
