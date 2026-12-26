// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createComplexNumericEvaluator } from '../../symbolic-engine/equation/numeric/complex-sampling';
import type { ComplexValue } from '../../numeric/complex';
import { compileGraphComplexPlan } from '../evaluator/complex-plan';

export type GraphComplexFunction = (z: ComplexValue) => ComplexValue | null;

/**
 * f(z) as Graphing draws it, null where it is undefined: one function for maps, loci, trajectories and traces, so that a
 * trace reads what the picture shows. The expression is compiled once. An operator that the compiled plan does not cover
 * goes to the public evaluator, which simplifies every part of the expression again at every point: a map of 11,000
 * points took it seconds where the plan takes milliseconds.
 */
export function graphComplexFunction(mathJson: unknown, parameters: Readonly<Record<string, number>>, variable = 'z'): GraphComplexFunction {
  const fast = compileGraphComplexPlan(mathJson, parameters, variable);
  if (fast.ok) return (z) => fast.plan.evaluate(z);
  const reference = createComplexNumericEvaluator({ expressionMathJson: mathJson, target: variable, parameters: { ...parameters } });
  return (z) => { const result = reference.evaluateAt(z); return result.status === 'finite' ? result.value : null; };
}
