// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  act,
  renderHook,
  waitFor,
} from '@testing-library/react';
import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import {
  DEFAULT_SETTINGS,
  type AppBootstrap,
  type CalculatorMemorySnapshot,
  type HistoryEntry,
  type Settings,
} from '../../types/calculator';
import {
  bootApp,
  clearCalculatorMemorySnapshot,
  loadCalculatorMemorySnapshotWithCleanup,
  loadHistoryEntriesWithCleanup,
  persistCalculatorMemorySnapshot,
  persistSettings,
  settingsOfOtherWindows,
} from '../../lib/app-state/persistence';
import { useAppPersistenceRuntime } from './useAppPersistenceRuntime';
import { historyEntryFixture } from '../../test-utils/history-result-document';

vi.mock('../../lib/app-state/persistence', () => ({
  HISTORY_CANONICAL_CLEANUP_NOTICE: (count: number) =>
    `${count} incompatible History ${count === 1 ? 'record was' : 'records were'} removed.`,
  acknowledgeResultCleanupNotice: vi.fn(),
  bootApp: vi.fn(),
  clearCalculatorMemorySnapshot: vi.fn(),
  loadCalculatorMemorySnapshotWithCleanup: vi.fn(),
  loadHistoryEntriesWithCleanup: vi.fn(),
  persistCalculatorMemorySnapshot: vi.fn(),
  persistSettings: vi.fn(),
  settingsOfOtherWindows: vi.fn(),
}));

function createHistoryEntry(id = 'history.1'): HistoryEntry {
  return historyEntryFixture({
    id,
    inputLatex: '2+2',
    mode: 'calculate',
    resultLatex: '4',
    timestamp: '2026-06-15T00:00:00.000Z',
  });
}

function createBootstrap(overrides: Partial<AppBootstrap> = {}): AppBootstrap {
  return {
    historyCount: 0,
    settings: DEFAULT_SETTINGS,
    version: 'test',
    ...overrides,
  };
}

function createSnapshot(overrides: Partial<CalculatorMemorySnapshot> = {}): CalculatorMemorySnapshot {
  return {
    ansLatex: '4',
    currentMode: 'calculate',
    displayOutcome: null,
    history: [],
    previousNonGuideMode: 'calculate',
    savedAt: '2026-06-15T00:00:00.000Z',
    session: {},
    settings: {
      ...DEFAULT_SETTINGS,
      calculatorMemoryEnabled: true,
    },
    variableMemory: [],
    version: 1,
    ...overrides,
  };
}

function createDelegates() {
  return {
    notify: vi.fn(),
    restoreLoadedHistory: vi.fn(),
    setSettings: vi.fn(),
    showAppNotice: vi.fn(),
  };
}

type Delegates = ReturnType<typeof createDelegates>;

function renderAppPersistenceRuntime(options: {
  delegates?: Delegates;
  settings?: Settings;
  history?: HistoryEntry[];
} = {}) {
  const delegates = options.delegates ?? createDelegates();
  const hook = renderHook(
    (props: { settings: Settings; history: HistoryEntry[] }) =>
      useAppPersistenceRuntime({
        history: props.history,
        notify: delegates.notify,
        restoreLoadedHistory: delegates.restoreLoadedHistory,
        setSettings: delegates.setSettings,
        settings: props.settings,
        showAppNotice: delegates.showAppNotice,
      }),
    {
      initialProps: {
        settings: options.settings ?? DEFAULT_SETTINGS,
        history: options.history ?? [],
      },
    },
  );

  return {
    delegates,
    hook,
  };
}

describe('useAppPersistenceRuntime', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(bootApp).mockResolvedValue(null as unknown as AppBootstrap);
    vi.mocked(loadHistoryEntriesWithCleanup).mockResolvedValue({ entries: [], removedCount: 0 });
    vi.mocked(loadCalculatorMemorySnapshotWithCleanup).mockResolvedValue({snapshot: null, removedCount: 0, pendingNoticeCount: 0});
    vi.mocked(persistCalculatorMemorySnapshot).mockImplementation(async (snapshot) => snapshot);
    vi.mocked(persistSettings).mockResolvedValue(DEFAULT_SETTINGS);
    vi.mocked(clearCalculatorMemorySnapshot).mockResolvedValue(undefined);
  });

  it('restores settings and History from saved calculator memory and drops its old workspace state', async () => {
    const savedHistory = [createHistoryEntry('history.saved')];
    // An older save: old Calculus's session, a stored variable, an answer and the Guide mode. None of it is read.
    const snapshot = createSnapshot({
      currentMode: 'guide',
      history: savedHistory,
      session: { calculus: { screen: 'indefiniteIntegral' } },
      variableMemory: [{
        name: 'a',
        numericValue: 5,
        updatedAt: '2026-06-15T00:00:00.000Z',
        valueLatex: '5',
      }],
    });
    const delegates = createDelegates();
    vi.mocked(bootApp).mockResolvedValue(createBootstrap({
      settings: {
        ...DEFAULT_SETTINGS,
        calculatorMemoryEnabled: true,
      },
    }));
    vi.mocked(loadCalculatorMemorySnapshotWithCleanup).mockResolvedValue({snapshot, removedCount: 0, pendingNoticeCount: 0});

    const { hook } = renderAppPersistenceRuntime({ delegates });

    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));

    expect(delegates.setSettings).toHaveBeenCalledWith(snapshot.settings);
    expect(delegates.restoreLoadedHistory).toHaveBeenCalledTimes(1);
    expect(delegates.restoreLoadedHistory).toHaveBeenCalledWith(savedHistory);
    expect(delegates.showAppNotice).not.toHaveBeenCalled();
  });

  it('falls back to bootstrap settings and loaded history when no saved memory is active', async () => {
    const loadedHistory = [createHistoryEntry()];
    const delegates = createDelegates();
    vi.mocked(bootApp).mockResolvedValue(createBootstrap());
    vi.mocked(loadHistoryEntriesWithCleanup).mockResolvedValue({
      entries: loadedHistory,
      removedCount: 0,
    });

    const { hook } = renderAppPersistenceRuntime({ delegates });

    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));

    expect(delegates.setSettings).toHaveBeenCalledWith(DEFAULT_SETTINGS);
    expect(delegates.restoreLoadedHistory).toHaveBeenCalledWith(loadedHistory);
  });

  it('notifies once when incompatible persisted History rows are cleaned', async () => {
    const delegates = createDelegates();
    vi.mocked(bootApp).mockResolvedValue(createBootstrap());
    vi.mocked(loadHistoryEntriesWithCleanup).mockResolvedValue({
      entries: [createHistoryEntry()],
      removedCount: 2,
    });

    const { hook } = renderAppPersistenceRuntime({ delegates });
    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));

    expect(delegates.showAppNotice).toHaveBeenCalledTimes(1);
    expect(delegates.showAppNotice).toHaveBeenCalledWith(
      '2 incompatible History records were removed.',
    );
  });

  it('restores cleaned calculator memory and reports its removed results once', async () => {
    const delegates = createDelegates();
    const snapshot = createSnapshot({ ansLatex: '0', displayOutcome: null });
    vi.mocked(loadCalculatorMemorySnapshotWithCleanup).mockResolvedValue({snapshot, removedCount: 1, pendingNoticeCount: 1});
    const { hook } = renderAppPersistenceRuntime({ delegates });
    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));
    expect(delegates.restoreLoadedHistory).toHaveBeenCalledWith(snapshot.history);
    expect(delegates.showAppNotice).toHaveBeenCalledTimes(1);
    expect(delegates.showAppNotice).toHaveBeenCalledWith('1 incompatible History record was removed.');
  });

  it('persists settings only after the hydrated settings baseline is established', async () => {
    const { hook } = renderAppPersistenceRuntime();

    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));
    expect(persistSettings).not.toHaveBeenCalled();

    hook.rerender({
      settings: {
        ...DEFAULT_SETTINGS,
        approxDigits: DEFAULT_SETTINGS.approxDigits + 2,
      },
      history: [],
    });

    await waitFor(() =>
      expect(persistSettings).toHaveBeenCalledWith({
        ...DEFAULT_SETTINGS,
        approxDigits: DEFAULT_SETTINGS.approxDigits + 2,
      }),
    );
  });

  it('saves only settings and History into calculator memory', async () => {
    const settings = { ...DEFAULT_SETTINGS, calculatorMemoryEnabled: true };
    const history = [createHistoryEntry('history.kept')];
    const { hook } = renderAppPersistenceRuntime({ settings, history });
    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));

    window.dispatchEvent(new Event('beforeunload'));

    await waitFor(() => expect(persistCalculatorMemorySnapshot).toHaveBeenCalled());
    expect(vi.mocked(persistCalculatorMemorySnapshot).mock.lastCall?.[0]).toMatchObject({
      version: 1,
      settings,
      history,
      variableMemory: [],
      ansLatex: '0',
      displayOutcome: null,
      session: {},
    });
  });

  it('takes over the settings another window saved, once they differ', async () => {
    const delegates = createDelegates(); const { hook } = renderAppPersistenceRuntime({ delegates }); await waitFor(() => expect(hook.result.current.hydrated).toBe(true));
    delegates.setSettings.mockClear(); const saved = (key: string) => act(async () => { window.dispatchEvent(new StorageEvent('storage', { key })); });
    vi.mocked(settingsOfOtherWindows).mockResolvedValue({ ...DEFAULT_SETTINGS }); await saved('state'); expect(settingsOfOtherWindows).toHaveBeenLastCalledWith('state');
    vi.mocked(settingsOfOtherWindows).mockResolvedValue(null); await saved('another'); expect(delegates.setSettings).not.toHaveBeenCalled();
    const theirs = { ...DEFAULT_SETTINGS, rememberTabs: false };
    vi.mocked(settingsOfOtherWindows).mockResolvedValue(theirs); await saved('state'); expect(delegates.setSettings).toHaveBeenCalledExactlyOnceWith(theirs);
  });

  it('resets calculator memory and says so', async () => {
    const delegates = createDelegates();
    const { hook } = renderAppPersistenceRuntime({ delegates });
    await waitFor(() => expect(hook.result.current.hydrated).toBe(true));

    act(() => {
      hook.result.current.resetCalculatorMemory();
    });

    expect(clearCalculatorMemorySnapshot).toHaveBeenCalledTimes(1);
    expect(delegates.notify).toHaveBeenCalledWith('Calculator memory reset');
  });
});
