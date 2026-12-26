// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import * as THREE from 'three';
import { Line2 } from 'three/addons/lines/Line2.js';
import { LineGeometry } from 'three/addons/lines/LineGeometry.js';
import { LineMaterial } from 'three/addons/lines/LineMaterial.js';
import { LineSegments2 } from 'three/addons/lines/LineSegments2.js';
import { LineSegmentsGeometry } from 'three/addons/lines/LineSegmentsGeometry.js';
import type {
  GraphDrawnSurfaceGridV1,
  GraphGpuRealProgramV1,
  GraphHitResult,
  GraphItemPresentation,
  GraphRendererCameraFrameV1,
  GraphRendererCapabilities,
  GraphRendererFieldFrameV1,
  GraphRendererFieldStatusV1,
  GraphRendererLifecycleCallbacksV1,
  GraphRendererPresentationFrame,
  GraphRendererSceneFrame,
  GraphRendererViewFrameV1,
  GraphSpaceColorsV1,
  GraphVector3V1,
  InteractiveGraph3dRenderer,
  InteractiveGraphFieldRenderer,
} from '../../contracts';
import { GRAPH_FLAT_SIGHT_START, validateGraphRendererFieldFrame } from '../../contracts';
import {
  defaultGraphItemPresentation,
  graphSceneBranchKey,
  normalizeGraphItemPresentation,
  resolveGraphPresentationColor,
} from '../../presentation';
import { EDGE_PIXELS, GraphSpaceScene, withPointEdge, type PointEdge } from './space';
import { returnGraphThreeStage, takeGraphThreeStage, type GraphThreeStage } from './stage';
import { createGraphGpuSurface, graphGpuSurfaceKey, type GraphGpuSurface, type GraphGpuSurfaceRange } from './gpu-surface';

type Size = { width: number; height: number };

/** How wide a drawn point is. */
const POINT_PIXELS = 7;
/** How far from a line or a point a click may land and still mean it. */
const PICK_REACH_PIXELS = 7;
const SURFACE_DETAIL = [1, 2 / 3, 1 / 2, 1 / 3, 1 / 4];
const SLOW_FRAME_MS = (1000 / 60) * 1.25;
const FAST_FRAME_MS = (1000 / 60) * 1.1;

/** Points of a surface lie no closer than this, in CSS pixels: a phone's picture is as fine as a computer's, with fewer of them. */
const SURFACE_POINT_PIXELS = 2.5;
const LEAST_SURFACE_POINTS = 96;

/** Points along a side of a surface, in steps of 32 so that a small change of size keeps the grid. */
export function surfaceResolution(maximum: number, level: number, size: Size) {
  const seen = Math.ceil(Math.max(size.width, size.height) / SURFACE_POINT_PIXELS / 32) * 32;
  return Math.max(32, Math.round(Math.min(maximum, Math.max(LEAST_SURFACE_POINTS, seen)) * SURFACE_DETAIL[level]!));
}
/** How far the z axis goes to each side, as a share of the floor. */
const AXIS_SHARE = 0.225;
type Camera = THREE.PerspectiveCamera | THREE.OrthographicCamera;

function asVector3(value: GraphVector3V1) {
  return new THREE.Vector3(value.x, value.y, value.z);
}

function disposeObject(root: THREE.Object3D) {
  root.traverse((object) => {
    const mesh = object as THREE.Mesh;
    if (mesh.geometry) mesh.geometry.dispose();
    const material = (mesh as THREE.Mesh & { material?: THREE.Material | THREE.Material[] }).material;
    if (Array.isArray(material)) material.forEach((entry) => entry.dispose());
    else material?.dispose();
  });
  root.removeFromParent();
}

export class GraphThreeRenderer implements InteractiveGraph3dRenderer, InteractiveGraphFieldRenderer {
  readonly capabilities: GraphRendererCapabilities = {
    rendererId: 'three-webgl', interactive: true, hitTesting: true, regionFill: true,
    polarGrid: false, contextRecovery: true, maximumVertices: 350_000,
  };

  private camera: Camera | null = null;
  private cameraFrame: GraphRendererCameraFrameV1 | null = null;
  private stage: GraphThreeStage | null = null;
  private canvas: HTMLCanvasElement | null = null;
  private contextLostListener: ((event: Event) => void) | null = null;
  private contextRestoredListener: (() => void) | null = null;
  private geometryRoot = new THREE.Group();
  private gpuSurfaceRoot = new THREE.Group();
  private gpuSurfaces = new Map<string, GraphGpuSurface>();
  /** Surfaces whose programs the graphics card is still making; what was drawn before stays until they are ready. */
  private comingSurfaces = new Map<string, GraphGpuSurface>();
  private comingFrame = 0;
  private gpuSurfaceMarkers = new Map<string, string>();
  private gpuSurfaceSequence = 0;
  private fieldFrame: GraphRendererFieldFrameV1 | null = null;
  private fieldFailures = new Map<string, string>();
  private surfaceRanges = new Map<string, GraphGpuSurfaceRange>();
  // Adaptive surface detail: a fraction of the frame's grid resolution,
  // lowered when frames arrive late (software or weak GPUs).
  private surfaceDetailLevel = 0;
  private surfaceFrameProbe = 0;
  private slowSurfaceFrames = 0;
  private fastSurfaceFrames = 0;
  private readonly surroundings = new GraphSpaceScene();
  /** The colours of the space; none until the first presentation. */
  private colors: GraphSpaceColorsV1 | null = null;
  private readonly pointEdges = new WeakMap<THREE.Material, PointEdge>();
  private itemObjects = new Map<string, THREE.Object3D[]>();
  private presentation = new Map<string, GraphItemPresentation>();
  /** Piecewise branch styles, keyed `<item>\u0000<branch>`. */
  private branchPresentation = new Map<string, GraphItemPresentation>();
  private raycaster = new THREE.Raycaster();
  private renderer: THREE.WebGLRenderer | null = null;
  private scene = new THREE.Scene();
  private sceneFrame: GraphRendererSceneFrame | null = null;
  private size: Size = { width: 1, height: 1 };
  private colorVisionMode: 'standard' | 'color-vision-friendly' = 'standard';
  private viewFrame: GraphRendererViewFrameV1 | null = null;
  private readonly callbacks: GraphRendererLifecycleCallbacksV1;

  constructor(callbacks: GraphRendererLifecycleCallbacksV1) {
    this.callbacks = callbacks;
    this.geometryRoot.name = 'graph-geometry';
    this.gpuSurfaceRoot.name = 'graph-gpu-surfaces';
    this.scene.add(this.surroundings.root, this.geometryRoot, this.gpuSurfaceRoot);
  }

  mount(target: HTMLElement) {
    this.disposeRenderer();
    const stage = takeGraphThreeStage(target.ownerDocument);
    const { canvas, renderer } = stage;
    if (this.colors) renderer.setClearColor(this.colors.ground, 1);
    // A GPU surface whose program fails on this device returns to its CPU mesh.
    renderer.debug.onShaderError = (gl, program, vertexShader, fragmentShader) => {
      const marker = /\/\/ graph-surface:(\S+)/u.exec(gl.getShaderSource(vertexShader) ?? '')?.[1];
      const log = [gl.getShaderInfoLog(vertexShader), gl.getShaderInfoLog(fragmentShader), gl.getProgramInfoLog(program)]
        .map((entry) => entry?.trim()).find(Boolean)?.slice(0, 300) ?? 'shader-compile-failed';
      const itemId = marker ? this.gpuSurfaceMarkers.get(marker) : undefined;
      if (itemId) this.fieldFailures.set(itemId, log);
      else console.error('THREE.WebGLProgram: shader error', log);
    };
    const onLost = (event: Event) => { event.preventDefault(); this.callbacks.onContextLost(); };
    const onRestored = () => { this.handleContextRestored(); this.callbacks.onContextRestored(); };
    canvas.addEventListener('webglcontextlost', onLost);
    canvas.addEventListener('webglcontextrestored', onRestored);
    this.contextLostListener = onLost;
    this.contextRestoredListener = onRestored;
    canvas.dataset.graphContextListeners = 'active';
    target.replaceChildren(canvas);
    this.stage = stage;
    this.canvas = canvas;
    this.renderer = renderer;
    this.resize(this.size.width, this.size.height, window.devicePixelRatio || 1);
    this.render();
  }

  resize(cssWidth: number, cssHeight: number, devicePixelRatio: number) {
    this.size = { width: Math.max(1, cssWidth), height: Math.max(1, cssHeight) };
    const { canvas, renderer, size: { width, height } } = this; const ratio = Math.min(2, Math.max(1, devicePixelRatio));
    // A canvas that is given a size, even its own, gets new memory for its picture.
    if (canvas && renderer && (canvas.width !== Math.floor(width * ratio) || canvas.height !== Math.floor(height * ratio) || renderer.getPixelRatio() !== ratio)) {
      renderer.setDrawingBufferSize(width, height, ratio);
    }
    if (this.gpuSurfaces.size + this.comingSurfaces.size > 0) this.syncGpuSurfaces();
    this.scene.traverse((object) => {
      const material = (object as Line2).material;
      if (material instanceof LineMaterial) material.resolution.set(this.size.width, this.size.height);
    });
    if (this.cameraFrame) this.applyCamera(this.cameraFrame);
    this.render();
  }

  setView(frame: GraphRendererViewFrameV1) {
    this.viewFrame = frame;
    this.applySpace();
    this.render();
  }

  setScene(frame: GraphRendererSceneFrame | null) {
    this.sceneFrame = frame;
    // Old objects are disposed only after the new scene has rendered: Three
    // deletes a shader program when its last material goes, so disposing
    // first would relink every program on every scene update.
    const retired = this.geometryRoot.children.slice();
    retired.forEach((object) => object.removeFromParent());
    this.itemObjects.clear();
    if (!frame) { this.render(); retired.forEach(disposeObject); return; }
    const planarScene = frame.version === 1 ? frame.scene : frame.scene.planarScene;
    const surfaceMeshes = frame.version === 1 ? [] : frame.scene.surfaceMeshes;
    for (const surface of surfaceMeshes) {
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute('position', new THREE.BufferAttribute(new Float32Array(surface.positions), 3));
      geometry.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(surface.normals), 3));
      const colors = new Float32Array(surface.positions.length);
      let minimum = Infinity; let maximum = -Infinity;
      for (let index = 2; index < surface.positions.length; index += 3) {
        minimum = Math.min(minimum, surface.positions[index]!); maximum = Math.max(maximum, surface.positions[index]!);
      }
      const span = Math.max(Number.EPSILON, maximum - minimum);
      const color = new THREE.Color();
      for (let vertex = 0; vertex < surface.positions.length / 3; vertex += 1) {
        const ratio = (surface.positions[vertex * 3 + 2]! - minimum) / span;
        color.setHSL(0.62 - ratio * 0.52, 0.76, 0.5);
        colors.set([color.r, color.g, color.b], vertex * 3);
      }
      geometry.setAttribute('color', new THREE.BufferAttribute(colors, 3));
      geometry.setIndex(new THREE.BufferAttribute(new Uint32Array(surface.triangleIndices), 1));
      const mesh = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({
        vertexColors: true, roughness: 0.72, metalness: 0.04, side: THREE.DoubleSide,
        wireframe: this.cameraFrame?.wireframe ?? false,
      }));
      this.registerItem(surface.itemId, mesh);
      // All height lines of a surface are one object: a phone then has one more thing to draw, not dozens.
      const pieces: number[] = []; const starts = [...surface.contourOffsets, surface.contourCoordinates.length / 3];
      for (let line = 0; line + 1 < starts.length; line += 1) {
        for (let at = starts[line]!; at + 1 < starts[line + 1]!; at += 1) pieces.push(...surface.contourCoordinates.subarray(at * 3, at * 3 + 6));
      }
      if (pieces.length > 0) {
        const contourGeometry = new LineSegmentsGeometry(); contourGeometry.setPositions(pieces);
        const contourMaterial = new LineMaterial({ color: 0xffffff, linewidth: 1, transparent: true, opacity: 0.62 });
        contourMaterial.resolution.set(this.size.width, this.size.height);
        const contours = new LineSegments2(contourGeometry, contourMaterial); contours.computeLineDistances();
        contours.userData.contour = true;
        this.registerItem(surface.itemId, contours);
      }
    }
    for (const region of planarScene.regions) {
      const geometry = new THREE.BufferGeometry();
      const positions = new Float32Array(region.vertices.length / 2 * 3);
      for (let index = 0; index < region.vertices.length / 2; index += 1) {
        positions[index * 3] = region.vertices[index * 2]!;
        positions[index * 3 + 1] = region.vertices[index * 2 + 1]!;
      }
      geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3));
      geometry.setIndex(new THREE.BufferAttribute(new Uint32Array(region.triangleIndices), 1));
      const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({
        color: 0xffffff, transparent: true, opacity: 0.2, side: THREE.DoubleSide, depthWrite: false,
      }));
      this.registerItem(region.itemId, mesh);
    }
    for (const path of planarScene.paths) {
      const starts = [...path.segmentOffsets];
      starts.push(path.coordinates.length / 2);
      for (let segment = 0; segment < starts.length - 1; segment += 1) {
        const positions: number[] = [];
        for (let vertex = starts[segment]!; vertex < starts[segment + 1]!; vertex += 1) {
          positions.push(path.coordinates[vertex * 2]!, path.coordinates[vertex * 2 + 1]!, 0);
        }
        if (positions.length < 6) continue;
        const geometry = new LineGeometry(); geometry.setPositions(positions);
        const material = new LineMaterial({ color: 0xffffff, linewidth: 2.25, worldUnits: false });
        material.resolution.set(this.size.width, this.size.height);
        if (path.strokeRole === 'strict-boundary' || path.strokeRole === 'complex-imaginary') material.dashed = true;
        const line = new Line2(geometry, material); line.renderOrder = 3;
        line.computeLineDistances();
        // The edge a space may ask for: the same line, wider, drawn before every curve so that it never crosses one.
        const edge = new Line2(geometry, material.clone()); edge.renderOrder = 2; edge.userData.edge = true; edge.material.depthWrite = false;
        for (const object of [edge, line]) { object.userData.branchKey = graphSceneBranchKey(path.itemId, path.pathId); this.registerItem(path.itemId, object); }
      }
    }
    for (const batch of planarScene.pointBatches) {
      const positions = new Float32Array(batch.coordinates.length / 2 * 3);
      for (let index = 0; index < batch.coordinates.length / 2; index += 1) {
        positions[index * 3] = batch.coordinates[index * 2]!;
        positions[index * 3 + 1] = batch.coordinates[index * 2 + 1]!;
      }
      const geometry = new THREE.BufferGeometry(); geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3));
      const material = new THREE.PointsMaterial({ color: 0xffffff, size: POINT_PIXELS, sizeAttenuation: false }); this.pointEdges.set(material, withPointEdge(material));
      const points = new THREE.Points(geometry, material); points.renderOrder = 3;
      points.userData.branchKey = graphSceneBranchKey(batch.itemId, batch.pointBatchId);
      this.registerItem(batch.itemId, points);
    }
    this.surfaceRanges.clear();
    for (const surface of surfaceMeshes) {
      let minimum = Infinity; let maximum = -Infinity;
      for (let index = 2; index < surface.positions.length; index += 3) {
        minimum = Math.min(minimum, surface.positions[index]!); maximum = Math.max(maximum, surface.positions[index]!);
      }
      if (Number.isFinite(minimum) && Number.isFinite(maximum)) this.surfaceRanges.set(surface.itemId, { minimum, maximum });
    }
    // The new drawing is there before the graphics card's own surface: it takes the place of the old formula's.
    for (const itemId of this.comingSurfaces.keys()) if (this.surfaceRanges.has(itemId)) this.dropSurface(this.gpuSurfaces, itemId);
    this.syncGpuSurfaces();
    this.applyPresentation();
    this.applyVerticalExaggeration();
    this.applySpace();
    this.renderFields();
    retired.forEach(disposeObject);
  }

  setFieldFrame(frame: GraphRendererFieldFrameV1 | null) {
    const validation = frame ? validateGraphRendererFieldFrame(frame) : null;
    if (frame && validation && !validation.ok) {
      frame.items.forEach((item) => this.fieldFailures.set(item.itemId, `invalid field frame (${validation.reason})`));
      this.fieldFrame = null;
    } else this.fieldFrame = frame;
    this.syncGpuSurfaces();
    this.applyPresentation();
    this.applyVerticalExaggeration();
    this.renderFields();
  }

  getFieldStatus(): GraphRendererFieldStatusV1 {
    return {
      drawnItemIds: [...this.gpuSurfaces.values()].filter((surface) => surface.mesh.visible).map((surface) => surface.itemId),
      failures: Object.fromEntries(this.fieldFailures),
    };
  }

  setPresentation(frame: GraphRendererPresentationFrame) {
    this.presentation = new Map(frame.items.map((entry) => [entry.itemId, entry.presentation]));
    this.branchPresentation = new Map(frame.items.flatMap((entry) => ('branches' in entry && entry.branches
      ? Object.entries(entry.branches).map(([key, style]) => [`${entry.itemId}\u0000${key}`, style] as const) : [])));
    this.colors = (frame.version === 2 ? frame.spaceColors : undefined) ?? null;
    this.colorVisionMode = frame.version === 2 ? frame.colorVisionMode : 'standard';
    if (this.colors) this.renderer?.setClearColor(this.colors.ground, 1);
    this.surroundings.setSpace((frame.version === 2 ? frame.space : undefined) ?? 'dark', this.colors);
    this.applyPresentation();
    this.applySpace();
    this.render();
  }

  setCamera(frame: GraphRendererCameraFrameV1) {
    const before = this.cameraFrame;
    this.cameraFrame = frame;
    this.applyCamera(frame);
    // A turning view sends a new camera on every display frame; only a changed selection or wireframe restyles the items.
    if (before?.selectedItemId !== frame.selectedItemId || before?.wireframe !== frame.wireframe) this.applyPresentation();
    this.applyVerticalExaggeration();
    if (before?.verticalExaggeration !== frame.verticalExaggeration) this.applySpace();
    this.render();
  }

  getSurfaceGrid(itemId: string): GraphDrawnSurfaceGridV1 | null {
    const surface = this.gpuSurfaces.get(itemId);
    return surface?.mesh.visible ? { domain: surface.domain, resolution: surface.resolution } : null;
  }

  /** What is drawn under a screen point: an item, the place in the graph's own numbers, and how far away it is drawn. */
  hitTest(clientX: number, clientY: number): GraphHitResult | null {
    if (!this.canvas || !this.camera || !this.cameraFrame || !this.sceneFrame) return null;
    const bounds = this.canvas.getBoundingClientRect();
    if (!(bounds.width > 0 && bounds.height > 0)) return null;
    // Thin lines and points are taken from a few pixels away. A point's reach is measured in graph units, at what is looked at.
    const { camera: state } = this.cameraFrame;
    const away = asVector3(state.position).distanceTo(asVector3(state.target));
    const perPixel = (state.projection === 'orthographic' ? state.orthographicScale
      : 2 * Math.tan(state.perspectiveFovDegrees * Math.PI / 360) * away) / bounds.height;
    this.raycaster.params.Points = { threshold: PICK_REACH_PIXELS * perPixel };
    this.raycaster.params.Line2 = { threshold: 2 * PICK_REACH_PIXELS };
    this.raycaster.setFromCamera(new THREE.Vector2(
      (clientX - bounds.left) / bounds.width * 2 - 1,
      -((clientY - bounds.top) / bounds.height) * 2 + 1,
    ), this.camera);
    // Without perspective things are drawn in front of the camera's own plane too, so the line starts far behind it.
    if (state.projection === 'orthographic') this.raycaster.ray.origin.addScaledVector(this.raycaster.ray.direction, -GRAPH_FLAT_SIGHT_START * away);
    // Contour lines lie on their surface, which is hit itself, and an edge under its curve. A surface the GPU draws is not hit here: its hidden mesh
    // is coarser than the picture, so it is read on the drawn grid (`getSurfaceGrid`).
    const targets = [...this.itemObjects.values()].flat().filter((object) => object.visible && !object.userData.contour && !object.userData.edge);
    const hit = this.raycaster.intersectObjects(targets, true)[0];
    const itemId = hit?.object.userData.graphItemId as string | undefined;
    if (!hit || !itemId) return null;
    const mesh = hit.object as THREE.Mesh;
    const corners = hit.face && mesh.geometry.getAttribute('position');
    const along = (axis: 'getX' | 'getY') => [hit.face!.a, hit.face!.b, hit.face!.c].map((index) => corners![axis](index));
    return {
      itemId, sceneRevision: this.sceneFrame.version !== 1
        ? this.sceneFrame.scene.planarScene.sceneRevision : this.sceneFrame.scene.sceneRevision,
      world: { x: hit.point.x, y: hit.point.y, z: hit.point.z / this.geometryRoot.scale.z }, distancePixels: 0, depth: hit.distance,
      ...(corners ? { cell: { xMin: Math.min(...along('getX')), xMax: Math.max(...along('getX')),
        yMin: Math.min(...along('getY')), yMax: Math.max(...along('getY')) } } : {}),
    };
  }

  handleContextRestored() {
    this.renderer?.resetState();
    this.resize(this.size.width, this.size.height, window.devicePixelRatio || 1);
    this.render();
    if (this.comingSurfaces.size > 0) this.comingFrame ||= requestAnimationFrame(this.lookForReady);
  }

  clear() { this.setScene(null); }

  dispose() {
    if (this.surfaceFrameProbe) cancelAnimationFrame(this.surfaceFrameProbe);
    this.surfaceFrameProbe = 0;
    if (this.comingFrame) cancelAnimationFrame(this.comingFrame);
    this.comingFrame = 0;
    for (const surfaces of [this.gpuSurfaces, this.comingSurfaces]) for (const itemId of [...surfaces.keys()]) this.dropSurface(surfaces, itemId);
    this.geometryRoot.children.slice().forEach(disposeObject);
    this.surroundings.dispose();
    this.disposeRenderer();
    this.camera = null;
    this.sceneFrame = null;
    this.itemObjects.clear();
  }

  /**
   * Reconciles GPU surfaces with the field frame. A surface draws once its
   * CPU mesh has supplied the height range; its CPU mesh and contour lines
   * are then hidden but stay in place, ready if the GPU program fails.
   */
  private syncGpuSurfaces() {
    const items = new Map((this.fieldFrame?.items ?? [])
      .filter((item) => item.route === 'real-surface' && item.program.kind === 'real' && item.surface)
      .map((item) => [item.itemId, item]));
    const wanted = (itemId: string) => {
      const item = items.get(itemId);
      return item?.program.kind === 'real' && item.surface && !this.fieldFailures.has(itemId) ? graphGpuSurfaceKey(item.program) : null;
    };
    for (const [itemId, surface] of this.comingSurfaces) if (surface.key !== wanted(itemId)) this.dropSurface(this.comingSurfaces, itemId);
    for (const itemId of this.gpuSurfaces.keys()) if (wanted(itemId) === null) this.dropSurface(this.gpuSurfaces, itemId);
    for (const [itemId, item] of items) {
      if (item.program.kind !== 'real' || !item.surface || this.fieldFailures.has(itemId)) continue;
      const resolution = surfaceResolution(item.surface.resolution, this.surfaceDetailLevel, this.size); const { domain } = item.surface;
      const drawn = this.gpuSurfaces.get(itemId); const known = drawn?.key === graphGpuSurfaceKey(item.program);
      // The formula drawn now is the wanted one again: nothing is awaited.
      if (known) this.dropSurface(this.comingSurfaces, itemId);
      const surface = known ? drawn : this.comingSurfaces.get(itemId) ?? this.beginSurface(itemId, item.program, resolution);
      surface.setResolution(resolution);
      const parameters = this.fieldFrame?.parameters ?? {}; const range = this.surfaceRanges.get(itemId) ?? null;
      surface.update({ domain, range, parameters: item.program.parameterNames.map((name) => parameters[name] ?? 0) });
      surface.mesh.visible = range !== null && this.gpuSurfaces.get(itemId) === surface;
    }
    if (this.canvas) this.canvas.dataset.gpuSurfaceResolution = [...this.gpuSurfaces.values()].map((surface) => surface.resolution).join(',');
    for (const [itemId, objects] of this.itemObjects) {
      const gpuDrawn = this.gpuSurfaces.get(itemId)?.mesh.visible === true;
      for (const object of objects) object.visible = !gpuDrawn;
    }
  }

  private dropSurface(from: Map<string, GraphGpuSurface>, itemId: string) {
    const surface = from.get(itemId); if (!surface) return;
    surface.dispose(); from.delete(itemId); this.gpuSurfaceMarkers.delete(surface.marker);
  }

  /** A surface of a new formula. Its program is made beside the page's own work, so typing never waits for it. */
  private beginSurface(itemId: string, program: GraphGpuRealProgramV1, resolution: number) {
    this.gpuSurfaceSequence += 1; const marker = `s${this.gpuSurfaceSequence}`; this.gpuSurfaceMarkers.set(marker, itemId);
    const surface = createGraphGpuSurface({ itemId, marker, program, resolution });
    this.gpuSurfaceRoot.add(surface.mesh);
    this.renderer?.compile(surface.mesh, this.camera ?? new THREE.PerspectiveCamera(), this.scene);
    if (this.isReady(surface)) { this.dropSurface(this.gpuSurfaces, itemId); this.gpuSurfaces.set(itemId, surface); return surface; }
    this.comingSurfaces.set(itemId, surface); this.comingFrame ||= requestAnimationFrame(this.lookForReady);
    return surface;
  }

  /** Whether a surface can be drawn without waiting; without the browser's word on it, it always can. */
  private isReady({ mesh }: GraphGpuSurface) {
    const made = this.renderer?.properties.get(mesh.material) as { currentProgram?: { isReady(): boolean } } | undefined;
    return made?.currentProgram?.isReady() ?? true;
  }

  private readonly lookForReady = () => {
    this.comingFrame = 0; if (this.renderer?.getContext().isContextLost()) return;
    const ready = [...this.comingSurfaces].filter(([, surface]) => this.isReady(surface));
    for (const [itemId, surface] of ready) { this.comingSurfaces.delete(itemId); this.dropSurface(this.gpuSurfaces, itemId); this.gpuSurfaces.set(itemId, surface); }
    if (this.comingSurfaces.size > 0) this.comingFrame = requestAnimationFrame(this.lookForReady);
    if (ready.length === 0) return;
    this.syncGpuSurfaces(); this.applyPresentation(); this.applyVerticalExaggeration(); this.renderFields(); this.callbacks.onFieldsReady?.();
  };

  /** Renders, then returns any surface whose program just failed to its CPU mesh. */
  private renderFields() {
    const failuresBefore = this.fieldFailures.size;
    this.render();
    if (this.fieldFailures.size === failuresBefore) return;
    this.syncGpuSurfaces();
    this.render();
  }

  private registerItem(itemId: string, object: THREE.Object3D) {
    object.userData.graphItemId = itemId;
    object.traverse((child) => { child.userData.graphItemId = itemId; });
    this.geometryRoot.add(object);
    this.itemObjects.set(itemId, [...(this.itemObjects.get(itemId) ?? []), object]);
  }

  private applyCamera(frame: GraphRendererCameraFrameV1) {
    const aspect = this.size.width / this.size.height;
    const state = frame.camera;
    // The depth range follows the distance, so a graph a millionth wide or a million wide is not cut away.
    const away = asVector3(state.position).distanceTo(asVector3(state.target));
    const camera = state.projection === 'perspective'
      ? new THREE.PerspectiveCamera(state.perspectiveFovDegrees, aspect, away / 500, away * 1000)
      : new THREE.OrthographicCamera(
          -state.orthographicScale * aspect / 2, state.orthographicScale * aspect / 2,
          state.orthographicScale / 2, -state.orthographicScale / 2, -GRAPH_FLAT_SIGHT_START * away, GRAPH_FLAT_SIGHT_START * away,
        );
    camera.position.copy(asVector3(state.position));
    camera.up.copy(asVector3(state.up));
    camera.lookAt(asVector3(state.target));
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld();
    this.camera = camera;
    this.surroundings.look(state, camera, aspect, this.size.height, this.renderer?.getPixelRatio() ?? 1);
  }

  private applyVerticalExaggeration() {
    this.geometryRoot.scale.z = this.cameraFrame?.verticalExaggeration ?? 1;
    this.gpuSurfaceRoot.scale.z = this.geometryRoot.scale.z;
  }

  private applyPresentation() {
    for (const [itemId, surface] of [...this.gpuSurfaces, ...this.comingSurfaces]) {
      const style = normalizeGraphItemPresentation(this.presentation.get(itemId) ?? defaultGraphItemPresentation(0));
      const selected = this.cameraFrame?.selectedItemId === itemId;
      const color = new THREE.Color(resolveGraphPresentationColor(style, this.colorVisionMode));
      surface.mesh.material.wireframe = this.cameraFrame?.wireframe ?? false;
      surface.mesh.material.emissive.set(selected ? color : 0x000000);
      surface.mesh.material.emissiveIntensity = selected ? 0.16 : 0;
      // Same stroke as the CPU contour lines (LineMaterial widths are CSS pixels).
      surface.setContourStyle({ color, opacity: style.strokeOpacity,
        widthPixels: ((style.strokeWidth === 'thin' ? 1.5 : style.strokeWidth === 'strong' ? 3 : 2.25) + (selected ? 1.25 : 0))
          * (this.renderer?.getPixelRatio() ?? 1) });
    }
    for (const [itemId, objects] of this.itemObjects) {
      const itemStyle = normalizeGraphItemPresentation(
        this.presentation.get(itemId) ?? defaultGraphItemPresentation(0),
      );
      const selected = this.cameraFrame?.selectedItemId === itemId;
      for (const object of objects) {
        // A piecewise branch takes its own style.
        const branch = typeof object.userData.branchKey === 'string' ? this.branchPresentation.get(`${itemId}\u0000${object.userData.branchKey}`) : undefined;
        const style = branch ? normalizeGraphItemPresentation(branch) : itemStyle;
        const color = new THREE.Color(resolveGraphPresentationColor(style, this.colorVisionMode));
        const material = (object as THREE.Mesh).material;
        if (material instanceof LineMaterial) {
          const edge = object.userData.edge ? this.colors?.edge ?? null : null; material.visible = !object.userData.edge || edge !== null;
          material.color.set(edge ?? color);
          material.linewidth = (style.strokeWidth === 'thin' ? 1.5 : style.strokeWidth === 'strong' ? 3 : 2.25)
            + (selected ? 1.25 : 0) + (edge ? 2 * EDGE_PIXELS : 0);
          material.opacity = style.strokeOpacity;
          material.transparent = style.strokeOpacity < 1;
          material.dashed = style.stroke !== 'solid';
          material.dashSize = style.stroke === 'dotted' ? 0.05 : 0.22;
          material.gapSize = style.stroke === 'dotted' ? 0.12 : 0.18;
          material.needsUpdate = true;
        } else if (material instanceof THREE.PointsMaterial) {
          const edge = this.colors?.edge ?? null; const rim = this.pointEdges.get(material)!; material.size = POINT_PIXELS + (edge ? 2 * EDGE_PIXELS : 0);
          rim.share.value = POINT_PIXELS / material.size; if (edge) rim.color.value.set(edge);
          material.color.copy(color); material.opacity = style.strokeOpacity;
          material.transparent = style.strokeOpacity < 1; material.visible = style.markers === 'semantic';
        } else if (material instanceof THREE.MeshBasicMaterial) {
          material.color.copy(color); material.opacity = style.regionOpacity;
          material.wireframe = this.cameraFrame?.wireframe ?? false;
        } else if (material instanceof THREE.MeshStandardMaterial) {
          material.wireframe = this.cameraFrame?.wireframe ?? false;
          material.emissive.set(selected ? color : 0x000000);
          material.emissiveIntensity = selected ? 0.16 : 0;
          material.needsUpdate = true;
        }
      }
    }
  }

  /** The ground's lines and the z axis, which reaches past everything that is drawn. */
  private applySpace() {
    const viewport = this.viewFrame?.viewport; const { kind, lines } = this.viewFrame?.grid ?? {};
    this.surroundings.setLines(viewport && kind !== 'none' ? lines ?? { minor: true, major: true } : null);
    if (!viewport) return;
    const side = Math.max(viewport.xMax - viewport.xMin, viewport.yMax - viewport.yMin) * AXIS_SHARE; const stretch = this.geometryRoot.scale.z;
    const ranges = [...this.surfaceRanges.values()];
    this.surroundings.setReach(Math.min(-side, ...ranges.map(({ minimum }) => minimum * stretch)), Math.max(side, ...ranges.map(({ maximum }) => maximum * stretch)));
    if (this.cameraFrame) this.applyCamera(this.cameraFrame);
  }

  private render() {
    if (!this.renderer || !this.camera) return;
    this.renderer.render(this.scene, this.camera);
    this.probeSurfaceFrame();
  }

  /**
   * The browser holds animation frames back while the GPU is still busy, so
   * the interval between the first and second frames after a render measures
   * GPU surface cost without timer queries. (Render-to-next-frame alone would
   * read as on time whenever a render lands late in a frame.) Late frames
   * lower the grid; a long run of on-time frames raises it again.
   */
  private probeSurfaceFrame() {
    if (this.surfaceFrameProbe || typeof requestAnimationFrame !== 'function') return;
    if (![...this.gpuSurfaces.values()].some((surface) => surface.mesh.visible)) return;
    this.surfaceFrameProbe = requestAnimationFrame(() => {
      const presented = performance.now();
      this.surfaceFrameProbe = requestAnimationFrame(() => this.recordSurfaceFrame(performance.now() - presented));
    });
  }

  private recordSurfaceFrame(interval: number) {
    this.surfaceFrameProbe = 0;
    if (interval > SLOW_FRAME_MS) { this.slowSurfaceFrames += 1; this.fastSurfaceFrames = 0; }
    else if (interval < FAST_FRAME_MS) { this.fastSurfaceFrames += 1; this.slowSurfaceFrames = 0; }
    let level = this.surfaceDetailLevel;
    if (this.slowSurfaceFrames >= 2 && level < SURFACE_DETAIL.length - 1) level += 1;
    else if (this.fastSurfaceFrames >= 90 && level > 0) level -= 1;
    if (level === this.surfaceDetailLevel) return;
    this.surfaceDetailLevel = level;
    this.slowSurfaceFrames = 0; this.fastSurfaceFrames = 0;
    this.syncGpuSurfaces();
    this.render();
  }

  private disposeRenderer() {
    if (this.canvas) {
      if (this.contextLostListener) this.canvas.removeEventListener('webglcontextlost', this.contextLostListener);
      if (this.contextRestoredListener) this.canvas.removeEventListener('webglcontextrestored', this.contextRestoredListener);
      this.canvas.dataset.graphContextListeners = 'disposed';
    }
    this.contextLostListener = null;
    this.contextRestoredListener = null;
    if (this.stage) { this.stage.renderer.debug.onShaderError = null; returnGraphThreeStage(this.stage); }
    this.stage = null;
    this.renderer = null;
    this.canvas = null;
  }
}
