// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { HistoryEntry } from '../../types/calculator';
import { HISTORY_RESULT_NOT_SHOWN, readHistoryResult } from './history-result';
import { canonicalDocumentFixture, mathValue } from '../../test-utils/canonical-result-current-fixture';
import { equationFixtures } from '../../lib/result-contract/current/equation-fixtures.test-support';

const entry = (resultDocument: unknown): HistoryEntry => ({
  id: 'history', mode: 'calculate', inputLatex: '1+1', timestamp: '2026-07-14T00:00:00.000Z',
  resultDocument,
} as HistoryEntry);

describe('readHistoryResult', () => {
  it('reads a current answer through the presentation and semantic authority', () => {
    const document = canonicalDocumentFixture({
      outcomeKind: 'success',
      title: 'Typed result',
      primary: { kind: 'math', value: mathValue('2', 2) },
      request: { kind: 'math', value: mathValue('1+1', ['Add', 1, 1]) },
      supplements: [{ role: 'condition', presentationLatex: 'x>0', math: mathValue('x>0', ['Greater', 'x', 0]) }],
      warnings: ['Typed warning'],
    });
    expect(readHistoryResult(entry(document))).toMatchObject({
      source: 'structured',
      title: 'Typed result',
      primaryLatex: '2',
      resolvedInputLatex: '1+1',
      supplementLatex: ['x>0'],
      warnings: ['Typed warning'],
      outcome: { canonicalResult: { version: 7 } },
    });
  });

  it('keeps a typed answer the generic read model cannot show, with a notice in place of the answer', () => {
    const result = readHistoryResult(entry(equationFixtures.finite));
    expect(result).toMatchObject({ source: 'unsupported', notice: HISTORY_RESULT_NOT_SHOWN, title: 'Equation' });
    expect(result.primaryLatex).toBeUndefined();
  });

  it('rejects malformed, retired and future documents', () => {
    for (const resultDocument of [{ version: 7, title: 'broken' }, { version: 2, title: 'retired' }, { version: 8, title: 'future' }]) {
      expect(() => readHistoryResult(entry(resultDocument))).toThrow('History entry requires a valid canonical result document.');
    }
  });
});
