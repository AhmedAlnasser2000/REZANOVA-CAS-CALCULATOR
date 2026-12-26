// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import {
  closeOtherWorkspaceInstances,
  closeWorkspaceInstance,
  createBlankWorkspaceInstance,
  createInitialWorkspaceInstancesState,
  focusLatestWorkspaceKindOrCreate,
  focusWorkspaceInstance,
  openAppPageWorkspaceInstance,
  getActiveWorkspaceInstance,
  renameWorkspaceInstance,
  updateWorkspaceInstanceSurfaceState,
  workspaceInstanceRuntimeContext,
  type WorkspaceInstanceFactoryOptions,
  type WorkspaceKind,
} from './workspace-instances';
import { GRAPHING_PAGE_WORKSPACE_KIND } from './app-page-workspaces';
import { isGraphWorkspaceSessionState } from '../graphing/graph-workspace-session-validation';

function createDeterministicOptions(): Required<WorkspaceInstanceFactoryOptions> {
  let timestamp = 1000;
  return {
    idFactory: (workspaceKind: WorkspaceKind, order: number) => `${workspaceKind}.${order}`,
    now: () => timestamp++,
  };
}

describe('workspace instance model', () => {
  it('creates an initial blank Equation instance', () => {
    const options = createDeterministicOptions();
    const state = createInitialWorkspaceInstancesState(options);
    const activeInstance = getActiveWorkspaceInstance(state);

    expect(state.activeInstanceId).toBe('new-equation.1');
    expect(state.instances).toHaveLength(1);
    expect(state.nextOrder).toBe(2);
    expect(activeInstance).toMatchObject({
      workspaceKind: 'new-equation',
      title: 'Equation',
      titleSource: 'default',
      compartmentId: 'equation',
      navigationRevision: 0,
      surfaceState: null,
    });
  });

  it('focuses an existing instance and updates activation metadata', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    state = focusWorkspaceInstance(state, 'notebook.1', options);

    expect(state.activeInstanceId).toBe('notebook.1');
    expect(getActiveWorkspaceInstance(state)?.lastActivatedAt).toBe(1002);
  });

  it('focuses the latest instance by kind or creates one when absent', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');

    state = focusLatestWorkspaceKindOrCreate(state, 'new-equation', options);
    expect(state.activeInstanceId).toBe('new-equation.2');
    expect(state.instances).toHaveLength(2);

    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    expect(state.activeInstanceId).toBe('new-equation.3');

    state = focusWorkspaceInstance(state, 'notebook.1', options);
    state = focusLatestWorkspaceKindOrCreate(state, 'new-equation', options);

    expect(state.activeInstanceId).toBe('new-equation.3');
    expect(state.instances).toHaveLength(3);
  });

  it('creates blank instances with the correct compartment metadata', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');

    state = createBlankWorkspaceInstance(state, 'new-integration', options);
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'new-integration.2',
      workspaceKind: 'new-integration',
      title: 'Integration',
      // Integration lives in the Calculus compartment.
      compartmentId: 'calculus',
      compartmentLabel: 'Calculus',
      surfaceLabel: 'Integration',
    });
    expect(getActiveWorkspaceInstance(createInitialWorkspaceInstancesState(options, 'notebook'))).toMatchObject({
      workspaceKind: 'notebook',
      title: 'Notebook',
      compartmentId: 'app-shell',
      compartmentLabel: 'App Page',
      surfaceLabel: 'Notebook page',
    });
  });

  it('builds a runtime context for OOE launch scoping', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    const activeInstance = getActiveWorkspaceInstance(state);

    expect(activeInstance ? workspaceInstanceRuntimeContext(activeInstance) : null).toEqual({
      workspaceInstanceId: 'new-equation.2',
      workspaceInstanceLabel: 'Equation',
      workspaceInstanceRevision: 0,
      workspaceKind: 'new-equation',
      compartmentId: 'equation',
      compartmentLabel: 'Equation',
    });
  });

  it('opens Settings, History, and Guide as singleton app pages without OOE runtime context', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');

    state = openAppPageWorkspaceInstance(state, 'settings', options);
    const settingsPage = getActiveWorkspaceInstance(state);

    expect(settingsPage).toMatchObject({
      id: 'settings.2',
      workspaceKind: 'settings',
      title: 'Settings',
      compartmentId: 'app-shell',
      compartmentLabel: 'App Page',
      surfaceLabel: 'Settings page',
    });
    expect(settingsPage ? workspaceInstanceRuntimeContext(settingsPage) : null).toBeNull();

    state = focusWorkspaceInstance(state, 'notebook.1', options);
    state = openAppPageWorkspaceInstance(state, 'settings', options);

    expect(state.instances.filter((instance) => instance.workspaceKind === 'settings'))
      .toHaveLength(1);
    expect(state.activeInstanceId).toBe('settings.2');

    state = openAppPageWorkspaceInstance(state, 'history', options);

    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'history.3',
      workspaceKind: 'history',
      title: 'History',
      compartmentId: 'app-shell',
    });
    expect(workspaceInstanceRuntimeContext(getActiveWorkspaceInstance(state)!)).toBeNull();

    state = openAppPageWorkspaceInstance(state, 'guide-page', options);

    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'guide-page.4',
      workspaceKind: 'guide-page',
      title: 'Guide',
      compartmentId: 'app-shell',
      compartmentLabel: 'App Page',
      surfaceLabel: 'Guide page',
    });
    expect(workspaceInstanceRuntimeContext(getActiveWorkspaceInstance(state)!)).toBeNull();

    state = focusWorkspaceInstance(state, 'notebook.1', options);
    state = openAppPageWorkspaceInstance(state, 'guide-page', options);

    expect(state.instances.filter((instance) => instance.workspaceKind === 'guide-page'))
      .toHaveLength(1);
    expect(state.activeInstanceId).toBe('guide-page.4');
  });

  it('creates independent Graph pages with numbered titles, session state, and runtime context', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');

    state = createBlankWorkspaceInstance(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    const firstGraphId = state.activeInstanceId;
    state = createBlankWorkspaceInstance(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    const secondGraphId = state.activeInstanceId;
    const firstGraph = state.instances.find((instance) => instance.id === firstGraphId);
    const secondGraph = state.instances.find((instance) => instance.id === secondGraphId);

    expect(firstGraph).toMatchObject({
      id: 'graphing.2',
      workspaceKind: 'graphing',
      title: 'Graphing',
      titleSource: 'default',
      compartmentId: 'graphing',
      compartmentLabel: 'Graphing',
      surfaceLabel: 'Graphing page',
    });
    expect(secondGraph).toMatchObject({
      id: 'graphing.3',
      workspaceKind: 'graphing',
      title: 'Graphing 2',
    });
    expect(isGraphWorkspaceSessionState(firstGraph?.surfaceState)).toBe(true);
    expect(isGraphWorkspaceSessionState(secondGraph?.surfaceState)).toBe(true);
    expect(firstGraph?.surfaceState).not.toBe(secondGraph?.surfaceState);
    expect(workspaceInstanceRuntimeContext(secondGraph!)).toMatchObject({
      workspaceInstanceId: 'graphing.3',
      workspaceInstanceLabel: 'Graphing 2',
      workspaceKind: 'graphing',
      compartmentId: 'graphing',
      compartmentLabel: 'Graphing',
    });

    state = renameWorkspaceInstance(state, firstGraphId, 'Quadratic study', options);
    const renamed = state.instances.find((instance) => instance.id === firstGraphId);
    expect(renamed).toMatchObject({ title: 'Quadratic study', titleSource: 'custom' });
    if (!isGraphWorkspaceSessionState(renamed?.surfaceState)) {
      throw new Error('Expected renamed Graph session state.');
    }
    expect(renamed.surfaceState.document).toMatchObject({
      title: 'Quadratic study',
      contentRevision: 1,
      mathematicsRevision: 0,
    });
    expect((secondGraph?.surfaceState as { document?: { title?: string } }).document?.title)
      .toBe('Graphing 2');

    state = closeWorkspaceInstance(state, firstGraphId, options);
    state = createBlankWorkspaceInstance(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Graphing');
  });

  it('keeps Graph creation non-singleton', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    state = focusLatestWorkspaceKindOrCreate(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    state = focusLatestWorkspaceKindOrCreate(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    expect(state.instances.filter((instance) => instance.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND)).toHaveLength(2);
  });

  it('renames with trimmed titles and falls back to the default label', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');

    state = renameWorkspaceInstance(state, 'notebook.1', '  Scratch numeric  ', options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Scratch numeric');
    expect(getActiveWorkspaceInstance(state)?.titleSource).toBe('custom');

    state = renameWorkspaceInstance(state, 'notebook.1', '   ', options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Notebook');
    expect(getActiveWorkspaceInstance(state)?.titleSource).toBe('default');
  });

  it('numbers automatic names from the second open tab on and never shares one (APP-FRAME1)', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options);
    const titles = () => state.instances.map((instance) => instance.title);
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    expect(titles()).toEqual(['Equation', 'Equation 2', 'Equation 3']);

    // The number that a closed tab had is free again.
    state = closeWorkspaceInstance(state, 'new-equation.2', options);
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    expect(titles()).toEqual(['Equation', 'Equation 3', 'Equation 2']);

    // A saved draft brings the name it had: taken, so it gets the first free one.
    state = renameWorkspaceInstance(state, state.activeInstanceId, 'Equation', options);
    expect(titles()).toEqual(['Equation', 'Equation 3', 'Equation 2']);
    // A name a person chose stays, also next to its twin.
    state = renameWorkspaceInstance(state, state.activeInstanceId, 'Homework', options);
    state = renameWorkspaceInstance(state, 'new-equation.1', 'Homework', options);
    expect(titles()).toEqual(['Homework', 'Equation 3', 'Homework']);
  });

  it('gives a tab saved or named under the old automatic names the new one (APP-FRAME1)', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    for (const [kind, old, name] of [
      ['new-integration', 'New Integration', 'Integration'], ['graphing', 'Untitled Graph 7', 'Graphing'], ['notebook', 'Untitled Notebook', 'Notebook 2'],
    ] as const) {
      state = createBlankWorkspaceInstance(state, kind, options);
      state = renameWorkspaceInstance(state, state.activeInstanceId, old, options);
      expect(getActiveWorkspaceInstance(state)).toMatchObject({ title: name, titleSource: 'default' });
    }
    // Notebook tells its title again and again: the tab keeps its number, also when a lower one is free by now.
    const notebook = state.activeInstanceId;
    state = closeWorkspaceInstance(state, 'notebook.1', options);
    state = renameWorkspaceInstance(state, notebook, 'Untitled Notebook', options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Notebook 2');
    state = renameWorkspaceInstance(state, notebook, 'New Integrations of 2026', options);
    expect(getActiveWorkspaceInstance(state)).toMatchObject({ title: 'New Integrations of 2026', titleSource: 'custom' });
  });

  it('updates a surface-state slot without changing the active instance', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');

    state = updateWorkspaceInstanceSurfaceState(
      state,
      'notebook.1',
      { latex: 'x^2' },
      options,
    );

    expect(state.activeInstanceId).toBe('notebook.1');
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      surfaceState: { latex: 'x^2' },
      updatedAt: 1001,
    });
  });

  it('closes instances and keeps the latest remaining instance active', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    state = createBlankWorkspaceInstance(state, 'new-integration', options);
    state = focusWorkspaceInstance(state, 'new-equation.2', options);
    state = closeWorkspaceInstance(state, 'new-equation.2', options);

    expect(state.instances.map((instance) => instance.id)).toEqual(['notebook.1', 'new-integration.3']);
    expect(state.activeInstanceId).toBe('new-integration.3');
  });

  it('closing the final instance creates a blank Equation fallback', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    state = closeWorkspaceInstance(state, 'notebook.1', options);

    expect(state.instances).toHaveLength(1);
    // Its number is a new one: the closed tab keeps its ID, under which it can come back.
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'new-equation.2',
      workspaceKind: 'new-equation',
      title: 'Equation',
    });
  });

  it('closes other instances around the selected target', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    state = createBlankWorkspaceInstance(state, 'new-equation', options);
    state = createBlankWorkspaceInstance(state, 'new-integration', options);
    state = closeOtherWorkspaceInstances(state, 'new-equation.2');

    expect(state.instances.map((instance) => instance.id)).toEqual(['new-equation.2']);
    expect(state.activeInstanceId).toBe('new-equation.2');
  });
});
