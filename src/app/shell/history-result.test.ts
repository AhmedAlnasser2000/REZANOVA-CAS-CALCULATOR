import { describe, expect, it } from 'vitest';
import type { HistoryEntry } from '../../types/calculator';
import { readHistoryResult } from './history-result';
import {
  canonicalResultDocumentV2Fixture,
  standardV2MathValue,
} from '../../test-utils/canonical-result-v2-fixture';

describe('readHistoryResult', () => {
  it('reads V2 History through the same presentation and semantic authority', () => {
    const entry: HistoryEntry = {
      id: 'v2-history',
      mode: 'calculate',
      inputLatex: '1+1',
      resultDocument: canonicalResultDocumentV2Fixture({
        outcomeKind: 'success',
        title: 'Typed result',
        primary: { kind: 'math', value: standardV2MathValue('2', 2) },
        request: { kind: 'math', value: standardV2MathValue('1+1', ['Add', 1, 1]) },
        supplements: [{
          role: 'condition',
          presentationLatex: 'x>0',
          math: standardV2MathValue('x>0', ['Greater', 'x', 0]),
        }],
        warnings: ['Typed warning'],
      }),
      timestamp: '2026-07-14T00:00:00.000Z',
    };

    expect(readHistoryResult(entry)).toMatchObject({
      source: 'structured',
      sourceVersion: 2,
      title: 'Typed result',
      primaryLatex: '2',
      resolvedInputLatex: '1+1',
      supplementLatex: ['x>0'],
      warnings: ['Typed warning'],
      outcome: { canonicalResult: { version: 2 } },
    });
  });

  it('rejects malformed or future documents from the V1 read path', () => {
    const entry = {
      id: 'legacy-with-bad-extension',
      mode: 'calculate',
      inputLatex: '2+2',
      resultDocument: { version: 2, title: 'future' },
      timestamp: '2026-07-12T00:00:00.000Z',
    } as unknown as HistoryEntry;

    expect(() => readHistoryResult(entry)).toThrow(
      'History entry requires a valid canonical result document.',
    );
  });
});
