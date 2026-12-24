// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ResultOrigin } from '../../types/calculator';
import type { GraphAnalysisRequestV1 } from '../graphing/contracts';

type GoldenBase = {
  id: string;
  lane: string;
  expected: GoldenExpectation;
  knownLimitationNote?: string;
};

export type GoldenGraphingCase = GoldenBase & {
  mode: 'graphing';
  request: GraphAnalysisRequestV1;
};

/** New Equation (EQUATION-ADOPTION1): rows through its worker service; checked through its presentation. */
export type GoldenNewEquationCase = GoldenBase & {
  mode: 'new-equation';
  rows: string[];
  targets: string[];
};

/** New Integration: one integral through its worker service; checked through its presentation read model. */
export type GoldenNewIntegrationCase = GoldenBase & {
  mode: 'new-integration';
  source: string;
};

export type GoldenCase =
  | GoldenNewEquationCase
  | GoldenNewIntegrationCase
  | GoldenGraphingCase;

export type GoldenExpectation = {
  kind: 'success' | 'error' | 'prompt';
  /** New Equation: the exact presentation as plain text, one row per line. */
  presentedText?: string;
  title?: string;
  exactEquals?: string;
  exactIncludes?: string[];
  answerRowsInclude?: string[];
  branchIncludes?: string[];
  periodicBranchesInclude?: string[];
  approxIncludes?: string[];
  resultOrigin?: ResultOrigin;
  detailTitlesInclude?: string[];
  errorIncludes?: string;
  warningIncludes?: string[];
  supplementIncludes?: string[];
  solveBadgesInclude?: string[];
  plannerBadgesInclude?: string[];
  actionLatexIncludes?: string[];
  detailLinesInclude?: string[];
  tableRows?: Array<{
    index: number;
    x: string;
    primary: string;
    secondary?: string;
  }>;
  rejectedCandidateCount?: number;
  runtimeStopReasonKind?: string;
};

const allGoldenCases: GoldenCase[] = [
  {
    id: 'graphing-analysis-quadratic',
    lane: 'graphing-analysis',
    mode: 'graphing',
    request: {
      version: 1,
      requestId: 'golden.graphing.analysis',
      workspaceInstanceId: 'golden.graphing',
      documentId: 'golden.graphing.document',
      revisions: { mathematics: 1, viewport: 1, parameter: 1 },
      items: [{
        version: 1,
        kind: 'relation',
        itemId: 'quadratic',
        source: {
          sourceKind: 'mathlive-latex',
          sourceLatex: 'x^2-4',
          sourceRevision: 1,
        },
        relation: {
          kind: 'explicit-y',
          rhs: {
            mathJson: ['Add', ['Power', 'x', 2], -4],
            freeSymbols: ['x'],
          },
          origin: 'bare-expression',
        },
        visible: true,
      }],
      parameterEnvironment: {},
      features: ['root', 'x-intercept', 'y-intercept', 'extremum'],
      numericWindow: {
        coordinateSystem: 'cartesian',
        xMin: -5,
        xMax: 5,
        yMin: -5,
        yMax: 5,
      },
      maximumTimeMs: 500,
    },
    expected: {
      kind: 'success',
      title: 'Graph analysis',
      exactEquals: '-2',
      detailTitlesInclude: ['Evidence'],
    },
  },
  {
    id: 'new-equation-quadratic',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['x^2-5x+6=0'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x = 2\nx = 3' },
  },
  {
    id: 'new-equation-assumption',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['x^2=a', 'a>0'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'Assuming a > 0\nx = √a\nx = -√a' },
  },
  {
    // EQUATION-CERTIFIED-NUMERICS1: a root without a closed form, certified on its isolating interval.
    id: 'new-equation-certified-root',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\cos x=x'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x ≈ 0.739085\n  the root of x - cos(x) = 0 between 1/2 and 3/4' },
  },
  {
    // EQUATION-CERTIFIED-NUMERICS1 PR B: a square system with no exact route, one certified point in its box.
    id: 'new-equation-certified-system',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\sin(x+y)=x', '\\cos(x-y)=y'],
    targets: ['x', 'y'],
    expected: { kind: 'success', title: 'Equation', presentedText: '(x, y) ≈ (0.935082, 0.998020)\n  the solution of y = cos(x - y), sin(x + y) = x with 5/6 ≤ x ≤ 1, 7/8 ≤ y ≤ 10/9' },
  },
  {
    // EQUATION-SEMIALGEBRAIC1 PR A: a region in two unknowns, Reduce-style cells with closed-form bounds.
    id: 'new-equation-region',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['x^2+y^2<1', 'y>x'],
    targets: ['x', 'y'],
    expected: { kind: 'success', title: 'Equation', presentedText: '-1 < x ≤ -√2/2 and -√(1 - x^2) < y < √(1 - x^2)\nor -√2/2 < x < √2/2 and x < y < √(1 - x^2)' },
  },
  {
    // EQUATION-SEMIALGEBRAIC1 PR B: quantifier elimination into a range of the free name.
    id: 'new-equation-forall',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\forall x: x^2+ax+1>0'],
    targets: ['a'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'a ∈ (-2, 2)' },
  },
  // EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B: the six retired old-Equation golden problems, on New Equation (user approval).
  {
    id: 'new-equation-linear',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['5x+6=3'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x = -3/5' },
  },
  {
    id: 'new-equation-cubic',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['x^3-6x^2+11x-6=0'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x = 1\nx = 2\nx = 3' },
  },
  {
    id: 'new-equation-rational-exclusion',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\frac{1}{3}+\\frac{1}{6x}=1'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x = 1/4' },
  },
  {
    id: 'new-equation-radical-candidate-rejection',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\sqrt{x+1}=x-1'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x = 3' },
  },
  {
    id: 'new-equation-absolute-value',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\left|x^2+x-2\\right|=3'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'x = (-1 - √21)/2\nx = (-1 + √21)/2' },
  },
  {
    id: 'new-equation-range-impossibility',
    lane: 'new-equation',
    mode: 'new-equation',
    rows: ['\\sin\\left(x\\right)=2'],
    targets: ['x'],
    expected: { kind: 'success', title: 'Equation', presentedText: 'No solution' },
  },
  {
    id: 'new-integration-polynomial',
    lane: 'new-integration',
    mode: 'new-integration',
    source: '\\int 3x^2\\,dx',
    expected: { kind: 'success', title: 'Verified antiderivative', exactIncludes: ['x^{3}'] },
  },
  {
    id: 'new-integration-arctangent',
    lane: 'new-integration',
    mode: 'new-integration',
    source: '\\int \\frac{1}{x^2+1}\\,dx',
    expected: { kind: 'success', title: 'Verified antiderivative' },
  },
];

/** Every golden case (55): print hygiene scans them all. */
export const ALL_GOLDEN_CASES: readonly GoldenCase[] = allGoldenCases;

/** The behaviour corpus run by the golden runner. */
export const goldenCases: GoldenCase[] = allGoldenCases;

/**
 * Cases on the generic canonical-result contract (41): the coverage, MathJSON coverage and result-intent ratchets
 * keep all of them. The six old-Equation cases left with that engine (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B, user
 * approval); their problems are New Equation cases now. The Trigonometry equation case left with it too.
 * New Equation and New Integration
 * (schema-7 typed kinds) use their own read models and are checked by the golden runner and print hygiene instead.
 */
export const CONTRACT_GOLDEN_CASES: GoldenCase[] = allGoldenCases.filter(goldenCase => goldenCase.mode !== 'new-equation' && goldenCase.mode !== 'new-integration');
