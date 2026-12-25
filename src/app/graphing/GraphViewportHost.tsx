// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useState } from 'react';
import {
  type GraphDocumentV4,
  type GraphGridPolicyV1,
  type GraphPaneViewStateV1,
  type GraphPiecewiseConditionEvidenceV1,
  type GraphRendererPresentationFrame,
  type GraphViewportV1,
  type GraphSpatialSceneRuntimeV2,
} from '../../lib/graphing';
import type { PtxTracedPoint } from './ptx/usePtxComplexTrace';
import type { PtxAsymptoteLine, PtxDot } from './ptx/usePtxPointsOfInterest';
import type { PtxStretch } from './ptx/ptx-stretch-layer';
import { GraphSvgViewport, type GraphTraceRouteKind } from './GraphSvgViewport';
import { GraphThreeViewport } from './GraphThreeViewport';

type Props = {
  document?: GraphDocumentV4 | null;
  /** GUIDE8: the 2D view stays where it is (no pan or zoom); taps still trace. */
  fixedView?: boolean;
  gpuRendering?: 'auto' | 'off';
  grid: GraphGridPolicyV1;
  itemRoutes: Readonly<Record<string, GraphTraceRouteKind>>;
  onPaneViewChange: (values: Partial<GraphPaneViewStateV1>) => void;
  onSelectItem: (itemId: string | null) => void;
  onSizeChange: (size: { width: number; height: number }) => void;
  onViewportChange: (viewport: GraphViewportV1) => void;
  paneView: GraphPaneViewStateV1;
  pending: boolean;
  presentation: GraphRendererPresentationFrame;
  /** The solved conditions of piecewise items in view, by item. */
  piecewiseConditions?: ReadonlyMap<string, GraphPiecewiseConditionEvidenceV1>;
  /** Asymptote lines to draw (dashed, labelled at the pane edge). */
  ptxAsymptotes?: readonly PtxAsymptoteLine[];
  /** Points of interest of the selected item, drawn as dots. */
  ptxDots?: readonly PtxDot[];
  ptxStretches?: readonly PtxStretch[];
  /** A point traced in the Complex pane, marked here at (Re z, Im z) in Both. */
  ptxMirror?: PtxTracedPoint;
  scene: GraphSpatialSceneRuntimeV2 | null;
  sceneViewport: GraphViewportV1 | null;
  selectedItemId: string | null;
  viewport: GraphViewportV1;
};

export function GraphViewportHost({
  document, fixedView = false, gpuRendering, grid, itemRoutes, onPaneViewChange, onSelectItem, onSizeChange, onViewportChange,
  paneView, pending, piecewiseConditions, presentation, ptxAsymptotes, ptxDots, ptxStretches, ptxMirror, scene, sceneViewport, selectedItemId, viewport,
}: Props) {
  const [fallbackReason, setFallbackReason] = useState<'context-lost' | 'unavailable' | null>(null);
  const [retrySequence, setRetrySequence] = useState(0);
  const onFallbackChange = useCallback((reason: typeof fallbackReason) => setFallbackReason(reason), []);
  const useSvg = paneView.dimension === '2d' || fallbackReason !== null;
  return <div className="graph-viewport-host" data-dimension={paneView.dimension}>
    {/* A fixed view is a 2D view: it offers no 3D (GUIDE8). */}
    {!fixedView ? <div aria-label="Graph dimension" className="graph-dimension-switch" role="group">
      <button aria-pressed={paneView.dimension === '2d'} onClick={() => {
        setFallbackReason(null); onPaneViewChange({ dimension: '2d' });
      }} type="button">2D</button>
      <button aria-pressed={paneView.dimension === '3d'} onClick={() => {
        setFallbackReason(null); onPaneViewChange({ dimension: '3d' });
      }} type="button">3D</button>
    </div> : null}
    {paneView.dimension === '3d' ? <GraphThreeViewport
      document={document}
      fallback={fallbackReason !== null}
      gpuRendering={gpuRendering}
      grid={grid}
      key={retrySequence}
      onFallbackChange={onFallbackChange}
      onSelectItem={onSelectItem}
      onSizeChange={onSizeChange}
      onViewChange={onPaneViewChange}
      piecewiseConditions={piecewiseConditions}
      presentation={presentation}
      scene={scene}
      sceneViewport={sceneViewport}
      selectedItemId={selectedItemId}
      view={paneView}
      viewport={viewport}
    /> : null}
    {useSvg ? <GraphSvgViewport
      document={document}
      fixedView={fixedView}
      gpuRendering={gpuRendering}
      grid={grid}
      itemRoutes={itemRoutes}
      onSizeChange={onSizeChange}
      onTraceItemChange={onSelectItem}
      onViewportChange={onViewportChange}
      pending={pending}
      {...(piecewiseConditions ? { piecewiseConditions } : {})}
      presentation={presentation}
      ptxAsymptotes={ptxAsymptotes}
      ptxDots={ptxDots}
      {...(ptxStretches ? { ptxStretches } : {})}
      ptxMirror={ptxMirror}
      scene={scene}
      sceneViewport={sceneViewport}
      selectedItemId={selectedItemId}
      viewport={viewport}
    /> : null}
    {fallbackReason ? <div className="graph-renderer-fallback" role="status">
      <strong>Precise 2D fallback</strong>
      <span>{fallbackReason === 'context-lost'
        ? 'WebGL2 context was lost. Your graph and camera are preserved.'
        : 'WebGL2 is unavailable. The precise SVG view remains active.'}</span>
      <button onClick={() => { setFallbackReason(null); setRetrySequence((value) => value + 1); }}
        type="button">Retry 3D</button>
    </div> : null}
  </div>;
}
