import { createContext, useContext, useEffect, useLayoutEffect, useState } from 'react';
import {
  buildGraphSampleInputRevisionId,
  graphSamplingApplicationHost,
  releaseGraphSampleResultBuffers,
  runGraphSampleWithOoe,
  type GraphDocumentV4,
  type GraphSampleRequestV6,
  type GraphScenePathRuntimeV2,
  type GraphScenePointBatchRuntimeV2,
  type GraphSceneRegionRuntimeV2,
  type GraphViewportV1,
} from '../../../lib/graphing';
import type { WorkspaceInstanceRuntimeContext } from '../../../types/calculator/workspace-instance-types';
import { classifiedGraphItems, graphItemFreeSymbols, graphParameterEnvironment } from '../graph-controller-support';
import { createGraphLiveLane, type GraphLiveLane, type GraphLiveQuality, type GraphLiveValues } from './graph-live-lane';

/** The sampled picture of the items that depend on the live values, at the view it was sampled for. */
export type GraphLivePicture = {
  paths: GraphScenePathRuntimeV2[];
  regions: GraphSceneRegionRuntimeV2[];
  pointBatches: GraphScenePointBatchRuntimeV2[];
  /** Every item this picture stands for, also those with nothing to draw at these values. */
  itemIds: string[];
  sourceViewport: GraphViewportV1;
  /** What the picture was sampled for; the saved picture replaces it once it is at least as good. */
  values: GraphLiveValues;
  quality: GraphLiveQuality;
  mathematicsRevision: number;
};

/** What the lane reads from the page it belongs to, as of the page's latest render. */
export type GraphMotionPage = {
  commit: (values: GraphLiveValues) => void;
  document: GraphDocumentV4;
  size: { width: number; height: number };
  viewport: GraphViewportV1;
  workspace: WorkspaceInstanceRuntimeContext;
};

export type GraphMotion = GraphLiveLane & {
  /** The page as of its latest render; null once it has closed, after which nothing is sampled, drawn or saved. */
  setPage(page: GraphMotionPage | null): void;
  getPicture(): GraphLivePicture | null;
  /** Pictures go straight to the renderer, not through React state: a moving slider never re-renders the page. */
  subscribePicture(listener: (picture: GraphLivePicture | null) => void): () => void;
  /** Items the GPU draws from the live values itself; the lane does not sample them. */
  setGpuDrawnItems(itemIds: ReadonlySet<string>): void;
};

/** Relations whose sampled picture is planar curves, regions or points. Complex items and surfaces have their own panes. */
const LIVE_ROUTES = new Set([
  'explicit-y', 'explicit-x', 'polar-radius', 'parametric-curve', 'implicit-equality', 'inequality', 'chained-inequality',
]);

export function createGraphMotion({ requestFrame }: {
  requestFrame: (callback: () => void) => void;
}): GraphMotion {
  let page: GraphMotionPage | null = null;
  let picture: GraphLivePicture | null = null;
  let gpuDrawn: ReadonlySet<string> = new Set();
  let sequence = 0;
  const listeners = new Set<(picture: GraphLivePicture | null) => void>();

  const lane = createGraphLiveLane<GraphLivePicture>({
    async sample(values, quality) {
      if (!page) return null;
      const snapshot = page.document;
      const symbols = Object.keys(values);
      const viewport = page.viewport;
      const items = classifiedGraphItems(snapshot).filter((item) => item.visible && !gpuDrawn.has(item.itemId)
        && (item.kind !== 'relation' || LIVE_ROUTES.has(item.relation.kind))
        && symbols.some((symbol) => graphItemFreeSymbols(item).has(symbol)));
      // Nothing is sampled for these values (GPU-drawn graphs follow them by themselves): the picture is finished.
      const about = { sourceViewport: viewport, values, quality, mathematicsRevision: snapshot.mathematicsRevision };
      if (items.length === 0) return { paths: [], regions: [], pointBatches: [], itemIds: [], ...about };
      sequence += 1;
      const current = sequence;
      const size = page.size;
      const workspaceContext = page.workspace;
      const request: GraphSampleRequestV6 = {
        version: 6,
        requestId: `${workspaceContext.workspaceInstanceId}.live.${current}`,
        workspaceInstanceId: workspaceContext.workspaceInstanceId,
        documentId: snapshot.documentId,
        revisions: { scene: current, mathematics: snapshot.mathematicsRevision, viewport: current, parameter: current },
        items,
        parameterEnvironment: { ...graphParameterEnvironment(snapshot), ...values },
        viewport,
        cssSize: { width: Math.max(1, Math.round(size.width)), height: Math.max(1, Math.round(size.height)) },
        overlays: { unitCircle: false },
        quality,
        priority: { dependentItemIds: items.map((item) => item.itemId) },
        movement: { panVelocityX: 0, panVelocityY: 0, zoomRatio: 1 },
      };
      const revision = buildGraphSampleInputRevisionId(request);
      const envelope = await runGraphSampleWithOoe(request, {
        // The lane itself decides what is still wanted; to the traffic controller its own request stays current.
        activeInputRevisionId: () => revision,
        isWorkspaceInstanceOpen: () => page !== null,
        workspaceInstance: workspaceContext,
      });
      const accepted = envelope.ooe.commitAssessment.legality === 'commitAllowed'
        && envelope.payload.status !== 'cancelled'
        && page?.document.mathematicsRevision === snapshot.mathematicsRevision;
      if (!accepted) {
        if (envelope.ooe.releasedBufferBytes === 0) releaseGraphSampleResultBuffers(envelope.payload);
        return null;
      }
      const scene = envelope.payload.scene.planarScene;
      return { paths: scene.paths, regions: scene.regions, pointBatches: scene.pointBatches,
        itemIds: items.map((item) => item.itemId), ...about };
    },
    stopRefinement: () => graphSamplingApplicationHost.supersedeActive('Superseded by a newer live value.'),
    draw(next) {
      if (next === picture) return;
      picture = next;
      listeners.forEach((listener) => listener(next));
    },
    commit: (values) => page?.commit(values),
    requestFrame,
  });

  return {
    ...lane,
    setPage(next) { page = next; },
    getPicture: () => picture,
    subscribePicture(listener) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    setGpuDrawnItems(itemIds) { gpuDrawn = itemIds; },
    reset() {
      lane.reset();
      if (picture === null) return;
      picture = null;
      listeners.forEach((listener) => listener(null));
    },
  };
}

export const GraphMotionContext = createContext<GraphMotion | null>(null);

/** The live lane of the Graphing page this component belongs to; null outside one (a component rendered alone). */
export function useGraphMotion() {
  return useContext(GraphMotionContext);
}

/**
 * One live lane per workspace instance. Moving values (a dragged slider) are drawn from the lane; the saved
 * document receives them through `onCommit` when the motion rests.
 */
export function useGraphLiveLane({ cssSize, document, onCommit, viewport, workspaceContext }: {
  cssSize: { width: number; height: number };
  document: GraphDocumentV4;
  onCommit: (values: GraphLiveValues) => void;
  viewport: GraphViewportV1;
  workspaceContext: WorkspaceInstanceRuntimeContext;
}): GraphMotion {
  // The page that holds a lane is mounted once per workspace instance, so one lane serves one instance.
  const [motion] = useState(() => createGraphMotion({ requestFrame: (callback) => { requestAnimationFrame(callback); } }));
  useLayoutEffect(() => {
    motion.setPage({ commit: onCommit, document, size: cssSize, viewport, workspace: workspaceContext });
  });
  useEffect(() => () => { motion.setPage(null); motion.reset(); }, [motion]);
  // Once the document holds the committed values, they are no longer held by the lane.
  useLayoutEffect(() => {
    const held = motion.values();
    if (!held || motion.isLive()) return;
    const saved = graphParameterEnvironment(document);
    if (Object.entries(held).every(([symbol, value]) => saved[symbol] === value)) motion.release();
  }, [document, motion]);
  return motion;
}
