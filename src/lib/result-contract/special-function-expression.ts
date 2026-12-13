// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CanonicalSpecialFunctionExpression, CanonicalSpecialFunctionName } from '../../types/calculator/canonical-result-special';

const FUNCTION_LATEX: Record<CanonicalSpecialFunctionName, string> = {
  erfi: String.raw`\operatorname{erfi}`,
  Si: String.raw`\operatorname{Si}`,
  Ci: String.raw`\operatorname{Ci}`,
  Ei: String.raw`\operatorname{Ei}`,
  li: String.raw`\operatorname{li}`,
  EllipticF: String.raw`\operatorname{EllipticF}`,
  EllipticE: String.raw`\operatorname{EllipticE}`,
  EllipticPi: String.raw`\operatorname{EllipticPi}`,
};

type Precedence = 0 | 1 | 2 | 3 | 4;

function expressionPrecedence(expression: CanonicalSpecialFunctionExpression): Precedence {
  if (expression.kind === 'sum' || expression.kind === 'piecewise') return 0;
  if (expression.kind === 'negation') return 1;
  if (expression.kind === 'product' || expression.kind === 'quotient') return 2;
  if (expression.kind === 'power') return 3;
  return 4;
}

function grouped(latex: string) {
  return String.raw`\left(${latex}\right)`;
}

function renderChild(
  expression: CanonicalSpecialFunctionExpression,
  parentPrecedence: Precedence,
) {
  const rendered = renderCanonicalSpecialFunctionExpression(expression);
  return expressionPrecedence(expression) < parentPrecedence ? grouped(rendered) : rendered;
}

function renderSum(terms: CanonicalSpecialFunctionExpression[]) {
  return terms.map((term, index) => {
    if (term.kind === 'negation') {
      const value = renderChild(term.operand, 1);
      return index === 0 ? `-${value}` : ` - ${value}`;
    }
    const value = renderChild(term, 0);
    return index === 0 ? value : ` + ${value}`;
  }).join('');
}

function renderPiecewise(expression: Extract<
  CanonicalSpecialFunctionExpression,
  { kind: 'piecewise' }
>) {
  const rows = expression.branches.map((branch) => (
    `${renderCanonicalSpecialFunctionExpression(branch.value)}`
      + String.raw` & \text{if } `
      + branch.condition.canonicalLatex
  ));
  if (expression.otherwise) {
    rows.push(
      `${renderCanonicalSpecialFunctionExpression(expression.otherwise)}`
        + String.raw` & \text{otherwise}`,
    );
  }
  return String.raw`\begin{cases} ${rows.join(String.raw` \\ `)} \end{cases}`;
}

export function renderCanonicalSpecialFunctionExpression(
  expression: CanonicalSpecialFunctionExpression,
): string {
  switch (expression.kind) {
    case 'standard-math':
      return expression.value.canonicalLatex;
    case 'named-function':
      return FUNCTION_LATEX[expression.name]
        + String.raw`\left(`
        + expression.arguments.map(renderCanonicalSpecialFunctionExpression).join(',')
        + String.raw`\right)`;
    case 'sum':
      return renderSum(expression.terms);
    case 'product':
      return expression.factors.map((factor) => renderChild(factor, 2)).join(String.raw` \cdot `);
    case 'quotient':
      return String.raw`\frac{${renderCanonicalSpecialFunctionExpression(expression.numerator)}}{${renderCanonicalSpecialFunctionExpression(expression.denominator)}}`;
    case 'power':
      return `{${renderChild(expression.base, 3)}}^{${renderCanonicalSpecialFunctionExpression(expression.exponent)}}`;
    case 'negation':
      return `-${renderChild(expression.operand, 1)}`;
    case 'piecewise':
      return renderPiecewise(expression);
  }
}
