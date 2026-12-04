import { describe, expect, it } from 'vitest';
import type { DisplayDetailSection, HistoryEntry, TableResponse } from '../../types/calculator';
import { buildHistoryDisplayEntry, readHistoryResult } from './historyDisplayEntry';
import { canonicalMathValue } from '../../lib/result-contract';
import { canonicalResultFixture } from '../../test-utils/canonical-result-fixture';
import {
  canonicalResultDocumentV2Fixture,
  standardV2MathValue,
} from '../../test-utils/canonical-result-v2-fixture';

describe('buildHistoryDisplayEntry', () => {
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

  it('persists display detail sections so History replay can restore result cards', () => {
    const detailSections: DisplayDetailSection[] = [
      {
        title: 'Coordinate Proof',
        lines: ['A c=b', 'c=\\begin{bmatrix}1\\\\2\\end{bmatrix}'],
        lineKinds: ['math', 'math'],
      },
    ];

    const entry = buildHistoryDisplayEntry({
      outcome: canonicalResultFixture({
        outcomeKind: 'success',
        title: '\\operatorname{coords}(A,b)',
        primaryMath: {
          canonicalLatex: 'c=\\begin{bmatrix}1\\\\2\\end{bmatrix}',
          mathJson: ['Equal', 'c', ['List', 1, 2]],
        },
        detailSections,
        warnings: [],
      }, {
        actions: [{
          kind: 'send',
          target: 'equation',
          math: canonicalMathValue('c=1'),
        }],
        runtimeAdvisories: { stopReason: { kind: 'range-guard', source: 'stage' } },
      }),
      inputLatex: '\\operatorname{coords}(A,b)',
      mode: 'matrix',
      context: {},
      currentCalculusHistoryContext: () => ({}),
    });

    expect(entry).toMatchObject({
      mode: 'matrix',
      inputLatex: '\\operatorname{coords}(A,b)',
      resultDocument: {
        version: 1,
        outcomeKind: 'success',
        title: '\\operatorname{coords}(A,b)',
        primaryMath: {
          canonicalLatex: 'c=\\begin{bmatrix}1\\\\2\\end{bmatrix}',
          mathJson: ['Equal', 'c', ['List', 1, 2]],
        },
        warnings: [],
      },
    });
    expect(entry).not.toHaveProperty('resultLatex');
    expect(entry).not.toHaveProperty('detailSections');
    expect(entry).not.toHaveProperty('primaryMath');
    expect(JSON.stringify(entry.resultDocument)).not.toMatch(/actions|runtimeAdvisories/u);
    expect(readHistoryResult(entry)).toMatchObject({
      source: 'structured',
      outcome: {
        kind: 'success',
        canonicalResult: {
          title: '\\operatorname{coords}(A,b)',
          primaryMath: { canonicalLatex: 'c=\\begin{bmatrix}1\\\\2\\end{bmatrix}' },
        },
      },
    });
  });

  it('keeps Calculus screens and seeds and writes no fields for the removed workspaces', () => {
    const entry = buildHistoryDisplayEntry({
      outcome: canonicalResultFixture({
        outcomeKind: 'success',
        title: 'Indefinite integral',
        primaryMath: canonicalMathValue('\\frac{x^{2}}{2}+C'),
        warnings: [],
      }),
      inputLatex: '\\int x\\,dx',
      mode: 'calculus',
      context: { calculusScreen: 'indefiniteIntegral' },
      currentCalculusHistoryContext: () => ({}),
    });

    expect(entry).toMatchObject({ mode: 'calculus', calculusScreen: 'indefiniteIntegral' });
    for (const removed of ['calculateSeed', 'geometrySeed', 'trigSeed', 'statisticsSeed', 'matrixSeed', 'vectorSeed', 'equationSeed']) {
      expect(entry).not.toHaveProperty(removed);
    }
  });

  it('stores exact Table rows and never leaks transient commit context', () => {
    const tableResponse: TableResponse = {
      headers: ['x', '\\sqrt{x}'],
      rows: [
        { x: '-1', primary: 'undefined' },
        { x: '0', primary: '0' },
      ],
      warnings: ['Some sampled rows were outside the real domain.'],
    };
    const entry = buildHistoryDisplayEntry({
      outcome: {
        kind: 'success',
        canonicalResult: {
          version: 1,
          outcomeKind: 'success',
          title: 'Table',
          primaryMath: { canonicalLatex: '\\operatorname{Table}(\\sqrt{x})' },
          warnings: [...tableResponse.warnings],
          table: {
            headers: [...tableResponse.headers],
            rows: tableResponse.rows.map((row) => ({
              x: { canonicalLatex: row.x },
              primary: { canonicalLatex: row.primary },
            })),
          },
        },
      },
      inputLatex: '\\sqrt{x}',
      mode: 'table',
      context: {
        historyTicketId: 'ticket.private',
        historyLaunchOrder: 7,
        suppressDisplayCommit: true,
        tableResponse,
      },
      currentCalculusHistoryContext: () => ({}),
    });

    expect(readHistoryResult(entry).tableResponse).toEqual(tableResponse);
    expect(entry).not.toHaveProperty('historyTicketId');
    expect(entry).not.toHaveProperty('suppressDisplayCommit');
    expect(entry).not.toHaveProperty('tableResponse');
  });

  it('fails closed when native canonical structure is oversized', () => {
    expect(() => buildHistoryDisplayEntry({
      outcome: {
        kind: 'success',
        canonicalResult: {
          version: 1,
          outcomeKind: 'success',
          title: 'Large result',
          primaryMath: { canonicalLatex: 'x=1' },
          warnings: ['x'.repeat(641_000)],
        },
      },
      inputLatex: 'x=1',
      mode: 'equation',
      context: {},
      currentCalculusHistoryContext: () => ({}),
    })).toThrow('History success entries require native canonical result authority.');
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
