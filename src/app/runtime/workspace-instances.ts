import type {
  WorkspaceInstanceId,
  WorkspaceInstanceRuntimeContext,
} from '../../types/calculator/workspace-instance-types';
import type { CompartmentId } from '../../lib/compartments/manifest';
import {
  FORMULA_VIEWER_WORKSPACE_KIND,
  formulaViewerArtifactFromSurfaceState,
  formulaViewerSurfaceState,
  type FormulaViewerArtifact,
  type FormulaViewerWorkspaceKind,
} from './formula-viewer-artifacts';
import {
  appPageWorkspaceTitle,
  GRAPHING_PAGE_WORKSPACE_KIND,
  isAppPageWorkspaceKind,
  type AppPageWorkspaceKind,
  type SingletonAppPageWorkspaceKind,
} from './app-page-workspaces';
import {
  createGraphWorkspaceSessionState,
  graphWorkspaceDefaultTitle,
  renameGraphWorkspaceSessionState,
} from '../graphing/graph-workspace-session';

export type { WorkspaceInstanceId, WorkspaceInstanceRuntimeContext };
/** Every workspace is a page since OLD-CODE-REMOVAL removed the calculator shell's modes (2026-12-04). */
export type WorkspaceKind = FormulaViewerWorkspaceKind | AppPageWorkspaceKind;

export type WorkspaceInstanceStateSlot = Readonly<Record<string, unknown>> | null;
export type WorkspaceInstanceTitleSource = 'default' | 'custom';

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
  nextGraphSequence: number;
};

export type WorkspaceInstanceFactoryOptions = {
  idFactory?: (workspaceKind: WorkspaceKind, order: number) => WorkspaceInstanceId;
  now?: () => number;
};

export type WorkspaceInstanceStateSlotUpdater =
  (currentState: WorkspaceInstanceStateSlot) => WorkspaceInstanceStateSlot;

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

export function defaultWorkspaceInstanceTitle(workspaceKind: WorkspaceKind) {
  if (isFormulaViewerWorkspaceKind(workspaceKind)) {
    return 'Formula Viewer';
  }
  return appPageWorkspaceTitle(workspaceKind);
}

export function isFormulaViewerWorkspaceKind(
  workspaceKind: WorkspaceKind,
): workspaceKind is FormulaViewerWorkspaceKind {
  return workspaceKind === FORMULA_VIEWER_WORKSPACE_KIND;
}

export function resolveWorkspaceInstanceCompartment(workspaceKind: WorkspaceKind) {
  if (isFormulaViewerWorkspaceKind(workspaceKind)) {
    return {
      compartmentId: 'app-shell' as CompartmentId,
      compartmentLabel: 'Formula Viewer',
      surfaceLabel: 'Formula Viewer',
    };
  }

  if (workspaceKind === 'new-integration') return {compartmentId: 'calculus' as CompartmentId, compartmentLabel: 'Calculus', surfaceLabel: 'New Integration'};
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
    isFormulaViewerWorkspaceKind(instance.workspaceKind)
    || (isAppPageWorkspaceKind(instance.workspaceKind)
      && instance.workspaceKind !== GRAPHING_PAGE_WORKSPACE_KIND && instance.workspaceKind !== 'new-integration' && instance.workspaceKind !== 'new-equation')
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
  const title = options.title?.trim() || defaultWorkspaceInstanceTitle(workspaceKind);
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
    nextGraphSequence: 1,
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
  const isGraphing = workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND;
  const instance = createWorkspaceInstance(workspaceKind, state.nextOrder, {
    ...options,
    ...(isGraphing && !('title' in options)
      ? {
          title: graphWorkspaceDefaultTitle(state.nextGraphSequence),
          titleSource: 'default' as const,
        }
      : {}),
  });
  return {
    activeInstanceId: instance.id,
    instances: [...state.instances, instance],
    nextOrder: state.nextOrder + 1,
    nextGraphSequence: state.nextGraphSequence + (isGraphing ? 1 : 0),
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

export function openFormulaViewerWorkspaceInstance(
  state: WorkspaceInstancesState,
  artifact: FormulaViewerArtifact,
  options: WorkspaceInstanceFactoryOptions = {},
): WorkspaceInstancesState {
  const existing = state.instances.find((instance) =>
    isFormulaViewerWorkspaceKind(instance.workspaceKind)
    && formulaViewerArtifactFromSurfaceState(instance.surfaceState)?.id === artifact.id);

  if (existing) {
    return focusWorkspaceInstance(state, existing.id, options);
  }

  const instance = {
    ...createWorkspaceInstance(FORMULA_VIEWER_WORKSPACE_KIND, state.nextOrder, {
      ...options,
      title: 'Formula Viewer',
      titleSource: 'default',
    }),
    surfaceState: formulaViewerSurfaceState(artifact),
  };

  return {
    activeInstanceId: instance.id,
    instances: [...state.instances, instance],
    nextOrder: state.nextOrder + 1,
    nextGraphSequence: state.nextGraphSequence,
  };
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
  const timestamp = (options.now ?? defaultNow)();
  const trimmedTitle = title.trim();
  return {
    ...state,
    instances: state.instances.map((instance) =>
      instance.id === instanceId
        ? {
            ...instance,
            title: trimmedTitle || defaultWorkspaceInstanceTitle(instance.workspaceKind),
            titleSource: trimmedTitle ? 'custom' : 'default',
            surfaceState: instance.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND
              ? renameGraphWorkspaceSessionState(
                  instance.surfaceState,
                  trimmedTitle || defaultWorkspaceInstanceTitle(instance.workspaceKind),
                ) as WorkspaceInstanceStateSlot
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
