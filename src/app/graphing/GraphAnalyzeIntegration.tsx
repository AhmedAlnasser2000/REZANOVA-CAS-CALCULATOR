// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import type { GraphSurfaceStateV5, GraphViewportV1 } from '../../lib/graphing';
import type { WorkspaceInstanceRuntimeContext } from '../../types/calculator/workspace-instance-types';
import { graphItemSourceLatex } from './graph-document';
import { GraphAnalysisMarkers, GraphAnalyzeOverlay } from './GraphAnalyzeOverlay';
import { graphFeatureNumber, graphPinnedAnnotation, graphPinOf } from './graph-analysis-overlay-support';
import type { GraphWorkspaceSessionStateV7 } from './graph-workspace-session';
import { useGraphAnalysis } from './useGraphAnalysis';

/** The markers of findings on the graph, and the Analyze panel: beside the graph in `dock`, or over it in a compact window. */
export function GraphAnalyzeIntegration({
  dock, docked, onAddAssumption, onRemoveAssumption, onSetViewport, onUpdateAnalyze, session, workspaceContext,
}: {
  /** The place beside the graph, once it is there. */
  dock: HTMLElement | null;
  docked: boolean;
  onAddAssumption: (sourceLatex: string) => boolean;
  onRemoveAssumption: (assumptionId: string) => void;
  onSetViewport: (viewport: GraphViewportV1) => void;
  onUpdateAnalyze: (values: Partial<GraphSurfaceStateV5['analyze']> & { open?: boolean }) => void;
  session: GraphWorkspaceSessionStateV7;
  workspaceContext: WorkspaceInstanceRuntimeContext;
}) {
  const [preview, setPreview] = useState<import('../../lib/graphing').GraphAnalysisEvidenceV1 | null>(null);
  const analysis = useGraphAnalysis({ session, workspaceContext });
  const selectedItem = session.document.items.find((item) => item.itemId === session.surface.selectedItemId);
  const evidence = useMemo(() => analysis.result?.evidence.filter((entry) =>
    session.surface.selectedItemId !== null && entry.itemIds.includes(session.surface.selectedItemId)) ?? [], [
    analysis.result, session.surface.selectedItemId,
  ]);
  const overlay = session.surface.analyzeOpen ? <GraphAnalyzeOverlay
    activeTab={session.surface.analyze.activeTab}
    analysis={evidence}
    assumptions={session.document.assumptions}
    complexSolve={selectedItem?.kind === 'relation' && (selectedItem.relation.kind === 'complex-mapping' || selectedItem.relation.kind === 'complex-roots')}
    hasSelection={Boolean(selectedItem)}
    message={analysis.message}
    onClose={() => { setPreview(null); onUpdateAnalyze({ open: false }); }}
    onAddAssumption={onAddAssumption}
    onPin={(entry) => {
      const annotation = graphPinnedAnnotation(entry);
      if (!annotation) return;
      const pins = session.surface.analyze.pinnedAnnotations;
      const pinned = graphPinOf(entry, pins);
      onUpdateAnalyze({ pinnedAnnotations: pinned ? pins.filter((pin) => pin !== pinned) : [...pins, annotation] });
    }}
    onPreview={setPreview}
    onRemoveAssumption={onRemoveAssumption}
    onRecenter={(entry) => {
      const x = graphFeatureNumber(entry.coordinates?.x); const y = graphFeatureNumber(entry.coordinates?.y);
      if (x === undefined && y === undefined) return;
      const viewport = session.surface.viewport;
      const width = viewport.xMax - viewport.xMin; const height = viewport.yMax - viewport.yMin;
      onSetViewport({ ...viewport,
        ...(x === undefined ? {} : { xMin: x - width / 2, xMax: x + width / 2 }),
        ...(y === undefined ? {} : { yMin: y - height / 2, yMax: y + height / 2 }) });
    }}
    onTabChange={(activeTab) => onUpdateAnalyze({ activeTab })}
    pinned={session.surface.analyze.pinnedAnnotations}
    selectedLatex={selectedItem && 'source' in selectedItem ? graphItemSourceLatex(selectedItem) : null}
    state={analysis.state}
  /> : null;
  // A solid view and the four small pictures of a map's parts have other places for a point, so nothing is marked there.
  const { complex, panes, viewPolicy: { mode } } = session.surface;
  const planes = (['real', 'complex'] as const).filter((plane) => (mode === 'both' || mode === plane)
    && (plane === 'real' ? panes.real.dimension === '2d' : complex.displayMode === 'domain-coloring'));
  return <>
    <GraphAnalysisMarkers planes={planes} pinned={session.surface.analyze.pinnedAnnotations} preview={preview}
      viewport={session.surface.viewport} />
    {!docked ? overlay : dock ? createPortal(overlay, dock) : null}
  </>;
}
