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
import { createGraphPlayClock } from './graph-play-clock';
import type { SliderPlayTrack } from './slider-play';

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
  /** Saves the values the motion rests on; `maxima` holds the grown range of a slider that played indefinitely. */
  commit: (values: GraphLiveValues, maxima: Readonly<Record<string, number>>) => void;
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
  /** Starts a slider playing on this track, or moves a playing slider onto it (from the track's start). */
  play(symbol: string, track: SliderPlayTrack): void;
  /** The hand has taken a playing slider: Play waits until `play` is called again. */
  holdPlay(symbol: string): void;
  /** Pauses a slider: it lands on its grid and the motion rests there (the document is saved). */
  pause(symbol: string): void;
  /** Stops a slider without landing or saving (its item is gone). */
  dropPlay(symbol: string): void;
  isPlaying(symbol: string): boolean;
  playingSymbols(): string[];
  subscribePlaying(listener: () => void): () => void;
  /** The page was hidden: the time until the next frame does not move the playing sliders. */
  skipPlayGap(): void;
  /** The page is closing: every playing slider lands, and the motion rests where it is. */
  leave(): void;
};

/** Relations whose sampled picture is planar curves, regions or points. Complex items and surfaces have their own panes. */
const LIVE_ROUTES = new Set([
  'explicit-y', 'explicit-x', 'polar-radius', 'parametric-curve', 'implicit-equality', 'inequality', 'chained-inequality',
]);

export function createGraphMotion({ now, requestFrame }: {
  /** Milliseconds, monotonic; the play clock reads it once per display frame. */
  now: () => number;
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
    commit: (values) => {
      const grown = maxima;
      maxima = {};
      page?.commit(values, grown);
    },
    requestFrame,
  });

  // Play: one clock for the page's sliders. Its values enter the lane like a hand's, and are published in the
  // frame the clock computed them in.
  const tracks = new Map<string, SliderPlayTrack>();
  /** Where sliders that played indefinitely have carried their maximum; saved with the next commit. */
  let maxima: Record<string, number> = {};
  /** Lands a slider on its grid; the caller rests the motion. */
  const land = (symbol: string) => {
    const track = tracks.get(symbol);
    if (!track) return;
    tracks.delete(symbol);
    const end = track.land();
    maxima[symbol] = end.maximum;
    lane.set(symbol, end.value);
  };
  const clock = createGraphPlayClock({
    requestFrame,
    now,
    frame(values) {
      Object.entries(values).forEach(([symbol, value]) => lane.set(symbol, value));
      lane.flush();
    },
    // Play once has reached its end: a definite end of that slider's motion.
    finished(symbol) {
      land(symbol);
      lane.flush();
      lane.rest();
    },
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
    play(symbol, track) {
      tracks.set(symbol, track);
      clock.start(symbol, { at: (elapsedMs) => track.at(elapsedMs) });
    },
    holdPlay: (symbol) => clock.hold(symbol),
    pause(symbol) {
      if (!clock.isPlaying(symbol)) return;
      clock.stop(symbol);
      land(symbol);
      lane.flush();
      lane.rest();
    },
    dropPlay(symbol) {
      tracks.delete(symbol);
      clock.stop(symbol);
    },
    isPlaying: (symbol) => clock.isPlaying(symbol),
    playingSymbols: () => clock.playing(),
    subscribePlaying: (listener) => clock.subscribe(listener),
    skipPlayGap: () => clock.skipGap(),
    leave() {
      clock.playing().forEach((symbol) => { clock.stop(symbol); land(symbol); });
      lane.flush();
      lane.rest();
    },
    reset() {
      clock.playing().forEach((symbol) => clock.stop(symbol));
      tracks.clear();
      maxima = {};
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
  onCommit: (values: GraphLiveValues, maxima: Readonly<Record<string, number>>) => void;
  viewport: GraphViewportV1;
  workspaceContext: WorkspaceInstanceRuntimeContext;
}): GraphMotion {
  // The page that holds a lane is mounted once per workspace instance, so one lane serves one instance.
  const [motion] = useState(() => createGraphMotion({
    now: () => performance.now(),
    requestFrame: (callback) => { requestAnimationFrame(callback); },
  }));
  useLayoutEffect(() => {
    motion.setPage({ commit: onCommit, document, size: cssSize, viewport, workspace: workspaceContext });
  });
  // Leaving the page is a definite end: playing sliders land and the live values are saved. This runs before
  // the page's own closing effects, which store the session.
  useLayoutEffect(() => () => motion.leave(), [motion]);
  useEffect(() => () => { motion.setPage(null); motion.reset(); }, [motion]);
  // No frames are drawn while the page is hidden; that time does not move a playing slider.
  useEffect(() => {
    const onVisibility = () => { if (!window.document.hidden) motion.skipPlayGap(); };
    window.document.addEventListener('visibilitychange', onVisibility);
    return () => window.document.removeEventListener('visibilitychange', onVisibility);
  }, [motion]);
  // A slider whose item was deleted stops playing.
  useLayoutEffect(() => {
    const sliders = graphParameterEnvironment(document);
    motion.playingSymbols().filter((symbol) => !(symbol in sliders)).forEach((symbol) => motion.dropPlay(symbol));
  }, [document, motion]);
  // Once the document holds the committed values, they are no longer held by the lane.
  useLayoutEffect(() => {
    const held = motion.values();
    if (!held || motion.isLive()) return;
    const saved = graphParameterEnvironment(document);
    if (Object.entries(held).every(([symbol, value]) => saved[symbol] === value)) motion.release();
  }, [document, motion]);
  return motion;
}
