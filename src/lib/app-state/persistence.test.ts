// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import {
  DEFAULT_SETTINGS,
  type CalculatorMemorySnapshot,
} from '../../types/calculator';
import {
  appendHistoryEntry as appendHistoryEntryPersistence,
  bootApp as bootAppPersistence,
  clearCalculatorMemorySnapshot as clearCalculatorMemorySnapshotPersistence,
  clearHistoryEntries as clearHistoryEntriesPersistence,
  deleteHistoryEntry as deleteHistoryEntryPersistence,
  loadCalculatorMemorySnapshotWithCleanup as loadCalculatorMemorySnapshotWithCleanupPersistence,
  loadHistoryEntriesWithCleanup as loadHistoryEntriesWithCleanupPersistence,
  persistCalculatorMemorySnapshot as persistCalculatorMemorySnapshotPersistence,
  persistSettings as persistSettingsPersistence,
} from './persistence';
import {
  appendHistoryEntry,
  bootApp,
  clearCalculatorMemorySnapshot,
  clearHistoryEntries,
  deleteHistoryEntry,
  loadCalculatorMemorySnapshotWithCleanup,
  loadHistoryEntriesWithCleanup,
  persistCalculatorMemorySnapshot,
  persistSettings,
} from './tauri';

vi.mock('./tauri', () => ({
  appendHistoryEntry: vi.fn(),
  bootApp: vi.fn(),
  clearCalculatorMemorySnapshot: vi.fn(),
  clearHistoryEntries: vi.fn(),
  deleteHistoryEntry: vi.fn(),
  loadCalculatorMemorySnapshotWithCleanup: vi.fn(),
  loadHistoryEntriesWithCleanup: vi.fn(),
  persistCalculatorMemorySnapshot: vi.fn(),
  persistSettings: vi.fn(),
}));

describe('app-state persistence facade', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('delegates async persistence helpers without eager loading', async () => {
    const snapshot: CalculatorMemorySnapshot = {
      ansLatex: '4',
      currentMode: 'calculate',
      displayOutcome: null,
      history: [],
      savedAt: '2026-06-15T00:00:00.000Z',
      session: {},
      settings: DEFAULT_SETTINGS,
      variableMemory: [],
      version: 1 as const,
    };
    const loadedHistory = { entries: [], removedCount: 0, pendingNoticeCount: 0 };
    const loadedMemory = { snapshot, removedCount: 0, pendingNoticeCount: 0 };
    vi.mocked(bootApp).mockResolvedValue({
      historyCount: 0,
      settings: DEFAULT_SETTINGS,
      version: 'test',
    });
    vi.mocked(loadHistoryEntriesWithCleanup).mockResolvedValue(loadedHistory);
    vi.mocked(loadCalculatorMemorySnapshotWithCleanup).mockResolvedValue(loadedMemory);
    vi.mocked(persistSettings).mockResolvedValue(DEFAULT_SETTINGS);
    vi.mocked(persistCalculatorMemorySnapshot).mockResolvedValue(snapshot);
    vi.mocked(appendHistoryEntry).mockResolvedValue({ ok: true });
    vi.mocked(clearHistoryEntries).mockResolvedValue(undefined);
    vi.mocked(deleteHistoryEntry).mockResolvedValue(undefined);
    vi.mocked(clearCalculatorMemorySnapshot).mockResolvedValue(undefined);

    await expect(bootAppPersistence()).resolves.toEqual({
      historyCount: 0,
      settings: DEFAULT_SETTINGS,
      version: 'test',
    });
    await expect(loadHistoryEntriesWithCleanupPersistence()).resolves.toBe(loadedHistory);
    await expect(loadCalculatorMemorySnapshotWithCleanupPersistence()).resolves.toBe(loadedMemory);
    await expect(persistSettingsPersistence({ approxDigits: 8 })).resolves.toBe(DEFAULT_SETTINGS);
    await expect(persistCalculatorMemorySnapshotPersistence(snapshot)).resolves.toBe(snapshot);
    await expect(appendHistoryEntryPersistence(snapshot.history[0] ?? {
      id: 'history.1',
      inputLatex: '2+2',
      mode: 'calculate',
      resultLatex: '4',
      timestamp: '2026-06-15T00:00:00.000Z',
    })).resolves.toEqual({ ok: true });
    await expect(clearHistoryEntriesPersistence()).resolves.toBeUndefined();
    await expect(deleteHistoryEntryPersistence('history.1')).resolves.toBeUndefined();
    await expect(clearCalculatorMemorySnapshotPersistence()).resolves.toBeUndefined();

    expect(bootApp).toHaveBeenCalledTimes(1);
    expect(loadHistoryEntriesWithCleanup).toHaveBeenCalledTimes(1);
    expect(loadCalculatorMemorySnapshotWithCleanup).toHaveBeenCalledTimes(1);
    expect(persistSettings).toHaveBeenCalledWith({ approxDigits: 8 });
    expect(persistCalculatorMemorySnapshot).toHaveBeenCalledWith(snapshot);
    expect(appendHistoryEntry).toHaveBeenCalledTimes(1);
    expect(clearHistoryEntries).toHaveBeenCalledTimes(1);
    expect(deleteHistoryEntry).toHaveBeenCalledWith('history.1');
    expect(clearCalculatorMemorySnapshot).toHaveBeenCalledTimes(1);
  });
});
