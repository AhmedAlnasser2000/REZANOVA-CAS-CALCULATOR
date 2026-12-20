// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState,
  type KeyboardEvent as ReactKeyboardEvent,
  type PointerEvent as ReactPointerEvent,
} from 'react';
import {
  buildGraphGridScene,
  graphPiecewiseBranchLabel,
  graphSceneBranchKey,
  GraphSvgReferenceRenderer,
  loadGraphComplexTraceEvaluator,
  ptxNumber,
  type GraphComplexTraceValue,
  type GraphDocumentV4,
  type GraphGridPolicyV1,
  type GraphRendererPresentationFrame,
  type GraphViewportV1,
  type GraphSpatialSceneRuntimeV2,
  type SampledSceneRuntimeV2,
} from '../../lib/graphing';
import {
  buildGraphTraceIndex,
  firstGraphTraceTarget,
  graphComplexValuePart,
  hitTestGraphTraceIndex,
  stepGraphTraceTarget,
  traceGraphPathAtPointer,
  type GraphTraceIndex,
  type GraphTraceTarget,
} from './graph-hit-testing';
import { GraphPointerGesture, gestureViewport, isFinger, zoomViewport } from './graph-pointer-gesture';
import { graphParameterEnvironment } from './graph-controller-support';
import { useGraphMotion } from './motion/useGraphLiveLane';
import { useGraphRealFieldGpu } from './useGraphRealFieldGpu';
import type { PtxTracedPoint } from './ptx/usePtxComplexTrace';
import type { PtxAsymptoteLine, PtxDot } from './ptx/usePtxPointsOfInterest';
import { placeAsymptotes } from './ptx/ptx-asymptote-layer';
import { placeStretches, type PtxStretch } from './ptx/ptx-stretch-layer';
import { ptxEndpointDots, ptxNextDot, ptxRealRefiners, ptxRealTraceBadge, ptxRealTraceText, ptxRefineRealTrace } from './ptx/ptx-real-trace';
import { PTX_SNAP_RADIUS_PIXELS } from './ptx/ptx-snap';
import { ptxRegionAt, ptxRegions } from './ptx/ptx-region-trace';

export type GraphTraceRouteKind = 'explicit-y' | 'explicit-x' | 'point-set'
  | 'real-surface'
  | { kind: 'polar-radius'; parameterSymbol: 'theta' }
  | { kind: 'parametric-curve'; parameterSymbol: string };

type Props = {
  /** Document for GPU visual evaluation of implicit/inequality relations. */
  document?: GraphDocumentV4 | null;
  /** GUIDE8: hold the view where it is. Drags, pinches and the wheel pan or zoom nothing (the page scrolls instead);
   * a tap or click still traces. Off everywhere except the Guide's live graph. */
  fixedView?: boolean;
  /** Latest-only preview lane that refreshes formula curves during gestures. */
  gpuRendering?: 'auto' | 'off';
  grid?: GraphGridPolicyV1;
  pending: boolean;
  presentation?: GraphRendererPresentationFrame;
  /** Asymptote lines to draw. */
  ptxAsymptotes?: readonly PtxAsymptoteLine[];
  /** Points of interest of the selected item. */
  ptxDots?: readonly PtxDot[];
  /** Stretches of the selected item: where it lies on the x-axis or on another curve. */
  ptxStretches?: readonly PtxStretch[];
  /** A point traced in the Complex pane, marked here at (Re z, Im z). */
  ptxMirror?: PtxTracedPoint;
  scene: GraphSpatialSceneRuntimeV2 | SampledSceneRuntimeV2 | null;
  sceneViewport?: GraphViewportV1 | null;
  viewport: GraphViewportV1;
  itemRoutes: Readonly<Record<string, GraphTraceRouteKind>>;
  onSizeChange: (size: { width: number; height: number }) => void;
  onTraceItemChange?: (itemId: string | null) => void;
  onViewportChange: (viewport: GraphViewportV1) => void;
};
type Size = { width: number; height: number };
type TraceLock = {
  itemId: string;
  kind: GraphTraceTarget['kind'];
  pathId?: string;
  pointBatchId?: string;
};
const CLICK_DISTANCE = 24;
const RETAIN_DISTANCE = 30;

function asSpatialScene(scene: GraphSpatialSceneRuntimeV2 | SampledSceneRuntimeV2 | null) {
  return scene && 'planarScene' in scene ? scene
    : scene ? { version: 2 as const, planarScene: scene, surfaceMeshes: [], complexTiles: [] } : null;
}

const NO_DOTS: readonly PtxDot[] = [];
const NO_LINES: readonly PtxAsymptoteLine[] = [];
const NO_STRETCHES: readonly PtxStretch[] = [];

/** How far around a sampled parameter to search: a few sample steps of the path. */
function parameterSearchSpan(values: Float64Array | undefined) {
  if (!values || values.length < 2) return 0.05;
  let low = Infinity; let high = -Infinity;
  for (const value of values) { if (value < low) low = value; if (value > high) high = value; }
  return Math.max(1e-9, 4 * (high - low) / (values.length - 1));
}

/** Draws the selected item's points of interest as grey dots at their graph positions. */
function placeDots(layer: HTMLDivElement | null, dots: readonly PtxDot[], live: GraphViewportV1, size: Size) {
  if (!layer) return;
  while (layer.children.length < dots.length) {
    const dot = document.createElement('div'); dot.className = 'graph-ptx-dot'; dot.dataset.testid = 'graph-ptx-dot'; layer.append(dot);
  }
  while (layer.children.length > dots.length) layer.lastElementChild?.remove();
  dots.forEach((dot, index) => {
    const element = layer.children[index] as HTMLDivElement;
    const x = (dot.x - live.xMin) / (live.xMax - live.xMin) * size.width;
    const y = (live.yMax - dot.y) / (live.yMax - live.yMin) * size.height;
    element.hidden = !(x >= -8 && x <= size.width + 8 && y >= -8 && y <= size.height + 8);
    element.style.transform = `translate3d(${x - 5}px,${y - 5}px,0)`;
    // An end or corner that does not belong to its curve or region is a ring, like a hole.
    element.classList.toggle('is-open', dot.detail?.included === false);
  });
}

/** Positions the Complex pane's traced point in this pane (x = Re z, y = Im z), hidden when off-screen. */
function placeMirror(element: HTMLDivElement | null, point: PtxTracedPoint | undefined, live: GraphViewportV1, size: Size) {
  if (!element) return;
  const x = point ? (point.x - live.xMin) / (live.xMax - live.xMin) * size.width : NaN;
  const y = point ? (live.yMax - point.y) / (live.yMax - live.yMin) * size.height : NaN;
  element.hidden = !(x >= 0 && x <= size.width && y >= 0 && y <= size.height);
  if (!element.hidden) element.style.transform = `translate3d(${x - 6}px,${y - 6}px,0)`;
}

function formatTraceNumber(value: number) {
  return String(Math.abs(value) < 1e-10 ? 0 : Number(value.toPrecision(6)));
}

/** Two callout lines for a real curve's Re/Im path: which part it is, then the whole value. */
function complexPartCallout(part: 'real' | 'imaginary', x: number, value: GraphComplexTraceValue) {
  const at = formatTraceNumber(x);
  const imaginary = formatTraceNumber(Math.abs(value.im));
  return [
    `Complex part · ${part === 'imaginary' ? 'Im' : 'Re'} f(${at}) = ${formatTraceNumber(part === 'imaginary' ? value.im : value.re)}`,
    `f(${at}) = ${formatTraceNumber(value.re)} ${value.im < 0 && imaginary !== '0' ? '−' : '+'} ${imaginary}i`,
  ];
}

function surfaceTargetAtScreen(
  scene: GraphSpatialSceneRuntimeV2,
  viewport: GraphViewportV1,
  size: Size,
  screen: { x: number; y: number },
  itemId?: string,
): GraphTraceTarget | null {
  let best: GraphTraceTarget | null = null;
  for (const mesh of scene.surfaceMeshes) {
    if (itemId && mesh.itemId !== itemId) continue;
    for (let vertex = 0; vertex < mesh.positions.length / 3; vertex += 1) {
      const x = mesh.positions[vertex * 3]!; const y = mesh.positions[vertex * 3 + 1]!;
      const projected = { x: (x - viewport.xMin) / (viewport.xMax - viewport.xMin) * size.width,
        y: (viewport.yMax - y) / (viewport.yMax - viewport.yMin) * size.height };
      const distancePixels = Math.hypot(projected.x - screen.x, projected.y - screen.y);
      if (distancePixels > CLICK_DISTANCE || (best && best.distancePixels <= distancePixels)) continue;
      best = { kind: 'surface', itemId: mesh.itemId, sceneRevision: scene.planarScene.sceneRevision,
        vertexIndex: vertex, world: { x, y, z: mesh.positions[vertex * 3 + 2]! }, screen: projected, distancePixels };
    }
  }
  return best;
}

export function GraphSvgViewport({
  grid = { kind: 'cartesian', major: true, minor: true, axisNumbers: true, angleLabels: false, unitCircle: false },
  document = null, fixedView = false, gpuRendering = 'auto', itemRoutes, onSizeChange, onTraceItemChange, onViewportChange, pending,
  presentation = { version: 1, contentRevision: 0, items: [] }, ptxAsymptotes = NO_LINES, ptxDots = NO_DOTS, ptxStretches = NO_STRETCHES, ptxMirror = null, scene, viewport, sceneViewport = viewport,
}: Props) {
  const mirrorRef = useRef<HTMLDivElement | null>(null);
  const mirrorPointRef = useRef(ptxMirror);
  const dotsLayerRef = useRef<HTMLDivElement | null>(null);
  const asymptoteLayerRef = useRef<SVGSVGElement | null>(null);
  const asymptotesRef = useRef({ lines: ptxAsymptotes, presentation });
  const stretchLayerRef = useRef<SVGSVGElement | null>(null);
  const stretchesRef = useRef({ stretches: ptxStretches, presentation });
  const dotsRef = useRef(ptxDots);
  // What a trace can snap to: the drawn dots plus piecewise end circles already in the scene.
  const snapDotsRef = useRef<readonly PtxDot[]>(ptxDots);
  const refinersRef = useRef<ReturnType<typeof ptxRealRefiners>>(new Map());
  const regionsRef = useRef<ReturnType<typeof ptxRegions>>([]);
  const spatialScene = useMemo(() => asSpatialScene(scene), [scene]);
  const hostRef = useRef<HTMLDivElement | null>(null);
  const rendererHostRef = useRef<HTMLDivElement | null>(null);
  const rendererRef = useRef<GraphSvgReferenceRenderer | null>(null);
  const traceMarkerRef = useRef<HTMLDivElement | null>(null);
  const traceLabelRef = useRef<HTMLDivElement | null>(null);
  const traceRef = useRef<GraphTraceTarget | null>(null);
  // Exact complex evaluators for curves showing their complex values (ℂ), by item.
  const complexTraceRef = useRef(new Map<string, (z: { re: number; im: number }) => GraphComplexTraceValue | null>());
  const traceLockRef = useRef<TraceLock | null>(null);
  const tracePointerRef = useRef<{ x: number; y: number } | null>(null);
  const traceIndexRef = useRef<GraphTraceIndex | null>(null);
  const traceFrameRef = useRef<number | null>(null);
  const viewFrameRef = useRef<number | null>(null);
  const sceneRef = useRef(spatialScene); const routesRef = useRef(itemRoutes);
  const documentRef = useRef(document);
  const pendingRef = useRef(pending); const viewportRef = useRef(viewport);
  const liveViewportRef = useRef(viewport); const gridRef = useRef(grid);
  const sizeRef = useRef<Size>({ width: 960, height: 600 });
  const gridHysteresisRef = useRef<string | undefined>(undefined);
  // One press of the pointers on the view (OFFLINE1 phone pass): one finger or the mouse pans, two fingers pan and
  // pinch-zoom, and a press on a curve with a finger traces it (a finger has no hover). Only a still, single press taps.
  const gestureRef = useRef(new GraphPointerGesture());
  const gestureBaseRef = useRef<GraphViewportV1 | null>(null);
  const pressRef = useRef<{
    pointerType: string;
    startClientX: number;
    startClientY: number;
    moved: boolean;
    tracing: boolean;
  } | null>(null);
  const wheelRef = useRef<{ scale: number; x: number; y: number; viewport: GraphViewportV1; step: number } | null>(null);
  const [size, setSize] = useState<Size>({ width: 960, height: 600 });
  const getGpuSlot = useCallback(() => rendererRef.current?.getGpuSlot() ?? null, []);
  const surfaceRanges = useMemo(() => new Map((spatialScene?.surfaceMeshes ?? []).map((mesh) => {
    let minimum = Infinity; let maximum = -Infinity;
    for (let index = 2; index < mesh.positions.length; index += 3) {
      minimum = Math.min(minimum, mesh.positions[index]!); maximum = Math.max(maximum, mesh.positions[index]!);
    }
    return [mesh.itemId, { minimum, maximum }] as const;
  }).filter(([, range]) => Number.isFinite(range.minimum))), [spatialScene]);
  const motion = useGraphMotion();
  const { draw: gpuDraw, status: gpuStatus, suppressed: gpuSuppressed } = useGraphRealFieldGpu({
    document, enabled: gpuRendering === 'auto', getSlot: getGpuSlot, presentation, readLiveValues: motion?.values, surfaceRanges,
  });
  const gpuDrawRef = useRef(gpuDraw);

  const renderView = useCallback((liveViewport: GraphViewportV1) => {
    liveViewportRef.current = liveViewport;
    placeMirror(mirrorRef.current, mirrorPointRef.current, liveViewport, sizeRef.current);
    placeDots(dotsLayerRef.current, dotsRef.current, liveViewport, sizeRef.current);
    placeAsymptotes(asymptoteLayerRef.current, asymptotesRef.current.lines, asymptotesRef.current.presentation, liveViewport, sizeRef.current);
    placeStretches(stretchLayerRef.current, stretchesRef.current.stretches, stretchesRef.current.presentation, liveViewport, sizeRef.current,
      sceneRef.current?.planarScene.paths ?? []);
    if (hostRef.current) hostRef.current.dataset.viewport = `${liveViewport.xMin},${liveViewport.xMax},${liveViewport.yMin},${liveViewport.yMax}`;
    const gridScene = buildGraphGridScene({ viewport: liveViewport, cssSize: sizeRef.current,
      policy: gridRef.current, previousHysteresisKey: gridHysteresisRef.current });
    gridHysteresisRef.current = gridScene.hysteresisKey;
    rendererRef.current?.setView({ version: 1, viewport: liveViewport, grid: gridScene,
      policy: { quality: 'interactive-preview', reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
        maximumVertices: 250_000, maximumLabels: 250, pixelRatioCap: 2 } });
    // GPU fields follow the live viewport every frame (visual evaluation only).
    const interacting = hostRef.current?.dataset.interacting === 'true';
    gpuDrawRef.current(liveViewport, interacting);
  }, []);

  const requestView = useCallback((next: GraphViewportV1) => {
    liveViewportRef.current = next;
    if (viewFrameRef.current !== null) return;
    viewFrameRef.current = requestAnimationFrame(() => { viewFrameRef.current = null; renderView(liveViewportRef.current); });
  }, [renderView]);

  const clientToScreen = useCallback((clientX: number, clientY: number) => {
    const projected = rendererRef.current?.clientToScreen(clientX, clientY);
    if (projected) return projected;
    const bounds = hostRef.current?.getBoundingClientRect();
    if (!bounds || bounds.width <= 0 || bounds.height <= 0) return { x: clientX, y: clientY };
    return {
      x: (clientX - bounds.left) * sizeRef.current.width / bounds.width,
      y: (clientY - bounds.top) * sizeRef.current.height / bounds.height,
    };
  }, []);

  useLayoutEffect(() => {
    if (!rendererHostRef.current) return;
    const renderer = new GraphSvgReferenceRenderer(); renderer.mount(rendererHostRef.current); rendererRef.current = renderer;
    renderView(viewportRef.current);
    return () => { renderer.dispose(); rendererRef.current = null; };
  }, [renderView]);

  useLayoutEffect(() => {
    const renderer = rendererRef.current; if (!renderer) return;
    renderer.resize(size.width, size.height, window.devicePixelRatio || 1); renderView(liveViewportRef.current);
  }, [renderView, size]);

  useLayoutEffect(() => {
    const renderer = rendererRef.current; if (!renderer) return;
    renderer.setScene(spatialScene && sceneViewport ? { version: 3, scene: spatialScene, sourceViewport: sceneViewport,
      policy: { quality: 'settled', reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
        maximumVertices: renderer.capabilities.maximumVertices, maximumLabels: 250, pixelRatioCap: 2 } } : null);
  }, [scene, sceneViewport, spatialScene]);

  useLayoutEffect(() => {
    rendererRef.current?.setPresentation(presentation);
  }, [presentation]);

  useLayoutEffect(() => {
    rendererRef.current?.setSuppressedItems(gpuSuppressed);
  }, [gpuSuppressed]);

  // A moving slider: GPU fields redraw from its live values in the same frame, sampled curves arrive as live
  // pictures, and the markers (computed for the saved values) are hidden until the motion rests.
  useLayoutEffect(() => {
    if (!motion) return undefined;
    const offValues = motion.subscribe(() => {
      if (hostRef.current) hostRef.current.dataset.live = motion.isSymbolLive() ? 'true' : 'false';
      // The view has not moved: of everything drawn per view, only the GPU fields depend on the values.
      gpuDrawRef.current(liveViewportRef.current, hostRef.current?.dataset.interacting === 'true');
    });
    const offPicture = motion.subscribePicture((picture) => rendererRef.current?.setGestureScene(picture));
    return () => { offValues(); offPicture(); };
  }, [motion]);

  useLayoutEffect(() => {
    motion?.setGpuDrawnItems(gpuSuppressed);
  }, [gpuSuppressed, motion]);


  useLayoutEffect(() => {
    asymptotesRef.current = { lines: ptxAsymptotes, presentation };
    placeAsymptotes(asymptoteLayerRef.current, ptxAsymptotes, presentation, liveViewportRef.current, sizeRef.current);
  }, [presentation, ptxAsymptotes]);

  useLayoutEffect(() => {
    stretchesRef.current = { stretches: ptxStretches, presentation };
    placeStretches(stretchLayerRef.current, ptxStretches, presentation, liveViewportRef.current, sizeRef.current, spatialScene?.planarScene.paths ?? []);
  }, [presentation, ptxStretches, spatialScene]);

  useLayoutEffect(() => {
    dotsRef.current = ptxDots;
    snapDotsRef.current = [...ptxDots, ...ptxEndpointDots(spatialScene?.planarScene.pointBatches ?? [])];
    placeDots(dotsLayerRef.current, ptxDots, liveViewportRef.current, sizeRef.current);
  }, [ptxDots, spatialScene]);
  useEffect(() => {
    refinersRef.current = ptxRealRefiners(document, document ? graphParameterEnvironment(document) : {});
    regionsRef.current = ptxRegions(document, document ? graphParameterEnvironment(document) : {});
  }, [document]);

  useLayoutEffect(() => {
    mirrorPointRef.current = ptxMirror;
    placeMirror(mirrorRef.current, ptxMirror, liveViewportRef.current, sizeRef.current);
  }, [ptxMirror]);

  useLayoutEffect(() => {
    gpuDrawRef.current = gpuDraw;
    requestView(liveViewportRef.current);
  }, [gpuDraw, requestView]);

  const hideTrace = useCallback(() => {
    if (traceMarkerRef.current) {
      traceMarkerRef.current.hidden = true;
      delete traceMarkerRef.current.dataset.traceItemId;
    }
    if (traceLabelRef.current) {
      traceLabelRef.current.hidden = true;
      delete traceLabelRef.current.dataset.traceItemId;
    }
  }, []);
  const clearTrace = useCallback(() => {
    traceRef.current = null;
    traceLockRef.current = null;
    tracePointerRef.current = null;
    hideTrace();
    onTraceItemChange?.(null);
  }, [hideTrace, onTraceItemChange]);
  const publishTrace = useCallback((target: GraphTraceTarget | null, announce = false) => {
    if (!target) { traceRef.current = null; hideTrace(); return; }
    // PTX: a path point is put on the true curve (and onto a dot it has arrived at) before it is shown.
    // Parametric and polar curves are searched in t near the sampled t, toward the pointer.
    const sampledParameter = target.parameterValue !== undefined ? {
      value: target.parameterValue, span: parameterSearchSpan(sceneRef.current?.planarScene.paths.find((path) => path.pathId === target?.pathId)?.parameterValues),
    } : undefined;
    const pointerScreen = tracePointerRef.current; const vpNow = viewportRef.current; const sizeNow = sizeRef.current;
    // Only a sweep follows the pointer; clicks and arrow steps refine around the picked point itself.
    const pointerWorld = !announce && pointerScreen ? { x: vpNow.xMin + pointerScreen.x / sizeNow.width * (vpNow.xMax - vpNow.xMin),
      y: vpNow.yMax - pointerScreen.y / sizeNow.height * (vpNow.yMax - vpNow.yMin) } : undefined;
    const certified = target.kind === 'path' && !graphComplexValuePart(target.pathId)
      ? ptxRefineRealTrace(refinersRef.current.get(target.itemId), target.itemId, target.world, viewportRef.current, sizeRef.current, snapDotsRef.current,
        sampledParameter, pointerWorld, target.pathId)
      : null;
    if (certified) {
      const vp = viewportRef.current; const size = sizeRef.current;
      target = { ...target, world: { x: certified.x, y: certified.y },
        screen: { x: (certified.x - vp.xMin) / (vp.xMax - vp.xMin) * size.width, y: (vp.yMax - certified.y) / (vp.yMax - vp.yMin) * size.height } };
    }
    traceRef.current = target;
    if (announce) onTraceItemChange?.(target.itemId);
    const marker = traceMarkerRef.current; const label = traceLabelRef.current; if (!marker || !label) return;
    marker.hidden = false; marker.style.transform = `translate3d(${target.screen.x - 6}px,${target.screen.y - 6}px,0)`;
    marker.classList.toggle('is-open', certified?.dot?.feature === 'hole' || certified?.dot?.detail?.included === false);
    marker.classList.remove('is-region');
    marker.dataset.traceItemId = target.itemId;
    const labelWidth = graphComplexValuePart(target.pathId) ? 240 : 150;
    const lx = Math.max(8, Math.min(sizeRef.current.width - labelWidth, target.screen.x + 12));
    const ly = Math.max(8, Math.min(sizeRef.current.height - 38, target.screen.y - 36));
    label.hidden = false; label.style.transform = `translate3d(${lx}px,${ly}px,0)`;
    label.dataset.traceItemId = target.itemId;
    delete label.dataset.hoverDot;
    const part = graphComplexValuePart(target.pathId);
    const complexValue = part ? complexTraceRef.current.get(target.itemId)?.({ re: target.world.x, im: 0 }) : null;
    if (part && complexValue) {
      // Label the Re/Im path as the complex part and show the whole value, evaluated exactly at x.
      const lines = complexPartCallout(part, target.world.x, complexValue);
      label.classList.add('is-complex-part');
      label.textContent = lines.join('\n');
      if (announce) label.setAttribute('aria-label', `Trace point, ${lines.join('; ')}`); else label.removeAttribute('aria-label');
      return;
    }
    label.classList.remove('is-complex-part');
    // A piecewise branch is named, and the marker and callout take its colour.
    const piecewise = documentRef.current?.items.find((item) => item.itemId === target?.itemId);
    const branchKey = target.pathId ? graphSceneBranchKey(target.itemId, target.pathId) : undefined;
    // Only an item of several pieces names them; a restriction such as x²{x > 0} has one.
    const branchName = branchKey && piecewise?.kind === 'piecewise'
      && piecewise.piecewise.branches.length + (piecewise.piecewise.otherwise ? 1 : 0) > 1
      ? graphPiecewiseBranchLabel(piecewise.piecewise, branchKey) : null;
    const stroke = target.pathId
      ? hostRef.current?.querySelector(`[data-path-id="${CSS.escape(target.pathId)}"]`)?.getAttribute('stroke') : null;
    for (const node of [marker, label]) {
      if (branchName && stroke) node.style.setProperty('--graph-trace-accent', stroke);
      else node.style.removeProperty('--graph-trace-accent');
    }
    const badge = certified ? ptxRealTraceBadge(certified) : null;
    if (badge) { label.dataset.ptxBadge = badge.badge; label.title = badge.detail; } else { delete label.dataset.ptxBadge; label.removeAttribute('title'); }
    const text = certified ? ptxRealTraceText(certified)
      : `(${formatTraceNumber(target.world.x)}, ${formatTraceNumber(target.world.y)}${target.world.z === undefined ? '' : `, ${formatTraceNumber(target.world.z)}`})`;
    const route = routesRef.current[target.itemId];
    label.textContent = text + (!certified?.parameter && !certified?.dot && target.parameterValue !== undefined && typeof route === 'object'
      ? ` · ${route.parameterSymbol}=${formatTraceNumber(target.parameterValue)}` : '')
      + (branchName ? ` · ${branchName.toLowerCase()}` : '');
    if (announce) label.setAttribute('aria-label', `Trace point ${text}`); else label.removeAttribute('aria-label');
  }, [hideTrace, onTraceItemChange]);

  useEffect(() => {
    const curves = (document?.items ?? []).flatMap((item) => (item.kind === 'relation' && item.relation.kind === 'explicit-y'
      && item.relation.complexValues ? [{ itemId: item.itemId, mathJson: item.relation.rhs.mathJson }] : []));
    const evaluators = complexTraceRef.current;
    if (curves.length === 0) { evaluators.clear(); return undefined; }
    let live = true;
    const parameters = document ? graphParameterEnvironment(document) : {};
    void loadGraphComplexTraceEvaluator().then((create) => {
      if (!live) return;
      evaluators.clear();
      for (const curve of curves) {
        try { evaluators.set(curve.itemId, create(curve.mathJson, parameters, { target: 'x' })); } catch {
          // Operators outside the complex evaluator: the callout falls back to (x, y).
        }
      }
    });
    return () => { live = false; };
  }, [document]);
  useEffect(() => { documentRef.current = document; }, [document]);

  useEffect(() => {
    sceneRef.current = spatialScene; routesRef.current = itemRoutes; pendingRef.current = pending;
    if (spatialScene && !pending) {
      traceIndexRef.current = buildGraphTraceIndex(spatialScene.planarScene, viewport, sizeRef.current);
    } else { traceIndexRef.current = null; hideTrace(); }
  }, [hideTrace, itemRoutes, pending, size, spatialScene, viewport]);

  useLayoutEffect(() => {
    viewportRef.current = viewport; gridRef.current = grid;
    if (!pressRef.current && !wheelRef.current) { liveViewportRef.current = viewport; renderView(viewport); }
  }, [grid, renderView, viewport]);

  useEffect(() => {
    const host = hostRef.current; if (!host) return;
    const commitSize = (width: number, height: number) => {
      const next = { width: Math.max(1, Math.round(width || 960)), height: Math.max(1, Math.round(height || 600)) };
      sizeRef.current = next; setSize(next); onSizeChange(next);
    };
    commitSize(host.clientWidth, host.clientHeight);
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(([entry]) => { if (entry) commitSize(entry.contentRect.width, entry.contentRect.height); });
    observer.observe(host); return () => observer.disconnect();
  }, [onSizeChange]);

  useEffect(() => {
    const host = hostRef.current; if (!host) return;
    const prevent = (event: Event) => event.preventDefault();
    const wheel = (event: WheelEvent) => {
      // A fixed view leaves the wheel to the page, so the article scrolls over the graph.
      if (fixedView) return;
      event.preventDefault(); clearTrace(); host.dataset.interacting = 'true';
      const pointer = clientToScreen(event.clientX, event.clientY);
      const x = Math.max(0, Math.min(sizeRef.current.width, pointer.x));
      const y = Math.max(0, Math.min(sizeRef.current.height, pointer.y));
      const state = wheelRef.current ?? { scale: 1, x, y, viewport: viewportRef.current, step: 0 };
      // One gesture may zoom as far as the wheel is turned (it was held to four times before GRAPH-MOTION1).
      state.scale *= Math.exp(-event.deltaY * 0.0015); state.step += 1; wheelRef.current = state;
      const next = zoomViewport(state.viewport, state.scale, state.x, state.y, sizeRef.current);
      requestView(next);
      // The wheel has no release. The zoom ends when its newest view has had its turn: a display frame with no
      // newer step, and that view's finished picture drawn. No timer.
      const end = (settled: GraphViewportV1) => {
        wheelRef.current = null; delete host.dataset.interacting;
        viewportRef.current = settled; onViewportChange(settled);
      };
      if (motion) { motion.moveView(next, end); return; }
      // A viewport with no page around it has no lane: the zoom ends after a display frame with no newer step.
      const step = state.step;
      requestAnimationFrame(() => requestAnimationFrame(() => {
        if (wheelRef.current === state && state.step === step) end(liveViewportRef.current);
      }));
    };
    host.addEventListener('wheel', wheel, { passive: false }); host.addEventListener('dragstart', prevent); host.addEventListener('selectstart', prevent);
    return () => { host.removeEventListener('wheel', wheel); host.removeEventListener('dragstart', prevent); host.removeEventListener('selectstart', prevent); };
  }, [clearTrace, clientToScreen, fixedView, motion, onViewportChange, requestView]);

  // Reset the refs as well: StrictMode remounts reuse them, and a cancelled
  // but still-set frame id would make every later requestView a no-op.
  useEffect(() => () => {
    if (viewFrameRef.current !== null) cancelAnimationFrame(viewFrameRef.current);
    if (traceFrameRef.current !== null) cancelAnimationFrame(traceFrameRef.current);
    viewFrameRef.current = null; traceFrameRef.current = null;
  }, []);

  /** The curve under a finger, for a trace that follows it. */
  const touchTraceTarget = (screen: { x: number; y: number }) => {
    const currentScene = sceneRef.current?.planarScene; const index = traceIndexRef.current;
    if (!currentScene || !index || pendingRef.current) return null;
    return hitTestGraphTraceIndex({ index, scene: currentScene, screen, maximumDistancePixels: 28 });
  };

  const handlePointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault(); event.currentTarget.focus({ preventScroll: true }); event.currentTarget.setPointerCapture(event.pointerId);
    const gesture = gestureRef.current;
    const screen = clientToScreen(event.clientX, event.clientY);
    gesture.down(event.pointerId, screen);
    // Each new segment starts from the view as it is now, so adding a finger never jumps it.
    gestureBaseRef.current = liveViewportRef.current;
    if (gesture.count > 1) {
      // A second finger: pan and pinch from here; any trace the first finger was drawing stops.
      const press = pressRef.current; if (press) { press.moved = true; press.tracing = false; }
      hideTrace(); if (!fixedView) event.currentTarget.dataset.interacting = 'true';
      return;
    }
    clearTrace();
    const target = isFinger(event.pointerType) ? touchTraceTarget(screen) : null;
    pressRef.current = { pointerType: event.pointerType, startClientX: event.clientX, startClientY: event.clientY,
      moved: false, tracing: Boolean(target) };
    if (target) {
      traceLockRef.current = {
        itemId: target.itemId,
        kind: target.kind,
        ...(target.pathId ? { pathId: target.pathId } : {}),
        ...(target.pointBatchId ? { pointBatchId: target.pointBatchId } : {}),
      };
      publishTrace(target, true);
    }
  };
  const handlePointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const gesture = gestureRef.current; const press = pressRef.current;
    if (press && gesture.has(event.pointerId)) {
      const frame = gesture.move(event.pointerId, clientToScreen(event.clientX, event.clientY));
      if (press.tracing) { sweepTrace(event.clientX, event.clientY); return; }
      if (!press.moved && Math.hypot(event.clientX - press.startClientX, event.clientY - press.startClientY) <= 4) return;
      // A fixed view only notes that the press moved, so its release is not a tap.
      if (fixedView) { press.moved = true; return; }
      if (!press.moved) { press.moved = true; hideTrace(); event.currentTarget.dataset.interacting = 'true'; }
      const base = gestureBaseRef.current;
      if (!frame || !base) return;
      const next = gestureViewport(base, frame, sizeRef.current);
      requestView(next);
      // The moving view is sampled like a moving slider: its newest state, on every display frame.
      motion?.moveView(next);
      return;
    }
    if (!traceLockRef.current) { hoverDot(clientToScreen(event.clientX, event.clientY)); return; }
    sweepTrace(event.clientX, event.clientY);
  };
  /** A running trace follows the pointer: hover with a mouse, a finger pressed on the curve. */
  const sweepTrace = (clientX: number, clientY: number) => {
    const lock = traceLockRef.current;
    const currentScene = sceneRef.current?.planarScene;
    const index = traceIndexRef.current;
    if (!lock || !currentScene || !index || pendingRef.current || wheelRef.current) return;
    tracePointerRef.current = clientToScreen(clientX, clientY);
    if (traceFrameRef.current !== null) return;
    traceFrameRef.current = requestAnimationFrame(() => {
      traceFrameRef.current = null;
      const screen = tracePointerRef.current;
      if (!screen) return;
      const route = routesRef.current[lock.itemId];
      const target = route === 'real-surface' && sceneRef.current
        ? surfaceTargetAtScreen(sceneRef.current, viewportRef.current, sizeRef.current, screen, lock.itemId)
        : route === 'explicit-y' || route === 'explicit-x'
        ? traceGraphPathAtPointer({ scene: currentScene, viewport: viewportRef.current, size: sizeRef.current,
            itemId: lock.itemId, pathId: lock.pathId, relationKind: route, screen })
        : hitTestGraphTraceIndex({ index, scene: currentScene, screen,
            maximumDistancePixels: RETAIN_DISTANCE, itemId: lock.itemId,
            pathId: lock.pathId, pointBatchId: lock.pointBatchId });
      publishTrace(target);
    });
  };

  /** A tap: on a curve it starts a trace; inside a region it selects the region. */
  const tapAt = (clientX: number, clientY: number, pointerType: string) => {
    const screen = clientToScreen(clientX, clientY);
    const currentScene = sceneRef.current?.planarScene; const index = traceIndexRef.current;
    const spatialScene = sceneRef.current;
    const current = currentScene && index && spatialScene && !pendingRef.current
      ? hitTestGraphTraceIndex({ index, scene: currentScene, screen,
          maximumDistancePixels: isFinger(pointerType) ? 28 : CLICK_DISTANCE })
      : null;
    const target = current ?? (spatialScene && !pendingRef.current
      ? surfaceTargetAtScreen(spatialScene, viewportRef.current, sizeRef.current, screen) : null);
    if (target) {
      traceLockRef.current = {
        itemId: target.itemId,
        kind: target.kind,
        ...(target.pathId ? { pathId: target.pathId } : {}),
        ...(target.pointBatchId ? { pointBatchId: target.pointBatchId } : {}),
      };
      publishTrace(target, true);
    }
    else {
      clearTrace();
      // A click inside a shaded region selects it (its corners show) and keeps its readout.
      const region = hoverRegion(screen);
      if (region) onTraceItemChange?.(region.itemId);
    }
  };

  const finishPointer = (event: ReactPointerEvent<HTMLDivElement>) => {
    const gesture = gestureRef.current; const press = pressRef.current;
    if (!press || !gesture.has(event.pointerId)) return;
    if (gesture.up(event.pointerId) > 0) { gestureBaseRef.current = liveViewportRef.current; return; }
    pressRef.current = null; delete event.currentTarget.dataset.interacting;
    // A finger tracing a curve leaves its trace where it lifted.
    if (press.tracing) return;
    if (press.moved && fixedView) return;
    if (press.moved) {
      // The release is the pan's definite end: the view is saved.
      motion?.endView();
      const settled = liveViewportRef.current; viewportRef.current = settled; onViewportChange(settled); return;
    }
    if (event.type === 'pointercancel') return;
    tapAt(event.clientX, event.clientY, press.pointerType);
  };

  /** Hovering inside a region (with no trace running) shows the point and each condition it meets with a ✓. */
  const hoverRegion = (screen: { x: number; y: number }) => {
    const vp = viewportRef.current; const size = sizeRef.current;
    const x = vp.xMin + screen.x / size.width * (vp.xMax - vp.xMin); const y = vp.yMax - screen.y / size.height * (vp.yMax - vp.yMin);
    const region = pendingRef.current ? null : ptxRegionAt(regionsRef.current, x, y);
    const marker = traceMarkerRef.current; const label = traceLabelRef.current;
    if (!region || !marker || !label) return null;
    const units = Math.max((vp.xMax - vp.xMin) / size.width, (vp.yMax - vp.yMin) / size.height);
    marker.hidden = false; marker.classList.remove('is-open'); marker.classList.add('is-region');
    marker.style.transform = `translate3d(${screen.x - 6}px,${screen.y - 6}px,0)`;
    label.hidden = false; label.dataset.hoverDot = `region:${region.itemId}`; label.classList.remove('is-complex-part');
    label.style.transform = `translate3d(${Math.max(8, Math.min(size.width - 260, screen.x + 12))}px,${Math.max(8, Math.min(size.height - 38, screen.y - 36))}px,0)`;
    // The point is the pointer itself: its coordinates to the pixel, and each condition evaluated there.
    label.textContent = `(${ptxNumber(x, units)}, ${ptxNumber(y, units)}) · ${region.text}`;
    delete label.dataset.ptxBadge; label.title = 'Inside the region: every condition holds at this point';
    return region;
  };

  /** Hovering a point of interest (with no trace running) shows what it is, like Desmos. */
  const hoverDot = (screen: { x: number; y: number }) => {
    const vp = viewportRef.current; const size = sizeRef.current;
    const dot = snapDotsRef.current.find((candidate) => Math.hypot(
      (candidate.x - vp.xMin) / (vp.xMax - vp.xMin) * size.width - screen.x,
      (vp.yMax - candidate.y) / (vp.yMax - vp.yMin) * size.height - screen.y) <= PTX_SNAP_RADIUS_PIXELS + 2);
    const marker = traceMarkerRef.current; const label = traceLabelRef.current;
    if (!marker || !label) return;
    if (!dot) { if (!hoverRegion(screen) && label.dataset.hoverDot) { delete label.dataset.hoverDot; hideTrace(); } return; }
    const x = (dot.x - vp.xMin) / (vp.xMax - vp.xMin) * size.width; const y = (vp.yMax - dot.y) / (vp.yMax - vp.yMin) * size.height;
    marker.hidden = false; marker.style.transform = `translate3d(${x - 6}px,${y - 6}px,0)`;
    marker.classList.toggle('is-open', dot.feature === 'hole' || dot.detail?.included === false);
    marker.classList.remove('is-region');
    label.hidden = false; label.dataset.hoverDot = dot.key; label.classList.remove('is-complex-part');
    label.style.transform = `translate3d(${Math.max(8, Math.min(size.width - 190, x + 12))}px,${Math.max(8, Math.min(size.height - 38, y - 36))}px,0)`;
    const point = { x: dot.x, y: dot.y, level: dot.level, errorBound: dot.errorBound, residual: 0, dot };
    label.textContent = ptxRealTraceText(point);
    const badge = ptxRealTraceBadge(point); label.dataset.ptxBadge = badge.badge; label.title = badge.detail;
  };

  const handleKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const currentScene = sceneRef.current?.planarScene; if (!currentScene || pendingRef.current) return;
    if (event.key === 'Escape') { clearTrace(); return; }
    if (event.shiftKey && traceRef.current && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
      // Shift+Arrow jumps to the traced curve's next point of interest.
      event.preventDefault();
      const current = traceRef.current;
      const next = ptxNextDot(dotsRef.current, current.itemId, current.world.x, event.key === 'ArrowRight' ? 1 : -1);
      const path = currentScene.paths.find((candidate) => candidate.pathId === current.pathId);
      let vertexIndex = current.vertexIndex;
      if (next && path) {
        let best = Infinity;
        for (let vertex = 0; vertex * 2 < path.coordinates.length; vertex += 1) {
          const gap = Math.abs(path.coordinates[vertex * 2]! - next.x);
          if (gap < best) { best = gap; vertexIndex = vertex; }
        }
      }
      if (next) publishTrace({ ...current, world: { x: next.x, y: next.y }, ...(vertexIndex === undefined ? {} : { vertexIndex }) }, true);
      return;
    }
    if (event.key === 'Enter' && !traceRef.current) {
      event.preventDefault();
      const first = firstGraphTraceTarget(currentScene, viewportRef.current, sizeRef.current);
      if (first) {
        traceLockRef.current = {
          itemId: first.itemId,
          kind: first.kind,
          ...(first.pathId ? { pathId: first.pathId } : {}),
          ...(first.pointBatchId ? { pointBatchId: first.pointBatchId } : {}),
        };
      }
      publishTrace(first, true); return;
    }
    if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key) || !traceRef.current) return;
    event.preventDefault();
    publishTrace(stepGraphTraceTarget({ scene: currentScene, viewport: viewportRef.current,
      size: sizeRef.current, current: traceRef.current, delta: event.key === 'ArrowRight' || event.key === 'ArrowUp' ? 1 : -1 }), true);
  };

  const hasGeometry = spatialScene !== null && (spatialScene.surfaceMeshes.length > 0
    || spatialScene.planarScene.paths.some((path) => !path.itemId.startsWith('graph-overlay.'))
    || spatialScene.planarScene.regions.length > 0 || spatialScene.planarScene.pointBatches.length > 0)
    || gpuStatus.gpuItems > 0;
  const hasComplexValues = spatialScene?.planarScene.paths.some((path) => (
    path.strokeRole === 'complex-real' || path.strokeRole === 'complex-imaginary')) ?? false;
  const gpuChipText = gpuStatus.gpuItems === 0
    ? (gpuStatus.reasons.includes('deep zoom uses precise CPU rendering') ? 'Precise mode' : 'Standard rendering')
    : gpuStatus.gpuItems === gpuStatus.candidates ? 'GPU' : `GPU ${gpuStatus.gpuItems}/${gpuStatus.candidates}`;
  return <div className={fixedView ? 'graph-svg-viewport is-fixed-view' : 'graph-svg-viewport'} data-graph-dismiss-swallow="" data-scene-pending={pending ? 'true' : 'false'} data-testid="graph-viewport"
    aria-describedby="graph-trace-instructions" aria-label={`Interactive ${grid.kind} graph. Press Enter to start keyboard tracing.`}
    role="region" onKeyDown={handleKeyDown} onPointerCancel={finishPointer} onPointerDown={handlePointerDown}
    onPointerMove={handlePointerMove} onPointerUp={finishPointer} ref={hostRef} tabIndex={0}>
    <div className="graph-svg-renderer-host" ref={rendererHostRef} />
    <div className="graph-trace-marker" hidden ref={traceMarkerRef} />
    <svg aria-hidden="true" className="graph-ptx-asymptotes" data-testid="graph-ptx-asymptotes" ref={asymptoteLayerRef} />
    <svg aria-hidden="true" className="graph-ptx-stretches" data-testid="graph-ptx-stretches" ref={stretchLayerRef} />
    <div className="graph-ptx-dots" ref={dotsLayerRef} />
    <div className="graph-ptx-mirror" data-testid="graph-ptx-mirror" hidden ref={mirrorRef} />
    <div aria-live="polite" className="graph-trace-callout" hidden ref={traceLabelRef} role="status" />
    <span className="graph-trace-instructions" id="graph-trace-instructions">Click a curve or point to trace it. Move to sweep, use arrows to step, and Escape to clear.</span>
    {gpuStatus.candidates > 0 ? <span className={`graph-real-renderer is-${gpuStatus.gpuItems > 0 ? 'gpu' : 'cpu'}`}
      data-testid="graph-real-renderer"
      title={gpuStatus.reasons.length > 0 ? [...new Set(gpuStatus.reasons)].join('; ')
        : 'Implicit curves, regions and surface height maps are drawn on the GPU; trace and Analyze use the precise CPU evaluation.'}>
      {gpuChipText}</span> : null}
    {hasComplexValues ? <span className="graph-complex-legend" data-testid="graph-complex-legend"
      title="Where a curve's value is not real: principal-branch real and imaginary parts">
      <svg aria-hidden="true" height="6" width="22"><line x1="1" x2="21" y1="3" y2="3" /></svg> Re
      <svg aria-hidden="true" height="6" width="22"><line strokeDasharray="5 4" x1="1" x2="21" y1="3" y2="3" /></svg> Im
    </span> : null}
    {!hasGeometry ? <div className="graph-viewport-empty" aria-hidden="true"><span>Enter an x-based expression to begin</span><small>Try x² − 4 or sin(x)</small></div> : null}
  </div>;
}
