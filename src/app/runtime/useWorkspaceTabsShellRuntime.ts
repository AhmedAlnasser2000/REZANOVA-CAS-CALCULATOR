import { useCallback, useEffect, useRef } from 'react';
import type {
  CanonicalRuntimeOutcome,
  ModeId,
} from '../../types/calculator';
import type { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';
import { useWorkspaceDisplayStateHostRuntime } from './useWorkspaceDisplayStateHostRuntime';
import { useWorkspaceRuntimeStateHostRuntime } from './useWorkspaceRuntimeStateHostRuntime';
import { useWorkspaceSurfaceStateHostRuntime } from './useWorkspaceSurfaceStateHostRuntime';
import { useWorkspaceTabsRuntime } from './useWorkspaceTabsRuntime';
import type { WorkspaceInstanceStateSlot } from './workspace-instances';
import type { WorkspaceDisplayReplayVariableSubstitutions } from './workspace-display-state';
import type { WorkspaceRuntimeState } from './workspace-runtime-state';
import type { CalculusSurfaceState } from './workspace-surface-state';

type WorkspaceInstancesRuntime = ReturnType<typeof useWorkspaceInstancesRuntime>;
type WorkspaceDisplayHostRuntime = ReturnType<typeof useWorkspaceDisplayStateHostRuntime>;
type WorkspaceRuntimeHostRuntime = ReturnType<typeof useWorkspaceRuntimeStateHostRuntime>;
type WorkspaceSurfaceHostRuntime = ReturnType<typeof useWorkspaceSurfaceStateHostRuntime>;

type SurfaceStateAdapter<TSurfaceState> = {
  captureSurfaceState: () => TSurfaceState;
  restoreSurfaceState: (state: TSurfaceState | null) => void;
};

type WorkspaceTabsShellRuntimeOptions = {
  commitVisibleModeSelection: (mode: ModeId) => void;
  currentMode: ModeId;
  discardPendingHistoryTicketsForWorkspaceInstance: (workspaceInstanceId: string) => void;
  markPendingHistoryTicketsForWorkspaceInstanceAsStopping: (workspaceInstanceId: string) => void;
  pendingHistoryTickets: Parameters<typeof useWorkspaceTabsRuntime>[0]['pendingHistoryTickets'];
  setEditorRuntimeStatusOverride: (status: string | null) => void;
  workspaceInstances: WorkspaceInstancesRuntime;
  display: {
    ansLatex: string;
    captureDisplayState: () => WorkspaceInstanceStateSlot;
    displayOutcome: CanonicalRuntimeOutcome | null;
    replayVariableSubstitutions: WorkspaceDisplayReplayVariableSubstitutions;
    restoreDisplayState: (state: WorkspaceInstanceStateSlot) => void;
  };
  runtime: {
    activeRuntimeState: WorkspaceRuntimeState;
    restoreRuntimeState: (state: WorkspaceRuntimeState) => void;
  };
  /** The one calculator-shell surface left: old Calculus, removed with OLD-CODE-REMOVAL. */
  calculus: SurfaceStateAdapter<CalculusSurfaceState>;
};

export function useWorkspaceTabsShellRuntime({
  calculus,
  commitVisibleModeSelection,
  currentMode,
  discardPendingHistoryTicketsForWorkspaceInstance,
  display,
  markPendingHistoryTicketsForWorkspaceInstanceAsStopping,
  pendingHistoryTickets,
  runtime,
  setEditorRuntimeStatusOverride,
  workspaceInstances,
}: WorkspaceTabsShellRuntimeOptions) {
  const workspaceDisplayHostRuntime = useWorkspaceDisplayStateHostRuntime({
    activeInstance: workspaceInstances.activeInstance,
    captureDisplayState: display.captureDisplayState,
    restoreDisplayState: display.restoreDisplayState,
    updateInstanceDisplayState: workspaceInstances.updateInstanceDisplayState,
  });
  const workspaceRuntimeHostRuntime = useWorkspaceRuntimeStateHostRuntime({
    activeInstance: workspaceInstances.activeInstance,
    activeRuntimeState: runtime.activeRuntimeState,
    restoreRuntimeState: runtime.restoreRuntimeState,
    updateInstanceRuntimeState: workspaceInstances.updateInstanceRuntimeState,
  });
  const workspaceStateHostRuntime = useWorkspaceSurfaceStateHostRuntime({
    workspaceInstances,
    calculus,
  });
  const workspaceDisplayHostRef = useRef<WorkspaceDisplayHostRuntime | null>(null);
  const workspaceRuntimeHostRef = useRef<WorkspaceRuntimeHostRuntime | null>(null);
  const workspaceStateHostRef = useRef<WorkspaceSurfaceHostRuntime | null>(null);

  useEffect(() => {
    workspaceDisplayHostRef.current = workspaceDisplayHostRuntime;
    workspaceRuntimeHostRef.current = workspaceRuntimeHostRuntime;
    workspaceStateHostRef.current = workspaceStateHostRuntime;
  }, [workspaceDisplayHostRuntime, workspaceRuntimeHostRuntime, workspaceStateHostRuntime]);

  useEffect(() => {
    workspaceDisplayHostRef.current?.captureActiveDisplayState();
    workspaceRuntimeHostRef.current?.captureActiveRuntimeState();
    workspaceStateHostRef.current?.syncSingletonMode(currentMode);
  }, [currentMode, workspaceInstances.syncSingletonMode]);

  const activateWorkspaceKind = useCallback((mode: ModeId) => {
    workspaceDisplayHostRef.current?.captureActiveDisplayState();
    workspaceRuntimeHostRef.current?.captureActiveRuntimeState();
    workspaceStateHostRef.current?.activateWorkspaceKind(mode);
  }, []);

  const retargetActiveWorkspaceKind = useCallback((mode: ModeId) => {
    if (workspaceInstances.activeInstance?.workspaceKind === mode) {
      return;
    }

    workspaceDisplayHostRef.current?.captureActiveDisplayState();
    workspaceRuntimeHostRef.current?.captureActiveRuntimeState();
    workspaceStateHostRef.current?.retargetActiveWorkspaceKind(mode);
  }, [
    workspaceInstances.activeInstance,
  ]);

  const createWorkspaceKindTab = useCallback((mode: ModeId) => {
    if (mode === 'guide' || mode === 'labs') {
      return;
    }

    workspaceDisplayHostRef.current?.captureActiveDisplayState();
    workspaceRuntimeHostRef.current?.captureActiveRuntimeState();
    workspaceStateHostRef.current?.createBlankInstance(mode);
  }, []);

  const workspaceTabsRuntime = useWorkspaceTabsRuntime({
    commitVisibleModeSelection,
    currentMode,
    discardPendingHistoryTicketsForWorkspaceInstance,
    markPendingHistoryTicketsForWorkspaceInstanceAsStopping,
    pendingHistoryTickets,
    setEditorRuntimeStatusOverride,
    workspaceDisplayHost: workspaceDisplayHostRuntime,
    workspaceInstances,
    workspaceRuntimeHost: workspaceRuntimeHostRuntime,
    workspaceStateHost: workspaceStateHostRuntime,
  });

  return {
    activateWorkspaceKind,
    createWorkspaceKindTab,
    retargetActiveWorkspaceKind,
    workspaceTabsRuntime,
  };
}
