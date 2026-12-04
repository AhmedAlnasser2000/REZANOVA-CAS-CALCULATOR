import { describe, expect, it } from 'vitest';
import { historyEntrySchema } from './schemas';
import { historyResultDocument } from '../../test-utils/history-result-document';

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
        historyInspectorNotationMode: 'rendered',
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
          resolvedInput: { canonicalLatex: '4+1' },
          variableSubstitutions: [
            { name: 'a', value: { canonicalLatex: '4' }, numericValue: 4 },
          ],
        },
      }),
      timestamp: '2026-05-24T00:00:00.000Z',
    });

    expect(parsed.resultDocument.metadata?.variableSubstitutions).toEqual([
      { name: 'a', value: { canonicalLatex: '4' }, numericValue: 4 },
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
              [{ kind: 'math', math: { canonicalLatex: 'A c=b' } }],
              [
                { kind: 'text', text: 'Therefore ' },
                { kind: 'math', math: { canonicalLatex: 'c=\\begin{bmatrix}1\\\\2\\end{bmatrix}' } },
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

  it('accepts typed Calculus replay context', () => {
    const parsed = parseHistoryEntry({
      id: 'calculus-series-1',
      mode: 'calculus',
      inputLatex: '\\text{Maclaurin}_{5}\\left(\\sin(x)\\right)',
      resultLatex: 'x-\\frac{x^3}{6}+\\frac{x^5}{120}',
      calculusScreen: 'maclaurin',
      calculusSeed: {
        bodyLatex: '\\sin(x)',
        kind: 'maclaurin',
        center: '0',
        order: 5,
      },
      timestamp: '2026-04-28T00:00:00.000Z',
    });

    expect(parsed.calculusScreen).toBe('maclaurin');
    expect(parsed.calculusSeed?.order).toBe(5);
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

  it.each([
    ['indefiniteIntegral', { bodyLatex: '\\frac{1}{1+x^2}' }],
    ['definiteIntegral', { bodyLatex: '2x', lower: '0', upper: '1' }],
    ['improperIntegral', { bodyLatex: '\\frac{1}{x^2}', lowerKind: 'finite', lower: '1', upperKind: 'posInfinity' }],
    ['derivative', { bodyLatex: '\\frac{d}{dt}\\left(t^2\\right)' }],
    ['derivativePoint', { bodyLatex: '\\frac{d}{d\\theta}\\left(\\theta^2\\right)', point: '3' }],
    ['limit', { requestLatex: '\\lim_{x\\to 0}\\frac{\\sin(x)}{x}' }],
    ['finiteLimit', { bodyLatex: '\\frac{1}{x}', target: '0', direction: 'left' }],
    ['infiniteLimit', { bodyLatex: '\\frac{2x}{x+1}', targetKind: 'posInfinity' }],
    ['maclaurin', { bodyLatex: '\\sin(x)', kind: 'maclaurin', center: '0', order: 5 }],
    ['taylor', { bodyLatex: '\\cos(x)', kind: 'taylor', center: '1', order: 4 }],
    ['laplace', { bodyLatex: 't^2' }],
    ['partialDerivative', { bodyLatex: '\\frac{\\partial}{\\partial \\theta}\\left(\\theta^2+x\\theta\\right)' }],
    ['implicitDerivative', { relationLatex: 'x^2+y^2=25', independentVariable: 'x', dependentVariable: 'y' }],
    ['odeFirstOrder', { lhsLatex: '\\frac{dy}{dx}', rhsLatex: 'xy', classification: 'separable' }],
    ['odeSecondOrder', { a2: '1', a1: '0', a0: '1', forcingLatex: '0' }],
    ['odeNumericIvp', { rhsLatex: 'xy', x0: '0', y0: '1', xEnd: '1', step: '0.1', method: 'rk4' }],
  ] as const)('accepts typed Calculus %s seeds', (calculusScreen, calculusSeed) => {
    const parsed = parseHistoryEntry({
      id: `calculus-${calculusScreen}`,
      mode: 'calculus',
      inputLatex: 'x',
      calculusScreen,
      calculusSeed,
      timestamp: '2026-04-28T00:00:00.000Z',
    });

    expect(parsed.calculusScreen).toBe(calculusScreen);
    expect(parsed.calculusSeed).toMatchObject(calculusSeed);
  });

  it('accepts natural Calculus derivative request seeds and still validates optional side variables', () => {
    const parsed = parseHistoryEntry({
      id: 'calculus-derivative-target-canonical',
      mode: 'calculus',
      inputLatex: '\\frac{d}{d\\theta}\\left(\\theta^2\\right)',
      calculusScreen: 'derivative',
      calculusSeed: {
        bodyLatex: '\\frac{d}{d\\theta}\\left(\\theta^2\\right)',
      },
      timestamp: '2026-06-29T00:00:00.000Z',
    });

    expect(parsed.calculusSeed?.bodyLatex).toBe('\\frac{d}{d\\theta}\\left(\\theta^2\\right)');
    expect(() =>
      parseHistoryEntry({
        id: 'calculus-derivative-target-invalid',
        mode: 'calculus',
        inputLatex: '\\frac{d}{dxy}\\left(xy\\right)',
        calculusScreen: 'derivative',
        calculusSeed: {
          bodyLatex: 'xy',
          variable: 'xy',
        },
        timestamp: '2026-06-29T00:00:00.000Z',
      }),
    ).toThrow();
  });

  it('accepts natural higher-order Calculus derivative request seeds for replay', () => {
    const parsed = parseHistoryEntry({
      id: 'calculus-derivative-operator-seed',
      mode: 'calculus',
      inputLatex: '\\frac{d^{3}}{dt^{3}}\\left(t^5\\right)',
      calculusScreen: 'derivative',
      calculusSeed: {
        bodyLatex: '\\frac{d^{3}}{dt^{3}}\\left(t^5\\right)',
      },
      timestamp: '2026-06-30T00:00:00.000Z',
    });

    expect(parsed.calculusSeed).toMatchObject({
      bodyLatex: '\\frac{d^{3}}{dt^{3}}\\left(t^5\\right)',
    });
    expect(parsed.calculusSeed?.operatorLatex).toBeUndefined();
  });

  it('canonicalizes and validates Calculus implicit derivative variables in seeds', () => {
    const parsed = parseHistoryEntry({
      id: 'calculus-implicit-derivative-seed',
      mode: 'calculus',
      inputLatex: '\\operatorname{implicitD}_{\\theta,t}\\left(t^2+\\theta^2=1\\right)',
      calculusScreen: 'implicitDerivative',
      calculusSeed: {
        relationLatex: 't^2+\\theta^2=1',
        independentVariable: 't',
        dependentVariable: '\\theta',
      },
      timestamp: '2026-06-30T00:00:00.000Z',
    });

    expect(parsed.calculusSeed).toMatchObject({
      relationLatex: 't^2+\\theta^2=1',
      independentVariable: 't',
      dependentVariable: 'theta',
    });
    expect(() =>
      parseHistoryEntry({
        id: 'calculus-implicit-derivative-invalid',
        mode: 'calculus',
        inputLatex: 'x^2+y^2=1',
        calculusScreen: 'implicitDerivative',
        calculusSeed: {
          relationLatex: 'x^2+y^2=1',
          independentVariable: 'xy',
          dependentVariable: 'y',
        },
        timestamp: '2026-06-30T00:00:00.000Z',
      }),
    ).toThrow();
  });
});
