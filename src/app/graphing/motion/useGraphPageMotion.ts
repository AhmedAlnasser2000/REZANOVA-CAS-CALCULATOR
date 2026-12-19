// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useLayoutEffect, useRef, type RefObject } from 'react';
import type { GraphViewportV1 } from '../../../lib/graphing';
import type { WorkspaceInstanceRuntimeContext } from '../../../types/calculator/workspace-instance-types';
import { graphParameterEnvironment } from '../graph-controller-support';
import type { useGraphWorkspaceController } from '../useGraphWorkspaceController';
import type { GraphLiveValues } from './graph-live-lane';
import { useGraphLiveLane, type GraphMotion } from './useGraphLiveLane';

type GraphWorkspaceController = ReturnType<typeof useGraphWorkspaceController>;

/**
 * The slider motion of a page that shows one Graph workspace (GUIDE8 moved it here, unchanged, from the Graph
 * page so that the Guide's live graph shares it): the live lane, what it commits when the motion rests, the
 * live picture's hand-back to the saved one, and saving the real pane's view.
 */
export function useGraphPageMotion({ controller, cssSize, workspaceContext }: {
  controller: GraphWorkspaceController;
  cssSize: { width: number; height: number };
  workspaceContext: WorkspaceInstanceRuntimeContext;
}): {
  controllerRef: RefObject<GraphWorkspaceController>;
  motion: GraphMotion;
  saveRealView: (viewport: GraphViewportV1) => void;
} {
  // A moving slider is drawn from the live lane; the document receives its value when the motion rests.
  const controllerRef = useRef(controller);
  useLayoutEffect(() => { controllerRef.current = controller; });
  const commitLiveValues = useCallback((values: GraphLiveValues, maxima: Readonly<Record<string, number>>) => {
    const current = controllerRef.current;
    let changed = false;
    current.session.document.items.forEach((item) => {
      if (item.kind !== 'parameter' || !(item.parameter.symbol in values)) return;
      const value = values[item.parameter.symbol]!;
      // A slider that played indefinitely rests in the range it has grown to, saved in the same step.
      const maximum = Math.max(item.parameter.maximum, maxima[item.parameter.symbol] ?? item.parameter.maximum);
      if (value === item.parameter.value && maximum === item.parameter.maximum) return;
      if (current.updateParameter(item.itemId, maximum === item.parameter.maximum ? { value } : { value, maximum })) changed = true;
    });
    // Back on the saved value: nothing to save, but a refinement the motion stopped must run again.
    if (!changed) current.flushSampling();
  }, []);
  const motion = useGraphLiveLane({ cssSize, document: controller.session.document, onCommit: commitLiveValues,
    viewport: controller.session.surface.viewport, workspaceContext });
  useLayoutEffect(() => motion.subscribeMotion(() => controllerRef.current.setLiveMotion(motion.isLive())), [motion]);
  // After the motion rests its last live picture stays until the saved picture can take its place: at once
  // when the live picture shows other values or another document; when it shows another view (the renderer
  // moves it to the saved view meanwhile), as soon as any saved picture of the saved view exists; otherwise
  // once the saved picture is at least as fine (a rested curve never turns coarse and fine again).
  const savedResult = controller.sampleResult;
  const savedSession = controller.session;
  useLayoutEffect(() => {
    const picture = motion.getPicture();
    if (!picture || motion.isLive()) return;
    const saved = graphParameterEnvironment(savedSession.document);
    const sameMathematics = picture.mathematicsRevision === savedSession.document.mathematicsRevision
      && Object.entries(picture.values).every(([symbol, value]) => saved[symbol] === value);
    const view = savedSession.surface.viewport;
    const sameView = picture.sourceViewport.xMin === view.xMin && picture.sourceViewport.xMax === view.xMax
      && picture.sourceViewport.yMin === view.yMin && picture.sourceViewport.yMax === view.yMax;
    const savedIsCurrent = savedResult !== null
      && savedResult.revisions.mathematics === savedSession.document.mathematicsRevision
      && savedResult.revisions.parameter === savedSession.surface.parameterRevision
      && savedResult.revisions.viewport === savedSession.surface.viewportRevision;
    const rank = { preview: 0, settled: 1, polish: 2 } as const;
    if (!sameMathematics || (savedIsCurrent && (!sameView || rank[savedResult.quality] >= rank[picture.quality]))) motion.clearPicture();
  }, [motion, savedResult, savedSession]);
  // Saving the real pane's view. When the live lane has just drawn that very view (a wheel zoom that ended),
  // the saved pipeline is told, so that the same picture is not sampled and drawn a second time.
  const saveRealView = useCallback((viewport: GraphViewportV1) => {
    const current = controllerRef.current;
    const picture = motion.getPicture();
    const saved = graphParameterEnvironment(current.session.document);
    const drawn = picture !== null && picture.mathematicsRevision === current.session.document.mathematicsRevision
      && picture.sourceViewport.xMin === viewport.xMin && picture.sourceViewport.xMax === viewport.xMax
      && picture.sourceViewport.yMin === viewport.yMin && picture.sourceViewport.yMax === viewport.yMax
      && Object.entries(picture.values).every(([symbol, value]) => saved[symbol] === value);
    current.setViewport(viewport, drawn);
  }, [motion]);
  return { controllerRef, motion, saveRealView };
}
