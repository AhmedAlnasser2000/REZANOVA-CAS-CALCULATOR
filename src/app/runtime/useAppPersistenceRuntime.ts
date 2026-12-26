// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type Dispatch,
  type SetStateAction,
} from 'react';
import {
  HISTORY_CANONICAL_CLEANUP_NOTICE,
  HISTORY_RETIREMENT_WIPE_NOTICE,
  acknowledgeResultCleanupNotice,
  bootApp,
  clearCalculatorMemorySnapshot,
  loadCalculatorMemorySnapshotWithCleanup,
  loadHistoryEntriesWithCleanup,
  persistSettings,
  settingsOfOtherWindows,
} from '../../lib/app-state/persistence';
import type {
  CalculatorMemorySnapshot,
  HistoryEntry,
  Settings,
} from '../../types/calculator';
import { useCalculatorMemoryPersistence } from './useCalculatorMemoryPersistence';

const CALCULATOR_MEMORY_VERSION = 1 as const;

type UseAppPersistenceRuntimeOptions = {
  history: HistoryEntry[];
  /** A short notice that clears itself. */
  notify: (notice: string) => void;
  restoreLoadedHistory: (history: HistoryEntry[]) => void;
  /** An app-level notice shown above every page until dismissed. */
  showAppNotice: (notice: string) => void;
  setSettings: Dispatch<SetStateAction<Settings>>;
  settings: Settings;
};

/**
 * Loads and saves the app's settings and History. Saved calculator memory keeps its version-1 format, but since
 * OLD-CODE-REMOVAL (2026-12-04) only its settings and History are read: the saved mode, variables, answer, result and
 * workspace session (old Calculus and the calculator Guide) are dropped on load, and new saves leave them empty.
 */
export function useAppPersistenceRuntime(options: UseAppPersistenceRuntimeOptions) {
  const optionsRef = useRef(options);
  useEffect(() => {
    optionsRef.current = options;
  });

  const [hydrated, setHydrated] = useState(false);
  const settingsReadyRef = useRef(false);

  const buildCalculatorMemorySnapshot = useCallback((): CalculatorMemorySnapshot => {
    const { history, settings } = optionsRef.current;
    return {
      version: CALCULATOR_MEMORY_VERSION,
      savedAt: new Date().toISOString(),
      // The version-1 format requires a mode; no workspace reads it any more.
      currentMode: 'calculate',
      settings,
      history,
      variableMemory: [],
      ansLatex: '0',
      displayOutcome: null,
      session: {},
    };
  }, []);

  const restoreCalculatorMemorySnapshot = useCallback((snapshot: CalculatorMemorySnapshot) => {
    optionsRef.current.setSettings(snapshot.settings);
    optionsRef.current.restoreLoadedHistory(snapshot.history);
  }, []);

  const {
    markDirty: markCalculatorMemoryDirty,
    restoreFromSnapshot: restoreCalculatorMemoryFromSnapshot,
    cancelScheduledSave: cancelScheduledCalculatorMemorySave,
    noteMemoryCleared: noteCalculatorMemoryCleared,
  } = useCalculatorMemoryPersistence({
    hydrated,
    settings: options.settings,
    buildSnapshot: buildCalculatorMemorySnapshot,
    restoreSnapshot: restoreCalculatorMemorySnapshot,
  });

  useEffect(() => {
    let cancelled = false;

    void (async () => {
      try {
        const [bootstrap, loadedHistory, loadedMemory] = await Promise.all([
          bootApp().catch(() => null),
          loadHistoryEntriesWithCleanup().catch(() => ({
            entries: [] as HistoryEntry[],
            removedCount: 0,
            pendingNoticeCount: 0,
          })),
          loadCalculatorMemorySnapshotWithCleanup().catch(() => ({ snapshot: null, removedCount: 0, pendingNoticeCount: 0 })),
        ]);
        if (cancelled) {
          return;
        }

        const savedMemory = loadedMemory.snapshot;
        if ((savedMemory?.settings.calculatorMemoryEnabled ?? bootstrap?.settings.calculatorMemoryEnabled) && savedMemory) {
          restoreCalculatorMemoryFromSnapshot(savedMemory);
        } else {
          if (bootstrap) {
            optionsRef.current.setSettings(bootstrap.settings);
          }
          optionsRef.current.restoreLoadedHistory(loadedHistory.entries);
        }
        const wiped = 'retirementWipedCount' in loadedHistory && (loadedHistory.retirementWipedCount ?? 0) > 0;
        if (wiped) {
          optionsRef.current.showAppNotice(HISTORY_RETIREMENT_WIPE_NOTICE);
        }
        const removedCount = (loadedHistory.pendingNoticeCount ?? loadedHistory.removedCount)
          + (loadedMemory.pendingNoticeCount ?? loadedMemory.removedCount);
        if (removedCount > 0) {
          // The wipe notice takes precedence.
          if (!wiped) optionsRef.current.showAppNotice(HISTORY_CANONICAL_CLEANUP_NOTICE(removedCount));
          acknowledgeResultCleanupNotice();
        }
      } catch {
        // Keep the default state if a non-critical bootstrap read fails.
      } finally {
        if (!cancelled) {
          setHydrated(true);
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [restoreCalculatorMemoryFromSnapshot]);

  useEffect(() => {
    if (!hydrated) {
      return;
    }

    if (!settingsReadyRef.current) {
      settingsReadyRef.current = true;
      return;
    }

    void persistSettings(options.settings);
  }, [hydrated, options.settings]);

  // Settings are the app's, not a window's: what one window changes holds in the others, which would save theirs over it.
  useEffect(() => {
    if (!hydrated) return undefined;
    const follow = async ({ key }: StorageEvent) => {
      const latest = await settingsOfOtherWindows(key); const { setSettings, settings } = optionsRef.current;
      if (latest && JSON.stringify(latest) !== JSON.stringify(settings)) setSettings(latest);
    };
    window.addEventListener('storage', follow);
    return () => window.removeEventListener('storage', follow);
  }, [hydrated]);

  useEffect(() => {
    if (hydrated) {
      markCalculatorMemoryDirty();
    }
  }, [hydrated, markCalculatorMemoryDirty, options.history, options.settings]);

  const resetCalculatorMemory = useCallback(() => {
    cancelScheduledCalculatorMemorySave();
    void clearCalculatorMemorySnapshot();
    noteCalculatorMemoryCleared();
    optionsRef.current.notify('Calculator memory reset');
  }, [cancelScheduledCalculatorMemorySave, noteCalculatorMemoryCleared]);

  return {
    hydrated,
    resetCalculatorMemory,
  };
}
