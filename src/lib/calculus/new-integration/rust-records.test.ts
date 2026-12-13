// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { ExecutionContext } from '../../symbolic-engine/integration/core/execution';
import { normalizeExponentialExpression } from '../../symbolic-engine/integration/core/exponential-normalization';
import { checkCompactRationalCandidateWithin, produceCompactRationalCandidateWithin } from '../../symbolic-engine/integration/core/rational-elementary-evidence';
import { checkCompactExponentialCandidateWithin, produceCompactExponentialCandidateWithin } from '../../symbolic-engine/integration/core/first-level-elementary-evidence';
import { exponentialDecisionResultWithin } from './exponential-result';
import { lowerExponentialIntegral, INTEGRATION_BOUNDS } from './exponential-lowering';
import { constructExecutionInput } from './execution-input';
import { rationalDecisionResultWithin } from './result';
import { exponentialResultRecord, problemRecord, projectResultRecord, resultRecord, type ResultRecord } from './rust-records';
import { TYPESCRIPT_INTEGRATION_LIMITS } from './types';

/** Today's pipeline (as service.ts runs it), rational or exponential: the schema-7 document and the record. */
function referee(source: string) {
  const ctx = new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS);
  return ctx.operation(() => {
    const lowered = lowerExponentialIntegral(ctx, source);
    const normalization = normalizeExponentialExpression(ctx, lowered.base, lowered.input, INTEGRATION_BOUNDS);
    const execution = constructExecutionInput(ctx, lowered.base, lowered.native, normalization.classification);
    const proof = {owner: lowered.base, input: lowered.input, normalization, bounds: INTEGRATION_BOUNDS};
    if (execution.kind === 'exponential') {
      const value = produceCompactExponentialCandidateWithin(ctx, execution.owner, execution.input, INTEGRATION_BOUNDS);
      const decision = checkCompactExponentialCandidateWithin(ctx, execution.owner, execution.input, value, INTEGRATION_BOUNDS);
      const document = exponentialDecisionResultWithin(ctx, execution.owner, execution.input, decision, INTEGRATION_BOUNDS, proof);
      return {problem: problemRecord(ctx, lowered),
        record: exponentialResultRecord(ctx, lowered, normalization, execution.owner, execution.input, decision), document};
    }
    const value = produceCompactRationalCandidateWithin(ctx, execution.owner, execution.input);
    const decision = checkCompactRationalCandidateWithin(ctx, execution.owner, execution.input, value);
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
      const projected = projectResultRecord(new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS), JSON.parse(text) as ResultRecord);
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
    const ctx = new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS);
    expect(() => projectResultRecord(ctx, {contract: 'rezanova-integration/result', version: 1, outcome: 'unsupported'})).toThrow('invalid-input');
    const {record} = referee('\\int x\\,dx');
    expect(() => projectResultRecord(ctx, {...record, version: 2} as unknown as ResultRecord)).toThrow('invalid-input');
  });
});

describe('PORT2 G5 records', () => {
  it('round-trips today\'s exponential schema-7 documents byte for byte', () => {
    for (const [source, outcome] of [
      ['\\int \\frac{e^x}{e^{2x}+1}\\,dx', 'exponential-antiderivative'], ['\\int x e^x\\,dx', 'exponential-antiderivative'],
      ['\\int e^{x^2}\\,dx', 'non-elementary'], ['\\int \\frac{x}{e^x+1}\\,dx', 'non-elementary'],
      ['\\int \\frac{e^{x}}{e^{x}}\\cdot\\frac{1}{x}\\,dx', 'antiderivative'],
    ]) {
      const {record, document} = referee(source);
      expect(record.outcome, source).toBe(outcome);
      const projected = projectResultRecord(new ExecutionContext(TYPESCRIPT_INTEGRATION_LIMITS), JSON.parse(JSON.stringify(record)) as ResultRecord);
      expect(JSON.stringify(projected), source).toBe(JSON.stringify(document));
    }
  });
});

