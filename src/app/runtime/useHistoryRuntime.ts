// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useState } from 'react';
import {
  clearHistoryEntries,
  deleteHistoryEntry,
} from '../../lib/app-state/persistence';
import type { HistoryEntry } from '../../types/calculator';

/**
 * The History page's entries: loaded at start, deleted one at a time or all at once. Since OLD-CODE-REMOVAL removed
 * the calculator shell (2026-12-04) nothing writes new entries; the pages that compute keep their own results.
 */
export function useHistoryRuntime({ notify }: { notify: (notice: string) => void }) {
  const [history, setHistory] = useState<HistoryEntry[]>([]);

  const restoreLoadedHistory = useCallback((entries: HistoryEntry[]) => {
    setHistory(entries);
  }, []);

  const deleteHistoryEntryById = useCallback((id: string) => {
    setHistory((currentHistory) => currentHistory.filter((entry) => entry.id !== id));
    void deleteHistoryEntry(id);
    notify('History entry deleted');
  }, [notify]);

  const resetHistory = useCallback(() => {
    setHistory([]);
    void clearHistoryEntries();
    notify('History reset');
  }, [notify]);

  return {
    deleteHistoryEntryById,
    history,
    resetHistory,
    restoreLoadedHistory,
  };
}
