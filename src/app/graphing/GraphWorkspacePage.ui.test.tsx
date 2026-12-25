// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { GraphAnalysisRequestV1, GraphSampleRequestV6 } from '../../lib/graphing';
import { GraphAxisUnitsContext } from './axis-units-context';
import { createGraphWorkspaceSessionState } from './graph-workspace-session';
import { createGraphNoteItem, replaceGraphDocumentNote } from './graph-document';
import GraphWorkspacePage from './GraphWorkspacePage';
import '../../styles/app/shell.css';
import '../../styles/app/graphing.css';

const { createGraphThreeRenderer, runGraphAnalyzeWithOoe, runGraphSampleWithOoe, threeRenderer } = vi.hoisted(() => {
  const threeRenderer = {
    capabilities: {
      rendererId: 'three-webgl', interactive: true, hitTesting: true, regionFill: true,
      polarGrid: false, contextRecovery: true, maximumVertices: 350_000,
    },
    mount: vi.fn(), resize: vi.fn(), setView: vi.fn(), setScene: vi.fn(),
    setPresentation: vi.fn(), setCamera: vi.fn(), clear: vi.fn(), dispose: vi.fn(),
    getSurfaceGrid: vi.fn(() => null), hitTest: vi.fn(() => null),
    handleContextRestored: vi.fn(),
  };
  return {
  createGraphThreeRenderer: vi.fn(async () => threeRenderer),
  runGraphAnalyzeWithOoe: vi.fn(async (request: GraphAnalysisRequestV1) => ({
    payload: {
      version: 1 as const, requestId: request.requestId, workspaceInstanceId: request.workspaceInstanceId,
      documentId: request.documentId, revisions: request.revisions, status: 'complete' as const,
      evidence: [{ version: 1 as const, evidenceId: `${request.requestId}.root`, documentId: request.documentId,
        revisions: request.revisions, itemIds: [request.items[0]!.itemId], feature: 'root' as const,
        level: 'exact-proved' as const,
        coordinates: { x: { kind: 'exact' as const, value: { canonicalLatex: '2', mathJson: 2 } },
          y: { kind: 'exact' as const, value: { canonicalLatex: '0', mathJson: 0 } } },
        conditions: [], basis: { source: 'graph-symbolic' as const, validator: 'test proof' } },
      { version: 1 as const, evidenceId: `${request.requestId}.estimate`, documentId: request.documentId,
        revisions: request.revisions, itemIds: [request.items[0]!.itemId], feature: 'extremum' as const,
        level: 'sampled-estimate' as const, coordinates: { x: { kind: 'approximate' as const, value: 1 }, y: { kind: 'approximate' as const, value: 2 } },
        conditions: [], basis: { source: 'sampler' as const } }],
      canonicalResult: { version: 7 as const, outcomeKind: 'success' as const, title: 'Graph analysis', warnings: [] },
      stopReasons: [], diagnostics: { elapsedMs: 1, evaluatedPointCount: 3, exactFindingCount: 1, validatedFindingCount: 0, analysisRevision: request.revisions.mathematics },
    },
    ooe: { commitAssessment: { commitDecision: 'committed' as const } },
  })),
  threeRenderer,
  runGraphSampleWithOoe: vi.fn(async (request: GraphSampleRequestV6) => ({
  payload: {
    version: 6 as const,
    requestId: request.requestId,
    workspaceInstanceId: request.workspaceInstanceId,
    documentId: request.documentId,
    revisions: request.revisions,
    viewport: request.viewport,
    quality: request.quality,
    status: 'complete' as const,
    scene: { version: 2 as const, surfaceMeshes: [], complexTiles: [], planarScene: {
      sceneRevision: request.revisions.scene, mathematicsRevision: request.revisions.mathematics,
      viewportRevision: request.revisions.viewport, parameterRevision: request.revisions.parameter,
      paths: request.items.filter((item) => item.visible && (item.kind === 'piecewise'
        || (item.kind === 'relation' && item.relation.kind !== 'real-surface'))).map((item) => ({
        pathId: `${item.itemId}.path`,
        itemId: item.itemId,
        coordinates: new Float64Array([-2, -2, 0, 0, 2, 2]),
        segmentOffsets: new Uint32Array([0]),
        parameterValues: new Float64Array([-2, 0, 2]),
        closed: false,
      })),
      regions: [],
      pointBatches: request.items.filter((item) => item.visible && item.kind === 'point-set').map((item) => ({
        pointBatchId: `${item.itemId}.points`,
        itemId: item.itemId,
        coordinates: new Float64Array([1, 2, 3, 4]),
      })),
      labels: [],
    } },
    snapshotHash: 'graph64:test',
    stopReasons: [],
    itemEvidence: request.items.filter((item) => item.visible).map((item) => ({
      itemId: item.itemId,
      route: item.kind === 'relation' ? item.relation.kind : item.kind,
      achievedQuality: request.quality === 'preview' ? 'coarse' as const : request.quality === 'settled' ? 'settled' as const : 'polished' as const,
      estimatedMaximumErrorPixels: 0.2,
      cache: 'miss' as const,
      refinable: request.quality !== 'polish',
    })),
    evidence: { sampleCount: 3, vertexCount: 3, elapsedMs: 1, cacheBytes: 0, schedulerPasses: 1 },
  },
  ooe: {
    commitAssessment: { legality: 'commitAllowed' as const },
    releasedBufferBytes: 0,
  },
  })),
  };
});

vi.mock('../../lib/graphing', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../lib/graphing')>()),
  buildGraphSampleInputRevisionId: vi.fn((request: GraphSampleRequestV6) => (
    `input.graph.sample.${request.revisions.scene}`
  )),
  createGraphThreeRenderer,
  buildGraphAnalyzeInputRevisionId: vi.fn(() => 'input.graph.analyze.test'),
  releaseGraphSampleResultBuffers: vi.fn(() => 0),
  runGraphSampleWithOoe,
  runGraphAnalyzeWithOoe,
}));

const workspaceContext = {
  workspaceInstanceId: 'graphing.2',
  workspaceInstanceLabel: 'Untitled Graph',
  workspaceInstanceRevision: 1,
  workspaceKind: 'graphing',
  compartmentId: 'graphing',
  compartmentLabel: 'Graphing',
} as const;

function setMathFieldValue(field: HTMLElement, value: string) {
  (field as HTMLElement & { setValue: (latex: string) => void }).setValue(value);
  fireEvent.input(field);
}

const runGraphSampleWithOoeDefault = runGraphSampleWithOoe.getMockImplementation()!;

describe('GraphWorkspacePage', () => {
  beforeEach(() => {
    runGraphSampleWithOoe.mockClear();
    runGraphAnalyzeWithOoe.mockClear();
    createGraphThreeRenderer.mockClear();
    threeRenderer.dispose.mockClear();
  });

  it('creates focused Notes, reorders them, and never samples content-only edits', async () => {
    const onUpdateSession = vi.fn();
    render(
      <GraphWorkspacePage
        onUpdateSession={onUpdateSession}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    await new Promise((resolve) => setTimeout(resolve, 600));
    runGraphSampleWithOoe.mockClear();

    fireEvent.click(screen.getByRole('button', { name: '+ Add item' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Note' }));
    const first = await screen.findByRole('textbox', { name: 'Graph note' });
    await waitFor(() => expect(first).toHaveFocus());
    fireEvent.change(first, { target: { value: 'First note' } });
    await new Promise((resolve) => setTimeout(resolve, 260));
    expect(runGraphSampleWithOoe).not.toHaveBeenCalled();
    expect(onUpdateSession.mock.calls.at(-1)?.[0].document).toMatchObject({
      version: 4, mathematicsRevision: 0,
    });

    fireEvent.click(screen.getByRole('button', { name: '+ Add item' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Note' }));
    const notes = screen.getAllByRole('textbox', { name: 'Graph note' });
    fireEvent.change(notes[1]!, { target: { value: 'Second note' } });
    fireEvent.click(screen.getByRole('button', { name: 'Move item 2 up' }));
    expect(screen.getAllByRole('textbox', { name: 'Graph note' }).map((note) => (
      (note as HTMLTextAreaElement).value
    ))).toEqual(['Second note', 'First note']);

    const firstHandle = screen.getByRole('button', { name: 'Reorder item 1' });
    fireEvent.keyDown(firstHandle, { key: ' ' });
    fireEvent.keyDown(firstHandle, { key: 'ArrowDown' });
    fireEvent.keyDown(firstHandle, { key: ' ' });
    expect(screen.getAllByRole('textbox', { name: 'Graph note' }).map((note) => (
      (note as HTMLTextAreaElement).value
    ))).toEqual(['First note', 'Second note']);

    const transfer = new Map<string, string>();
    const dataTransfer = {
      effectAllowed: 'none',
      getData: (type: string) => transfer.get(type) ?? '',
      setData: (type: string, value: string) => transfer.set(type, value),
    };
    fireEvent.dragStart(screen.getByRole('button', { name: 'Reorder item 2' }), { dataTransfer });
    fireEvent.drop(screen.getAllByTestId('graph-persisted-row')[0]!, { dataTransfer });
    expect(screen.getAllByRole('textbox', { name: 'Graph note' }).map((note) => (
      (note as HTMLTextAreaElement).value
    ))).toEqual(['Second note', 'First note']);

    fireEvent.change(screen.getAllByRole('textbox', { name: 'Graph note' })[0]!, {
      target: { value: 'x'.repeat(16_385) },
    });
    expect(screen.getByRole('alert')).toHaveTextContent('No text was removed');
    expect((screen.getAllByRole('textbox', { name: 'Graph note' })[0] as HTMLTextAreaElement).value)
      .toBe('Second note');
  });

  it('renders Notes read-only when the presentation rail is active', () => {
    const base = createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph');
    const note = { ...createGraphNoteItem('note.1'), text: 'Presentation note' };
    const session = {
      ...base,
      document: replaceGraphDocumentNote(base.document, note),
      surface: { ...base.surface, presentationMode: true },
    };
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={session}
        workspaceContext={workspaceContext}
      />,
    );
    const textarea = screen.getByRole('textbox', { name: 'Graph note' });
    expect(textarea).toHaveAttribute('readonly');
    expect(screen.queryByRole('button', { name: 'Delete note' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Reorder item 1' })).not.toBeInTheDocument();
  });

  it('keeps one trailing blank row and plots a bare x expression without requiring y=', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );

    expect(screen.getAllByTestId('graph-expression-blank-row')).toHaveLength(1);
    const blankField = screen.getByTestId('graph-expression-editor-graphing.2.item.1');
    setMathFieldValue(blankField, '\\sin(x)');

    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(1);
    expect(screen.getAllByTestId('graph-expression-blank-row')).toHaveLength(1);
    expect(screen.queryByRole('button', { name: /Reorder item/u })).not.toBeInTheDocument();
    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    const request = runGraphSampleWithOoe.mock.calls.at(-1)?.[0];
    expect(request?.items[0]).toMatchObject({
      source: { sourceLatex: '\\sin(x)' },
      relation: { kind: 'explicit-y', origin: 'bare-expression' },
    });
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull());
  });

  it('preserves the exact MathLive element when the first character promotes its row', () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );

    const blankField = screen.getByTestId('graph-expression-editor-graphing.2.item.1');
    blankField.focus();
    setMathFieldValue(blankField, 's');

    expect(screen.getByTestId('graph-expression-editor-graphing.2.item.1')).toBe(blankField);
    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(1);
    expect(screen.getAllByTestId('graph-expression-blank-row')).toHaveLength(1);
  });

  it('renders explicit-x relations and finite point sets through distinct scene routes', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );

    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x=y^2');
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.2'),
      '\\{(1,2),(3,4)\\}',
    );

    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    const request = runGraphSampleWithOoe.mock.calls.at(-1)?.[0];
    expect(request?.items.map((item) => item.kind)).toEqual(['relation', 'point-set']);
    expect(request?.items[0]).toMatchObject({ relation: { kind: 'explicit-x' } });
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelectorAll('path')).toHaveLength(1));
    expect(screen.getByTestId('graph-scene-points').querySelectorAll('circle')).toHaveLength(2);
  });

  it('sends implicit inequalities as structured relation authority', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );

    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'x^2+y^2\\le 9',
    );

    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].items[0]).toMatchObject({
      kind: 'relation',
      relation: { kind: 'inequality', operator: '<=' },
    });
  });

  it('plots polar and parametric authority while offering an explicit polar-grid switch', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'r=2\\cos(2\\theta)',
    );
    expect(await screen.findByRole('button', { name: 'Switch to Polar grid' })).toBeVisible();
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(
      ([request]) => request.items[0]?.kind === 'relation'
        && request.items[0].relation.kind === 'polar-radius',
    )).toBe(true), { timeout: 2_500 });
    fireEvent.click(screen.getByRole('button', { name: 'Switch to Polar grid' }));
    expect(screen.getByRole('region', { name: /Interactive polar graph/u })).toBeVisible();
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.2'),
      '(\\cos(t),\\sin(t))',
    );
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].items[1])
      .toMatchObject({ relation: { kind: 'parametric-curve', parameterSymbol: 't' } }));

    fireEvent.click(screen.getByRole('button', { name: 'Grid & Axes' }));
    expect(screen.getByRole('region', { name: 'Grid and axes settings' })).toBeVisible();
    fireEvent.click(screen.getByRole('checkbox', { name: 'Unit Circle overlay' }));
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(
      ([request]) => request.overlays.unitCircle,
    )).toBe(true));
  });

  it('opens guided piecewise branches while retaining structured direct-entry authority', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'y=\\begin{cases}x^2&x<0\\\\\\sqrt{x}&x\\ge0\\end{cases}',
    );
    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].items[0]).toMatchObject({
      kind: 'piecewise',
      piecewise: { branches: [{ condition: { kind: 'comparison' } }, { condition: { kind: 'comparison' } }] },
    });
    const summary = screen.getByTestId('graph-piecewise-summary');
    const summaryEditor = screen.getByTestId('graph-expression-editor-graphing.2.item.1');
    const row = summary.closest('[data-testid="graph-expression-row"]');
    const expand = screen.getByRole('button', { name: 'Expand piecewise branches' });
    expect(summary).toBeVisible();
    expect(row).toHaveAttribute('data-piecewise-state', 'summary');
    expect(expand).toHaveAttribute('aria-expanded', 'false');
    expect(summaryEditor).toHaveAttribute('tabindex', '0');
    expect(screen.queryByRole('button', { name: /Reorder item/u })).not.toBeInTheDocument();
    fireEvent.click(expand);
    expect(screen.getByRole('group', { name: 'Piecewise branches' })).toBeInTheDocument();
    expect(row).toHaveAttribute('data-piecewise-state', 'expanded');
    expect(screen.getByRole('button', { name: 'Collapse piecewise branches' }))
      .toHaveAttribute('aria-expanded', 'true');
    expect(summaryEditor).toHaveAttribute('tabindex', '-1');
    fireEvent.click(screen.getByRole('button', { name: 'Collapse piecewise branches' }));
    expect(screen.queryByRole('group', { name: 'Piecewise branches' })).not.toBeInTheDocument();
    expect(row).toHaveAttribute('data-piecewise-state', 'summary');
    expect(summaryEditor).toHaveAttribute('tabindex', '0');
    fireEvent.click(screen.getByRole('button', { name: 'Expand piecewise branches' }));
    // Brace layout: a drag handle and an options menu per branch, Apply off until something changes.
    expect(screen.getAllByRole('button', { name: /^Move branch \d/u })).toHaveLength(2);
    expect(screen.getByRole('button', { name: 'Apply' })).toBeDisabled();
    fireEvent.click(screen.getByRole('button', { name: '+ Branch' }));
    expect(screen.getAllByRole('button', { name: /^Branch \d options$/u })).toHaveLength(3);
    fireEvent.click(screen.getByRole('button', { name: 'Branch 3 options' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Remove branch 3' }));
    const firstValue = screen.getByTestId(/graph-piecewise-draft-value-.*branch\.1/u);
    setMathFieldValue(firstValue, 'x^3');
    fireEvent.click(screen.getByRole('button', { name: 'Apply' }));
    await waitFor(() => expect(screen.queryByRole('group', { name: 'Piecewise branches' })).not.toBeInTheDocument());
    fireEvent.click(screen.getByRole('button', { name: 'Undo graph edit' }));
    expect(screen.getByTestId('graph-expression-editor-graphing.2.item.1')).toHaveAttribute(
      'data-value', expect.stringContaining('x^2'),
    );
  });

  it('explains an unrecognized piecewise condition and clears the guidance after correction', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    fireEvent.click(screen.getByRole('button', { name: '+ Add item' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Piecewise Function' }));
    const condition = screen.getByTestId(/graph-piecewise-draft-condition-.*branch\.1/u);
    setMathFieldValue(condition, 'x+1');
    expect(await screen.findByText('A condition needs a comparison such as x < 2.')).toBeVisible();
    setMathFieldValue(condition, 'x<0');
    await waitFor(() => expect(screen.queryByText('A condition needs a comparison such as x < 2.'))
      .not.toBeInTheDocument(), { timeout: 800 });
  });

  it('creates piecewise authority only after the Add Item draft is complete', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    fireEvent.click(screen.getByRole('button', { name: '+ Add item' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Piecewise Function' }));
    expect(screen.getByTestId('graph-piecewise-authoring-draft')).toBeVisible();
    expect(screen.queryAllByTestId('graph-expression-row')).toHaveLength(0);
    const valueOne = screen.getByTestId(/graph-piecewise-draft-value-.*branch\.1/u);
    await waitFor(() => expect(document.activeElement).toBe(valueOne));
    setMathFieldValue(valueOne, 'x^2');
    setMathFieldValue(screen.getByTestId(/graph-piecewise-draft-condition-.*branch\.1/u), 'x<0');
    setMathFieldValue(screen.getByTestId(/graph-piecewise-draft-value-.*branch\.2/u), '\\sqrt{x}');
    expect(screen.getByTestId('graph-piecewise-authoring-draft')).toBeVisible();
    setMathFieldValue(screen.getByTestId(/graph-piecewise-draft-condition-.*branch\.2/u), 'x\\ge0');
    await waitFor(() => expect(screen.queryByTestId('graph-piecewise-authoring-draft')).not.toBeInTheDocument());
    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(1);
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(
      ([request]) => request.items[0]?.kind === 'piecewise',
    )).toBe(true));
  });

  it('retains incomplete piecewise authoring across an inactive-tab unmount', () => {
    const onUpdateSession = vi.fn();
    const rendered = render(
      <GraphWorkspacePage
        onUpdateSession={onUpdateSession}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    fireEvent.click(screen.getByRole('button', { name: '+ Add item' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Piecewise Function' }));
    setMathFieldValue(screen.getByTestId(/graph-piecewise-draft-value-.*branch\.1/u), 'x^2');
    rendered.unmount();
    const persisted = onUpdateSession.mock.calls.at(-1)?.[0];
    expect(persisted?.authoring.piecewiseDrafts[0].branches[0].valueLatex).toBe('x^2');

    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={persisted}
        workspaceContext={workspaceContext}
      />,
    );
    expect(screen.getByTestId(/graph-piecewise-draft-value-.*branch\.1/u)).toHaveAttribute('data-value', 'x^2');
    expect(screen.getAllByTestId('graph-expression-blank-row')).toHaveLength(1);
  });

  it('hides outdated piecewise geometry after invalid-edit grace until atomic recovery', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'y=\\begin{cases}x^2&x<0\\\\\\sqrt{x}&x\\ge0\\end{cases}',
    );
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelectorAll('path')).toHaveLength(1));
    fireEvent.click(screen.getByRole('button', { name: 'Expand piecewise branches' }));
    fireEvent.click(screen.getByRole('button', { name: '+ Branch' }));
    await waitFor(() => expect(screen.getByText('Complete piecewise branches')).toBeVisible(), { timeout: 1_000 });
    expect(screen.getByTestId('graph-scene-paths').querySelectorAll('path')).toHaveLength(0);
    fireEvent.click(screen.getByRole('button', { name: 'Branch 3 options' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Remove branch 3' }));
    fireEvent.click(screen.getByRole('button', { name: 'Apply' }));
    await waitFor(() => expect(screen.queryByText('Complete piecewise branches')).not.toBeInTheDocument());
    expect(screen.getByTestId('graph-scene-paths').querySelectorAll('path')).toHaveLength(1);
  });

  it('creates graph-local sliders explicitly and samples dependents through one parameter environment', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'a x',
    );
    expect(await screen.findByRole('button', { name: 'Create slider for a' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Create slider for a' }));
    const slider = await screen.findByRole('slider', { name: 'a slider' });
    expect(slider).toHaveValue('1');
    fireEvent.change(slider, { target: { value: '2' } });
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(
      ([request]) => request.parameterEnvironment.a === 2 && request.revisions.parameter >= 2,
    )).toBe(true));
    expect(screen.queryByRole('button', { name: 'Create slider for a' })).not.toBeInTheDocument();
  });

  it('renders authored finite definitions as editable graph-local parameter rows', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'a=2',
    );
    expect(await screen.findByTestId('graph-parameter-a')).toBeInTheDocument();
    expect(screen.getByText('Authored parameter')).toBeInTheDocument();
    expect(screen.getByRole('slider', { name: 'a slider' })).toHaveValue('2');
  });

  it('plays a slider from its Play button and pauses it', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(
      screen.getByTestId('graph-expression-editor-graphing.2.item.1'),
      'a x',
    );
    fireEvent.click(await screen.findByRole('button', { name: 'Create slider for a' }));
    fireEvent.click(await screen.findByRole('button', { name: 'Play a' }));
    await waitFor(() => expect(
      screen.getByTestId('graph-parameter-a').querySelector('output'),
    ).not.toHaveTextContent('1.00'));
    fireEvent.click(screen.getByRole('button', { name: 'Pause a' }));
    await waitFor(() => expect(screen.getByRole('button', { name: 'Play a' })).toBeEnabled());
  });

  it('adds a guided Point Set item while retaining one trailing blank row', () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );

    fireEvent.click(screen.getByRole('button', { name: '+ Add item' }));
    fireEvent.click(screen.getByRole('menuitem', { name: 'Point Set' }));

    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(1);
    expect(screen.getAllByTestId('graph-expression-blank-row')).toHaveLength(1);
    expect(screen.getByTestId('graph-expression-editor-graphing.2.item.1')).toBeInTheDocument();
  });

  it('assigns a stable distinguishing palette to successive expression rows', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );

    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.2'), 'x^2');

    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    expect(screen.getAllByTestId('graph-expression-row').map((row) => row.dataset.colorToken)).toEqual([
      'graph-blue',
      'graph-green',
    ]);
  });

  it('keeps old geometry pending during typing grace, then clears an invalid settled draft', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    const blankField = screen.getByTestId('graph-expression-editor-graphing.2.item.1');
    setMathFieldValue(blankField, 'x');
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull());

    const expressionField = screen.getByTestId('graph-expression-editor-graphing.2.item.1');
    setMathFieldValue(expressionField, '\\frac{1}{');
    expect(screen.getByTestId('graph-viewport')).toHaveAttribute('data-scene-pending', 'true');
    expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull();

    expect(await screen.findByText('Keep typing to finish the expression.')).toBeInTheDocument();
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).toBeNull());
  });

  it('supports visibility, delete, and document undo without adding nonworking controls', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x^2');
    await waitFor(() => expect(screen.getByRole('button', { name: 'Hide graph' })).toBeEnabled());

    fireEvent.click(screen.getByRole('button', { name: 'Hide graph' }));
    expect(screen.getByRole('button', { name: 'Show graph' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Delete expression' }));
    expect(screen.queryByTestId('graph-expression-row')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Undo graph edit' }));
    expect(screen.getByTestId('graph-expression-row')).toBeInTheDocument();

    expect(screen.getByRole('button', { name: 'Analyze' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /Export/i })).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Complex' })).toBeInTheDocument();
  });

  it('does not resample when only the expression rail presentation changes', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(
      ([request]) => request.quality === 'polish',
    )).toBe(true));
    runGraphSampleWithOoe.mockClear();

    fireEvent.click(screen.getByRole('button', { name: 'Collapse expression rail' }));
    await new Promise((resolve) => setTimeout(resolve, 220));
    expect(runGraphSampleWithOoe).not.toHaveBeenCalled();
  });

  it('updates theme and curve style without resampling mathematics', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Styled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    await waitFor(() => expect(screen.getByRole('button', { name: 'Style graph item' })).toBeEnabled());
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(
      ([request]) => request.quality === 'polish' && request.revisions.mathematics === 1,
    )).toBe(true), { timeout: 900 });
    await new Promise((resolve) => setTimeout(resolve, 600));
    runGraphSampleWithOoe.mockClear();

    fireEvent.change(screen.getByRole('combobox', { name: 'Graph theme' }), { target: { value: 'paper' } });
    await new Promise((resolve) => setTimeout(resolve, 220));
    expect(runGraphSampleWithOoe).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { name: 'Style graph item' }));
    fireEvent.change(screen.getByRole('combobox', { name: 'Curve width' }), { target: { value: 'strong' } });

    expect(screen.getByTestId('graph-page')).toHaveAttribute('data-graph-theme', 'paper');
    await new Promise((resolve) => setTimeout(resolve, 220));
    expect(runGraphSampleWithOoe).not.toHaveBeenCalled();
  });

  it('opens a non-modal Analyze overlay, previews, pins, explains, styles, and recenters explicitly', async () => {
    const onUpdateSession = vi.fn();
    render(<GraphWorkspacePage onUpdateSession={onUpdateSession}
      session={createGraphWorkspaceSessionState('graphing.2', 'Analyze Graph')} workspaceContext={workspaceContext} />);
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    await waitFor(() => expect(screen.getByRole('button', { name: 'Analyze' })).toBeEnabled());
    fireEvent.click(screen.getByRole('button', { name: 'Analyze' }));
    expect(await screen.findByRole('complementary', { name: 'Analyze graph' })).toBeVisible();
    // One analysis for the panel (the marker search of the now selected item runs beside it, through the same call).
    await waitFor(() => expect(runGraphAnalyzeWithOoe.mock.calls.filter(([request]) => request.requestId.includes('.analysis.'))).toHaveLength(1));
    // Proof is quiet: only the finding that is not proved says so.
    expect(screen.queryByText(/^(?:Exact|Proved)$/u)).toBeNull();
    expect(screen.getByText('Read from samples')).toBeVisible();

    const rootCard = screen.getByText('x = 2').closest<HTMLElement>('.graph-feature-card')!;
    fireEvent.mouseEnter(rootCard);
    expect(document.querySelector('.graph-analysis-marker.is-preview')).not.toBeNull();
    fireEvent.click(rootCard.querySelectorAll('button')[1]!);
    expect(onUpdateSession.mock.calls.at(-1)?.[0].surface.analyze.pinnedAnnotations).toHaveLength(1);
    const estimateCard = screen.getByText('x ≈ 1').closest<HTMLElement>('.graph-feature-card')!;
    expect(estimateCard.querySelectorAll('button')[1]).toBeDisabled();

    fireEvent.click(screen.getByRole('tab', { name: 'Evidence' }));
    expect(screen.getByText('test proof')).toBeVisible();
    // Style lives on the row swatch only; Analyze has no Style tab, and no Complex solve for a real curve.
    expect(screen.queryByRole('tab', { name: 'Style' })).toBeNull();
    expect(screen.queryByText('Complex solve')).toBeNull();
    fireEvent.click(screen.getByRole('tab', { name: 'Features' }));
    const viewportBefore = onUpdateSession.mock.calls.at(-1)?.[0].surface.viewportRevision;
    const currentRootCard = screen.getByText('x = 2').closest<HTMLElement>('.graph-feature-card')!;
    fireEvent.click(currentRootCard.querySelectorAll('button')[0]!);
    await waitFor(() => expect(onUpdateSession.mock.calls.at(-1)?.[0].surface.viewportRevision).toBeGreaterThan(viewportBefore));
  });

  it('keeps the 2D/3D switch visible and persists 3D view state without resampling', async () => {
    const onUpdateSession = vi.fn();
    render(
      <GraphWorkspacePage
        onUpdateSession={onUpdateSession}
        session={createGraphWorkspaceSessionState('graphing.2', '3D Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    await new Promise((resolve) => setTimeout(resolve, 600));
    runGraphSampleWithOoe.mockClear();

    expect(screen.getByRole('button', { name: '2D' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByRole('button', { name: '3D' })).toHaveAttribute('aria-pressed', 'false');
    fireEvent.click(screen.getByRole('button', { name: '3D' }));
    await waitFor(() => expect(screen.getByTestId('graph-three-viewport')).toHaveAttribute('data-ready', 'true'));
    expect(screen.getByRole('button', { name: '3D' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByText('Left drag to turn · Right drag to move · Scroll to zoom')).toBeVisible();
    expect(screen.getByText('Real · Three interactive').closest('footer')).toHaveClass('graph-page-footer');
    expect(onUpdateSession.mock.calls.at(-1)?.[0]).toMatchObject({
      version: 7,
      document: { mathematicsRevision: 0 },
      surface: { version: 6, panes: { real: { dimension: '3d' }, complex: { dimension: '2d' } } },
    });
    await new Promise((resolve) => setTimeout(resolve, 220));
    expect(runGraphSampleWithOoe).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole('button', { name: '2D' }));
    expect(screen.getByRole('button', { name: '2D' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByTestId('graph-viewport')).toBeVisible();
    expect(threeRenderer.dispose).toHaveBeenCalledOnce();
  });

  it('has one 2D/3D switch for the page: waiting on 2D with only Complex open, and for the Real pane with Both (GRAPH-TRUTH1 T3)', async () => {
    const onUpdateSession = vi.fn(); const session = createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph');
    const complex = { ...session.surface.panes.complex, dimension: '3d' as const };
    vi.stubGlobal('ResizeObserver', class { observe() { /* no sizes in a test page */ } disconnect() { /* nothing to stop */ } });
    render(<GraphWorkspacePage onUpdateSession={onUpdateSession} workspaceContext={workspaceContext}
      session={{ ...session, surface: { ...session.surface, panes: { ...session.surface.panes, complex } } }} />);
    const press = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
    press('Complex');
    expect(screen.getByRole('button', { name: '2D' })).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByRole('button', { name: '3D' })).toBeDisabled();
    press('Both');
    expect(screen.getByRole('button', { name: '3D' })).toBeEnabled(); press('3D');
    expect(screen.getByRole('button', { name: '3D' })).toHaveAttribute('aria-pressed', 'true');
    await waitFor(() => expect(onUpdateSession.mock.calls.at(-1)?.[0].surface.panes.real.dimension).toBe('3d'));
    expect(screen.getByTestId('graph-three-viewport')).toBeInTheDocument(); vi.unstubAllGlobals();
  });

  it('offers plain numbers or multiples of π for each axis, for a rectangular grid only (GRAPH-TRUTH1 T3)', () => {
    const onChange = vi.fn();
    render(<GraphAxisUnitsContext.Provider value={{ units: { x: 'pi', y: 'pi' }, onChange }}>
      <GraphWorkspacePage onUpdateSession={vi.fn()} session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')} workspaceContext={workspaceContext} />
    </GraphAxisUnitsContext.Provider>);
    fireEvent.click(screen.getByRole('button', { name: 'Grid & Axes' }));
    const x = within(screen.getByRole('group', { name: 'Numbers on the x axis' })); const y = within(screen.getByRole('group', { name: 'Numbers on the y axis' }));
    expect(x.getByRole('button', { name: 'Plain numbers' })).toHaveAttribute('aria-pressed', 'false');
    expect(y.getByRole('button', { name: 'Multiples of π' })).toHaveAttribute('aria-pressed', 'true');
    fireEvent.click(x.getByRole('button', { name: 'Plain numbers' })); expect(onChange).toHaveBeenLastCalledWith({ x: 'plain', y: 'pi' });
    fireEvent.click(y.getByRole('button', { name: 'Plain numbers' })); expect(onChange).toHaveBeenLastCalledWith({ x: 'pi', y: 'plain' });
    fireEvent.click(screen.getByRole('button', { name: 'Polar' }));
    expect(x.getByRole('button', { name: 'Multiples of π' })).toBeDisabled();
  });

  it('authors explicit real surfaces and locks optional x/y bounds from the compact row', async () => {
    const onUpdateSession = vi.fn();
    render(<GraphWorkspacePage onUpdateSession={onUpdateSession}
      session={createGraphWorkspaceSessionState('graphing.2', 'Surface Graph')} workspaceContext={workspaceContext} />);
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'z=x^2+y^2');
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.some(([request]) => (
      request.items[0]?.kind === 'relation' && request.items[0].relation.kind === 'real-surface'
    ))).toBe(true));
    fireEvent.click(screen.getByRole('button', { name: 'Expand surface bounds' }));
    expect(screen.getByRole('region', { name: 'Surface domain' })).toHaveTextContent('Current ground-plane view');
    const xMinimum = screen.getByRole('spinbutton', { name: 'x min' });
    fireEvent.change(xMinimum, { target: { value: '-4' } }); fireEvent.blur(xMinimum);
    await waitFor(() => expect(screen.getByRole('region', { name: 'Surface domain' })).toHaveTextContent('Locked bounds'));
    await waitFor(() => expect(onUpdateSession.mock.calls.some(([state]) => (
      state.document.items[0]?.kind === 'relation' && state.document.items[0].relation.kind === 'real-surface'
        && state.document.items[0].relation.bounds?.xMin === -4
    ))).toBe(true));
  });

  it('clears a stale picture when sampling fails, and draws again on the next success (GRAPHING-FIX2)', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    const field = screen.getByTestId('graph-expression-editor-graphing.2.item.1');
    setMathFieldValue(field, 'x');
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull());
    runGraphSampleWithOoe.mockRejectedValue(new Error('worker lost'));
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x+1');
    await waitFor(() => expect(screen.getByText(/Graph sampling stopped safely; nothing is drawn/u)).toBeInTheDocument());
    expect(screen.getByTestId('graph-scene-paths').querySelector('path')).toBeNull();
    runGraphSampleWithOoe.mockReset();
    runGraphSampleWithOoe.mockImplementation(runGraphSampleWithOoeDefault);
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x+2');
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull());
  });

  it('keeps the current graph if only its refinement fails', async () => {
    render(<GraphWorkspacePage onUpdateSession={vi.fn()} workspaceContext={workspaceContext}
      session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')} />);
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].quality).toBe('polish'));
    runGraphSampleWithOoe.mockImplementationOnce(runGraphSampleWithOoeDefault)
      .mockRejectedValueOnce(new Error('worker lost'));
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    expect(await screen.findByText(/Refinement stopped/)).toHaveAttribute('title', 'worker lost');
    expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull();
  });

  it('draws a saved change with no wait: the finer quality first, then the polish (GRAPH-MOTION1)', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].quality).toBe('polish'));
    runGraphSampleWithOoe.mockClear();
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    // Asked for by the time the edit has been applied: no timer stands before the drawing.
    expect(runGraphSampleWithOoe).toHaveBeenCalledTimes(1);
    expect(runGraphSampleWithOoe.mock.calls[0]?.[0].quality).toBe('settled');
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.map((call) => call[0].quality)).toEqual(['settled', 'polish']));
  });

  it('does not hold another row back behind a row whose error already shows (GRAPH-MOTION1)', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    const settled = () => waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].quality).toBe('polish'));
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull());
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.2'), 'x+1');
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelectorAll('path')).toHaveLength(2));
    await settled();
    runGraphSampleWithOoe.mockClear();
    // A row that has just become unfinished: nothing is drawn anew until its message is due.
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), '\\frac{1}{');
    expect(runGraphSampleWithOoe).not.toHaveBeenCalled();
    expect(await screen.findByText('Keep typing to finish the expression.')).toBeInTheDocument();
    await settled();
    runGraphSampleWithOoe.mockClear();
    // Its message shows now; an edit of the other row is drawn at once, not after another grace.
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.2'), 'x+2');
    expect(runGraphSampleWithOoe).toHaveBeenCalledTimes(1);
    expect(runGraphSampleWithOoe.mock.calls[0]?.[0].quality).toBe('settled');
  });

  it('starts the marker search at the change, and says so when it stopped at its time limit (GRAPH-MOTION1)', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    const markerSearches = () => runGraphAnalyzeWithOoe.mock.calls.filter(([request]) => request.requestId.includes('.ptx-points.'));
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    // Opening Analyze selects the row; the marker search is for the selected row.
    await waitFor(() => expect(screen.getByRole('button', { name: 'Analyze' })).toBeEnabled());
    fireEvent.click(screen.getByRole('button', { name: 'Analyze' }));
    await waitFor(() => expect(markerSearches()).toHaveLength(1));
    expect(screen.queryByText(/Marker search stopped at its time limit/u)).toBeNull();

    const complete = runGraphAnalyzeWithOoe.getMockImplementation()!;
    // The same answer, but stopped at the time limit.
    const stopped = async (request: GraphAnalysisRequestV1) => {
      const envelope = await complete(request);
      return { ...envelope, payload: { ...envelope.payload, status: 'partial' as const,
        stopReasons: [{ code: 'analysis-inconclusive' as const, detailCode: 'time-budget-exceeded', path: request.items[0]!.itemId }] } };
    };
    runGraphAnalyzeWithOoe.mockImplementation(stopped as unknown as typeof complete);
    runGraphAnalyzeWithOoe.mockClear();
    const began = performance.now();
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x+1');
    await waitFor(() => expect(markerSearches()).toHaveLength(1), { interval: 5 });
    // It used to wait 260 ms before it started.
    expect(performance.now() - began).toBeLessThan(150);
    expect(await screen.findByText(/Marker search stopped at its time limit/u)).toBeInTheDocument();
    // The Analyze panel says the same of its own search.
    expect(await screen.findByText(/The search stopped at its time limit, so there may be more\./u)).toBeInTheDocument();

    runGraphAnalyzeWithOoe.mockImplementation(complete);
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x+2');
    await waitFor(() => expect(screen.queryByText(/Marker search stopped at its time limit/u)).toBeNull());
  });

  it('does not sample a wheel zoom\'s view twice: the lane draws its first picture, the saved pipeline its polish (GRAPH-MOTION1)', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].quality).toBe('polish'));
    runGraphSampleWithOoe.mockClear();
    const kinds = () => runGraphSampleWithOoe.mock.calls.map(([request]) => `${request.requestId.includes('.live.') ? 'lane' : 'saved'}:${request.quality}`);
    const host = screen.getByTestId('graph-viewport');
    fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -24 });
    fireEvent.wheel(host, { clientX: 200, clientY: 160, deltaY: -24 });
    // The zoom ends by itself; then the saved pipeline polishes the view the lane has drawn.
    await waitFor(() => expect(kinds()).toContain('saved:polish'));
    expect(kinds()).toEqual(['lane:settled', 'saved:polish']);
    expect(host).not.toHaveAttribute('data-interacting');
  });

  it('samples a pan\'s final view from its first picture when the lane has not drawn that view (GRAPH-MOTION1)', async () => {
    render(
      <GraphWorkspacePage
        onUpdateSession={vi.fn()}
        session={createGraphWorkspaceSessionState('graphing.2', 'Untitled Graph')}
        workspaceContext={workspaceContext}
      />,
    );
    setMathFieldValue(screen.getByTestId('graph-expression-editor-graphing.2.item.1'), 'x');
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].quality).toBe('polish'));
    runGraphSampleWithOoe.mockClear();
    const host = screen.getByTestId('graph-viewport');
    // jsdom has no pointer capture.
    Object.assign(host, { setPointerCapture: vi.fn(), releasePointerCapture: vi.fn(), hasPointerCapture: () => true });
    // Pressed, moved and released within one frame: the lane has drawn nothing for the final view.
    fireEvent.pointerDown(host, { button: 0, clientX: 100, clientY: 100, pointerId: 7 });
    fireEvent.pointerMove(host, { clientX: 180, clientY: 130, pointerId: 7 });
    fireEvent.pointerUp(host, { clientX: 180, clientY: 130, pointerId: 7 });
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.map(([request]) => request.quality)).toContain('polish'));
    const saved = runGraphSampleWithOoe.mock.calls.map(([request]) => request).filter((request) => request.requestId.includes('.sample.'));
    expect(saved.map((request) => request.quality)).toEqual(['settled', 'polish']);
  });
});
