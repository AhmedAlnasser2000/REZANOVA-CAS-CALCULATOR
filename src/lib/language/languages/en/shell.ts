// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { LanguageCatalog } from '../../types';

export const englishShell = {
  workspaceTabs: {
    workspaceTabs: 'Workspace tabs',
    openWorkspaces: 'Open workspaces',
    newEquationTab: 'New Equation tab',
    openCreateMenu: 'Open tab menu',
    createMenuTitle: 'New workspace',
    newGraphPage: 'New Graph',
    newNotebookPage: 'New Notebook',
    openGuidePage: 'Open Guide Page',
    openSettingsPage: 'Open Settings Page',
    openHistoryPage: 'Open History Page',
    openNewIntegrationPage: 'New Integration',
    beingRebuiltTitle: 'Being rebuilt',
    workspaceTabName: 'Workspace tab name',
    save: 'Save',
    cancel: 'Cancel',
    close: 'Close',
    rename: 'Rename',
    closeOthers: 'Close Others',
    stopJobsInThisTab: 'Stop Jobs in This Tab',
    cancelJobsAndClose: 'Cancel jobs and close',
    keepOpen: 'Keep open',
    closeWithActiveJobs: 'Close workspace tab with active jobs',
    activeWorkCloseMessage: 'This tab has active work. Cancel jobs before closing?',
    runningMeta: 'running',
    closeTab: (title) => `Close ${title}`,
    openActionsFor: (title) => `Open actions for ${title}`,
    closeTabPrompt: (title) => `Close ${title}?`,
    closeOtherTabsAround: (title) => `Close other tabs around ${title}?`,
    otherTabsActiveWorkCloseMessage: (count) =>
      `${count} other tab${count === 1 ? ' has' : 's have'} active work. Cancel jobs before closing?`,
  },
} satisfies LanguageCatalog['shell'];
