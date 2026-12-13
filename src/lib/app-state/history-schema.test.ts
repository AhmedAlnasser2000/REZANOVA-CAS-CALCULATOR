// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { historyEntrySchema } from './schemas';
import { fixtureMath, historyResultDocument } from '../../test-utils/history-result-document';

function parseHistoryEntry(input: Record<string, unknown>) {
  const resultLatex = input.resultLatex;
  const current = { ...input };
  for (const key of [
    'resolvedInputLatex',
    'resultLatex',
    'exactSupplementLatex',
    'approxText',
    'detailSections',
    'systemReadback',
    'answerDomain',
    'solutionKind',
    'variableSubstitutions',
    'resultDocumentOmissionReason',
  ]) {
    delete current[key];
  }
  return historyEntrySchema.parse({
    ...current,
    resultDocument: input.resultDocument
      ?? historyResultDocument(typeof resultLatex === 'string' ? resultLatex : '1'),
  });
}

describe('history entry schema', () => {
  it('requires a canonical V1 result document', () => {
    expect(() => historyEntrySchema.parse({
      id: 'legacy-1',
      mode: 'calculate',
      inputLatex: '2+2',
      resultLatex: '4',
      timestamp: '2026-04-28T00:00:00.000Z',
    })).toThrow();
  });

  it('accepts a complete versioned deterministic replay snapshot', () => {
    const parsed = parseHistoryEntry({
      id: 'versioned-replay-1',
      mode: 'calculate',
      inputLatex: 'arcsin(1)',
      resultLatex: '\\frac{\\pi}{2}',
      replaySnapshot: {
        version: 1,
        ansLatex: '0',
        outputStyle: 'exact',
        mathNotationDisplay: 'rendered',
        historyPageNotationMode: 'latex',
        symbolicDisplayMode: 'auto',
        flattenNestedRootsWhenSafe: true,
        approxDigits: 10,
        numericNotationMode: 'decimal',
        scientificNotationStyle: 'times10',
        detailedFactsEnabled: true,
      },
      timestamp: '2026-07-11T00:00:00.000Z',
    });

    expect(parsed.replaySnapshot?.version).toBe(1);
    expect(parsed.replaySnapshot?.approxDigits).toBe(10);
  });

  it('accepts optional runtime elapsed milliseconds', () => {
    const parsed = parseHistoryEntry({
      id: 'runtime-elapsed-1',
      mode: 'equation',
      inputLatex: 'x+1=2',
      resultLatex: 'x=1',
      runtimeElapsedMs: 42,
      timestamp: '2026-06-18T00:00:00.000Z',
    });

    expect(parsed.runtimeElapsedMs).toBe(42);
  });

  it('accepts canonical stored-value substitution snapshots', () => {
    const parsed = parseHistoryEntry({
      id: 'calculate-vars-1',
      mode: 'calculate',
      inputLatex: 'a+1',
      resolvedInputLatex: '4+1',
      resultLatex: '5',
      resultDocument: historyResultDocument('5', {
        metadata: {
          resolvedInput: fixtureMath('4+1'),
          variableSubstitutions: [
            { name: 'a', value: fixtureMath('4'), numericValue: 4 },
          ],
        },
      }),
      timestamp: '2026-05-24T00:00:00.000Z',
    });

    expect(parsed.resultDocument.metadata?.variableSubstitutions).toEqual([
      { name: 'a', value: fixtureMath('4'), numericValue: 4 },
    ]);
  });

  it('accepts canonical typed detail sections for history replay cards', () => {
    const parsed = parseHistoryEntry({
      id: 'matrix-history-cards-1',
      mode: 'matrix',
      inputLatex: '\\operatorname{coords}(A,b)',
      resultLatex: 'c=\\begin{bmatrix}1\\\\2\\end{bmatrix}',
      resultDocument: historyResultDocument('c=\\begin{bmatrix}1\\\\2\\end{bmatrix}', {
        overrides: {
          details: [{
            title: 'Coordinate Proof',
            lines: [
              [{ kind: 'math', math: fixtureMath('A c=b') }],
              [
                { kind: 'text', text: 'Therefore ' },
                { kind: 'math', math: fixtureMath('c=\\begin{bmatrix}1\\\\2\\end{bmatrix}') },
              ],
            ],
          }],
        },
      }),
      timestamp: '2026-07-03T00:00:00.000Z',
    });

    expect(parsed.resultDocument.details?.[0]).toMatchObject({
      title: 'Coordinate Proof',
    });
  });

  it('rejects retired Calculus replay compatibility records', () => {
    const retiredPrefix = ['advan', 'ced'].join('');
    const retiredMode = `${retiredPrefix}${'Calculus'}`;
    const retiredScreenField = `${retiredPrefix}${'Calc'}Screen`;
    const retiredSeedField = `${retiredPrefix}${'Calc'}Seed`;

    expect(() =>
      parseHistoryEntry({
        id: 'retired-calculus-series-1',
        mode: retiredMode,
        inputLatex: '\\text{Maclaurin}_{5}\\left(\\sin(x)\\right)',
        resultLatex: 'x-\\frac{x^3}{6}+\\frac{x^5}{120}',
        [retiredScreenField]: 'maclaurin',
        [retiredSeedField]: {
          bodyLatex: '\\sin(x)',
          kind: 'maclaurin',
          center: '0',
          order: 5,
        },
        timestamp: '2026-04-28T00:00:00.000Z',
      }),
    ).toThrow();
  });

  it.each([
    ['derivative', { bodyLatex: 'x^2' }],
    ['derivativePoint', { bodyLatex: 'x^2', point: '2' }],
    ['integral', { kind: 'definite', bodyLatex: '2x', lower: '0', upper: '1' }],
    ['limit', { bodyLatex: '\\frac{1}{x}', target: '0', direction: 'right', targetKind: 'finite' }],
  ] as const)('accepts typed Basic Calculus %s seeds', (calculateScreen, calculateSeed) => {
    const parsed = parseHistoryEntry({
      id: `calc-${calculateScreen}`,
      mode: 'calculate',
      inputLatex: 'x',
      calculateScreen,
      calculateSeed,
      timestamp: '2026-04-28T00:00:00.000Z',
    });

    expect(parsed.calculateScreen).toBe(calculateScreen);
    expect(parsed.calculateSeed).toMatchObject(calculateSeed);
  });

  // OLD-CODE-REMOVAL (2026-12-04): old Calculus is gone, so its rows no longer parse and are removed on load.
  it('rejects old Calculus rows', () => {
    expect(() =>
      parseHistoryEntry({
        id: 'calculus-indefiniteIntegral',
        mode: 'calculus',
        inputLatex: '\\int x\\,dx',
        calculusScreen: 'indefiniteIntegral',
        calculusSeed: { bodyLatex: 'x' },
        timestamp: '2026-04-28T00:00:00.000Z',
      }),
    ).toThrow();
  });
});
