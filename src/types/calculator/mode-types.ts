// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export type ModeId =
  | 'calculate'
  | 'equation'
  | 'matrix'
  | 'vector'
  | 'table'
  | 'guide'
  | 'trigonometry'
  | 'statistics'
  | 'geometry'
  | 'labs';

export type LauncherCategoryId =
  | 'core'
  | 'linear'
  | 'calculus'
  | 'shapeMath'
  | 'data'
  | 'labs';

export type LauncherLeafId =
  | 'new-integration'
  | 'new-equation'
  | 'calculate'
  | 'equation'
  | 'matrix'
  | 'vector'
  | 'table'
  | 'trigonometry'
  | 'statistics'
  | 'geometry'
  | 'labs';

export type AngleUnit = 'deg' | 'rad' | 'grad';
export type OutputStyle = 'exact' | 'decimal' | 'both';
export type EquationAnswerMode = 'exact' | 'isolate';
export type LegacyEquationAnswerMode = EquationAnswerMode | 'approximate';
export type ComplexExactForm = 'rectangular' | 'polar' | 'cis';
export type AnswerDomain = 'real' | 'complex' | 'conditional-real' | 'unknown-domain';
export type SolutionKind =
  | 'exact-symbolic'
  | 'approximate-numeric'
  | 'isolate-formula'
  | 'inequality-solution-set'
  | 'condition-fact-only-stop';
export type MathNotationDisplay = 'rendered' | 'plainText' | 'latex';
export type NumericNotationMode = 'decimal' | 'scientific' | 'auto';
export type ScientificNotationStyle = 'times10' | 'e';
export type PolynomialEquationView = 'quadratic' | 'cubic' | 'quartic';
export type SimultaneousEquationView = 'linear2' | 'linear3' | 'polynomialSystem2';

export type EquationScreen =
  | 'home'
  | 'symbolic'
  | 'polynomialMenu'
  | PolynomialEquationView
  | 'simultaneousMenu'
  | SimultaneousEquationView;
export type LimitDirection = 'two-sided' | 'left' | 'right';
export type LimitTargetKind = 'finite' | 'posInfinity' | 'negInfinity';
