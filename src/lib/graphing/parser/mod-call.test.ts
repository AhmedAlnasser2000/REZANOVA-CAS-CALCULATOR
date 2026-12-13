// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphSourceV1 } from '../contracts';
import { compileGraphExpression, createGraphExpressionEvaluator } from '../evaluator';
import { flooredRemainder } from '../evaluator/remainder';
import { classifyGraphSource } from './source';

// GRAPH-MODROUND1 gate 2: mod typed as a function, mod(a, b), reads as the Mod operator.
// The math field turns the typed letters into \bmod, so typing mod(x,3) gives \bmod\left(x,3\right).

const R = String.raw;
const source = (sourceLatex: string): GraphSourceV1 => ({ sourceKind: 'mathlive-latex', sourceLatex, sourceRevision: 0 });

function rightHandSide(sourceLatex: string) {
  const result = classifyGraphSource(source(sourceLatex));
  if (!result.ok || result.itemKind !== 'relation' || result.relation.kind !== 'explicit-y') throw new Error(`Expected y = f(x) for ${sourceLatex}.`);
  return result.relation.rhs;
}

function valueAt(sourceLatex: string, x: number) {
  const compiled = compileGraphExpression({ planId: 'mod-call', sourceRevision: 0, expression: rightHandSide(sourceLatex) });
  if (!compiled.ok) throw new Error(`compile ${sourceLatex}`);
  const value = createGraphExpressionEvaluator(compiled.plan).evaluate({ x });
  if (value.status !== 'finite') throw new Error(`not finite: ${sourceLatex} at ${x}`);
  return value.value;
}

const mod = flooredRemainder;
const POINTS = [-7.25, -3, -1, -0.5, 0, 0.75, 2.5, 3, 4.5, 11];

describe('mod typed as a function', () => {
  it.each([
    [R`\bmod\left(x,3\right)`],
    [R`\bmod(x,3)`],
    [R`\operatorname{mod}\left(x,3\right)`],
    [R`\mathrm{mod}\left(x,3\right)`],
    [R`x\bmod3`],
    [R`\operatorname{Mod}\left(x,3\right)`],
  ])('reads %s as the Mod operator', (latex) => {
    expect(rightHandSide(latex)).toEqual({ mathJson: ['Mod', 'x', 3], freeSymbols: ['x'] });
  });

  it.each<[string, (x: number) => number]>([
    [R`y=\bmod\left(x,3\right)`, (x) => mod(x, 3)],
    [R`\bmod\left(x,-3\right)`, (x) => mod(x, -3)],
    [R`\bmod\left(x,3\right)+1`, (x) => mod(x, 3) + 1],
    [R`x+\bmod\left(x,3\right)`, (x) => x + mod(x, 3)],
    [R`\bmod\left(x,3\right)^2`, (x) => mod(x, 3) ** 2],
    [R`\sin\left(\bmod\left(x,3\right)\right)`, (x) => Math.sin(mod(x, 3))],
    [R`\bmod\left(\bmod\left(x,5\right),3\right)`, (x) => mod(mod(x, 5), 3)],
    [R`\frac{\bmod\left(x,3\right)}{2}`, (x) => mod(x, 3) / 2],
    [R`\bmod\left(x^2+1,\frac{3}{2}\right)`, (x) => mod(x * x + 1, 1.5)],
    // A number or factor written directly before mod( multiplies it, as 2sin(x) does.
    [R`2\bmod\left(x,3\right)`, (x) => 2 * mod(x, 3)],
    [R`2\bmod\left(x,3\right)+1`, (x) => 2 * mod(x, 3) + 1],
    [R`x+2\bmod\left(x,3\right)`, (x) => x + 2 * mod(x, 3)],
    [R`2\bmod\left(x,3\right)^2`, (x) => 2 * mod(x, 3) ** 2],
    [R`x\bmod\left(x+1,3\right)`, (x) => x * mod(x + 1, 3)],
    [R`2\operatorname{mod}\left(x,3\right)+1`, (x) => 2 * mod(x, 3) + 1],
    [R`\operatorname{mod}\left(x,3\right)^2`, (x) => mod(x, 3) ** 2],
    // The infix spelling keeps its meaning.
    [R`x\bmod3`, (x) => mod(x, 3)],
    [R`x+2\bmod3`, (x) => x + 2],
    [R`x\bmod\left(3\right)`, (x) => mod(x, 3)],
  ])('%s has the value of the function reading', (latex, expected) => {
    for (const x of POINTS) expect(valueAt(latex, x), `${latex} at ${x}`).toBeCloseTo(expected(x), 9);
  });

  it.each([
    [R`\bmod\left(x\right)`],
    [R`\bmod\left(x,2,3\right)`],
    [R`\operatorname{mod}\left(x,2,3\right)`],
    [R`\operatorname{mod}\left(x\right)`],
    [R`\bmod`],
    [R`\bmod\left(x,\right)`],
  ])('still refuses %s', (latex) => {
    expect(classifyGraphSource(source(latex)).ok).toBe(false);
  });
});
