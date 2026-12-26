// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { House, Move } from 'lucide-react';
import { useCallback, useId, useLayoutEffect, useRef, useState, type RefObject } from 'react';
import { Dropdown } from '../../components/Dropdown';
import {
  createGraphThreeRenderer,
  type GraphCameraStateV1,
  type GraphDocumentV4,
  type GraphGridPolicyV1,
  type GraphPaneViewStateV1,
  type GraphPiecewiseConditionEvidenceV1,
  type GraphRendererPresentationFrame,
  type GraphViewportV1,
  type GraphRendererFieldStatusV1,
  type InteractiveGraph3dRenderer,
  type InteractiveGraphFieldRenderer,
  type GraphSpatialSceneRuntimeV2,
} from '../../lib/graphing';
import { isTouchScreen } from '../../lib/device/phone';
import { PTX_LABEL_DIGITS, PTX_OPEN_DIGITS } from './ptx/ptx-number-text';
import { AxisBalls, type AxisBallsHandle } from './three-controls/AxisBalls';
import { placeBeside, type Box } from './three-controls/label-place';
import { useGraphThreeControls, useKeyboardLayout, walkHint } from './three-controls/controls-context';
import { SavedViews } from './three-controls/saved-views';
import { useSurfacePicking, type PickedPoint } from './three-controls/useSurfacePicking';
import { ThreeViewController } from './three-controls/view-controller';
import { cameraOfView, drawnCamera, project, viewOfCamera, type Vec, type View } from './three-controls/view-camera';
import { ViewPad } from './three-controls/ViewPad';
import { useGraphSurfaceGpu } from './useGraphSurfaceGpu';

const HEIGHTS = ['1', '2', '5'].map((value) => ({ value, label: `${value}x` }));

type Props = {
  document?: GraphDocumentV4 | null;
  fallback: boolean;
  gpuRendering?: 'auto' | 'off';
  grid: GraphGridPolicyV1;
  onFallbackChange: (reason: 'context-lost' | 'unavailable' | null) => void;
  onSelectItem: (itemId: string | null) => void;
  onSizeChange: (size: { width: number; height: number }) => void;
  onViewChange: (values: Partial<GraphPaneViewStateV1>) => void;
  piecewiseConditions?: ReadonlyMap<string, GraphPiecewiseConditionEvidenceV1>;
  presentation: GraphRendererPresentationFrame;
  scene: GraphSpatialSceneRuntimeV2 | null;
  sceneViewport: GraphViewportV1 | null;
  selectedItemId: string | null;
  view: GraphPaneViewStateV1;
  viewport: GraphViewportV1;
};

const calmly = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const putAt = (mark: HTMLElement, { x, y }: { x: number; y: number }) => { mark.style.transform = `translate3d(${x}px,${y}px,0) translate(-50%,-50%)`; };
const NO_NUMBER = 'No number here. The drawing may join two sides of a break.';
/** The camera of a new graph, which nobody has moved yet. */
const untouched = ({ orientation, position, target }: GraphCameraStateV1) => orientation === 'isometric'
  && position.x === 8 && position.y === -10 && position.z === 8 && target.x === 0 && target.y === 0 && target.z === 0;

export function GraphThreeViewport({
  document = null, fallback, gpuRendering = 'auto', grid, onFallbackChange, onSelectItem, onSizeChange, onViewChange, piecewiseConditions,
  presentation, scene, sceneViewport, selectedItemId, view, viewport,
}: Props) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const rendererHostRef = useRef<HTMLDivElement | null>(null);
  const rendererRef = useRef<(InteractiveGraph3dRenderer & Partial<InteractiveGraphFieldRenderer>) | null>(null);
  const ballsRef = useRef<AxisBallsHandle | null>(null);
  const markRef = useRef<HTMLSpanElement | null>(null);
  const dotRef = useRef<HTMLSpanElement | null>(null);
  const labelRef = useRef<HTMLElement | null>(null);
  /** The controls on the picture, which a label must not go under. */
  const taken = useRef<Box[]>([]);
  const [touch] = useState(isTouchScreen);
  const [ready, setReady] = useState(false);
  const [size, setSize] = useState({ width: 960, height: 600 });
  const [flat, setFlat] = useState(view.camera3d.projection === 'orthographic');
  const [walking, setWalking] = useState(false);
  const [padOpen, setPadOpen] = useState(false);
  const [picked, setPicked] = useState<PickedPoint | null>(null);
  const [open, setOpen] = useState(false);
  /** Said to a screen reader when a point is read, not again for every step of a slider that moves it. */
  const [said, setSaid] = useState('');
  const sentenceId = useId();
  const [fieldStatus, setFieldStatus] = useState<GraphRendererFieldStatusV1>({ drawnItemIds: [], failures: {} });
  const { controls, onChangeControls } = useGraphThreeControls();
  const layout = useKeyboardLayout();
  const surfaceGpu = useGraphSurfaceGpu({ document, enabled: gpuRendering === 'auto', viewport });
  const { verticalExaggeration: stretch, wireframe } = view;
  const picking = useSurfacePicking({ document, parameters: surfaceGpu.parameters, piecewiseConditions, scene, sceneViewport, stretch, viewport });
  // A point of the floor belongs to the drawing it was read from; one of a surface follows its formula.
  const [readFrom, setReadFrom] = useState(scene);
  if (readFrom !== scene) { setReadFrom(scene); if (picked?.flat) setPicked(null); }
  const point = picked && picking.show(picked);
  /** A click on a part of the drawing that has no number, and the drawing it was made on. */
  const [missed, setMissed] = useState<{ place: Vec; on: typeof picking } | null>(null);
  const nothing = missed?.on === picking ? missed : null; const labelled = point?.place ?? nothing?.place ?? null;

  // The view moves outside React: it is drawn as it moves and saved when it rests.
  const [saved] = useState(() => new SavedViews(view.camera3d));
  const [controller] = useState(() => new ThreeViewController(viewOfCamera(view.camera3d)));
  /** Puts the label and the dot where the point is in the picture. */
  const placeLabel = useCallback((now: View) => {
    const label = labelRef.current; const dot = dotRef.current; if (!labelled || !label || !dot) return;
    const seen = project(now, labelled, size); label.hidden = dot.hidden = !(seen.depth > 0); if (label.hidden) return;
    const behind = point !== null && picking.hidden(now, size, labelled, seen); label.classList.toggle('is-behind', behind); dot.classList.toggle('is-behind', behind); putAt(dot, seen);
    const { left, top } = placeBeside(seen, { width: label.offsetWidth, height: label.offsetHeight }, size, taken.current); label.style.transform = `translate3d(${left}px,${top}px,0)`;
  }, [labelled, picking, point, size]);
  useLayoutEffect(() => {
    const host = hostRef.current; if (!host) return; const corner = host.getBoundingClientRect();
    taken.current = [...(host.parentElement ?? host).querySelectorAll('[data-view-control]:not(.graph-trace-callout), .graph-walk-help')].map((element) => {
      const { left, top, right, bottom } = element.getBoundingClientRect(); return { left: left - corner.left, top: top - corner.top, right: right - corner.left, bottom: bottom - corner.top };
    });
  }, [controls.feel.pad, labelled, padOpen, size, walking]);
  useLayoutEffect(() => {
    const meet = (now: View, x: number, y: number) => picking.meet(rendererRef.current, rendererHostRef.current, now, size, x, y);
    controller.surround({
      box: picking.box, from: picking.from, size, controls, calm: calmly(),
      under: (now, x, y) => { const met = meet(now, x, y); return met && picking.placeAt(now, size, met, x, y); },
      chosen: () => point?.place ?? (selectedItemId ? picking.middleOf(selectedItemId) : null),
      draw: (now, about) => {
        const camera = cameraOfView(now); const host = hostRef.current; const mark = markRef.current;
        rendererRef.current?.setCamera({ version: 1, camera: drawnCamera(now, camera), selectedItemId, verticalExaggeration: stretch, wireframe });
        if (host) Object.assign(host.dataset, { cameraOrientation: camera.orientation, cameraProjection: camera.projection,
          cameraPosition: Object.values(camera.position).join(), cameraTarget: Object.values(camera.target).join() });
        ballsRef.current?.show(now); setFlat(now.flat); placeLabel(now);
        const turning = about !== null && controls.feel.dot; mark?.classList.toggle('is-shown', turning); if (mark && turning) putAt(mark, project(now, about, size));
      },
      rest: (now) => onViewChange({ camera3d: saved.send(cameraOfView(now)) }),
      read: (x, y) => {
        const met = meet(controller.view, x, y); const read = met && picking.read(controller.view, size, met, x, y); const shown = read && picking.show(read);
        const none = met?.surface && !read; setMissed(none ? { place: picking.placeAt(controller.view, size, met, x, y), on: picking } : null);
        setOpen(false); setPicked(read); setSaid(shown ? `Point ${shown.text(PTX_LABEL_DIGITS)}` : none ? NO_NUMBER : ''); onSelectItem(met?.itemId ?? null);
      },
      clear: () => { setPicked(null); setMissed(null); setSaid(''); }, walking: setWalking,
    });
  }, [controller, controls, onSelectItem, onViewChange, picking, placeLabel, point, saved, selectedItemId, size, stretch, wireframe]);
  useLayoutEffect(() => { placeLabel(controller.view); }, [controller, open, placeLabel]);
  // What the camera's drawing depends on; everything else draws itself.
  useLayoutEffect(() => { controller.refresh(); }, [controller, ready, selectedItemId, size, stretch, wireframe]);
  useLayoutEffect(() => (hostRef.current ? controller.connect(hostRef.current) : undefined), [controller]);

  // A view that did not come from here: a loaded graph, an undo.
  useLayoutEffect(() => { if (saved.isNews(view.camera3d)) controller.adopt(viewOfCamera(view.camera3d)); }, [controller, saved, view.camera3d]);
  // A new graph opens with all of it in view, from the first picture on: before the drawing arrives, the floor decides.
  // The first surface decides the view that is kept; the floor alone does not.
  const hasSurface = Boolean(scene?.surfaceMeshes.length);
  useLayoutEffect(() => {
    if (untouched(view.camera3d)) controller.open(viewOfCamera(view.camera3d), ready && hasSurface);
  }, [controller, hasSurface, ready, scene, size, view.camera3d]);

  const readFieldStatus = useCallback(() => {
    const next = rendererRef.current?.getFieldStatus?.() ?? { drawnItemIds: [], failures: {} };
    setFieldStatus((current) => (JSON.stringify(current) === JSON.stringify(next) ? current : next));
  }, []);
  useLayoutEffect(() => {
    let cancelled = false;
    const host = rendererHostRef.current;
    if (!host) return undefined;
    void createGraphThreeRenderer({
      onContextLost: () => onFallbackChange('context-lost'),
      onContextRestored: () => onFallbackChange(null),
      onFieldsReady: readFieldStatus,
    }).then((renderer) => {
      if (cancelled) { renderer.dispose(); return; }
      try {
        renderer.mount(host);
        rendererRef.current = renderer;
        setReady(true);
        onFallbackChange(null);
      } catch {
        renderer.dispose();
        onFallbackChange('unavailable');
      }
    }).catch(() => onFallbackChange('unavailable'));
    return () => {
      cancelled = true;
      rendererRef.current?.dispose();
      rendererRef.current = null;
    };
  }, [onFallbackChange, readFieldStatus]);

  useLayoutEffect(() => {
    const host = hostRef.current;
    if (!host) return undefined;
    const commit = (width: number, height: number) => {
      const next = { width: Math.max(1, Math.round(width || 960)), height: Math.max(1, Math.round(height || 600)) };
      setSize(next); onSizeChange(next);
    };
    commit(host.clientWidth, host.clientHeight);
    if (typeof ResizeObserver === 'undefined') return undefined;
    const observer = new ResizeObserver(([entry]) => {
      if (entry) commit(entry.contentRect.width, entry.contentRect.height);
    });
    observer.observe(host);
    return () => observer.disconnect();
  }, [onSizeChange]);

  useLayoutEffect(() => {
    const renderer = rendererRef.current;
    if (!renderer || !ready) return;
    renderer.resize(size.width, size.height, window.devicePixelRatio || 1);
    renderer.setView({
      version: 1,
      viewport,
      grid: { version: 3, kind: grid.kind, strokes: [], numbers: [], lines: { major: grid.major, minor: grid.minor }, mark: '', zoom: '' },
      policy: { quality: 'settled', reducedMotion: calmly(),
        maximumVertices: renderer.capabilities.maximumVertices, maximumLabels: 250, pixelRatioCap: 2 },
    });
  }, [grid.kind, grid.major, grid.minor, ready, size, viewport]);

  useLayoutEffect(() => {
    const renderer = rendererRef.current;
    if (!renderer || !ready) return;
    renderer.setPresentation(presentation);
  }, [presentation, ready]);

  useLayoutEffect(() => {
    const renderer = rendererRef.current;
    if (!renderer || !ready) return;
    renderer.setScene(scene && sceneViewport ? {
      version: 3, scene, sourceViewport: sceneViewport,
      policy: { quality: 'settled', reducedMotion: calmly(),
        maximumVertices: renderer.capabilities.maximumVertices, maximumLabels: 250, pixelRatioCap: 2 },
    } : null);
  }, [ready, scene, sceneViewport]);

  // GPU surfaces follow the field frame; a slider move is a uniform update.
  const surfaceFrame = surfaceGpu.frame;
  useLayoutEffect(() => {
    const renderer = rendererRef.current;
    if (!renderer || !ready || typeof renderer.setFieldFrame !== 'function') return;
    renderer.setFieldFrame(surfaceFrame);
    queueMicrotask(readFieldStatus);
  }, [readFieldStatus, ready, scene, surfaceFrame]);

  /** Height stretches the drawing about the floor; the middle of the picture stays at the same place of the graph. */
  const changeHeight = useCallback((next: number) => {
    const { target, ...now } = controller.view; const moved = { ...now, target: [target[0], target[1], target[2] * next / stretch] as const };
    controller.adopt(moved);
    // The floor alone has no view to keep yet: the first surface still opens whole.
    if (!hasSurface && untouched(view.camera3d)) { onViewChange({ verticalExaggeration: next }); return; }
    onViewChange({ verticalExaggeration: next, camera3d: saved.send(cameraOfView(moved)) });
  }, [controller, hasSurface, onViewChange, saved, stretch, view.camera3d]);
  const focus = () => hostRef.current?.focus({ preventScroll: true });

  const gpuSurfaces = fieldStatus.drawnItemIds.length;
  const surfaceReasons = [...new Set([...surfaceGpu.reasons,
    ...Object.values(fieldStatus.failures).map((reason) => `GPU draw failed (${reason})`)])];
  const surfaceChip = surfaceGpu.candidates === 0 || (gpuSurfaces === 0 && surfaceReasons.length === 0) ? null
    : gpuSurfaces === 0 ? (surfaceGpu.preciseMode ? 'Precise mode' : 'Standard rendering')
      : gpuSurfaces === surfaceGpu.candidates ? 'GPU' : `GPU ${gpuSurfaces}/${surfaceGpu.candidates}`;

  return <div aria-label="3D graph viewport" aria-hidden={fallback} className={`graph-three-viewport${fallback ? ' is-fallback' : ''}`}
    data-surface-mesh-count={scene?.surfaceMeshes.length ?? 0} data-gpu-surfaces={gpuSurfaces}
    data-graph-dismiss-swallow="" data-ready={ready ? 'true' : 'false'} data-space={presentation.version === 2 ? presentation.space : undefined} data-testid="graph-three-viewport" data-touch={touch ? '' : undefined}
    ref={hostRef} tabIndex={fallback ? -1 : 0}>
    <div className="graph-three-renderer-host" ref={rendererHostRef} />
    <span aria-hidden="true" className="graph-turning-point" ref={markRef} />
    {labelled ? <span aria-hidden="true" className={point ? 'graph-trace-marker' : 'graph-trace-marker is-none'} ref={dotRef} /> : null}
    {nothing && !point ? <span aria-hidden="true" className="graph-trace-callout graph-three-trace is-none" ref={labelRef}>{NO_NUMBER}</span> : null}
    {point ? <button aria-describedby={open ? sentenceId : undefined} aria-label={`Point ${point.text(open ? PTX_OPEN_DIGITS : PTX_LABEL_DIGITS)}`} className="graph-trace-callout is-held graph-three-trace" data-view-control="" onClick={() => setOpen(!open)}
      ref={labelRef as RefObject<HTMLButtonElement | null>} title={open ? 'Show fewer digits' : 'Show more digits'} type="button">
      {point.text(open ? PTX_OPEN_DIGITS : PTX_LABEL_DIGITS)}{open ? <small className="graph-trace-sentence" id={sentenceId}>{point.sentence}</small> : null}
    </button> : null}
    <span className="graph-three-said" role="status">{said}</span>
    <div className="graph-three-side">
      <div aria-label="3D view controls" className="graph-three-controls" data-view-control="" role="toolbar">
        <button aria-pressed={!flat} onClick={() => controller.toggleLens()} title="Far things look smaller" type="button">Perspective</button>
        <label>Height <Dropdown aria-label="Vertical exaggeration" onChange={(value) => changeHeight(Number(value))} options={HEIGHTS} value={String(stretch)} /></label>
        <button aria-pressed={wireframe} onClick={() => onViewChange({ wireframe: !wireframe })} type="button">Wireframe</button>
        {touch ? null : <button aria-pressed={walking} onClick={() => { controller.setWalking(!walking); focus(); }} title="Move through the graph with the keyboard" type="button">Walk</button>}
      </div>
      <div className="graph-view-corner">
        <AxisBalls handle={ballsRef} onFace={(side) => controller.face(side)} view={controller.view} />
        <div className="graph-view-corner-buttons" data-view-control="">
          <button aria-label="Back to the first view" onClick={() => controller.home()} title="Back to the first view" type="button"><House aria-hidden="true" size={18} /></button>
          {touch && !controls.feel.pad ? <button aria-expanded={padOpen} aria-label="Arrow buttons" onClick={() => setPadOpen(!padOpen)} title="Arrow buttons" type="button"><Move aria-hidden="true" size={18} /></button> : null}
        </div>
      </div>
    </div>
    {controls.feel.pad || (touch && padOpen) ? <ViewPad controller={controller} /> : null}
    {walking ? <p className="graph-walk-help">{walkHint(controls.bindings, layout)}</p> : null}
    {surfaceChip ? <span className={`graph-real-renderer graph-surface-renderer is-${gpuSurfaces > 0 ? 'gpu' : 'cpu'}`}
      data-testid="graph-surface-renderer"
      title={surfaceReasons.length > 0 ? surfaceReasons.join('; ')
        : 'Surfaces are drawn on the GPU; a point you read, Analyze and export use the formula itself.'}>
      {surfaceChip}</span> : null}
    {onChangeControls ? <button className="graph-change-controls" data-view-control="" onClick={onChangeControls} type="button">Change controls</button> : null}
  </div>;
}
