// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { act, renderHook, waitFor } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';
import type {
  WorkspaceInstanceFactoryOptions,
  WorkspaceKind,
} from './workspace-instances';
import {
  getGraphWorkspaceModuleLoadState,
  resetGraphWorkspaceModuleLoaderForTest,
} from './graph-workspace-module-loader';

function createDeterministicOptions(): Required<WorkspaceInstanceFactoryOptions> {
  let timestamp = 2000;
  return {
    idFactory: (workspaceKind: WorkspaceKind, order: number) => `${workspaceKind}.${order}`,
    now: () => timestamp++,
  };
}

describe('useWorkspaceInstancesRuntime', () => {
  it('loads the Graph runtime chunk only after a Graph instance becomes active', async () => {
    resetGraphWorkspaceModuleLoaderForTest();
    const hook = renderHook(() => useWorkspaceInstancesRuntime({ ...createDeterministicOptions(), initialWorkspaceKind: 'notebook' }));
    expect(getGraphWorkspaceModuleLoadState()).toBe('idle');

    act(() => {
      hook.result.current.createBlankInstance('graphing');
    });

    await waitFor(() => {
      expect(getGraphWorkspaceModuleLoadState()).toBe('loaded');
    });
    expect(hook.result.current.activeRuntimeContext).toMatchObject({
      workspaceInstanceId: 'graphing.2',
      workspaceKind: 'graphing',
      compartmentId: 'graphing',
    });
  });

  it('starts with a single active Equation instance', () => {
    const hook = renderHook(() => useWorkspaceInstancesRuntime(createDeterministicOptions()));

    expect(hook.result.current.activeInstance).toMatchObject({
      id: 'new-equation.1',
      workspaceKind: 'new-equation',
      title: 'Equation',
    });
    expect(hook.result.current.workspaceInstances).toHaveLength(1);
  });

  it('opens singleton app pages once and focuses them again', () => {
    const hook = renderHook(() => useWorkspaceInstancesRuntime(createDeterministicOptions()));

    act(() => {
      hook.result.current.openAppPageInstance('settings');
      hook.result.current.focusInstance('new-equation.1');
      hook.result.current.openAppPageInstance('settings');
    });

    expect(hook.result.current.activeInstance).toMatchObject({
      id: 'settings.2',
      workspaceKind: 'settings',
    });
    expect(hook.result.current.workspaceInstances).toHaveLength(2);
  });

  it('exposes active runtime context and open-instance checks', () => {
    const hook = renderHook(() => useWorkspaceInstancesRuntime({ ...createDeterministicOptions(), initialWorkspaceKind: 'notebook' }));

    act(() => {
      hook.result.current.createBlankInstance('new-equation');
    });

    expect(hook.result.current.activeRuntimeContext).toMatchObject({
      workspaceInstanceId: 'new-equation.2',
      workspaceInstanceLabel: 'Equation',
      workspaceInstanceRevision: 0,
      workspaceKind: 'new-equation',
    });
    expect(hook.result.current.isWorkspaceInstanceOpen('new-equation.2')).toBe(true);
    expect(hook.result.current.isWorkspaceInstanceOpen('new-equation.2', {
      workspaceInstanceRevision: 0,
    })).toBe(true);
    expect(hook.result.current.isWorkspaceInstanceOpen('new-equation.2', {
      workspaceInstanceRevision: 1,
    })).toBe(false);
    expect(hook.result.current.isWorkspaceInstanceOpen('new-equation.missing')).toBe(false);
  });

  it('supports rename, close others, close, and final-tab fallback operations', () => {
    const hook = renderHook(() => useWorkspaceInstancesRuntime({ ...createDeterministicOptions(), initialWorkspaceKind: 'notebook' }));

    act(() => {
      hook.result.current.createBlankInstance('graphing');
      hook.result.current.renameInstance('graphing.2', '  Scratch  ');
    });

    expect(hook.result.current.activeInstance).toMatchObject({
      id: 'graphing.2',
      title: 'Scratch',
    });

    act(() => {
      hook.result.current.closeOtherInstances('graphing.2');
      hook.result.current.closeInstance('graphing.2');
    });

    // Closing the last tab leaves a blank Equation tab, the starting workspace.
    expect(hook.result.current.activeInstance).toMatchObject({
      id: 'new-equation.1',
      workspaceKind: 'new-equation',
      title: 'Equation',
    });
    expect(hook.result.current.workspaceInstances).toHaveLength(1);
  });
});
