// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { GUIDE_ARTICLES } from './content';
import { exampleRows } from './examples';
import { guideEquationDraft } from '../../app/runtime/guide-examples';
import { localBinding } from '../new-equation/testing/local-binding';
import { automaticTargets } from '../new-equation/bridge';
import { executeEquationWithRust } from '../new-equation/engine-node';
import { problemRecord } from '../new-equation/problem-record';
import { executeIntegrationWithRust } from '../calculus/new-integration/engine-node';
import { DEFAULT_INTEGRATION_LIMITS } from '../calculus/new-integration/types';
import { buildVisibleGraphItem } from '../../app/graphing/graph-document';

const expected: Record<string, string[]> = {
  radical: ['x = 2'], exclusion: ['x = 2'], imaginary: ['x = \\sqrt{-1}', 'x = -\\sqrt{-1}'],
  quadratic: ['x = 2', 'x = 3'], assumption: ['Assuming', 'a > 0', '\\sqrt{a}', '-\\sqrt{a}'],
  sine: ['\\frac{\\pi}{6}', '\\frac{5\\pi}{6}', '2\\pi k'], pair: ['3, 2'],
  'closed-interval': ['[-2, 2'], positive: ['(-2, 2'],
};

for (const article of GUIDE_ARTICLES) for (const example of article.examples) {
  it('checks the published input for ' + example.id, () => {
    const { target } = example;
    expect(exampleRows(example).every(s => s.trim())).toBe(true);
    if (target.kind === 'equation') {
      const draft = guideEquationDraft(target);
      const read = localBinding().read(draft.rows);
      if (read.kind !== 'ok') throw Error('Input failed to bind');
      expect(read.problem.blocked).toBe(false);
      expect(read.lowered.refusals).toEqual([]);
      const result = executeEquationWithRust({
        rows: [...read.lowered.rows], input:draft.rows, targets:draft.targets ?? automaticTargets(read.lowered),
        domain:draft.domain, limits:draft.limits, digits:6,
        problem:problemRecord(read.problem,draft.rows,draft.targets,draft.limits,read.build),
      });
      expect(result.document.outcomeKind).toBe('success');
      const answer = result.presentations?.exact?.copyLatex;
      for (const fragment of expected[example.id]) expect(answer).toContain(fragment);
      if (example.id === 'radical' || example.id === 'exclusion') expect(answer).toBe('x = 2');
    } else if (target.kind === 'integration') {
      const result = executeIntegrationWithRust({request:{source:target.source, limits: DEFAULT_INTEGRATION_LIMITS}});
      if (example.id === 'independent') {
        expect(result.document.outcomeKind).toBe('error');
        expect(result.document.title).toBe('Unsupported structure');
        expect(result.checks).toEqual([]);
      } else {
        expect(result.document.outcomeKind).toBe('success');
        const negative = example.id === 'non-elementary';
        expect(result.document.title).toBe(negative ? 'Verified non-elementary' : 'Verified antiderivative');
        expect(result.checks).toContain(negative
          ? 'Complete negative Laurent-component rational RDE certificate'
          : 'Complete derivative identity');
      }
    } else {
      const items = target.rows.map((sourceLatex,index) => buildVisibleGraphItem({
        itemId: 'g.'+index, sourceLatex, sourceRevision:1,index,
      }));
      expect(items.some(item => item.kind === 'invalid-relation-draft')).toBe(false);
      expect(items.at(-1)?.kind).toBe('relation');
    }
  });
}
