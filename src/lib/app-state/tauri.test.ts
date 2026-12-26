// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { DEFAULT_SETTINGS, type CalculatorMemorySnapshot, type HistoryEntry } from '../../types/calculator';
import {
  HISTORY_ENTRY_MAX_SERIALIZED_BYTES,
  LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY,
  WEB_PREVIEW_APP_STATE_STORAGE_KEY,
  appendHistoryEntry,
  bootApp,
  clearCalculatorMemorySnapshot,
  clearHistoryEntries,
  deleteHistoryEntry,
  loadCalculatorMemorySnapshotWithCleanup,
  loadHistoryEntriesWithCleanup,
  persistCalculatorMemorySnapshot,
  persistSettings,
  settingsOfOtherWindows,
} from './tauri';
import { fixtureMath, historyResultDocument } from '../../test-utils/history-result-document';
import { HISTORY_RETIREMENT_WIPE_KEY } from './history-retirement-wipe';
import { canonicalDocumentFixture, mathValue } from '../../test-utils/canonical-result-current-fixture';

/** Read helpers over the loaders the app uses. */
async function loadHistoryEntries() {
  return (await loadHistoryEntriesWithCleanup()).entries;
}

async function loadCalculatorMemorySnapshot() {
  return (await loadCalculatorMemorySnapshotWithCleanup()).snapshot;
}

class MemoryStorage {
  private values = new Map<string, string>();

  getItem(key: string) {
    return this.values.get(key) ?? null;
  }

  setItem(key: string, value: string) {
    this.values.set(key, value);
  }

  removeItem(key: string) {
    this.values.delete(key);
  }

  clear() {
    this.values.clear();
  }
}

function createHistoryEntry(id: string): HistoryEntry {
  return {
    id,
    mode: 'calculate',
    inputLatex: `${id}+1`,
    resultDocument: historyResultDocument(`${id}+1`),
    timestamp: `2026-05-25T00:00:${id.padStart(2, '0')}Z`,
  };
}

function createTypedHistoryEntry(id: string): HistoryEntry {
  return {
    id,
    mode: 'calculate',
    inputLatex: `${id}+1`,
    resultDocument: canonicalDocumentFixture({
      outcomeKind: 'success',
      title: 'Typed result',
      primary: { kind: 'math', value: mathValue('2', 2) },
      request: { kind: 'math', value: mathValue('1+1', ['Add', 1, 1]) },
      warnings: [],
    }),
    timestamp: '2026-07-14T00:00:00.000Z',
  };
}

function createAngleHistoryEntry(id: string): HistoryEntry {
  return {
    id,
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
  };
}

function createRichHistoryEntry(): HistoryEntry & {
  futureHistoryExtension: { version: number; payload: string[] };
} {
  return {
    id: 'history.rich.1',
    mode: 'equation',
    inputLatex: 'x+y=3, x-y=-1',
    historyLaunchOrder: 7,
    runtimeElapsedMs: 42,
    replaySnapshot: {
      version: 1,
      ansLatex: '5',
      outputStyle: 'both',
      mathNotationDisplay: 'rendered',
      historyPageNotationMode: 'latex',
      symbolicDisplayMode: 'powers',
      flattenNestedRootsWhenSafe: false,
      approxDigits: 12,
      numericNotationMode: 'scientific',
      scientificNotationStyle: 'e',
      detailedFactsEnabled: true,
    },
    resultDocument: {
      version: 7,
      outcomeKind: 'success',
      title: 'Solved system',
      primary: { kind: 'math', value: fixtureMath('(x,y)=(1,2)') },
      supplements: [
        { role: 'general', presentationLatex: 'x=1', math: fixtureMath('x=1') },
        { role: 'general', presentationLatex: 'y=2', math: fixtureMath('y=2') },
      ],
      approximations: { primary: '(1.0, 2.0)' },
      details: [{
        title: 'Verification',
        lines: [[{ kind: 'math', math: fixtureMath('x+y=3') }]],
      }],
      systemReadback: {
        variables: [fixtureMath('x'), fixtureMath('y')],
        rows: [{
          values: [fixtureMath('1'), fixtureMath('2')],
          approxText: '(1.0, 2.0)',
        }],
        label: 'Solution',
        source: 'linear-system',
      },
      metadata: {
        resolvedInput: fixtureMath('x+y=3, x-y=-1'),
        answerDomain: 'complex',
        solutionKind: 'exact-symbolic',
        variableSubstitutions: [{
          name: 'a',
          value: fixtureMath('2'),
          numericValue: 2,
        }],
      },
      warnings: [],
    },
    timestamp: '2026-07-11T00:00:00.000Z',
    futureHistoryExtension: {
      version: 2,
      payload: ['kept', 'verbatim'],
    },
  };
}

describe('web-preview app-state persistence', () => {
  let storage: MemoryStorage;

  beforeEach(() => {
    storage = new MemoryStorage();
    // These tests cover ordinary loading; the one-time retirement wipe has its own tests.
    storage.setItem(HISTORY_RETIREMENT_WIPE_KEY, 'done');
    vi.stubGlobal('window', {
      localStorage: storage,
    });
  });

  it('gives the settings another window saved, and nothing for any other change', async () => {
    await persistSettings({ approxDigits: 7, rememberTabs: false }); const key = 'rezanova-cas:app-state:v1';
    expect(settingsOfOtherWindows(key)).toMatchObject({ approxDigits: 7, rememberTabs: false });
    expect(settingsOfOtherWindows('other')).toBeNull(); expect(settingsOfOtherWindows(null)).toBeNull();
    window.localStorage.setItem(key, '{'); expect(settingsOfOtherWindows(key)).toBeNull(); window.localStorage.removeItem(key); expect(settingsOfOtherWindows(key)).toBeNull();
  });

  it('clears all stored History once when Equation is upgraded, then loads normally', async () => {
    storage.removeItem(HISTORY_RETIREMENT_WIPE_KEY);
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      currentMode: 'calculate',
      settings: DEFAULT_SETTINGS,
      history: [{ id: 'old', future: true }, { id: 'older' }],
      variableMemory: [],
      calculatorMemory: null,
    }));

    await expect(loadHistoryEntriesWithCleanup()).resolves.toMatchObject({ entries: [], retirementWipedCount: 2 });
    const stored = JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}') as { history: unknown[] };
    expect(stored.history).toEqual([]);
    expect(storage.getItem(HISTORY_RETIREMENT_WIPE_KEY)).toBe('done');
    const again = await loadHistoryEntriesWithCleanup();
    expect(again.retirementWipedCount).toBeUndefined();
  });

  it('reads state saved under the pre-rename key and moves it on the next save', async () => {
    storage.setItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      settings: { ...DEFAULT_SETTINGS, approxDigits: 9 }, history: [], calculatorMemory: null,
    }));
    await expect(bootApp()).resolves.toMatchObject({ settings: { approxDigits: 9 } });
    expect(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY)).toBeNull();
    await persistSettings({ approxDigits: 7 });
    expect(storage.getItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY)).toBeNull();
    expect(JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}')).toMatchObject({ settings: { approxDigits: 7 } });
  });

  it('prefers the new key when both keys hold state, and drops corrupt pre-rename state', async () => {
    const state = (approxDigits: number) => JSON.stringify({ settings: { ...DEFAULT_SETTINGS, approxDigits }, history: [], calculatorMemory: null });
    storage.setItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY, state(9));
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, state(7));
    await expect(bootApp()).resolves.toMatchObject({ settings: { approxDigits: 7 } });
    storage.clear();
    storage.setItem(HISTORY_RETIREMENT_WIPE_KEY, 'done');
    storage.setItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY, '{not json');
    await expect(bootApp()).resolves.toMatchObject({ settings: DEFAULT_SETTINGS });
    expect(storage.getItem(LEGACY_WEB_PREVIEW_APP_STATE_STORAGE_KEY)).toBeNull();
  });

  it('ignores an older state\'s retired mode and variables, and drops them on the next save', async () => {
    // OLD-CODE-REMOVAL (2026-12-04) retired the calculator shell's saved mode and stored variables.
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      currentMode: 'calculus',
      settings: DEFAULT_SETTINGS,
      history: [createHistoryEntry('1')],
      variableMemory: [{ name: 'a', valueLatex: '5', numericValue: 5 }],
      calculatorMemory: null,
    }));
    await expect(bootApp()).resolves.toEqual({ settings: DEFAULT_SETTINGS, historyCount: 1, version: 'web-preview' });
    await persistSettings({ approxDigits: 7 });
    const stored = JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}');
    expect(stored).not.toHaveProperty('currentMode');
    expect(stored).not.toHaveProperty('variableMemory');
    expect(await loadHistoryEntries()).toEqual([createHistoryEntry('1')]);
  });

  it('does not report the retirement wipe when there was no History to clear', async () => {
    storage.removeItem(HISTORY_RETIREMENT_WIPE_KEY);
    await expect(loadHistoryEntriesWithCleanup()).resolves.toMatchObject({ entries: [], retirementWipedCount: 0 });
  });

  it('persists and clears current results as supported history rather than opaque future data', async () => {
    const entry: HistoryEntry = {
      id: 'current-contract', mode: 'calculate', inputLatex: '1+1',
      resultDocument: { version: 7, outcomeKind: 'success', title: 'Current answer',
        primary: { kind: 'math', value: { canonicalLatex: '2', mathJson: 2 } }, warnings: [] },
      timestamp: '2026-10-06T00:00:00.000Z',
    };
    expect(await appendHistoryEntry(entry)).toEqual({ ok: true });
    expect(await loadHistoryEntries()).toEqual([entry]);
    await clearHistoryEntries();
    expect(await loadHistoryEntries()).toEqual([]);
    const stored = JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}');
    expect(stored.history).toEqual([]);
  });

  it('persists settings, history and calculator memory', async () => {
    const settings = await persistSettings({
      languageCode: 'en',
      calculatorMemoryAutosaveMode: 'interval',
      calculatorMemoryAutosaveIntervalSeconds: 5,
    });
    await appendHistoryEntry(createHistoryEntry('1'));

    const snapshot: CalculatorMemorySnapshot = {
      version: 1,
      savedAt: '2026-05-25T00:00:00Z',
      currentMode: 'equation',
      previousNonGuideMode: 'equation',
      settings,
      history: [createHistoryEntry('1')],
      variableMemory: [{ name: 'a', valueLatex: '5', numericValue: 5 }],
      ansLatex: '6',
      displayOutcome: { kind: 'success', title: 'Result', warnings: [], exactLatex: '6' },
      session: { equation: { latex: 'x+1=2', screen: 'symbolic' } },
    };
    await persistCalculatorMemorySnapshot(snapshot);

    expect(await bootApp()).toMatchObject({ historyCount: 1 });
    expect((await bootApp()).settings.calculatorMemoryAutosaveIntervalSeconds).toBe(20);
    expect((await bootApp()).settings.languageCode).toBe('en');
    expect(await loadHistoryEntries()).toHaveLength(1);
    expect(await loadCalculatorMemorySnapshot()).toMatchObject({
      ansLatex: '6',
      currentMode: 'calculate',
      displayOutcome: null,
      session: {},
    });
  });

  it('preserves every HistoryEntry field and unknown extensions across browser reload and Calculator Memory', async () => {
    const entry = createRichHistoryEntry();
    expect(await appendHistoryEntry(entry)).toEqual({ ok: true });
    expect(await loadHistoryEntries()).toEqual([entry]);

    const reloadedState = JSON.parse(
      storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}',
    ) as { history?: unknown[] };
    expect(reloadedState.history).toEqual([entry]);
    expect(await loadHistoryEntries()).toEqual([entry]);

    await persistCalculatorMemorySnapshot({
      version: 1,
      savedAt: '2026-07-11T00:01:00.000Z',
      currentMode: 'equation',
      previousNonGuideMode: 'equation',
      settings: DEFAULT_SETTINGS,
      history: [entry],
      variableMemory: [],
      ansLatex: '1',
      displayOutcome: null,
      session: {},
    });

    expect((await loadCalculatorMemorySnapshot())?.history).toEqual([entry]);
  });

  it('loads older rows and settings that carry fields G1 STRIP1 and OLD-CODE-REMOVAL removed, dropping those fields', async () => {
    const entry = createRichHistoryEntry();
    const oldRow = {
      ...entry,
      calculusScreen: 'odeNumericIvp',
      calculusSeed: {
        rhsLatex: 'x+y',
        x0: '0',
        y0: '1',
        xEnd: '2',
        step: '0.1',
        method: 'rk4',
      },
      calculateScreen: 'limit',
      calculateSeed: { bodyLatex: '1/x', target: '0', direction: 'left', targetKind: 'finite' },
      geometryScreen: 'rectangle',
      geometrySeed: {
        screen: 'rectangle',
        request: { kind: 'rectangle', widthLatex: '3', heightLatex: '4' },
      },
      trigScreen: 'periodPhase',
      trigSeed: {
        screen: 'periodPhase',
        request: {
          kind: 'periodPhase',
          expressionLatex: '\\sin(x)',
          variable: 'x',
          angleUnit: 'rad',
        },
      },
      statisticsScreen: 'regression',
      statisticsSeed: {
        screen: 'regression',
        request: {
          kind: 'regression',
          points: [{ x: '1', y: '2' }, { x: '2', y: '4' }],
        },
        workingSource: 'dataset',
      },
      matrixSeed: {
        operation: 'rankA',
        matrixA: [[1, 2], [2, 4]],
        editorExpressionLatex: '\\operatorname{rank}(A)',
      },
      vectorSeed: {
        operation: 'normA',
        vectorA: [3, 4],
        angleUnit: 'rad',
        editorExpressionLatex: '\\operatorname{norm}(u)',
      },
      equationScreen: 'symbolic',
      equationSeed: {
        screen: 'symbolic',
        equationLatex: 'x+y=3, x-y=-1',
        equationSolveTarget: 'x',
        numericInterval: { start: '-10', end: '10', subdivisions: 40 },
        complexRegion: { reMin: '-2', reMax: '2', imMin: '-2', imMax: '2' },
      },
      equationSolveTarget: 'x',
      equationAnswerMode: 'exact',
      equationDomainIntent: 'complex',
      complexExactForm: 'rectangular',
      numericInterval: { start: '-10', end: '10', subdivisions: 40 },
      replaySnapshot: {
        ...entry.replaySnapshot,
        historyInspectorNotationMode: 'plainText',
        angleUnit: 'rad',
        equationAnswerMode: 'exact',
        equationDomainIntent: 'complex',
        complexExactForm: 'rectangular',
      },
    };
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      currentMode: 'calculate',
      settings: {
        ...DEFAULT_SETTINGS,
        angleUnit: 'grad',
        equationAnswerMode: 'isolate',
        equationDomainIntent: 'complex',
        complexExactForm: 'cis',
        autoSwitchToEquation: true,
      },
      history: [oldRow],
      variableMemory: [],
      calculatorMemory: null,
    }));

    expect(await loadHistoryEntries()).toEqual([entry]);
    const rewritten = JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}') as { history: unknown[] };
    expect(rewritten.history).toEqual([entry]);
    expect((await bootApp()).settings).toEqual(DEFAULT_SETTINGS);
  });

  it('removes old Calculus rows on load and counts them for the notice', async () => {
    const entry = createRichHistoryEntry();
    const calculusRow = { ...entry, id: 'history.old-calculus.1', mode: 'calculus' };
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      currentMode: 'calculus',
      settings: DEFAULT_SETTINGS,
      history: [calculusRow, entry],
      variableMemory: [],
      calculatorMemory: null,
    }));

    const loaded = await loadHistoryEntriesWithCleanup();
    expect(loaded.entries).toEqual([entry]);
    expect(loaded.removedCount).toBe(1);
    expect((await bootApp()).settings).toEqual(DEFAULT_SETTINGS);
  });

  it('round-trips current answers of each ordinary kind byte for byte', async () => {
    const rich = createRichHistoryEntry();
    const typed = createTypedHistoryEntry('history.typed.1');
    const angle = createAngleHistoryEntry('history.angle.1');
    expect(await appendHistoryEntry(rich)).toEqual({ ok: true });
    expect(await appendHistoryEntry(typed)).toEqual({ ok: true });
    expect(await appendHistoryEntry(angle)).toEqual({ ok: true });

    expect(await loadHistoryEntries()).toEqual([rich, typed, angle]);
    const stored = JSON.parse(
      storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}',
    ) as { history: unknown[] };
    expect(stored.history).toEqual([rich, typed, angle]);
  });

  it('reports invalid, oversized, and unavailable History persistence without discarding session ownership', async () => {
    expect(await appendHistoryEntry({
      id: 'invalid',
      mode: 'calculate',
      inputLatex: '1+1',
    } as HistoryEntry)).toEqual({ ok: false, reason: 'invalid' });

    expect(await appendHistoryEntry({
      ...createHistoryEntry('invalid-structured'),
      resultDocument: { version: 2, title: 'Future shape' },
    } as unknown as HistoryEntry)).toEqual({ ok: false, reason: 'invalid' });

    // A retired result format is refused, however small (CANONICAL-RESULT-RETIREMENT1).
    expect(await appendHistoryEntry({
      ...createHistoryEntry('retired-format'),
      resultDocument: { version: 1, outcomeKind: 'success', title: 'V1', primaryMath: { canonicalLatex: '1' }, warnings: [] },
    } as unknown as HistoryEntry)).toEqual({ ok: false, reason: 'invalid' });

    // An entry over the size cap is refused; there is no smaller stored form.
    const large = createHistoryEntry('large');
    large.inputLatex = 'x'.repeat(1_760_000);
    large.resultDocument = historyResultDocument('1', { overrides: { primary: { kind: 'math', value: { canonicalLatex: '1', mathJson: 'x'.repeat(300_000) } } } });
    expect(await appendHistoryEntry(large)).toEqual({ ok: false, reason: 'over-size' });

    expect(await appendHistoryEntry({
      ...createHistoryEntry('oversized'),
      inputLatex: 'x'.repeat(HISTORY_ENTRY_MAX_SERIALIZED_BYTES),
    })).toEqual({ ok: false, reason: 'over-size' });

    expect(await appendHistoryEntry({
      ...createTypedHistoryEntry('oversized-v2'),
      inputLatex: 'x'.repeat(HISTORY_ENTRY_MAX_SERIALIZED_BYTES),
    })).toEqual({ ok: false, reason: 'over-size' });

    expect(await appendHistoryEntry({
      ...createAngleHistoryEntry('oversized-v3'),
      inputLatex: 'x'.repeat(HISTORY_ENTRY_MAX_SERIALIZED_BYTES),
    })).toEqual({ ok: false, reason: 'over-size' });

    vi.spyOn(storage, 'setItem').mockImplementation(() => {
      throw new Error('storage unavailable');
    });
    expect(await appendHistoryEntry(createHistoryEntry('unavailable'))).toEqual({
      ok: false,
      reason: 'unavailable',
    });
  });

  it('trims and clears persisted history', async () => {
    for (let index = 0; index < 85; index += 1) {
      await appendHistoryEntry(createHistoryEntry(`${index}`));
    }

    const entries = await loadHistoryEntries();
    expect(entries).toHaveLength(80);
    expect(entries[0].id).toBe('5');

    await clearHistoryEntries();
    expect(await loadHistoryEntries()).toEqual([]);
  });

  it('deletes one persisted history entry by id', async () => {
    await appendHistoryEntry(createHistoryEntry('1'));
    await appendHistoryEntry(createHistoryEntry('2'));

    await deleteHistoryEntry('1');

    expect(await loadHistoryEntries()).toEqual([createHistoryEntry('2')]);
  });

  it('drops invalid history rows and survives corrupt state', async () => {
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      currentMode: 'calculate',
      settings: DEFAULT_SETTINGS,
      history: [createHistoryEntry('1'), { id: 'bad' }],
      variableMemory: [],
      calculatorMemory: {
        version: 1,
        savedAt: '2026-05-25T00:00:00Z',
        currentMode: 'calculate',
        settings: DEFAULT_SETTINGS,
        history: [
          createHistoryEntry('1'),
          { id: 'legacy-null-optionals', mode: 'calculate', inputLatex: '2+2', resultLatex: null },
        ],
        variableMemory: [],
        ansLatex: '4',
        session: { calculate: { latex: '2+2' } },
      },
    }));

    expect(await loadHistoryEntries()).toEqual([createHistoryEntry('1')]);
    expect(await loadCalculatorMemorySnapshot()).toMatchObject({
      ansLatex: '0',
      history: [createHistoryEntry('1')],
      displayOutcome: null,
      session: {},
    });

    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, '{bad json');
    expect(await bootApp()).toEqual({ settings: DEFAULT_SETTINGS, historyCount: 0, version: 'web-preview' });
  });

  it('cleans only incompatible memory results, invalidates dependent Ans and preserves drafts and settings', async () => {
    const valid = createTypedHistoryEntry('deferred-result');
    const bad = { ...valid, id: 'invalid-result', resultDocument: { version: 7 } };
    const settings = { ...DEFAULT_SETTINGS, approxDigits: 9 };
    const raw = { settings, currentMode: 'calculate', history: [valid], variableMemory: [],
      calculatorMemory: { version: 1, savedAt: '2026-10-06T00:00:00Z', settings,
        history: [valid, bad], variableMemory: [], ansLatex: '99', displayOutcome: {kind: 'success', canonicalResult: bad.resultDocument}, session: {} } };
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify(raw));
    storage.setItem('rezanova.new-integration.drafts.v1', 'integration draft');
    storage.setItem('rezanova.new-equation.drafts.v1', 'equation draft');
    storage.setItem('notebook-document', 'notebook content');
    const first = await loadCalculatorMemorySnapshotWithCleanup();
    expect(first).toMatchObject({removedCount: 1, snapshot: {history: [valid], ansLatex: '0', displayOutcome: null, settings}});
    expect(await loadCalculatorMemorySnapshotWithCleanup()).toEqual({...first, removedCount: 0});
    expect(await loadHistoryEntries()).toEqual([valid]);
    expect((await bootApp()).settings).toEqual(settings);
    expect(storage.getItem('rezanova.new-integration.drafts.v1')).toBe('integration draft');
    expect(storage.getItem('rezanova.new-equation.drafts.v1')).toBe('equation draft');
    expect(storage.getItem('notebook-document')).toBe('notebook content');
  });

  it('counts History and memory cleanups fully whichever loader writes back first', async () => {
    // The app loads both at once; each cleanup writes back only its own field, so neither hides the other's count.
    const valid = createTypedHistoryEntry('current-result');
    const retired = { ...valid, id: 'retired-result', resultDocument: { ...valid.resultDocument, version: 2 } };
    const bad = { ...valid, id: 'invalid-result', resultDocument: { version: 7 } };
    const seed = () => storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      settings: DEFAULT_SETTINGS, history: [retired, valid],
      calculatorMemory: { version: 1, savedAt: '2026-10-06T00:00:00Z', settings: DEFAULT_SETTINGS,
        history: [retired, valid, bad], variableMemory: [], ansLatex: '99', displayOutcome: null, session: {} },
    }));
    const stored = () => JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}') as {
      history: { id: string }[]; calculatorMemory: { history: { id: string }[] } };

    seed();
    expect((await loadHistoryEntriesWithCleanup()).removedCount).toBe(1);
    expect((await loadCalculatorMemorySnapshotWithCleanup()).removedCount).toBe(2);
    seed();
    expect((await loadCalculatorMemorySnapshotWithCleanup()).removedCount).toBe(2);
    expect((await loadHistoryEntriesWithCleanup()).removedCount).toBe(1);
    expect(stored().history.map((row) => row.id)).toEqual(['current-result']);
    expect(stored().calculatorMemory.history.map((row) => row.id)).toEqual(['current-result']);
  });

  it('can repeat memory cleanup after an interrupted atomic storage replacement', async () => {
    const raw = JSON.stringify({ settings: DEFAULT_SETTINGS, history: [], calculatorMemory: {
      version: 1, savedAt: '2026-10-06T00:00:00Z', settings: DEFAULT_SETTINGS,
      history: [{id: 'bad'}], variableMemory: [], ansLatex: '99', session: {},
    }});
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, raw);
    const write = vi.spyOn(storage, 'setItem').mockImplementationOnce(() => { throw Error('Interrupted write'); });
    await expect(loadCalculatorMemorySnapshotWithCleanup()).rejects.toThrow('Interrupted write');
    expect(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY)).toBe(raw);
    write.mockRestore();
    expect(await loadCalculatorMemorySnapshotWithCleanup()).toMatchObject({removedCount: 1, snapshot: {ansLatex: '0', history: []}});
    expect(await loadCalculatorMemorySnapshotWithCleanup()).toMatchObject({removedCount: 0});
  });

  it('removes rows of a retired format once, with the notice, and keeps newer versions verbatim outside retention', async () => {
    const future = {
      id: 'future-result-v8',
      mode: 'calculate',
      inputLatex: 'future()',
      resultDocument: { version: 8, title: 'Future result', payload: ['kept', 'verbatim'] },
      timestamp: '2026-07-12T00:00:00.000Z',
    };
    const retiredV1 = { id: 'retired-v1', mode: 'calculate', inputLatex: '2+2', timestamp: '2026-07-10T00:00:00.000Z',
      resultDocument: { version: 1, outcomeKind: 'success', title: 'V1', primaryMath: { canonicalLatex: '4', mathJson: 4 }, warnings: [] } };
    const retiredV6 = { ...createHistoryEntry('retired-v6'), resultDocument: { ...historyResultDocument('4'), version: 6 } };
    storage.setItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY, JSON.stringify({
      currentMode: 'calculate',
      settings: DEFAULT_SETTINGS,
      history: [
        future,
        { id: 'legacy', mode: 'calculate', inputLatex: '2+2', resultLatex: '4', timestamp: '2026-07-10T00:00:00.000Z' },
        retiredV1,
        retiredV6,
        ...Array.from({ length: 41 }, (_, index) => createHistoryEntry(String(index))),
        createTypedHistoryEntry('mixed-typed'),
        ...Array.from({ length: 41 }, (_, index) => createHistoryEntry(String(index + 41))),
      ],
      variableMemory: [],
      calculatorMemory: null,
    }));

    const loaded = await loadHistoryEntriesWithCleanup();
    expect(loaded.removedCount).toBe(3);
    expect(loaded.entries).toHaveLength(80);
    expect(loaded.entries[0]?.id).toBe('3');
    expect(loaded.entries.some((entry) => entry.id === 'mixed-typed')).toBe(true);

    const stored = JSON.parse(storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}') as {
      history: unknown[];
    };
    expect(stored.history).toContainEqual(future);
    expect(stored.history).toHaveLength(81);
    await expect(loadHistoryEntriesWithCleanup()).resolves.toMatchObject({ removedCount: 0 });

    await clearHistoryEntries();
    expect(await loadHistoryEntries()).toEqual([]);
    const afterClear = JSON.parse(
      storage.getItem(WEB_PREVIEW_APP_STATE_STORAGE_KEY) ?? '{}',
    ) as { history: unknown[] };
    expect(afterClear.history).toEqual([future]);
  });

  it('clears calculator memory without clearing settings or history', async () => {
    await persistSettings({ approxDigits: 11 });
    await appendHistoryEntry(createHistoryEntry('1'));
    await persistCalculatorMemorySnapshot({
      version: 1,
      savedAt: '2026-05-25T00:00:00Z',
      currentMode: 'calculate',
      settings: { ...DEFAULT_SETTINGS, approxDigits: 11 },
      history: [createHistoryEntry('1')],
      variableMemory: [],
      ansLatex: '2',
      session: { calculate: { latex: '1+1' } },
    });

    await clearCalculatorMemorySnapshot();

    expect(await loadCalculatorMemorySnapshot()).toBeNull();
    expect((await bootApp()).settings.approxDigits).toBe(11);
    expect(await loadHistoryEntries()).toHaveLength(1);
  });
});
