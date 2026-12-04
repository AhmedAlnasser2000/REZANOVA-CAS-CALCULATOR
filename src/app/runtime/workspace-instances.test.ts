import { describe, expect, it } from 'vitest';
import {
  closeOtherWorkspaceInstances,
  closeWorkspaceInstance,
  createBlankWorkspaceInstance,
  createInitialWorkspaceInstancesState,
  focusLatestWorkspaceKindOrCreate,
  focusWorkspaceInstance,
  openFormulaViewerWorkspaceInstance,
  openAppPageWorkspaceInstance,
  getActiveWorkspaceInstance,
  renameWorkspaceInstance,
  updateWorkspaceInstanceSurfaceState,
  workspaceInstanceRuntimeContext,
  type WorkspaceInstanceFactoryOptions,
  type WorkspaceKind,
} from './workspace-instances';
import {
  buildFormulaViewerArtifact,
  formulaViewerArtifactFromSurfaceState,
  type FormulaViewerArtifact,
} from './formula-viewer-artifacts';
import type { DisplayBlock } from '../../lib/display/result/display-blocks';
import { GRAPHING_PAGE_WORKSPACE_KIND } from './app-page-workspaces';
import { isGraphWorkspaceSessionState } from '../graphing/graph-workspace-session-validation';

function createDeterministicOptions(): Required<WorkspaceInstanceFactoryOptions> {
  let timestamp = 1000;
  return {
    idFactory: (workspaceKind: WorkspaceKind, order: number) => `${workspaceKind}.${order}`,
    now: () => timestamp++,
  };
}

function createFormulaViewerArtifact(suffix = 'one'): FormulaViewerArtifact {
  const block: DisplayBlock = {
    id: `answer.${suffix}`,
    kind: 'answer',
    label: 'Answer',
    rawContent: [],
    renderKind: 'caseMath',
    text: 'z\\in',
    lines: [
      {
        conditionLatex: String.raw`\Delta>0`,
        groupLatex: String.raw`F=b`,
        id: `row.${suffix}`,
        latex: `z_${suffix}`,
      },
    ],
  };
  return buildFormulaViewerArtifact({
    block,
    displayBlocks: [block],
    now: () => 5,
    source: {
      sourceWorkspaceInstanceId: 'new-equation.1',
      sourceWorkspaceKind: 'new-equation',
      sourceWorkspaceTitle: 'Equation',
    },
  });
}

describe('workspace instance model', () => {
  it('creates an initial blank Equation instance', () => {
    const options = createDeterministicOptions();
    const state = createInitialWorkspaceInstancesState(options);
    const activeInstance = getActiveWorkspaceInstance(state);

    expect(state.activeInstanceId).toBe('new-equation.1');
    expect(state.instances).toHaveLength(1);
    expect(state.nextOrder).toBe(2);
    expect(state.nextGraphSequence).toBe(1);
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
      title: 'New Integration',
      // New Integration lives in the Calculus compartment.
      compartmentId: 'calculus',
      compartmentLabel: 'Calculus',
      surfaceLabel: 'New Integration',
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

  it('opens Formula Viewer as a session-only workspace without OOE runtime context', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'notebook');
    const firstArtifact = createFormulaViewerArtifact('one');

    state = openFormulaViewerWorkspaceInstance(state, firstArtifact, options);
    const firstViewer = getActiveWorkspaceInstance(state);

    expect(firstViewer).toMatchObject({
      id: 'formula-viewer.2',
      workspaceKind: 'formula-viewer',
      title: 'Formula Viewer',
      compartmentId: 'app-shell',
      compartmentLabel: 'Formula Viewer',
      surfaceLabel: 'Formula Viewer',
    });
    expect(firstViewer ? workspaceInstanceRuntimeContext(firstViewer) : null).toBeNull();
    expect(formulaViewerArtifactFromSurfaceState(firstViewer?.surfaceState))
      .toBe(firstArtifact);

    state = focusWorkspaceInstance(state, 'notebook.1', options);
    state = openFormulaViewerWorkspaceInstance(state, firstArtifact, options);

    expect(state.instances).toHaveLength(2);
    expect(state.activeInstanceId).toBe('formula-viewer.2');

    state = openFormulaViewerWorkspaceInstance(state, createFormulaViewerArtifact('two'), options);

    expect(state.instances.map((instance) => instance.workspaceKind))
      .toEqual(['notebook', 'formula-viewer', 'formula-viewer']);
    expect(state.activeInstanceId).toBe('formula-viewer.3');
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

  it('creates independent Graph pages with monotonic titles, session state, and runtime context', () => {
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
      title: 'Untitled Graph',
      titleSource: 'default',
      compartmentId: 'graphing',
      compartmentLabel: 'Graphing',
      surfaceLabel: 'Graphing page',
    });
    expect(secondGraph).toMatchObject({
      id: 'graphing.3',
      workspaceKind: 'graphing',
      title: 'Untitled Graph 2',
    });
    expect(isGraphWorkspaceSessionState(firstGraph?.surfaceState)).toBe(true);
    expect(isGraphWorkspaceSessionState(secondGraph?.surfaceState)).toBe(true);
    expect(firstGraph?.surfaceState).not.toBe(secondGraph?.surfaceState);
    expect(workspaceInstanceRuntimeContext(secondGraph!)).toMatchObject({
      workspaceInstanceId: 'graphing.3',
      workspaceInstanceLabel: 'Untitled Graph 2',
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
      .toBe('Untitled Graph 2');

    state = closeWorkspaceInstance(state, firstGraphId, options);
    state = createBlankWorkspaceInstance(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Untitled Graph 3');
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
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'new-equation.1',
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
