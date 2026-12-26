// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { createComplexNumericEvaluator } from '../../symbolic-engine/equation/numeric/complex-sampling';
import { complex } from '../../numeric/complex';
import { adaptGraphExpressionMathJson, parseGraphLatexToStructuralMathJson } from '../parser/mathjson';
import { compileGraphComplexIntervalPlan } from './complex-interval';
import { compileGraphComplexPlan } from './complex-plan';

function canonical(latex: string) {
  const parsed = parseGraphLatexToStructuralMathJson(latex);
  if (!parsed.ok) throw new Error(`parse ${latex}`);
  const adapted = adaptGraphExpressionMathJson(parsed.mathJson);
  if (!adapted.ok) throw new Error(`adapt ${latex}: ${adapted.stopReason.detailCode}`);
  return adapted.expression.mathJson;
}

const EXPRESSIONS = [
  'z^2+z-3', String.raw`\frac{z^3}{z^2+1}`, String.raw`|z-1|`, String.raw`\operatorname{Re}(z^2)`, String.raw`\Im(z)`,
  String.raw`\arg(z)`, String.raw`\overline{z}+2iz`, String.raw`e^{z}-2`, String.raw`\ln(z)`, String.raw`\sqrt{z}`,
  String.raw`\sin(z)\cos(z)`, String.raw`\tan(z)`, String.raw`z^{1/3}`, String.raw`z^{i}`, String.raw`\sinh(z)+\cosh(z)`,
  String.raw`\sqrt[3]{z}`, String.raw`a z^2`, String.raw`\frac{1}{z}`,
  String.raw`\arcsin(z)+\arccos(2z)`, String.raw`\arctan(z)`, String.raw`\operatorname{arsinh}(z)`, String.raw`\operatorname{arcosh}(z)`,
  String.raw`\operatorname{artanh}(z)`,
];

describe('fast complex plan', () => {
  it.each(EXPRESSIONS)('matches the public complex evaluator for %s', (latex) => {
    const mathJson = canonical(latex);
    const parameters = { a: 1.5 };
    const fast = compileGraphComplexPlan(mathJson, parameters);
    if (!fast.ok) throw new Error(fast.reason);
    const reference = createComplexNumericEvaluator({ expressionMathJson: mathJson, target: 'z', parameters });
    let compared = 0;
    for (let re = -2.3; re <= 2.3; re += 0.37) {
      for (let im = -2.1; im <= 2.1; im += 0.41) {
        const z = complex(re, im);
        const expected = reference.evaluateAt(z);
        const actual = fast.plan.evaluate(z);
        if (expected.status !== 'finite' || !expected.value) { expect(actual).toBeNull(); continue; }
        expect(actual).not.toBeNull();
        const scale = Math.max(1, Math.hypot(expected.value.re, expected.value.im));
        expect(Math.abs(actual!.re - expected.value.re) / scale).toBeLessThan(1e-9);
        expect(Math.abs(actual!.im - expected.value.im) / scale).toBeLessThan(1e-9);
        compared += 1;
      }
    }
    expect(compared).toBeGreaterThan(80);
  });

  it('takes the degree of a root from a slider', () => {
    const plan = compileGraphComplexPlan(['Root', 'z', 'n'], { n: 3 });
    expect(plan.ok && plan.plan.evaluate(complex(8))!.re).toBeCloseTo(2, 12);
    const none = compileGraphComplexPlan(['Root', 'z', 'n'], { n: 1 });
    expect(none.ok && none.plan.evaluate(complex(8))).toBeNull();
  });

  it('reports operators it does not cover', () => {
    expect(compileGraphComplexPlan(['Floor', 'z'])).toEqual({ ok: false, reason: 'operator:Floor' });
    expect(compileGraphComplexPlan(['Add', 'z', 'q'])).toEqual({ ok: false, reason: 'symbol:q' });
  });

  it('treats a name every object inherits as an operator it does not cover, never as a function to call', () => {
    // A lookup in a plain object finds `constructor`, `toString` and the rest on every object.
    for (const name of ['constructor', 'toString', 'valueOf', 'hasOwnProperty', '__proto__']) {
      expect(compileGraphComplexPlan([name, 'z']), name).toEqual({ ok: false, reason: `operator:${name}` });
    }
  });

  it('the interval plan does the same: an inherited name is an operation it does not cover', () => {
    const plan = (head: string) => compileGraphComplexIntervalPlan([head, 'z']);
    expect(plan('Sin')).not.toBeNull();
    expect(plan('Arcsin')).toBeNull();
    for (const name of ['constructor', 'toString', 'valueOf', 'hasOwnProperty', '__proto__']) expect(plan(name), name).toBeNull();
  });
});
