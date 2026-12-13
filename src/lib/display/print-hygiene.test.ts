// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { CanonicalRuntimeOutcome, TableResponse } from '../../types/calculator';
import {
  canonicalDocumentFixture,
  fixtureMath,
  mathValue,
  sendAction,
} from '../../test-utils/canonical-result-current-fixture';
import baseline from '../__golden__/print-hygiene-baseline.json';
import { buildPrintHygieneBaseline } from '../__golden__/print-hygiene-baseline';
import { parsePrintHygieneUpdateArgs } from '../__golden__/print-hygiene-update-policy';
import {
  collectCanonicalRuntimeMathFragments,
  collectTableResponseMathFragments,
  findMalformedMathFragments,
  normalizePrintHygieneValue,
} from './print-hygiene';

describe('print hygiene fragment collection', () => {
  it('collects stable typed paths across every mathematical surface of a current document', () => {
    const f = fixtureMath;
    const outcome: CanonicalRuntimeOutcome = {
      kind: 'success',
      actions: [sendAction('equation', f('x=1'))],
      canonicalResult: canonicalDocumentFixture({
        outcomeKind: 'success',
        title: 'Coverage',
        primary: { kind: 'math', value: mathValue('(x+1)', ['Add', 'x', 1]) },
        answerRows: { rows: [{ math: f('x=1') }] },
        branchReadback: { target: f('x'), relation: '=', branches: [f('1'), f('-1')] },
        systemReadback: { variables: [f('x'), f('y')], rows: [{ values: [f('1'), f('2')] }] },
        periodicFamily: {
          carrier: f('\\sin(x)'),
          parameter: f('n'),
          parameterConstraints: [f('n\\in\\mathbb{Z}')],
          branches: [f('x=2\\pi n')],
          representatives: [{ label: 'principal', exact: f('0') }],
          suggestedIntervals: [{ label: 'cycle', start: f('0'), end: f('2\\pi') }],
          piecewiseBranches: [{ condition: f('n>0'), result: f('2\\pi n') }],
          principalRange: f('[-\\pi,\\pi]'),
          reducedCarrier: f('\\sin(x)=0'),
        },
        supplements: [{ role: 'general', presentationLatex: 'x\\ne0', math: f('x\\ne0') }],
        details: [
          { title: 'Math', lines: [[{ kind: 'math', math: f('x^2') }]] },
          { title: 'Mixed', lines: [[{ kind: 'text', text: 'Root: ' }, { kind: 'math', math: f('x=1') }]] },
          { title: 'Prose', lines: [[{ kind: 'text', text: 'NaN is a token name in this explanation.' }]] },
        ],
        summaries: {
          solve: [[{ kind: 'text', text: 'Reduced carrier: ' }, { kind: 'math', math: f('x^2=1') }]],
          transform: { math: f('x\\mapsto x+1') },
        },
        warnings: [],
        metadata: {
          resolvedInput: f('x^2=1'),
          variableSubstitutions: [{ name: 'a', value: f('\\frac{1}{2}'), numericValue: 0.5 }],
        },
      }),
    };

    const fragments = collectCanonicalRuntimeMathFragments(outcome);
    expect(fragments).toContainEqual({
      path: 'canonicalResult.primaryMath.canonicalLatex',
      kind: 'primary-answer',
      value: '(x+1)',
    });
    expect(fragments).toContainEqual({
      path: 'canonicalResult.details[1].lines[0][1].math.canonicalLatex',
      kind: 'detail-math-part',
      value: 'x=1',
    });
    expect(fragments).toContainEqual({
      path: 'canonicalResult.summaries.solve[0][1].math.canonicalLatex',
      kind: 'solve-summary-math-part',
      value: 'x^2=1',
    });
    expect(fragments.map((fragment) => fragment.value)).not.toContain('NaN is a token name in this explanation.');
    expect(new Set(fragments.map((fragment) => fragment.kind)).size).toBe(24);
  });

  it('collects prompt carry math without treating its prose as math', () => {
    const outcome: CanonicalRuntimeOutcome = {
      kind: 'prompt',
      title: 'Route',
      message: 'Internal error is prose here.',
      targetMode: 'equation',
      carryLatex: 'x=1',
      warnings: [],
    };
    expect(collectCanonicalRuntimeMathFragments(outcome)).toEqual([
      { path: 'carryLatex', kind: 'prompt-carry', value: 'x=1' },
    ]);
  });

  it('finds bounded malformed markers without matching longer identifiers', () => {
    const fragments = [
      { path: 'a', kind: 'primary-answer' as const, value: 'NaN+undefined' },
      { path: 'b', kind: 'primary-answer' as const, value: '[object Object]' },
      { path: 'c', kind: 'primary-answer' as const, value: 'solver_internal-error' },
      { path: 'c2', kind: 'primary-answer' as const, value: 'InternalError' },
      { path: 'd', kind: 'primary-answer' as const, value: 'undefinedVariable+isNaNValue' },
    ];
    expect(findMalformedMathFragments(fragments).map((item) => item.marker)).toEqual([
      'nan',
      'undefined',
      'object-object',
      'internal-error',
      'internal-error',
    ]);
  });

  it('allows literal undefined Table cells while checking other Table corruption', () => {
    const response: TableResponse = {
      headers: ['x', 'f(x)'],
      rows: [
        { x: '-1', primary: 'undefined' },
        { x: '0', primary: '[object Object]' },
      ],
      warnings: [],
    };
    const fragments = collectTableResponseMathFragments(response);
    expect(findMalformedMathFragments(fragments)).toEqual([
      expect.objectContaining({ path: 'tableResponse.rows[1].primary', marker: 'object-object' }),
    ]);
  });

  it('normalizes whitespace without stripping pedagogical parentheses', () => {
    expect(normalizePrintHygieneValue('  (x + 1)\n  = 2  ')).toBe('(x + 1) = 2');
  });
});

describe('print hygiene baseline', () => {
  it('matches all 15 golden executions and keeps two successful cases per workspace', async () => {
    const generated = await buildPrintHygieneBaseline(baseline.acceptedReason);
    expect(generated).toEqual(baseline);
    // G1 STRIP1 (2026-12-04) removed seven workspaces and their 38 golden cases (55 to 17); OLD-CODE-REMOVAL
    // (2026-12-04) removed old Calculus and its two (17 to 15).
    expect(generated.caseCount).toBe(15);
    const establishedWorkspaceCounts = Object.entries(generated.successfulWorkspaceCounts)
      .filter(([workspace]) => workspace !== 'graphing')
      .map(([, count]) => count);
    expect(establishedWorkspaceCounts.every((count) => count >= 2)).toBe(true);
    expect(generated.successfulWorkspaceCounts.graphing).toBe(1);
  });

  it('requires explicit acceptance and a durable reason for updates', () => {
    expect(() => parsePrintHygieneUpdateArgs([])).toThrow('--accept');
    expect(() => parsePrintHygieneUpdateArgs(['--accept'])).toThrow('non-empty --reason');
    expect(() => parsePrintHygieneUpdateArgs(['-u', '--accept', '--reason', 'no'])).toThrow('not supported');
    expect(parsePrintHygieneUpdateArgs(['--accept', '--reason', 'Initial curated baseline'])).toEqual({
      accepted: true,
      reason: 'Initial curated baseline',
    });
  });
});
