// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { isNotebookLibrarySurfaceState } from '../../lib/notebook/document/surface-state';
import {
  NOTEBOOK_WORKSPACE_CLOSE_EVENT,
  NOTEBOOK_WORKSPACE_FOCUS_EVENT,
  NOTEBOOK_WORKSPACE_OPEN_QUERY_EVENT,
  NOTEBOOK_WORKSPACE_TITLE_EVENT,
  type NotebookWorkspaceCloseDetail,
  type NotebookWorkspaceFocusDetail,
  type NotebookWorkspaceOpenQueryDetail,
  type NotebookWorkspaceTitleDetail,
} from '../../lib/notebook/persistence/workspace-events';
import {
  NOTEBOOK_PAGE_WORKSPACE_KIND,
  GRAPHING_PAGE_WORKSPACE_KIND,
  type SingletonAppPageWorkspaceKind,
} from './app-page-workspaces';
import type { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';
import {
  type WorkspaceInstanceId,
  type WorkspaceKind,
  DEFAULT_WORKSPACE_KIND,
} from './workspace-instances';
import {
  requestWorkspaceTabJobCancellation,
  subscribeToWorkspaceTabJobChanges,
  summarizeWorkspaceTabJobs,
} from './workspaceTabJobs';
import { handOverPendingWork } from './pending-work';
import { workspaceFormulas } from './workspace-formulas';
import {
  resolveWorkspaceSurfaceDescriptor,
  type WorkspaceSurfaceKind,
  type WorkspaceTabActionPolicy,
} from './workspace-surfaces';

type WorkspaceInstancesRuntime = ReturnType<typeof useWorkspaceInstancesRuntime>;

type WorkspaceTabItem = {
  id: WorkspaceInstanceId;
  title: string;
  workspaceKind: WorkspaceKind;
  surfaceKind: WorkspaceSurfaceKind;
  actionPolicy: WorkspaceTabActionPolicy;
  isActive: boolean;
  activeJobCount: number;
};

type UseWorkspaceTabsRuntimeOptions = {
  workspaceInstances: WorkspaceInstancesRuntime;
};

/** The tab strip's actions on the open pages. */
export function useWorkspaceTabsRuntime({ workspaceInstances }: UseWorkspaceTabsRuntimeOptions) {
  const [ooeJobRevision, setOoeJobRevision] = useState(0);

  useEffect(() => subscribeToWorkspaceTabJobChanges(() => {
    setOoeJobRevision((revision) => revision + 1);
  }), []);

  const jobSummaries = summarizeWorkspaceTabJobs(workspaceInstances.workspaceInstances);
  void ooeJobRevision;

  const activeInstanceRef = useRef(workspaceInstances.activeInstance);

  useEffect(() => {
    const previous = activeInstanceRef.current;
    const current = workspaceInstances.activeInstance;
    if (previous?.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND
      && previous.id !== current?.id) {
      requestWorkspaceTabJobCancellation(
        previous.id,
        'Graph workspace became inactive.',
      );
    }
    activeInstanceRef.current = current;
  }, [workspaceInstances.activeInstance]);

  useEffect(() => () => {
    const activeInstance = activeInstanceRef.current;
    if (activeInstance?.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND) {
      requestWorkspaceTabJobCancellation(
        activeInstance.id,
        'Graph workspace runtime disposed.',
      );
    }
  }, []);

  const tabs = useMemo<WorkspaceTabItem[]>(() =>
    workspaceInstances.workspaceInstances.map((instance) => {
      const summary = jobSummaries[instance.id] ?? { activeJobCount: 0 };
      const surfaceDescriptor = resolveWorkspaceSurfaceDescriptor(instance.workspaceKind);
      return {
        actionPolicy: surfaceDescriptor.tabActionPolicy,
        id: instance.id,
        title: instance.title,
        workspaceKind: instance.workspaceKind,
        surfaceKind: surfaceDescriptor.surfaceKind,
        isActive: instance.id === workspaceInstances.activeInstanceId,
        activeJobCount: summary.activeJobCount,
      };
    }), [
      jobSummaries,
      workspaceInstances.activeInstanceId,
      workspaceInstances.workspaceInstances,
    ]);

  const formulasOf = useCallback((instanceId: WorkspaceInstanceId) => {
    const instance = workspaceInstances.workspaceInstances.find((candidate) => candidate.id === instanceId);
    return instance ? workspaceFormulas(instance) : null;
  }, [workspaceInstances.workspaceInstances]);

  const closedTabs = useMemo(() => workspaceInstances.closedTabs.map(({ tab }) => ({
    id: tab.id, title: tab.title, workspaceKind: tab.workspaceKind, formula: workspaceFormulas(tab)?.[0] ?? null,
  })), [workspaceInstances.closedTabs]);
  const closedNote = useMemo(() => (workspaceInstances.undoableClose
    ? { titles: workspaceInstances.undoableClose.tabs.map(({ tab }) => tab.title), index: workspaceInstances.undoableClose.tabs[0].index } : null),
  [workspaceInstances.undoableClose]);

  const focusTab = useCallback((instanceId: WorkspaceInstanceId) => {
    workspaceInstances.focusInstance(instanceId);
  }, [workspaceInstances]);

  const createTab = useCallback(() => {
    // A new tab is an Equation tab, the starting workspace (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B).
    workspaceInstances.createBlankInstance(DEFAULT_WORKSPACE_KIND);
  }, [workspaceInstances]);

  const cancelTabJobs = useCallback((instanceId: WorkspaceInstanceId, reason: string) =>
    requestWorkspaceTabJobCancellation(instanceId, reason), []);

  const closeTab = useCallback((instanceId: WorkspaceInstanceId) => {
    if (!workspaceInstances.workspaceInstances.some((instance) => instance.id === instanceId)) {
      return;
    }
    void handOverPendingWork();
    cancelTabJobs(instanceId, 'Workspace tab closed.');
    workspaceInstances.closeInstance(instanceId);
  }, [cancelTabJobs, workspaceInstances]);

  const closeOtherTabs = useCallback((instanceId: WorkspaceInstanceId) => {
    if (!workspaceInstances.workspaceInstances.some((instance) => instance.id === instanceId)) {
      return;
    }
    void handOverPendingWork();
    for (const instance of workspaceInstances.workspaceInstances) {
      if (instance.id !== instanceId) {
        cancelTabJobs(instance.id, 'Other workspace tabs closed.');
      }
    }
    workspaceInstances.closeOtherInstances(instanceId);
  }, [cancelTabJobs, workspaceInstances]);

  const stopTabJobs = useCallback((instanceId: WorkspaceInstanceId) => {
    const target = workspaceInstances.workspaceInstances.find((instance) => instance.id === instanceId);
    if (!target || !resolveWorkspaceSurfaceDescriptor(target.workspaceKind).tabActionPolicy.canStopJobs) {
      return;
    }
    cancelTabJobs(instanceId, 'Workspace tab Stop requested.');
  }, [cancelTabJobs, workspaceInstances.workspaceInstances]);

  const openAppPageTab = useCallback((workspaceKind: SingletonAppPageWorkspaceKind) => {
    workspaceInstances.openAppPageInstance(workspaceKind);
  }, [workspaceInstances]);

  const createNotebookPageTab = useCallback(() => {
    workspaceInstances.createBlankInstance(NOTEBOOK_PAGE_WORKSPACE_KIND);
  }, [workspaceInstances]);

  const createGraphPageTab = useCallback(() => {
    workspaceInstances.createBlankInstance(GRAPHING_PAGE_WORKSPACE_KIND);
  }, [workspaceInstances]);

  const renameTab = useCallback((instanceId: WorkspaceInstanceId, title: string) => {
    const target = workspaceInstances.workspaceInstances.find((instance) => instance.id === instanceId);
    if (!target || !resolveWorkspaceSurfaceDescriptor(target.workspaceKind).tabActionPolicy.canRename) {
      return;
    }
    workspaceInstances.renameInstance(instanceId, title);
  }, [workspaceInstances]);

  const syncNotebookTitle = useCallback((instanceId: WorkspaceInstanceId, title: string) => {
    const target = workspaceInstances.workspaceInstances.find((instance) => (
      instance.id === instanceId && instance.workspaceKind === NOTEBOOK_PAGE_WORKSPACE_KIND
    ));
    if (target) {
      workspaceInstances.renameInstance(instanceId, title);
    }
  }, [workspaceInstances]);

  useEffect(() => {
    const focusNotebook = (event: Event) => {
      const detail = (event as CustomEvent<NotebookWorkspaceFocusDetail>).detail;
      const target = workspaceInstances.workspaceInstances.find((instance) => (
        instance.workspaceKind === NOTEBOOK_PAGE_WORKSPACE_KIND
        && isNotebookLibrarySurfaceState(instance.surfaceState)
        && instance.surfaceState.libraryId === detail?.libraryId
      ));
      if (!target || !detail) {
        return;
      }
      detail.handled = true;
      focusTab(target.id);
    };
    const closeNotebook = (event: Event) => {
      const detail = (event as CustomEvent<NotebookWorkspaceCloseDetail>).detail;
      if (detail?.instanceId) {
        closeTab(detail.instanceId);
      }
    };
    const titleNotebook = (event: Event) => {
      const detail = (event as CustomEvent<NotebookWorkspaceTitleDetail>).detail;
      if (detail?.instanceId) {
        syncNotebookTitle(detail.instanceId, detail.title);
      }
    };
    const queryNotebookOpen = (event: Event) => {
      const detail = (event as CustomEvent<NotebookWorkspaceOpenQueryDetail>).detail;
      if (!detail?.libraryId) {
        return;
      }
      detail.open = workspaceInstances.workspaceInstances.some((instance) => (
        instance.id !== detail.excludingInstanceId
        && instance.workspaceKind === NOTEBOOK_PAGE_WORKSPACE_KIND
        && isNotebookLibrarySurfaceState(instance.surfaceState)
        && instance.surfaceState.libraryId === detail.libraryId
      ));
    };
    window.addEventListener(NOTEBOOK_WORKSPACE_FOCUS_EVENT, focusNotebook);
    window.addEventListener(NOTEBOOK_WORKSPACE_CLOSE_EVENT, closeNotebook);
    window.addEventListener(NOTEBOOK_WORKSPACE_TITLE_EVENT, titleNotebook);
    window.addEventListener(NOTEBOOK_WORKSPACE_OPEN_QUERY_EVENT, queryNotebookOpen);
    return () => {
      window.removeEventListener(NOTEBOOK_WORKSPACE_FOCUS_EVENT, focusNotebook);
      window.removeEventListener(NOTEBOOK_WORKSPACE_CLOSE_EVENT, closeNotebook);
      window.removeEventListener(NOTEBOOK_WORKSPACE_TITLE_EVENT, titleNotebook);
      window.removeEventListener(NOTEBOOK_WORKSPACE_OPEN_QUERY_EVENT, queryNotebookOpen);
    };
  }, [closeTab, focusTab, syncNotebookTitle, workspaceInstances.workspaceInstances]);

  const { dismissUndo, reopenClosed, undoClose } = workspaceInstances;
  return useMemo(() => ({
    closedNote,
    closedTabs,
    formulasOf,
    onDismissClosedNote: dismissUndo,
    onReopenTab: reopenClosed,
    onUndoClose: undoClose,
    onCloseOtherTabs: closeOtherTabs,
    onCloseTab: closeTab,
    onCreateBlankTab: createTab,
    onCreateGraphPageTab: createGraphPageTab,
    onFocusTab: focusTab,
    onCreateNotebookPageTab: createNotebookPageTab,
    onOpenAppPageTab: openAppPageTab,
    onRenameTab: renameTab,
    onStopJobsInTab: stopTabJobs,
    tabs,
  }), [
    closedNote,
    closedTabs,
    dismissUndo,
    formulasOf,
    reopenClosed,
    undoClose,
    closeOtherTabs,
    closeTab,
    createTab,
    createGraphPageTab,
    focusTab,
    createNotebookPageTab,
    openAppPageTab,
    renameTab,
    stopTabJobs,
    tabs,
  ]);
}
