// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ComputeEngine } from '@cortex-js/compute-engine';
import { describe, expect, it } from 'vitest';
import { LATEX_PARSE_DEAD_ENDS, parseLatexBounded, UnfinishedFormulaError } from './bounded-latex-parse';

const ce = new ComputeEngine();
const nest = (depth: number, open: string, close: string, inside = 'x') => open.repeat(depth) + inside + close.repeat(depth);

describe('parseLatexBounded', () => {
  // Each of these took from seconds to hours without the limit: every level multiplied the time by about 20.
  it.each([
    ['the phone keyboard after Backspace', String.raw`\int\ln\left(\tan\left(\log_2\left(\left|2\right.\right.\right.\right.`],
    ['brackets left open', nest(12, String.raw`\sin\left(`, String.raw`\right.`)],
    ['brackets left open around a number', nest(12, String.raw`\sin\left(`, String.raw`\right.`, '2')],
    ['brackets of two kinds', nest(12, String.raw`\left(`, String.raw`\right]`)],
    ['closed brackets with a part missing in each', nest(12, String.raw`\sin\left(`, String.raw`+\right)`)],
    ['one open bracket deep inside closed ones', nest(12, String.raw`\sin\left(`, String.raw`\right)`, String.raw`\left(x\right.`)],
    ['plain brackets never closed', nest(12, String.raw`\sin(`, '')],
  ])('gives up soon on %s', (_name, latex) => {
    const start = performance.now();
    expect(() => parseLatexBounded(ce, latex, { form: 'structural' })).toThrow(UnfinishedFormulaError);
    expect(performance.now() - start).toBeLessThan(3_000);
  });

  it.each([
    nest(40, String.raw`\sin\left(`, String.raw`\right)`),
    String.raw`\frac{\sin\left(\cos\left(\ln\left(x^2+1\right)\right)\right)}{\sqrt{\left|x-3\right|}}+\sum_{n=1}^{10}\frac{x^n}{n!}`,
    String.raw`\begin{cases}x&x>0\\-x&x\le0\end{cases}`,
    '|x|+|y|',
  ])('reads a finished formula as the Compute Engine does: %s', (latex) => {
    expect(parseLatexBounded(ce, latex, { form: 'structural' }).json).toEqual(ce.parse(latex, { form: 'structural' }).json);
  });

  it('still says what is wrong with a formula that has one unfinished part', () => {
    expect(JSON.stringify(parseLatexBounded(ce, String.raw`\sin\left(x+\right)`, { form: 'structural' }).json)).toContain('Error');
  });

  it('asks what the caller wants done with an unexpected token', () => {
    const seen: unknown[] = [];
    parseLatexBounded(ce, String.raw`\sin\left(x+\right)`, { parseUnexpectedToken: (lhs) => { seen.push(lhs); return null; } });
    expect(seen.length).toBeGreaterThan(0);
    expect(seen.length).toBeLessThan(LATEX_PARSE_DEAD_ENDS);
  });
});
