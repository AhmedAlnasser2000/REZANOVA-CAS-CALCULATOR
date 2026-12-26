// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ComplexNumericEvaluator } from '../../symbolic-engine/equation/numeric/complex-sampling';
import { complexAbs, type ComplexValue } from '../../numeric/complex';
import { compileGraphComplexPlan } from '../evaluator/complex-plan';

export type GraphComplexFunction = (z: ComplexValue) => ComplexValue | null;

/**
 * f(z) as Graphing draws it, null where it is undefined, and null everywhere when it has an operation with no complex
 * value (floor, for one). One function serves maps, loci, trajectories, traces and Analyze, so that a trace and a zero
 * agree with the picture. The expression is compiled once.
 */
export function graphComplexFunction(mathJson: unknown, parameters: Readonly<Record<string, number>>, variable = 'z'): GraphComplexFunction {
  const compiled = compileGraphComplexPlan(mathJson, parameters, variable);
  return compiled.ok ? (z) => compiled.plan.evaluate(z) : () => null;
}

/** The same function in the form the Newton search takes. */
export function graphComplexEvaluator(mathJson: unknown, parameters: Readonly<Record<string, number>>): ComplexNumericEvaluator {
  const f = graphComplexFunction(mathJson, parameters);
  return {
    evaluateAt(z) {
      const value = f(z);
      return value
        ? { status: 'finite', value, residualNorm: complexAbs(value), diagnostics: [], evaluationCount: 1 }
        : { status: 'undefined', value: null, residualNorm: null, diagnostics: [], evaluationCount: 1 };
    },
  };
}
