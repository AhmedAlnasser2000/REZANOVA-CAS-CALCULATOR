// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  WorkspaceInstanceId,
  WorkspaceInstanceRuntimeContext,
} from '../../types/calculator/workspace-instance-types';
import type { CompartmentId } from '../../lib/compartments/manifest';
import {
  appPageWorkspaceTitle,
  freeWorkspaceTitle,
  GRAPHING_PAGE_WORKSPACE_KIND,
  type AppPageWorkspaceKind,
  type SingletonAppPageWorkspaceKind,
  workspaceTitleFor,
} from './app-page-workspaces';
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

type WorkspaceInstancesState = {
  activeInstanceId: WorkspaceInstanceId;
  instances: WorkspaceInstance[];
  nextOrder: number;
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

export function createInitialWorkspaceInstancesState(
  options: WorkspaceInstanceFactoryOptions = {},
  workspaceKind: WorkspaceKind = DEFAULT_WORKSPACE_KIND,
): WorkspaceInstancesState {
  const instance = createWorkspaceInstance(workspaceKind, 1, options);
  return {
    activeInstanceId: instance.id,
    instances: [instance],
    nextOrder: 2,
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
        ? {
            ...instance,
            title: next,
            titleSource: source,
            surfaceState: instance.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND
              ? renameGraphWorkspaceSessionState(instance.surfaceState, next) as WorkspaceInstanceStateSlot
              : instance.surfaceState,
            updatedAt: timestamp,
          }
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

export function closeWorkspaceInstance(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  const remaining = state.instances.filter((instance) => instance.id !== instanceId);
  if (remaining.length === state.instances.length) {
    return state;
  }

  if (remaining.length === 0) {
    return createInitialWorkspaceInstancesState(options);
  }

  if (state.activeInstanceId !== instanceId) {
    return {
      ...state,
      instances: remaining,
    };
  }

  const nextActive = latestInstance(remaining) ?? remaining[0];
  return {
    ...state,
    activeInstanceId: nextActive.id,
    instances: remaining,
  };
}

export function closeOtherWorkspaceInstances(
  state: WorkspaceInstancesState,
  instanceId: WorkspaceInstanceId,
): WorkspaceInstancesState {
  const target = state.instances.find((instance) => instance.id === instanceId);
  if (!target) {
    return state;
  }

  return {
    ...state,
    activeInstanceId: target.id,
    instances: [target],
  };
}
