// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { GraphSampleRequestV6 } from '../../../lib/graphing';
import { getGuideArticle } from '../../../lib/guide/content';
import type { GuideExample } from '../../../types/calculator';
import type { GraphWorkspaceSessionStateV7 } from '../../graphing/graph-workspace-session';
import { GuideLiveGraph } from './GuideLiveGraph';
import { guideLiveGraphSession } from './live-graph-session';
import '../../../styles/app/shell.css';
import '../../../styles/app/graphing.css';

const { runGraphSampleWithOoe } = vi.hoisted(() => ({
  runGraphSampleWithOoe: vi.fn(async (request: GraphSampleRequestV6) => ({
    payload: {
      version: 6 as const, requestId: request.requestId, workspaceInstanceId: request.workspaceInstanceId,
      documentId: request.documentId, revisions: request.revisions, viewport: request.viewport,
      quality: request.quality, status: 'complete' as const,
      scene: { version: 2 as const, surfaceMeshes: [], complexTiles: [], planarScene: {
        sceneRevision: request.revisions.scene, mathematicsRevision: request.revisions.mathematics,
        viewportRevision: request.revisions.viewport, parameterRevision: request.revisions.parameter,
        paths: request.items.filter((item) => item.visible && item.kind === 'relation').map((item) => ({
          pathId: `${item.itemId}.path`, itemId: item.itemId,
          coordinates: new Float64Array([-2, 5, 0, 1, 2, 9]), segmentOffsets: new Uint32Array([0]),
          parameterValues: new Float64Array([-2, 0, 2]), closed: false,
        })),
        regions: [], pointBatches: [], labels: [],
      } },
      snapshotHash: 'graph64:test', stopReasons: [],
      itemEvidence: request.items.filter((item) => item.visible).map((item) => ({
        itemId: item.itemId, route: item.kind === 'relation' ? item.relation.kind : item.kind,
        achievedQuality: 'settled' as const, estimatedMaximumErrorPixels: 0.2, cache: 'miss' as const, refinable: false,
      })),
      evidence: { sampleCount: 3, vertexCount: 3, elapsedMs: 1, cacheBytes: 0, schedulerPasses: 1 },
    },
    ooe: { commitAssessment: { legality: 'commitAllowed' as const }, releasedBufferBytes: 0 },
  })),
}));

vi.mock('../../../lib/graphing', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../../lib/graphing')>()),
  buildGraphSampleInputRevisionId: vi.fn((request: GraphSampleRequestV6) => `input.graph.sample.${request.revisions.scene}`),
  releaseGraphSampleResultBuffers: vi.fn(() => 0),
  runGraphSampleWithOoe,
}));

const parabola = getGuideArticle('graph')!.examples.find((example) => example.id === 'parabola') as GuideExample;

function setMathFieldValue(field: HTMLElement, value: string) {
  (field as HTMLElement & { setValue: (latex: string) => void }).setValue(value);
  fireEvent.input(field);
}

function renderLive(session: GraphWorkspaceSessionStateV7 = guideLiveGraphSession(parabola)) {
  const handlers = { onChange: vi.fn(), onClose: vi.fn(), onOpenInNewTab: vi.fn(), onReset: vi.fn() };
  render(<GuideLiveGraph example={parabola} generation={0} session={session} {...handlers} />);
  return handlers;
}

describe('GuideLiveGraph (GUIDE8)', () => {
  beforeEach(() => { runGraphSampleWithOoe.mockClear(); localStorage.clear(); });

  it('shows the example\'s two rows, the slider for a and the graph, and nothing that adds or removes rows', async () => {
    renderLive();
    expect(screen.getByRole('region', { name: 'Try it here: From two crossings to one touch' })).toBeInTheDocument();
    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(2);
    expect(screen.queryByTestId('graph-expression-blank-row')).not.toBeInTheDocument();
    expect(screen.getByRole('slider', { name: 'a slider' })).toHaveValue('2');
    expect(screen.getByTestId('graph-viewport')).toHaveClass('is-fixed-view');
    expect(screen.queryByRole('button', { name: '+ Add item' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Delete expression' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: '3D' })).not.toBeInTheDocument();
    await waitFor(() => expect(runGraphSampleWithOoe).toHaveBeenCalled());
    expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].workspaceInstanceId).toBe('guide.live.parabola');
    await waitFor(() => expect(screen.getByTestId('graph-scene-paths').querySelector('path')).not.toBeNull());
  });

  it('hands Reset, Open in New Tab and Close to the card', () => {
    const handlers = renderLive();
    fireEvent.click(screen.getByRole('button', { name: 'Reset' }));
    expect(handlers.onReset).toHaveBeenCalledTimes(1);
    fireEvent.click(screen.getByRole('button', { name: 'Open in New Tab' }));
    expect(handlers.onOpenInNewTab).toHaveBeenCalledTimes(1);
    expect(handlers.onOpenInNewTab.mock.calls[0]![0].document.items).toHaveLength(2);
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(handlers.onClose).toHaveBeenCalledTimes(1);
  });

  it('reports each edit to the card and writes nothing to storage', async () => {
    const handlers = renderLive();
    const curve = guideLiveGraphSession(parabola).document.items[1]!;
    setMathFieldValue(screen.getByTestId(`graph-expression-editor-${curve.itemId}`), 'y=x^2+ax+2');
    await waitFor(() => expect(handlers.onChange).toHaveBeenCalled());
    const saved = handlers.onChange.mock.calls.at(-1)![0] as GraphWorkspaceSessionStateV7;
    expect(saved.document.items[1]).toMatchObject({ source: { sourceLatex: 'y=x^2+ax+2' } });
    expect(localStorage.length).toBe(0);
  });

  it('sends a piecewise row to a Graph tab, with the row kept as typed', async () => {
    renderLive();
    const curve = guideLiveGraphSession(parabola).document.items[1]!;
    setMathFieldValue(screen.getByTestId(`graph-expression-editor-${curve.itemId}`),
      'y=\\begin{cases}x^2&x<0\\\\x&x\\ge0\\end{cases}');
    expect(await screen.findByText('Open in New Tab to edit this kind of row.')).toBeVisible();
    expect(screen.queryByRole('button', { name: 'Expand piecewise branches' })).not.toBeInTheDocument();
    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(2);
  });

  it('keeps an emptied row as a row with its message, and the graph keeps working', async () => {
    renderLive();
    const curve = guideLiveGraphSession(parabola).document.items[1]!;
    const field = screen.getByTestId(`graph-expression-editor-${curve.itemId}`);
    setMathFieldValue(field, '');
    fireEvent.blur(field);
    expect(screen.getAllByTestId('graph-expression-row')).toHaveLength(2);
    expect(screen.getByRole('slider', { name: 'a slider' })).toBeInTheDocument();
    setMathFieldValue(field, 'y=x^2');
    await waitFor(() => expect(runGraphSampleWithOoe.mock.calls.at(-1)?.[0].items.at(-1))
      .toMatchObject({ source: { sourceLatex: 'y=x^2' } }));
  });
});
