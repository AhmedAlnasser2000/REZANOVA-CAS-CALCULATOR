// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { canonicalDocumentFixture, fixtureMath as f } from '../../../test-utils/canonical-result-current-fixture';
import {
  collectUnsafeSymbolicOutputFragments,
  hasInternalSymbolicErrorLatex,
  hasUnsafeSymbolicOutput,
} from '../symbolic-output-hygiene';

describe('symbolic output hygiene', () => {
  it('detects internal symbolic readback fragments', () => {
    expect(hasInternalSymbolicErrorLatex('\\mathtip{\\error{\\blacksquare}}{tuple<bad>}')).toBe(true);
    expect(hasInternalSymbolicErrorLatex('x=2')).toBe(false);
  });

  it('scans success outcomes across exact, supplement, detail, and periodic latex', () => {
    const outcome = {
      kind: 'success' as const,
      canonicalResult: canonicalDocumentFixture({
        outcomeKind: 'success',
        title: 'Solve',
        primary: { kind: 'math', value: f('x=2') },
        supplements: [{ role: 'general', presentationLatex: 'x\\ne0', math: f('x\\ne0') }],
        details: [{ title: 'Facts', lines: [[{ kind: 'text', text: 'safe' }]] }],
        periodicFamily: {
          carrier: f('x'),
          parameter: f('n\\in\\mathbb{Z}'),
          branches: [f('x=2\\pi n')],
          piecewiseBranches: [{
            condition: f('n\\in\\mathbb{Z}'),
            result: f('\\mathtip{\\error{\\blacksquare}}{tuple<bad>}'),
          }],
        },
        warnings: [],
      }),
    };

    expect(hasUnsafeSymbolicOutput(outcome)).toBe(true);
    expect(collectUnsafeSymbolicOutputFragments(outcome)).toHaveLength(1);
  });
});
