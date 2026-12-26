// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  WorkspaceInstanceId,
  WorkspaceInstanceRuntimeContext,
} from '../../types/calculator/workspace-instance-types';
import type { CompartmentId } from '../../lib/compartments/manifest';
import { isNotebookLibrarySurfaceState } from '../../lib/notebook/document/surface-state';
import {
  appPageWorkspaceTitle,
  freeWorkspaceTitle,
  GRAPHING_PAGE_WORKSPACE_KIND,
  isSingletonWorkspaceKind,
  type AppPageWorkspaceKind,
  type SingletonAppPageWorkspaceKind,
  workspaceTitleFor,
} from './app-page-workspaces';
import { rememberClosed, tabHasWork, type ClosedTab, type UndoableClose } from './closed-tabs';
import {
  createGraphWorkspaceSessionState,
  renameGraphWorkspaceSessionState,
} from '../graphing/graph-workspace-session';

export type { WorkspaceInstanceId };
/** Every workspace is a page since OLD-CODE-REMOVAL removed the calculator shell's modes (2026-12-04). */
export type WorkspaceKind = AppPageWorkspaceKind;

export type WorkspaceInstanceStateSlot = Readonly<Record<string, unknown>> | null;
type WorkspaceInstanceTitleSource = 'default' | 'custom';

export type WorkspaceInstance = {
  id: WorkspaceInstanceId;
  workspaceKind: WorkspaceKind;
  title: string;
  titleSource: WorkspaceInstanceTitleSource;
  compartmentId: CompartmentId;
  compartmentLabel: string;
  surfaceLabel: string;
  navigationRevision: number;
  createdAt: number;
  updatedAt: number;
  lastActivatedAt: number;
  order: number;
  surfaceState: WorkspaceInstanceStateSlot;
};

export type WorkspaceInstancesState = {
  activeInstanceId: WorkspaceInstanceId;
  instances: WorkspaceInstance[];
  nextOrder: number;
  /** Tabs closed with work in them, the newest first: the "+" list offers them. */
  closed: readonly ClosedTab[];
  /** The last closing that took work away, while its note offers Undo. */
  undo: UndoableClose | null;
};

export type WorkspaceInstanceFactoryOptions = {
  idFactory?: (workspaceKind: WorkspaceKind, order: number) => WorkspaceInstanceId;
  now?: () => number;
};

// Equation (the New Equation page) since the old Equation workspace was retired (EQUATION-RECONSTRUCTION-CLOSEOUT1 PR B).
export const DEFAULT_WORKSPACE_KIND: WorkspaceKind = 'new-equation';

function defaultWorkspaceInstanceId(workspaceKind: WorkspaceKind, order: number) {
  return `workspace.${workspaceKind}.${order}`;
}

function defaultNow() {
  return Date.now();
}

function resolveFactoryOptions(options: WorkspaceInstanceFactoryOptions = {}) {
  return {
    idFactory: options.idFactory ?? defaultWorkspaceInstanceId,
    now: options.now ?? defaultNow,
  };
}

function resolveWorkspaceInstanceCompartment(workspaceKind: WorkspaceKind) {
  if (workspaceKind === 'new-integration') return {compartmentId: 'calculus' as CompartmentId, compartmentLabel: 'Calculus', surfaceLabel: 'Integration'};
  if (workspaceKind === 'new-equation') return { compartmentId: 'equation' as CompartmentId, compartmentLabel: 'Equation', surfaceLabel: 'Equation' };

  if (workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND) {
    return {
      compartmentId: 'graphing' as CompartmentId,
      compartmentLabel: 'Graphing',
      surfaceLabel: 'Graphing page',
    };
  }

  return {
    compartmentId: 'app-shell' as CompartmentId,
    compartmentLabel: 'App Page',
    surfaceLabel: `${appPageWorkspaceTitle(workspaceKind)} page`,
  };
}

export function workspaceInstanceRuntimeContext(
  instance: WorkspaceInstance,
): WorkspaceInstanceRuntimeContext | null {
  if (
    instance.workspaceKind !== GRAPHING_PAGE_WORKSPACE_KIND
    && instance.workspaceKind !== 'new-integration'
    && instance.workspaceKind !== 'new-equation'
  ) {
    return null;
  }

  return {
    workspaceInstanceId: instance.id,
    workspaceInstanceLabel: instance.title,
    workspaceInstanceRevision: instance.navigationRevision,
    workspaceKind: instance.workspaceKind,
    compartmentId: instance.compartmentId,
    compartmentLabel: instance.compartmentLabel,
  };
}

export function createWorkspaceInstance(
  workspaceKind: WorkspaceKind,
  order: number,
  options: WorkspaceInstanceFactoryOptions & {
    title?: string;
    titleSource?: WorkspaceInstanceTitleSource;
  } = {},
): WorkspaceInstance {
  const { idFactory, now } = resolveFactoryOptions(options);
  const timestamp = now();
  const compartment = resolveWorkspaceInstanceCompartment(workspaceKind);
  const title = options.title?.trim() || appPageWorkspaceTitle(workspaceKind);
  const titleSource = options.titleSource ?? (options.title?.trim() ? 'custom' : 'default');
  const id = idFactory(workspaceKind, order);

  return {
    id,
    workspaceKind,
    title,
    titleSource,
    ...compartment,
    navigationRevision: 0,
    createdAt: timestamp,
    updatedAt: timestamp,
    lastActivatedAt: timestamp,
    order,
    surfaceState: workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND
      ? createGraphWorkspaceSessionState(id, title)
      : null,
  };
}

/** What is kept of a tab between two starts; its workspace gives the rest (tab-session.ts). */
export type SavedTab = Pick<WorkspaceInstance, 'id' | 'workspaceKind' | 'title' | 'titleSource' | 'order' | 'createdAt' | 'updatedAt' | 'lastActivatedAt' | 'surfaceState'>;

export function savedTabOf({ createdAt, id, lastActivatedAt, order, surfaceState, title, titleSource, updatedAt, workspaceKind }: WorkspaceInstance): SavedTab {
  return { id, workspaceKind, title, titleSource, order, createdAt, updatedAt, lastActivatedAt, surfaceState };
}

export function restoreSavedTab(saved: SavedTab): WorkspaceInstance {
  return { ...saved, ...resolveWorkspaceInstanceCompartment(saved.workspaceKind), navigationRevision: 0 };
}

export function createInitialWorkspaceInstancesState(
  options: WorkspaceInstanceFactoryOptions = {},
  workspaceKind: WorkspaceKind = DEFAULT_WORKSPACE_KIND,
): WorkspaceInstancesState {
  const instance = createWorkspaceInstance(workspaceKind, 1, options);
  return {
    activeInstanceId: instance.id,
    instances: [instance],
    nextOrder: 2,
    closed: [],
    undo: null,
  };
}

export function getActiveWorkspaceInstance(state: WorkspaceInstancesState) {
  return state.instances.find((instance) => instance.id === state.activeInstanceId) ?? null;
}

function compareActivation(a: WorkspaceInstance, b: WorkspaceInstance) {
  if (a.lastActivatedAt !== b.lastActivatedAt) {
    return a.lastActivatedAt - b.lastActivatedAt;
  }
  return a.order - b.order;
}

function latestInstance(instances: readonly WorkspaceInstance[]) {
  return [...instances].sort(compareActivation).at(-1) ?? null;
}

function latestInstanceByKind(
  instances: readonly WorkspaceInstance[],
  workspaceKind: WorkspaceKind,
) {
  return latestInstance(instances.filter((instance) => instance.workspaceKind === workspaceKind));
}

function touchActiveInstance(
  instance: WorkspaceInstance,
  timestamp: number,
): WorkspaceInstance {
  return {
    ...instance,
    updatedAt: timestamp,
    lastActivatedAt: timestamp,
  };
}

export function focusWorkspaceInstance(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
  options: Pick<WorkspaceInstanceFactoryOptions, 'now'> = {},
): WorkspaceInstancesState {
  if (state.activeInstanceId === instanceId) {
    return state;
  }

  const target = state.instances.find((instance) => instance.id === instanceId);
  if (!target) {
    return state;
  }

  const timestamp = (options.now ?? defaultNow)();
  return {
    ...state,
    activeInstanceId: instanceId,
    instances: state.instances.map((instance) =>
      instance.id === instanceId ? touchActiveInstance(instance, timestamp) : instance),
  };
}

export function createBlankWorkspaceInstance(
  state: WorkspaceInstancesState,
  workspaceKind: WorkspaceKind = DEFAULT_WORKSPACE_KIND,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  const instance = createWorkspaceInstance(workspaceKind, state.nextOrder, {
    ...options,
    title: freeWorkspaceTitle(workspaceKind, state.instances.map(({ title }) => title)),
    titleSource: 'default',
  });
  return {
    ...state,
    activeInstanceId: instance.id,
    instances: [...state.instances, instance],
    nextOrder: state.nextOrder + 1,
  };
}

export function focusLatestWorkspaceKindOrCreate(
  state: WorkspaceInstancesState,
  workspaceKind: WorkspaceKind,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  if (workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND) {
    return createBlankWorkspaceInstance(state, workspaceKind, options);
  }
  const existing = latestInstanceByKind(state.instances, workspaceKind);
  if (!existing) {
    return createBlankWorkspaceInstance(state, workspaceKind, options);
  }

  return focusWorkspaceInstance(state, existing.id, options);
}

export function openAppPageWorkspaceInstance(
  state: WorkspaceInstancesState,
  workspaceKind: SingletonAppPageWorkspaceKind,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  return focusLatestWorkspaceKindOrCreate(state, workspaceKind, options);
}

function withTitle(instance: WorkspaceInstance, title: string): WorkspaceInstance {
  return {
    ...instance,
    title,
    surfaceState: instance.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND
      ? renameGraphWorkspaceSessionState(instance.surfaceState, title) as WorkspaceInstanceStateSlot
      : instance.surfaceState,
  };
}

export function renameWorkspaceInstance(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
  title: string,
  options: Pick<WorkspaceInstanceFactoryOptions, 'now'> = {},
): WorkspaceInstancesState {
  const target = state.instances.find((instance) => instance.id === instanceId);
  if (!target) {
    return state;
  }
  const timestamp = (options.now ?? defaultNow)();
  const others = state.instances.filter((instance) => instance !== target).map((instance) => instance.title);
  const { title: next, source } = workspaceTitleFor(
    target.workspaceKind, title, others, target.titleSource === 'default' ? target.title : null);
  return {
    ...state,
    instances: state.instances.map((instance) =>
      instance === target
        ? { ...withTitle(instance, next), titleSource: source, updatedAt: timestamp }
        : instance),
  };
}

export function updateWorkspaceInstanceSurfaceState(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
  surfaceState: WorkspaceInstanceStateSlot,
  options: Pick<WorkspaceInstanceFactoryOptions, 'now'> = {},
): WorkspaceInstancesState {
  const target = state.instances.find((instance) => instance.id === instanceId);
  if (!target) {
    return state;
  }

  const timestamp = (options.now ?? defaultNow)();
  return {
    ...state,
    instances: state.instances.map((instance) =>
      instance.id === instanceId
        ? {
            ...instance,
            surfaceState,
            updatedAt: timestamp,
          }
        : instance),
  };
}

/** Takes tabs out of the strip; what they held stays in the "+" list, and whole behind the note's Undo. */
function closeInstances(
  state: WorkspaceInstancesState,
  closes: (instance: WorkspaceInstance) => boolean,
  options: WorkspaceInstanceFactoryOptions,
): WorkspaceInstancesState {
  const closedAt = (options.now ?? defaultNow)();
  const closing = state.instances.flatMap((tab, index): ClosedTab[] => (closes(tab)
    ? [{ tab, index, closedAt, wasActive: tab.id === state.activeInstanceId }] : []));
  if (closing.length === 0) return state;

  const remaining = state.instances.filter((instance) => !closes(instance));
  // An empty Equation tab takes the place of the last one, under an ID of its own: the closed tab keeps its ID.
  const filler = remaining.length === 0 ? createWorkspaceInstance(DEFAULT_WORKSPACE_KIND, state.nextOrder, options) : null;
  const instances = filler ? [filler] : remaining;
  return {
    activeInstanceId: instances.some(({ id }) => id === state.activeInstanceId)
      ? state.activeInstanceId : (latestInstance(instances) ?? instances[0]).id,
    instances,
    nextOrder: state.nextOrder + (filler ? 1 : 0),
    closed: rememberClosed(state.closed, closing),
    undo: closing.some(({ tab }) => tabHasWork(tab)) ? { tabs: closing, fillerId: filler?.id ?? null } : null,
  };
}

export function closeWorkspaceInstance(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  return closeInstances(state, (instance) => instance.id === instanceId, options);
}

export function closeOtherWorkspaceInstances(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  if (!state.instances.some((instance) => instance.id === instanceId)) return state;
  return { ...closeInstances(state, (instance) => instance.id !== instanceId, options), activeInstanceId: instanceId };
}

/** Puts a closed tab back where it stood. An automatic title another tab has taken in the meantime becomes the next free one. */
function putBack(instances: readonly WorkspaceInstance[], { index, tab }: ClosedTab): WorkspaceInstance[] {
  const taken = instances.map(({ title }) => title);
  const title = tab.titleSource === 'default' && taken.includes(tab.title) ? freeWorkspaceTitle(tab.workspaceKind, taken) : tab.title;
  const back = title === tab.title ? tab : withTitle(tab, title);
  return [...instances.slice(0, index), back, ...instances.slice(index)];
}

/** The open tab that already is this one: the same page, or the same notebook, opened again after it was closed. */
function openTwin(instances: readonly WorkspaceInstance[], { id, surfaceState, workspaceKind }: WorkspaceInstance) {
  return instances.find((open) => open.id === id || (open.workspaceKind === workspaceKind && (isSingletonWorkspaceKind(workspaceKind)
    || (isNotebookLibrarySurfaceState(surfaceState) && isNotebookLibrarySurfaceState(open.surfaceState) && open.surfaceState.libraryId === surfaceState.libraryId))));
}

/** Puts closed tabs back, given in the order they stood in, and `front`, one of them, in front; without it the tab in front stays there. */
function reopen(state: WorkspaceInstancesState, tabs: readonly ClosedTab[], front: WorkspaceInstance | undefined, options: Pick<WorkspaceInstanceFactoryOptions, 'now'>): WorkspaceInstancesState {
  const instances = tabs.filter(({ tab }) => !openTwin(state.instances, tab)).reduce(putBack, state.instances);
  const back = { ...state, instances, closed: state.closed.filter((closed) => !tabs.some(({ tab }) => tab.id === closed.tab.id)), undo: null };
  const target = front && openTwin(instances, front);
  return target ? focusWorkspaceInstance(back, target.id, options) : back;
}

/** Undo: everything the last closing took, where it was, with the tab in front that was in front. */
export function undoWorkspaceClose(state: WorkspaceInstancesState, options: Pick<WorkspaceInstanceFactoryOptions, 'now'> = {}): WorkspaceInstancesState {
  const { undo } = state; if (!undo) return state;
  const [only, ...more] = state.instances;
  const filled = only.id === undo.fillerId && more.length === 0 && !tabHasWork(only);
  return reopen(filled ? { ...state, instances: [] } : state, undo.tabs, undo.tabs.find(({ wasActive }) => wasActive)?.tab, options);
}

/** Brings one closed tab back from the "+" list, to the front. */
export function reopenClosedInstance(state: WorkspaceInstancesState, instanceId: WorkspaceInstanceId, options: Pick<WorkspaceInstanceFactoryOptions, 'now'> = {}): WorkspaceInstancesState {
  const closed = state.closed.find(({ tab }) => tab.id === instanceId);
  return closed ? reopen(state, [closed], closed.tab, options) : state;
}
