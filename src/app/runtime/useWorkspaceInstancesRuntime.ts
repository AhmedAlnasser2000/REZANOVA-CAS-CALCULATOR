// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import type { SingletonAppPageWorkspaceKind } from './app-page-workspaces';
import {
  closeOtherWorkspaceInstances,
  closeWorkspaceInstance,
  createBlankWorkspaceInstance,
  createInitialWorkspaceInstancesState,
  DEFAULT_WORKSPACE_KIND,
  focusWorkspaceInstance,
  getActiveWorkspaceInstance,
  openAppPageWorkspaceInstance,
  renameWorkspaceInstance,
  reopenClosedInstance,
  undoWorkspaceClose,
  updateWorkspaceInstanceSurfaceState,
  workspaceInstanceRuntimeContext,
  type WorkspaceInstanceFactoryOptions,
  type WorkspaceInstanceId,
  type WorkspaceInstancesState,
  type WorkspaceInstanceStateSlot,
  type WorkspaceKind,
} from './workspace-instances';
import { GRAPHING_PAGE_WORKSPACE_KIND } from './app-page-workspaces';
import { loadGraphWorkspaceRuntimeForInstance } from './graph-workspace-module-loader';

export function useWorkspaceInstancesRuntime(
  options: WorkspaceInstanceFactoryOptions & {
    /** The first tab's kind; the app starts on Equation. */
    initialWorkspaceKind?: WorkspaceKind;
    /** The tabs that were open before, when there are any (tab-session-window.ts). */
    startTabs?: () => WorkspaceInstancesState | null;
  } = {},
) {
  const factoryOptions = useCallback(
    () => ({
      idFactory: options.idFactory,
      now: options.now,
    }),
    [options.idFactory, options.now],
  );

  const [state, setState] = useState(() =>
    options.startTabs?.() ?? createInitialWorkspaceInstancesState({
      idFactory: options.idFactory,
      now: options.now,
    }, options.initialWorkspaceKind));

  const focusInstance = useCallback((instanceId: WorkspaceInstanceId) => {
    setState((currentState) =>
      focusWorkspaceInstance(currentState, instanceId, factoryOptions()));
  }, [factoryOptions]);

  const createBlankInstance = useCallback((workspaceKind: WorkspaceKind = DEFAULT_WORKSPACE_KIND) => {
    setState((currentState) =>
      createBlankWorkspaceInstance(currentState, workspaceKind, factoryOptions()));
  }, [factoryOptions]);

  const newIntegrationSequence = useRef(0);
  const createNewIntegrationTabs = useCallback((drafts: {title: string; state: WorkspaceInstanceStateSlot}[]) => {
    const ids = drafts.map(() => `workspace.new-integration.${Date.now().toString(36)}.${++newIntegrationSequence.current}`);
    setState(previous => drafts.reduce((current, draft, index) => {
      const options = {...factoryOptions(), idFactory: () => ids[index]};
      let next = createBlankWorkspaceInstance(current, 'new-integration', options);
      next = updateWorkspaceInstanceSurfaceState(next, ids[index], draft.state, options);
      return renameWorkspaceInstance(next, ids[index], draft.title, options);
    }, previous));
    return ids;
  }, [factoryOptions]);

  const newEquationSequence = useRef(0);
  const createNewEquationTabs = useCallback((drafts: { title: string; state: WorkspaceInstanceStateSlot }[]) => {
    const ids = drafts.map(() => `workspace.new-equation.${Date.now().toString(36)}.${++newEquationSequence.current}`);
    setState(previous => drafts.reduce((current, draft, index) => {
      const options = { ...factoryOptions(), idFactory: () => ids[index] };
      let next = createBlankWorkspaceInstance(current, 'new-equation', options);
      next = updateWorkspaceInstanceSurfaceState(next, ids[index], draft.state, options);
      return renameWorkspaceInstance(next, ids[index], draft.title, options);
    }, previous));
    return ids;
  }, [factoryOptions]);

  const graphTabSequence = useRef(0);
  /** A new Graph tab whose session `build` makes from the tab's ID and title (a gallery example opened in its own tab). */
  const openGraphTab = useCallback((build: (instanceId: WorkspaceInstanceId, title: string) => WorkspaceInstanceStateSlot) => {
    const id = `workspace.graphing.${Date.now().toString(36)}.${++graphTabSequence.current}`;
    setState((previous) => {
      const options = { ...factoryOptions(), idFactory: () => id };
      const next = createBlankWorkspaceInstance(previous, GRAPHING_PAGE_WORKSPACE_KIND, options);
      const instance = next.instances.find((candidate) => candidate.id === id);
      return instance ? updateWorkspaceInstanceSurfaceState(next, id, build(id, instance.title), options) : next;
    });
    return id;
  }, [factoryOptions]);

  const renameInstance = useCallback((instanceId: WorkspaceInstanceId, title: string) => {
    setState((currentState) =>
      renameWorkspaceInstance(currentState, instanceId, title, factoryOptions()));
  }, [factoryOptions]);

  const updateInstanceSurfaceState = useCallback((
    instanceId: WorkspaceInstanceId,
    surfaceState: WorkspaceInstanceStateSlot,
  ) => {
    setState((currentState) =>
      updateWorkspaceInstanceSurfaceState(currentState, instanceId, surfaceState, factoryOptions()));
  }, [factoryOptions]);

  const closeInstance = useCallback((instanceId: WorkspaceInstanceId) => {
    setState((currentState) =>
      closeWorkspaceInstance(currentState, instanceId, factoryOptions()));
  }, [factoryOptions]);

  const closeOtherInstances = useCallback((instanceId: WorkspaceInstanceId) => {
    setState((currentState) => closeOtherWorkspaceInstances(currentState, instanceId, factoryOptions()));
  }, [factoryOptions]);

  const undoClose = useCallback(() => setState((currentState) => undoWorkspaceClose(currentState, factoryOptions())), [factoryOptions]);
  /** The note of the last closing goes; its tabs stay in the "+" list. */
  const dismissUndo = useCallback(() => setState((currentState) => (currentState.undo ? { ...currentState, undo: null } : currentState)), []);
  const reopenClosed = useCallback((instanceId: WorkspaceInstanceId) =>
    setState((currentState) => reopenClosedInstance(currentState, instanceId, factoryOptions())), [factoryOptions]);
  const forgetClosed = useCallback(() => setState((currentState) => ({ ...currentState, closed: [], undo: null })), []);

  const openAppPageInstance = useCallback((workspaceKind: SingletonAppPageWorkspaceKind) => {
    setState((currentState) =>
      openAppPageWorkspaceInstance(currentState, workspaceKind, factoryOptions()));
  }, [factoryOptions]);

  /** The closed tabs that can still be brought back: what belongs to them is kept until then. */
  const keptClosedIds = useMemo(() => [...new Set([...state.closed, ...state.undo?.tabs ?? []].map(({ tab }) => tab.id))], [state.closed, state.undo]);

  const activeInstance = getActiveWorkspaceInstance(state);
  const activeRuntimeContext = activeInstance
    ? workspaceInstanceRuntimeContext(activeInstance)
    : null;

  useEffect(() => {
    if (activeInstance?.workspaceKind !== GRAPHING_PAGE_WORKSPACE_KIND) {
      return;
    }
    void loadGraphWorkspaceRuntimeForInstance(activeInstance).catch(() => {
      // A visible Graph error boundary is introduced with the page in Move 8.
    });
  }, [activeInstance]);

  const isWorkspaceInstanceOpen = useCallback((
    instanceId: WorkspaceInstanceId,
    job?: { workspaceInstanceRevision?: number | null },
  ) => {
    const instance = state.instances.find((candidate) => candidate.id === instanceId);
    if (!instance) {
      return false;
    }
    return job?.workspaceInstanceRevision == null
      || job.workspaceInstanceRevision === instance.navigationRevision;
  }, [state.instances]);

  return useMemo(() => ({
    activeInstance,
    activeInstanceId: state.activeInstanceId,
    activeRuntimeContext,
    closeInstance,
    closeOtherInstances,
    closedTabs: state.closed,
    createBlankInstance,
    createNewEquationTabs,
    createNewIntegrationTabs,
    dismissUndo,
    focusInstance,
    forgetClosed,
    isWorkspaceInstanceOpen,
    keptClosedIds,
    openAppPageInstance, openGraphTab,
    renameInstance,
    reopenClosed,
    state,
    undoableClose: state.undo,
    undoClose,
    updateInstanceSurfaceState,
    workspaceInstances: state.instances,
  }), [
    activeInstance,
    activeRuntimeContext,
    closeInstance,
    closeOtherInstances,
    createBlankInstance,
    createNewEquationTabs,
    createNewIntegrationTabs,
    dismissUndo,
    focusInstance,
    forgetClosed,
    isWorkspaceInstanceOpen,
    keptClosedIds,
    openAppPageInstance, openGraphTab,
    renameInstance,
    reopenClosed,
    state,
    undoClose,
    updateInstanceSurfaceState,
  ]);
}

