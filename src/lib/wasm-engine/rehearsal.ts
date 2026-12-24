// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * The engine pools' practice problems (CORE-ALLOC1; docs/architecture/engine/core-alloc1-spec.md §6), as the pages ask
 * them. This file imports nothing, so tools/first-solve.mjs can read it too.
 */

/** ln x = 2 over the reals: among five typed problems it prepared the most code for others. */
export const EQUATION_REHEARSAL = {
  name: 'solve',
  input: JSON.stringify({
    rows: [{ kind: 'relation', json: ['Equal', ['Ln', 'x'], 2], symbols: ['x'], signs: ['eq'], source: 0 }],
    input: [{ math: '\\ln x=2' }], targets: ['x'], domain: 'real', limits: { work: 20_000_000_000, allocation: 1_000_000_000_000 }, digits: 6,
  }),
} as const;

/** The integral of 1/(x² + 1). */
export const INTEGRATION_REHEARSAL = {
  name: 'solve',
  input: JSON.stringify({
    action: 'solve', source: '\\int \\frac{1}{x^2+1}\\,dx', limits: { work: 38_600_000_000, allocation: 11_600_000_000 },
    tree: '{"fn":["Integrate",{"fn":["Divide",{"num":"1"},{"fn":["Add",{"fn":["Power",{"sym":"x"},{"num":"2"}]},{"num":"1"}]}]},{"sym":"x"}]}',
  }),
} as const;
