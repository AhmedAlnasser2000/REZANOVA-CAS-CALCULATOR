// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { HistoryEntry } from '../../types/calculator';
import { hasValidHistoryResultDocument, historyEntrySchema } from './schemas';
import { fixtureMath, historyResultDocument } from '../../test-utils/history-result-document';

const HISTORY_ENTRY_FIELDS = [
  'id',
  'mode',
  'inputLatex',
  'historyLaunchOrder',
  'runtimeElapsedMs',
  'replaySnapshot',
  'resultDocument',
  'timestamp',
] as const satisfies readonly (keyof HistoryEntry)[];

type MissingHistoryEntryField = Exclude<keyof HistoryEntry, (typeof HISTORY_ENTRY_FIELDS)[number]>;
type ExtraHistoryEntryField = Exclude<(typeof HISTORY_ENTRY_FIELDS)[number], keyof HistoryEntry>;
const HISTORY_ENTRY_FIELD_PARITY: [MissingHistoryEntryField, ExtraHistoryEntryField] extends [never, never]
  ? true
  : never = true;

describe('HistoryEntry persistence parity', () => {
  it('ratchets exact HistoryEntry field parity', () => {
    expect(HISTORY_ENTRY_FIELD_PARITY).toBe(true);
    expect([...historyEntrySchema.keyof().options].sort())
      .toEqual([...HISTORY_ENTRY_FIELDS].sort());
  });

  it('accepts canonical system context', () => {
    const parsed = historyEntrySchema.parse({
      id: 'equation-system-replay-1',
      mode: 'equation',
      inputLatex: 'x+y=3, x-y=-1',
      resultDocument: historyResultDocument('(x,y)=(1,2)', {
        overrides: {
          systemReadback: {
            variables: [fixtureMath('x'), fixtureMath('y')],
            rows: [{
              values: [fixtureMath('1'), fixtureMath('2')],
              approxText: '(1.0, 2.0)',
            }],
            label: 'Solution',
            source: 'linear-system',
          },
        },
      }),
      timestamp: '2026-07-11T00:00:00.000Z',
    });

    expect(parsed.resultDocument.systemReadback?.rows[0]?.values).toEqual([fixtureMath('1'), fixtureMath('2')]);
  });

  it('preserves validated future extension fields without interpreting them', () => {
    const parsed = historyEntrySchema.parse({
      id: 'future-extension-1',
      mode: 'calculate',
      inputLatex: '2+2',
      resultDocument: historyResultDocument('4'),
      futureHistoryExtension: {
        version: 2,
        payload: ['kept', 'verbatim'],
      },
      timestamp: '2026-07-11T00:00:00.000Z',
    });

    expect(parsed.futureHistoryExtension).toEqual({
      version: 2,
      payload: ['kept', 'verbatim'],
    });
  });

  it('accepts current success documents and rejects retired, malformed and error documents', () => {
    const current = historyResultDocument('4');
    const valid = historyEntrySchema.parse({
      id: 'structured-result-1',
      mode: 'calculate',
      inputLatex: '2+2',
      resultDocument: current,
      timestamp: '2026-07-12T00:00:00.000Z',
    });
    expect(hasValidHistoryResultDocument(valid)).toBe(true);

    for (const resultDocument of [
      // A well-formed V1 document: its format is retired (CANONICAL-RESULT-RETIREMENT1).
      { version: 1, outcomeKind: 'success', title: 'Calculate', primaryMath: { canonicalLatex: '4', mathJson: 4 }, warnings: [] },
      { ...current, version: 6 },
      { version: 7, title: 'Malformed shape' },
      { version: 7, outcomeKind: 'error', title: 'Stopped', error: 'Stopped.', warnings: [] },
    ]) {
      expect(() => historyEntrySchema.parse({
        id: 'structured-result-rejected',
        mode: 'calculate',
        inputLatex: '2+2',
        resultDocument,
        timestamp: '2026-07-12T00:00:00.000Z',
      })).toThrow();
    }
  });

  it('accepts typed angle quantities and rejects the retired storage-mode field', () => {
    const entry = {
      id: 'vector-angle-grad',
      mode: 'vector',
      inputLatex: 'angle(u,v)',
      resultDocument: {
        version: 7,
        outcomeKind: 'success',
        title: 'Angle',
        primary: {
          kind: 'angle-quantity',
          presentation: { primaryLatex: '100^{g}' },
          magnitude: { canonicalLatex: '100', mathJson: 100 },
          unit: 'grad',
        },
        warnings: [],
      },
      timestamp: '2026-07-15T00:00:00.000Z',
    } as const;

    expect(historyEntrySchema.parse(entry).resultDocument.version).toBe(7);
    expect(() => historyEntrySchema.parse({
      ...entry,
      resultStorageMode: 'canonical-only-fallback',
    })).toThrow(/resultStorageMode has been removed/u);
  });
});
