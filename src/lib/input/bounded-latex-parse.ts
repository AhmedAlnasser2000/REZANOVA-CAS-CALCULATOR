// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ComputeEngine } from '@cortex-js/compute-engine';

type ParseOptions = NonNullable<Parameters<ComputeEngine['parse']>[1]>;

/** How many dead ends one parse may meet. A finished formula meets none (278 formulas of the tests, 2026-12-31), nested `mod`s a few. */
export const LATEX_PARSE_DEAD_ENDS = 300;

/** The formula was given up: a bracket is open or a part is missing, in several places inside each other. */
export class UnfinishedFormulaError extends Error {
  constructor() {
    super('The formula is not finished: a bracket is open, or something is missing inside one.');
    this.name = 'UnfinishedFormulaError';
  }
}

/**
 * The Compute Engine's reading of LaTeX, with an end. Its parser tries the inside of a bracket again in several ways
 * when it cannot read it, and does the same for each bracket inside, so every level of an unfinished formula multiplies
 * the work by about 20: `\sin\left(\sin\left(\sin\left(x\right.\right.\right.` took five seconds, and one level more
 * froze the page. The parser has no limit of its own; it does call `parseUnexpectedToken`, a documented option, at
 * each dead end, so the dead ends are counted there. The count does not depend on the computer's speed.
 */
export function parseLatexBounded(engine: ComputeEngine, latex: string, options: ParseOptions = {}): ReturnType<ComputeEngine['parse']> {
  let deadEnds = 0;
  return engine.parse(latex, {
    ...options,
    parseUnexpectedToken: (lhs, parser) => {
      deadEnds += 1;
      if (deadEnds > LATEX_PARSE_DEAD_ENDS) throw new UnfinishedFormulaError();
      return options.parseUnexpectedToken?.(lhs, parser) ?? null;
    },
  });
}
