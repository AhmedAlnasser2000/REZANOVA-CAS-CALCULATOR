// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { LanguageCatalog } from '../../types';

export const englishHistory = {
  title: 'History',
  empty: 'No stored history yet.',
  actions: {
    stop: 'Stop',
    replayCurrentTab: 'Replay in Current Tab',
    openInNewTab: 'Open in New Tab',
    copyResult: 'Copy Result',
    deleteEntry: 'Delete',
    deleteSelected: 'Delete Selected',
    selectEntry: 'Select entry',
  },
  filters: {
    search: 'Search history',
    allWorkspaces: 'All workspaces',
    allDates: 'All dates',
  },
  pending: {
    tabLabel: (label) => `Tab: ${label}`,
  },
  labels: {
    approx: 'Approx',
    details: 'Details',
    input: 'Input',
    result: 'Result',
    status: 'Status',
  },
  timeline: {
    entries: (count) => `${count} item${count === 1 ? '' : 's'}`,
  },
  staleAnswer: 'Replay this entry to refresh its saved answer.',
} satisfies LanguageCatalog['history'];
