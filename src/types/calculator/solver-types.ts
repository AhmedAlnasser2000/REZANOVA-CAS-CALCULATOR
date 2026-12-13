// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { AngleUnit, ModeId, OutputStyle } from './mode-types';

export type PlannerBadge =
  | 'Canonicalized'
  | 'Reduced Derivative'
  | 'Reduced Partial'
  | 'Reduced Numeric Operator'
  | 'Compacted Repeated Factors'
  | 'Trig Solve Backend'
  | 'Hard Stop';

export type SolveBadge =
  | 'Reciprocal Rewrite'
  | 'Principal Range'
  | 'Outer Inversion'
  | 'Composition Branch'
  | 'Nested Recursion'
  | 'Periodic Family'
  | 'Parameterized Family'
  | 'Trig Rewrite'
  | 'Trig Square Split'
  | 'Trig Sum-Product'
  | 'Log Combine'
  | 'Log Quotient'
  | 'Log Base Normalize'
  | 'Same-Base Equality'
  | 'LCD Clear'
  | 'Radical Isolation'
  | 'Root Isolation'
  | 'Power Lift'
  | 'Conjugate Transform'
  | 'Symbolic Substitution'
  | 'Inverse Isolation'
  | 'Numeric Interval'
  | 'Candidate Checked'
  | 'Range Guard';

export type TransformBadge =
  | 'Rewrite as Root'
  | 'Rewrite as Power'
  | 'Change Base'
  | 'Combine Fractions'
  | 'Cancel Factors'
  | 'Use LCD'
  | 'Rationalize'
  | 'Conjugate';

export type CanonicalizationContext = {
  mode: ModeId;
  screenHint?: string;
  liveAssist?: boolean;
};

export type NumericSolveInterval = {
  start: string;
  end: string;
  subdivisions: number;
};

export type ComplexSolveRegion = {
  reMin: string;
  reMax: string;
  imMin: string;
  imMax: string;
  gridSize?: number;
  randomSeedCount?: number;
  samplesPerEdge?: number;
  subdivisionDepth?: number;
  cellBudget?: number;
};

export type SolveDomainConstraint =
  | { kind: 'interval'; variable: 'x'; min?: number; minInclusive: boolean; max?: number; maxInclusive: boolean }
  | { kind: 'nonzero'; expressionLatex: string; expressionMathJson?: import('./math-payload-types').SerializableMathJson }
  | { kind: 'positive'; expressionLatex: string; expressionMathJson?: import('./math-payload-types').SerializableMathJson }
  | { kind: 'nonnegative'; expressionLatex: string; expressionMathJson?: import('./math-payload-types').SerializableMathJson }
  | { kind: 'expression-interval'; expressionLatex: string; expressionMathJson?: import('./math-payload-types').SerializableMathJson; min?: number; minInclusive: boolean; max?: number; maxInclusive: boolean }
  | { kind: 'carrier-range'; carrier: 'sin' | 'cos'; min: -1; max: 1 }
  | { kind: 'carrier-square-range'; carrier: 'sin2' | 'cos2'; min: 0; max: 1 }
  | { kind: 'exp-positive' };

export type SolveCarrierKind =
  | 'sin'
  | 'cos'
  | 'tan'
  | 'exp'
  | 'power'
  | 'ln'
  | 'log';

export type SubstitutionSolveDiagnostics = {
  family:
    | 'trig-polynomial'
    | 'exp-polynomial'
    | 'inverse-isolation'
    | 'same-base-equality'
    | 'log-same-base'
    | 'log-quotient'
    | 'log-mixed-base'
    | 'log-mixed-base-rational'
    | 'trig-sum-product';
  carrierKind: SolveCarrierKind;
  polynomialDegree?: 1 | 2;
  branchCount: number;
  filteredBranchCount: number;
};

export type GuardedSolveRequest = {
  originalLatex: string;
  resolvedLatex: string;
  resolvedMathJson?: import('./math-payload-types').SerializableMathJson;
  solveTarget?: string;
  validationLatex?: string;
  compositionInversionDepth?: number;
  periodicReductionDepth?: number;
  radicalTransformDepth?: number;
  repeatedClearingDepth?: number;
  angleUnit: AngleUnit;
  outputStyle: OutputStyle;
  ansLatex: string;
  numericInterval?: NumericSolveInterval;
  domainConstraints?: SolveDomainConstraint[];
  exactSupplementLatex?: string[];
  polynomialCarrierHints?: unknown[];
};
