import { useMemo } from 'react';
import type { ModeId } from '../../types/calculator';
import type {
  WorkspaceInstance,
  WorkspaceInstanceId,
  WorkspaceInstanceStateSlot,
  WorkspaceKind,
} from './workspace-instances';
import {
  useWorkspaceStateHostRuntime,
  type WorkspaceSurfaceStateAdapter,
} from './useWorkspaceStateHostRuntime';
import type { CalculusSurfaceState } from './workspace-surface-state';

type WorkspaceInstancesRuntimeForStateHost = {
  activeInstance: WorkspaceInstance | null;
  activateWorkspaceKind: (workspaceKind: WorkspaceKind) => void;
  createBlankInstance: (workspaceKind?: WorkspaceKind) => void;
  focusInstance: (instanceId: WorkspaceInstanceId) => void;
  retargetActiveWorkspaceKind: (workspaceKind: WorkspaceKind) => void;
  syncSingletonMode: (workspaceKind: ModeId) => void;
  updateInstanceSurfaceState: (
    instanceId: WorkspaceInstanceId,
    surfaceState: WorkspaceInstanceStateSlot,
  ) => void;
};

type SurfaceStateAdapter<TSurfaceState> = {
  captureSurfaceState: () => TSurfaceState;
  restoreSurfaceState: (state: TSurfaceState | null) => void;
};

type WorkspaceSurfaceStateHostOptions = {
  workspaceInstances: WorkspaceInstancesRuntimeForStateHost;
  /** The one calculator-shell surface left: old Calculus, removed with OLD-CODE-REMOVAL. */
  calculus: SurfaceStateAdapter<CalculusSurfaceState>;
};

export function useWorkspaceSurfaceStateHostRuntime({
  calculus,
  workspaceInstances,
}: WorkspaceSurfaceStateHostOptions) {
  const adapters = useMemo<WorkspaceSurfaceStateAdapter[]>(() => [
    {
      workspaceKind: 'calculus',
      captureSurfaceState: calculus.captureSurfaceState,
      restoreSurfaceState: (state) =>
        calculus.restoreSurfaceState(state as CalculusSurfaceState | null),
    },
  ], [calculus]);

  return useWorkspaceStateHostRuntime({
    activeInstance: workspaceInstances.activeInstance,
    activateWorkspaceKind: workspaceInstances.activateWorkspaceKind,
    adapters,
    createBlankInstance: workspaceInstances.createBlankInstance,
    focusInstance: workspaceInstances.focusInstance,
    retargetActiveWorkspaceKind: workspaceInstances.retargetActiveWorkspaceKind,
    syncSingletonMode: workspaceInstances.syncSingletonMode,
    updateInstanceSurfaceState: workspaceInstances.updateInstanceSurfaceState,
  });
}
