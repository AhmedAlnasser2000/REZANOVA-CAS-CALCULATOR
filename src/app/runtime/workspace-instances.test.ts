import { describe, expect, it } from 'vitest';
import {
  clearWorkspaceInstanceState,
  closeOtherWorkspaceInstances,
  closeWorkspaceInstance,
  createBlankWorkspaceInstance,
  createInitialWorkspaceInstancesState,
  duplicateWorkspaceInstance,
  focusLatestWorkspaceKindOrCreate,
  focusWorkspaceInstance,
  openFormulaViewerWorkspaceInstance,
  openAppPageWorkspaceInstance,
  getActiveWorkspaceInstance,
  renameWorkspaceInstance,
  retargetActiveWorkspaceInstanceKind,
  updateWorkspaceInstanceDisplayState,
  updateWorkspaceInstanceRuntimeState,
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
      sourceWorkspaceInstanceId: 'equation.1',
      sourceWorkspaceKind: 'equation',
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
      displayState: null,
      runtimeState: null,
    });
  });

  it('focuses an existing instance and updates activation metadata', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = createBlankWorkspaceInstance(state, 'equation', options);
    state = focusWorkspaceInstance(state, 'calculate.1', options);

    expect(state.activeInstanceId).toBe('calculate.1');
    expect(getActiveWorkspaceInstance(state)?.lastActivatedAt).toBe(1002);
  });

  it('focuses the latest instance by kind or creates one when absent', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

    state = focusLatestWorkspaceKindOrCreate(state, 'equation', options);
    expect(state.activeInstanceId).toBe('equation.2');
    expect(state.instances).toHaveLength(2);

    state = createBlankWorkspaceInstance(state, 'equation', options);
    expect(state.activeInstanceId).toBe('equation.3');

    state = focusWorkspaceInstance(state, 'calculate.1', options);
    state = focusLatestWorkspaceKindOrCreate(state, 'equation', options);

    expect(state.activeInstanceId).toBe('equation.3');
    expect(state.instances).toHaveLength(3);
  });

  it('creates blank instances with the correct compartment metadata', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

    state = createBlankWorkspaceInstance(state, 'matrix', options);
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'matrix.2',
      workspaceKind: 'matrix',
      title: 'Matrix',
      // G1 STRIP1 (2026-12-04) removed the Linear Algebra compartment with its workspaces; their IDs resolve to the
      // App Shell under their own label, which the tab strip shows.
      compartmentId: 'app-shell',
      compartmentLabel: 'Matrix',
      surfaceLabel: 'Matrix workspace',
    });
  });

  it('builds a runtime context for OOE launch scoping', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = createBlankWorkspaceInstance(state, 'equation', options);
    const activeInstance = getActiveWorkspaceInstance(state);

    expect(activeInstance ? workspaceInstanceRuntimeContext(activeInstance) : null).toEqual({
      workspaceInstanceId: 'equation.2',
      workspaceInstanceLabel: 'Equation',
      workspaceInstanceRevision: 0,
      workspaceKind: 'equation',
      compartmentId: 'equation',
      compartmentLabel: 'Equation',
    });
  });

  it('opens Formula Viewer as a session-only workspace without OOE runtime context', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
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

    state = focusWorkspaceInstance(state, 'calculate.1', options);
    state = openFormulaViewerWorkspaceInstance(state, firstArtifact, options);

    expect(state.instances).toHaveLength(2);
    expect(state.activeInstanceId).toBe('formula-viewer.2');

    state = openFormulaViewerWorkspaceInstance(state, createFormulaViewerArtifact('two'), options);

    expect(state.instances.map((instance) => instance.workspaceKind))
      .toEqual(['calculate', 'formula-viewer', 'formula-viewer']);
    expect(state.activeInstanceId).toBe('formula-viewer.3');
  });

  it('opens Settings, History, and Guide as singleton app pages without OOE runtime context', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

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

    state = focusWorkspaceInstance(state, 'calculate.1', options);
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

    state = focusWorkspaceInstance(state, 'calculate.1', options);
    state = openAppPageWorkspaceInstance(state, 'guide-page', options);

    expect(state.instances.filter((instance) => instance.workspaceKind === 'guide-page'))
      .toHaveLength(1);
    expect(state.activeInstanceId).toBe('guide-page.4');
  });

  it('creates independent Graph pages with monotonic titles, session state, and runtime context', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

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

  it('keeps Graph creation non-singleton and blocks retarget, duplicate, and clear shortcuts', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = focusLatestWorkspaceKindOrCreate(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    state = focusLatestWorkspaceKindOrCreate(state, GRAPHING_PAGE_WORKSPACE_KIND, options);
    expect(state.instances.filter((instance) => instance.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND)).toHaveLength(2);

    const graphId = state.activeInstanceId;
    const graphState = getActiveWorkspaceInstance(state)?.surfaceState;
    expect(duplicateWorkspaceInstance(state, graphId, options)).toBe(state);
    expect(clearWorkspaceInstanceState(state, graphId, options)).toBe(state);
    expect(retargetActiveWorkspaceInstanceKind(state, 'calculate', options)).toBe(state);
    expect(getActiveWorkspaceInstance(state)?.surfaceState).toBe(graphState);
  });

  it('renames with trimmed titles and falls back to the default label', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

    state = renameWorkspaceInstance(state, 'calculate.1', '  Scratch numeric  ', options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Scratch numeric');
    expect(getActiveWorkspaceInstance(state)?.titleSource).toBe('custom');

    state = renameWorkspaceInstance(state, 'calculate.1', '   ', options);
    expect(getActiveWorkspaceInstance(state)?.title).toBe('Calculate');
    expect(getActiveWorkspaceInstance(state)?.titleSource).toBe('default');
  });

  it('retargets the active instance to a new kind and invalidates prior surface state', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = updateWorkspaceInstanceSurfaceState(
      state,
      'calculate.1',
      { draft: '56+76' },
      options,
    );
    state = updateWorkspaceInstanceDisplayState(
      state,
      'calculate.1',
      { ansLatex: '132' },
      options,
    );
    state = retargetActiveWorkspaceInstanceKind(state, 'calculus', options);

    expect(state.activeInstanceId).toBe('calculate.1');
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'calculate.1',
      workspaceKind: 'calculus',
      title: 'Calculus',
      titleSource: 'default',
      compartmentId: 'calculus',
      navigationRevision: 1,
      surfaceState: null,
      displayState: null,
      runtimeState: null,
    });
  });

  it('preserves custom tab titles when retargeting the active instance', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = renameWorkspaceInstance(state, 'calculate.1', 'Scratch', options);
    state = retargetActiveWorkspaceInstanceKind(state, 'equation', options);

    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'calculate.1',
      workspaceKind: 'equation',
      title: 'Scratch',
      titleSource: 'custom',
      navigationRevision: 1,
    });
  });

  it('duplicates metadata and placeholder state into a new active instance', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = renameWorkspaceInstance(state, 'calculate.1', 'Scratch', options);
    state = updateWorkspaceInstanceSurfaceState(
      state,
      'calculate.1',
      { draft: 'x+1' },
      options,
    );
    state = duplicateWorkspaceInstance(state, 'calculate.1', options);

    expect(state.activeInstanceId).toBe('calculate.2');
    expect(state.instances).toHaveLength(2);
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      title: 'Scratch copy',
      titleSource: 'custom',
      workspaceKind: 'calculate',
      compartmentId: 'app-shell',
      navigationRevision: 0,
      surfaceState: { draft: 'x+1' },
      displayState: null,
      runtimeState: null,
    });
  });

  it('duplicates with an explicit captured surface-state override', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = updateWorkspaceInstanceSurfaceState(
      state,
      'calculate.1',
      { draft: 'stale' },
      options,
    );
    state = duplicateWorkspaceInstance(state, 'calculate.1', {
      ...options,
      surfaceState: { draft: 'live' },
    });

    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'calculate.2',
      surfaceState: { draft: 'live' },
    });
  });

  it('updates a surface-state slot without changing the active instance', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

    state = updateWorkspaceInstanceSurfaceState(
      state,
      'calculate.1',
      { latex: 'x^2' },
      options,
    );

    expect(state.activeInstanceId).toBe('calculate.1');
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      surfaceState: { latex: 'x^2' },
      updatedAt: 1001,
    });
  });

  it('updates a display-state slot with direct values and updater functions', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

    state = updateWorkspaceInstanceDisplayState(
      state,
      'calculate.1',
      { ansLatex: '2', displayOutcome: null },
      options,
    );
    state = updateWorkspaceInstanceDisplayState(
      state,
      'calculate.1',
      (currentState) => ({ ...(currentState ?? {}), ansLatex: '4' }),
      options,
    );

    expect(state.activeInstanceId).toBe('calculate.1');
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      displayState: { ansLatex: '4', displayOutcome: null },
      updatedAt: 1002,
    });
  });

  it('updates a runtime-state slot with direct values and updater functions', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');

    state = updateWorkspaceInstanceRuntimeState(
      state,
      'calculate.1',
      { editorAnalysisStopped: true },
      options,
    );
    state = updateWorkspaceInstanceRuntimeState(
      state,
      'calculate.1',
      (currentState) => ({ ...(currentState ?? {}), runtimeStatusOverride: 'Stop requested' }),
      options,
    );

    expect(state.activeInstanceId).toBe('calculate.1');
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      runtimeState: {
        editorAnalysisStopped: true,
        runtimeStatusOverride: 'Stop requested',
      },
      updatedAt: 1002,
    });
  });

  it('clears state placeholders without changing identity', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = {
      ...state,
      instances: state.instances.map((instance) => ({
        ...instance,
        surfaceState: { draft: 'x+1' },
        displayState: { result: '2' },
        runtimeState: { busy: true },
      })),
    };
    state = clearWorkspaceInstanceState(state, 'calculate.1', options);

    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'calculate.1',
      surfaceState: null,
      displayState: null,
      runtimeState: null,
    });
  });

  it('closes instances and keeps the latest remaining instance active', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = createBlankWorkspaceInstance(state, 'equation', options);
    state = createBlankWorkspaceInstance(state, 'calculus', options);
    state = focusWorkspaceInstance(state, 'equation.2', options);
    state = closeWorkspaceInstance(state, 'equation.2', options);

    expect(state.instances.map((instance) => instance.id)).toEqual(['calculate.1', 'calculus.3']);
    expect(state.activeInstanceId).toBe('calculus.3');
  });

  it('closing the final instance creates a blank Equation fallback', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = closeWorkspaceInstance(state, 'calculate.1', options);

    expect(state.instances).toHaveLength(1);
    expect(getActiveWorkspaceInstance(state)).toMatchObject({
      id: 'new-equation.1',
      workspaceKind: 'new-equation',
      title: 'Equation',
    });
  });

  it('closes other instances around the selected target', () => {
    const options = createDeterministicOptions();
    let state = createInitialWorkspaceInstancesState(options, 'calculate');
    state = createBlankWorkspaceInstance(state, 'equation', options);
    state = createBlankWorkspaceInstance(state, 'calculus', options);
    state = closeOtherWorkspaceInstances(state, 'equation.2');

    expect(state.instances.map((instance) => instance.id)).toEqual(['equation.2']);
    expect(state.activeInstanceId).toBe('equation.2');
  });
});
