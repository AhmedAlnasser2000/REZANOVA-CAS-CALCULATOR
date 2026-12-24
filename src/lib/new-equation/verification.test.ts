// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import type { CanonicalEquationDocument } from '../../types/calculator/canonical-result-current';
import { executeEquationWithRust } from './engine-node';
import { equationRows } from './testing/latex-rows';
import { DEFAULT_EQUATION_LIMITS } from './types';
import { checkMessage, verificationSummary } from './verification';

/** One problem per kind of answer, solved and checked by the real engine: its status, and what its sentence must say. */
const PROBLEMS: readonly [string, string[], string[], 'real' | 'complex', string, string, RegExp][] = [
  ['finite', ['x^2=4'], ['x'], 'real', 'verified', 'Verified exactly', /put back into the original rows exactly.*no others/],
  ['cofinite', ['\\frac{x^2-4}{x-2}=x+2'], ['x'], 'complex', 'verified', 'Verified exactly', /left out were checked exactly/],
  ['intervals', ['x^2<4'], ['x'], 'real', 'verified', 'Verified exactly', /everywhere inside the intervals and nowhere outside/],
  ['empty', ['x^2=-1'], ['x'], 'real', 'verified', 'Verified exactly', /no value satisfies every row/],
  ['case-tree', ['ax=b'], ['x'], 'real', 'verified', 'Verified exactly', /all of its parameter values/],
  ['periodic', ['\\sin x=\\frac{1}{2}'], ['x'], 'real', 'verified', 'Verified exactly', /every value of its integer|repeat with it/],
  ['cylindrical', ['x^2+y^2<4'], ['x', 'y'], 'real', 'verified', 'Verified exactly', /ends of every cell/],
  ['truth', ['\\forall x: x^2\\ge 0'], [], 'real', 'verified', 'Verified exactly', /decided exactly for every value/],
  ['certified', ['x^5-x-1=0', 'x>0'], ['x'], 'real', 'verified', 'Verified exactly', /./],
  ['isolated', ['e^x=3-x'], ['x'], 'real', 'verified', '', /./],
  ['nested', ['\\sin(x^2)=\\frac{1}{2}'], ['x'], 'real', 'verified', 'Verified exactly', /proved exactly, and nothing else satisfies|every value of its integer/],
  ['letters', ['\\sin x=a'], ['x'], 'real', 'verified', 'Verified exactly', /all of its parameter values/],
  ['one letter case', ['\\sqrt{a+x}=4'], ['x'], 'real', 'verified', 'Verified exactly', /put back into the original rows exactly/],
  ['degree 4 with a letter', ['z^4+z+1=b^4'], ['z'], 'real', 'tested', 'Tested, not proven', /tested at exact parameter values.*no proof that it is complete/],
  ['a quotient over ℂ', ['\\frac{x^3+x+1}{x-m}=0'], ['x'], 'complex', 'tested', 'Tested, not proven', /no proof that it is complete/],
  ['digits', ['x^2+y^2=4', 'e^x=y'], ['x', 'y'], 'real', 'tested', 'Tested, not proven', /no proof that there are no other/],
];

it.each(PROBLEMS)('%s: the status and its sentence', (_, rows, targets, domain, status, headline, detail) => {
  const response = executeEquationWithRust({ ...equationRows(rows), targets, domain, limits: { ...DEFAULT_EQUATION_LIMITS }, digits: 6 });
  const summary = verificationSummary(response.document as CanonicalEquationDocument);
  expect(summary, response.document.error).toBeDefined();
  expect(summary?.status).toBe(status);
  if (headline) expect(summary?.headline).toBe(headline);
  expect(summary?.detail).toMatch(detail);
  // "Verified" never sits above a sentence that leaves something open.
  expect(/no proof/.test(summary!.detail)).toBe(status === 'tested');
});

it('gives a refused answer its values, and says when there are none', () => {
  expect(checkMessage({ status: 'failed', reason: 'a solution does not satisfy the rows', at: 'x = 3' })).toBe('At x = 3: a solution does not satisfy the rows.');
  expect(checkMessage({ status: 'failed', reason: 'two claimed roots share an interval' }))
    .toBe('Two claimed roots share an interval. The check found no values that show it, so the fault may also be in the check itself.');
  expect(checkMessage({ status: 'not-checked', reason: 'the rows are not polynomials' })).toBe('The rows are not polynomials.');
});
