// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { AxisNumberFade, placeAxisNumber } from '../../axes';
import { NUMBER_WIDTH } from '../../axes/axis-numbers';
import type {
  GraphHitResult,
  GraphAppearanceThemeV1,
  GraphItemPresentation,
  GraphRendererCapabilities,
  GraphRendererPresentationFrame,
  GraphRendererSceneFrame,
  GraphSurfaceMeshRuntimeV1,
  GraphRendererViewFrameV1,
  GraphScenePathRuntimeV2,
  GraphScenePointBatchRuntimeV2,
  GraphSceneRegionRuntimeV2,
  GraphViewportV1,
  InteractiveGraphRenderer,
} from '../../contracts';
import {
  defaultGraphItemPresentation,
  graphSceneBranchKey,
  normalizeGraphItemPresentation,
  resolveGraphPresentationColor,
} from '../../presentation';

const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';
type Size = { width: number; height: number };
export type GraphRendererScreenPoint = { x: number; y: number };

function svgElement<K extends keyof SVGElementTagNameMap>(name: K) {
  return document.createElementNS(SVG_NAMESPACE, name);
}

function setBranch(node: SVGElement, branchKey: string | undefined) {
  if (branchKey) node.dataset.branchId = branchKey;
  else delete node.dataset.branchId;
}

function setAttribute(node: Element, name: string, value: string) {
  if (node.getAttribute(name) !== value) node.setAttribute(name, value);
}

function project(x: number, y: number, viewport: GraphViewportV1, size: Size) {
  return {
    x: (x - viewport.xMin) / (viewport.xMax - viewport.xMin) * size.width,
    y: (viewport.yMax - y) / (viewport.yMax - viewport.yMin) * size.height,
  };
}

function pathData(path: GraphScenePathRuntimeV2, viewport: GraphViewportV1, size: Size) {
  const starts = new Set(path.segmentOffsets);
  const parts: string[] = [];
  for (let vertex = 0; vertex * 2 + 1 < path.coordinates.length; vertex += 1) {
    const point = project(path.coordinates[vertex * 2]!, path.coordinates[vertex * 2 + 1]!, viewport, size);
    parts.push(`${starts.has(vertex) ? 'M' : 'L'}${point.x.toFixed(2)} ${point.y.toFixed(2)}`);
  }
  return parts.join('');
}

function regionData(region: GraphSceneRegionRuntimeV2, viewport: GraphViewportV1, size: Size) {
  const parts: string[] = [];
  // Neighbouring triangles share corners, so each corner is written once.
  const corners: string[] = [];
  const corner = (index: number) => {
    const vertex = region.triangleIndices[index]!;
    const written = corners[vertex]; if (written !== undefined) return written;
    const point = project(region.vertices[vertex * 2]!, region.vertices[vertex * 2 + 1]!, viewport, size);
    return (corners[vertex] = `${point.x.toFixed(2)} ${point.y.toFixed(2)}`);
  };
  for (let index = 0; index + 2 < region.triangleIndices.length; index += 3) {
    parts.push(`M${corner(index)}L${corner(index + 1)}L${corner(index + 2)}Z`);
  }
  return parts.join('');
}

function surfaceBands(mesh: GraphSurfaceMeshRuntimeV1, viewport: GraphViewportV1, size: Size) {
  let minimum = Infinity; let maximum = -Infinity;
  for (let index = 2; index < mesh.positions.length; index += 3) {
    minimum = Math.min(minimum, mesh.positions[index]!); maximum = Math.max(maximum, mesh.positions[index]!);
  }
  const span = Math.max(Number.EPSILON, maximum - minimum);
  const bands = Array.from({ length: 12 }, () => [] as string[]);
  for (let index = 0; index + 2 < mesh.triangleIndices.length; index += 3) {
    const vertices = [0, 1, 2].map((offset) => mesh.triangleIndices[index + offset]!);
    const average = vertices.reduce((sum, vertex) => sum + mesh.positions[vertex * 3 + 2]!, 0) / 3;
    const band = Math.max(0, Math.min(11, Math.floor((average - minimum) / span * 12)));
    const points = vertices.map((vertex) => project(
      mesh.positions[vertex * 3]!, mesh.positions[vertex * 3 + 1]!, viewport, size,
    ));
    bands[band]!.push(`M${points[0]!.x.toFixed(2)} ${points[0]!.y.toFixed(2)}L${points[1]!.x.toFixed(2)} ${points[1]!.y.toFixed(2)}L${points[2]!.x.toFixed(2)} ${points[2]!.y.toFixed(2)}Z`);
  }
  return bands;
}

function surfaceContourData(mesh: GraphSurfaceMeshRuntimeV1, viewport: GraphViewportV1, size: Size) {
  const starts = new Set(mesh.contourOffsets);
  const parts: string[] = [];
  for (let vertex = 0; vertex * 3 + 2 < mesh.contourCoordinates.length; vertex += 1) {
    const point = project(mesh.contourCoordinates[vertex * 3]!, mesh.contourCoordinates[vertex * 3 + 1]!, viewport, size);
    parts.push(`${starts.has(vertex) ? 'M' : 'L'}${point.x.toFixed(2)} ${point.y.toFixed(2)}`);
  }
  return parts.join('');
}

function syncKeyed<T extends SVGElement>(
  host: SVGGElement,
  values: readonly { id: string; update: (node: T) => void }[],
  tagName: keyof SVGElementTagNameMap,
) {
  const existing = new Map([...host.children].map((node) => [
    (node as SVGElement).dataset.graphKey ?? '', node as T,
  ]));
  const keep = new Set<string>();
  values.forEach(({ id, update }) => {
    let node = existing.get(id);
    if (!node) {
      node = svgElement(tagName) as T;
      node.dataset.graphKey = id;
      host.append(node);
    }
    update(node);
    keep.add(id);
  });
  existing.forEach((node, id) => { if (!keep.has(id)) node.remove(); });
}

/** Writes an axis number: the digits it shares with the one before fainter, and the digits of a power raised. Browsers do
 *  not agree how wide the thin space between groups of digits is, so it is drawn as a distance. */
function writeAxisNumber(node: SVGTextElement, text: string, faint: number) {
  const written = `${text}|${faint}`; if (node.dataset.written === written) return;
  node.dataset.written = written; node.replaceChildren(); let raised = false; let gap = false;
  for (const [part, isFaint] of [[text.slice(0, faint), true], [text.slice(faint), false]] as const) {
    for (const run of part.split(/(\u202f|[⁻⁰¹²³⁴⁵⁶⁷⁸⁹]+)/u)) {
      if (!run) continue; if (run === '\u202f') { gap = true; continue; }
      const span = svgElement('tspan'); const up = /^[⁻⁰¹²³⁴⁵⁶⁷⁸⁹]/u.test(run);
      span.textContent = up ? run.normalize('NFKC') : run;
      if (up) span.classList.add('graph-axis-number-raised'); if (isFaint) span.classList.add('graph-axis-number-faint');
      if (up !== raised) span.setAttribute('dy', up ? '-4' : '4');
      if (gap) span.setAttribute('dx', String(NUMBER_WIDTH / 2));
      raised = up; gap = false; node.append(span);
    }
  }
}

export class GraphSvgReferenceRenderer implements InteractiveGraphRenderer {
  readonly capabilities: GraphRendererCapabilities = {
    rendererId: 'svg', interactive: true, hitTesting: false, regionFill: true,
    polarGrid: true, contextRecovery: false, maximumVertices: 250_000,
  };

  private size: Size = { width: 1, height: 1 };
  private svg: SVGSVGElement | null = null;
  private geometrySvg: SVGSVGElement | null = null;
  private gpuSlot: HTMLDivElement | null = null;
  private suppressedItems: ReadonlySet<string> = new Set();
  /** Shapes not written yet. A hidden one costs nothing: a region that the GPU draws is written only if it is shown. */
  private unwritten = new WeakMap<SVGElement, () => string>();
  private gesturePaths: SVGGElement | null = null;
  private gestureRegions: SVGGElement | null = null;
  private gesturePoints: SVGGElement | null = null;
  private gestureFrame: { sourceViewport: GraphViewportV1; projectionSize: Size; itemIds: Set<string>; replacesPoints: boolean } | null = null;
  private gridLines: SVGGElement | null = null;
  private numbersSvg: SVGSVGElement | null = null;
  private numbers: SVGGElement | null = null;
  private readonly fade = new AxisNumberFade();
  private fadeFrame: number | null = null;
  /** Whether the view was drawn since the last display frame. */
  private viewMoved = false;
  private geometry: SVGGElement | null = null;
  private regions: SVGGElement | null = null;
  private paths: SVGGElement | null = null;
  private points: SVGGElement | null = null;
  private view: GraphRendererViewFrameV1 | null = null;
  private scene: GraphRendererSceneFrame | null = null;
  private surfaces: SVGGElement | null = null;
  private presentation = new Map<string, GraphItemPresentation>();
  private branchPresentation = new Map<string, GraphItemPresentation>();
  private theme: GraphAppearanceThemeV1 = 'technical';
  private colorVisionMode: 'standard' | 'color-vision-friendly' = 'standard';
  private sceneProjectionSize: Size = { width: 1, height: 1 };

  mount(target: HTMLElement) {
    this.dispose();
    // Grid SVG, GPU field slot, geometry SVG, numbers SVG: GPU-drawn fields sit above the
    // grid and below CPU curves, points, and markers. The numbers of the axes stand above the curves.
    const svg = svgElement('svg');
    svg.classList.add('graph-svg-canvas', 'graph-svg-grid-canvas');
    svg.setAttribute('aria-hidden', 'true');
    const geometrySvg = svgElement('svg');
    geometrySvg.classList.add('graph-svg-canvas', 'graph-svg-geometry-canvas');
    geometrySvg.setAttribute('aria-hidden', 'true');
    const gpuSlot = document.createElement('div');
    gpuSlot.className = 'graph-svg-gpu-slot';
    const grid = svgElement('g'); grid.classList.add('graph-svg-grid'); grid.dataset.testid = 'graph-scene-grid';
    const gridLines = svgElement('g'); grid.append(gridLines);
    const numbersSvg = svgElement('svg');
    numbersSvg.classList.add('graph-svg-canvas', 'graph-svg-numbers-canvas');
    numbersSvg.setAttribute('aria-hidden', 'true');
    const numbers = svgElement('g'); numbers.classList.add('graph-svg-ticks'); numbers.dataset.testid = 'graph-scene-grid-labels';
    numbersSvg.append(numbers);
    const geometry = svgElement('g'); geometry.classList.add('graph-svg-sampled-geometry');
    const surfaces = svgElement('g'); surfaces.classList.add('graph-svg-surfaces'); surfaces.dataset.testid = 'graph-scene-surfaces';
    const regions = svgElement('g'); regions.classList.add('graph-svg-regions'); regions.dataset.testid = 'graph-scene-regions';
    const paths = svgElement('g'); paths.classList.add('graph-svg-paths'); paths.dataset.testid = 'graph-scene-paths';
    const points = svgElement('g'); points.classList.add('graph-svg-points'); points.dataset.testid = 'graph-scene-points';
    const gesturePaths = svgElement('g'); gesturePaths.classList.add('graph-svg-gesture-paths');
    gesturePaths.dataset.testid = 'graph-scene-gesture-paths';
    const gestureRegions = svgElement('g'); gestureRegions.classList.add('graph-svg-regions', 'graph-svg-gesture-regions');
    const gesturePoints = svgElement('g'); gesturePoints.classList.add('graph-svg-points', 'graph-svg-gesture-points');
    geometry.append(surfaces, regions, paths, points); svg.append(grid);
    geometrySvg.append(geometry, gestureRegions, gesturePaths, gesturePoints);
    target.replaceChildren(svg, gpuSlot, geometrySvg, numbersSvg);
    Object.assign(this, { svg, geometrySvg, gpuSlot, gesturePaths, gestureRegions, gesturePoints, gridLines, numbersSvg, numbers, geometry, surfaces, regions, paths, points });
    this.resize(this.size.width, this.size.height, 1);
  }

  resize(cssWidth: number, cssHeight: number, devicePixelRatio: number) {
    void devicePixelRatio;
    const next = { width: Math.max(1, cssWidth), height: Math.max(1, cssHeight) };
    // A graph of another size is another picture, not a zoom: its numbers do not fade.
    if (next.width !== this.size.width || next.height !== this.size.height) this.fade.reset();
    this.size = next;
    this.numbersSvg?.setAttribute('viewBox', `0 0 ${this.size.width} ${this.size.height}`);
    this.svg?.setAttribute('viewBox', `0 0 ${this.size.width} ${this.size.height}`);
    this.geometrySvg?.setAttribute('viewBox', `0 0 ${this.size.width} ${this.size.height}`);
  }

  clientToScreen(clientX: number, clientY: number): GraphRendererScreenPoint | null {
    const bounds = this.svg?.getBoundingClientRect();
    if (!bounds || bounds.width <= 0 || bounds.height <= 0) return null;
    return {
      x: (clientX - bounds.left) * this.size.width / bounds.width,
      y: (clientY - bounds.top) * this.size.height / bounds.height,
    };
  }

  setView(frame: GraphRendererViewFrameV1) {
    this.view = frame;
    if (!this.gridLines) return;
    const { strokes } = frame.grid; const roles = ['minor', 'major', 'axis'] as const;
    syncKeyed<SVGPathElement>(this.gridLines, roles.map((role) => ({
      id: `grid-lines:${role}`,
      update: (node) => {
        let data = '';
        for (const stroke of strokes) if (stroke.role === role) for (let at = 0; at < stroke.points.length; at += 2) {
          data += `${at === 0 ? 'M' : !stroke.curved ? 'L' : at % 6 === 2 ? 'C' : ' '}${stroke.points[at]!.toFixed(2)} ${stroke.points[at + 1]!.toFixed(2)}`;
        }
        setAttribute(node, 'd', data);
        node.dataset.gridLine = role;
      },
    })), 'path');
    this.viewMoved = true; this.drawNumbers(performance.now());
    this.updateGeometryTransform();
  }

  /** The numbers of the axes above the curves. While one is fading, the next display frame draws them again, unless the
   *  view itself is being drawn at every frame. */
  private drawNumbers(time: number) {
    if (this.fadeFrame !== null) { cancelAnimationFrame(this.fadeFrame); this.fadeFrame = null; }
    if (!this.numbers || !this.view) return;
    const { grid, policy, viewport } = this.view; const { numbers, busy } = this.fade.next(grid, time, policy.reducedMotion);
    syncKeyed<SVGTextElement>(this.numbers, numbers.map(({ number, strength }) => ({
      id: number.key,
      update: (node) => {
        const { left, base } = placeAxisNumber(number, viewport, this.size);
        setAttribute(node, 'x', left.toFixed(2)); setAttribute(node, 'y', base.toFixed(2));
        writeAxisNumber(node, number.text, number.faint);
        node.style.opacity = strength === 1 ? '' : strength.toFixed(3);
      },
    })), 'text');
    const onFrame = (now: number) => {
      if (this.viewMoved) { this.viewMoved = false; this.fadeFrame = requestAnimationFrame(onFrame); } else { this.fadeFrame = null; this.drawNumbers(now); }
    };
    if (busy) this.fadeFrame = requestAnimationFrame(onFrame);
  }

  setScene(frame: GraphRendererSceneFrame | null) {
    this.scene = frame;
    if (!this.surfaces || !this.regions || !this.paths || !this.points) return;
    if (!frame) { this.surfaces.replaceChildren(); this.regions.replaceChildren(); this.paths.replaceChildren(); this.points.replaceChildren(); return; }
    this.sceneProjectionSize = { ...this.size };
    const { sourceViewport, policy } = frame;
    const scene = frame.version === 1 ? frame.scene : frame.scene.planarScene;
    const surfaceMeshes = frame.version === 1 ? [] : frame.scene.surfaceMeshes;
    const surfacePaths = surfaceMeshes.flatMap((mesh) => {
      const bands = surfaceBands(mesh, sourceViewport, this.size);
      return [
        ...bands.map((parts, band) => ({
          id: `${mesh.meshId}:band:${band}`,
          update: (node: SVGPathElement) => {
            node.dataset.itemId = mesh.itemId; node.dataset.surfaceBand = String(band);
            node.setAttribute('d', parts.join('')); node.setAttribute('stroke', 'none');
            node.setAttribute('fill', `hsl(${220 - band * 16} 78% ${36 + band * 1.8}%)`);
            node.setAttribute('fill-opacity', '0.82');
          },
        })),
        { id: `${mesh.meshId}:contours`, update: (node: SVGPathElement) => {
          node.dataset.itemId = mesh.itemId; node.dataset.surfaceContours = 'true';
          node.setAttribute('d', surfaceContourData(mesh, sourceViewport, this.size));
          node.setAttribute('fill', 'none'); node.setAttribute('stroke', 'rgba(255,255,255,.55)');
          node.setAttribute('stroke-width', '1'); node.setAttribute('vector-effect', 'non-scaling-stroke');
        } },
      ];
    });
    syncKeyed<SVGPathElement>(this.surfaces, surfacePaths, 'path');
    syncKeyed<SVGPathElement>(this.regions, scene.regions.map((region) => ({ id: region.regionId, update: (node) => {
      node.dataset.regionId = region.regionId; node.dataset.itemId = region.itemId;
      const { size } = this; this.unwritten.set(node, () => regionData(region, sourceViewport, size));
    } })), 'path');
    syncKeyed<SVGPathElement>(this.paths, scene.paths.map((path) => ({ id: path.pathId, update: (node) => {
      node.dataset.pathId = path.pathId; node.setAttribute('d', pathData(path, sourceViewport, this.size));
      node.dataset.itemId = path.itemId; setBranch(node, graphSceneBranchKey(path.itemId, path.pathId));
      node.dataset.strokeRole = path.strokeRole ?? 'default';
      node.setAttribute('fill', 'none');
      node.setAttribute('vector-effect', 'non-scaling-stroke');
    } })), 'path');
    const pointValues = scene.pointBatches.flatMap((batch) => Array.from({ length: batch.coordinates.length / 2 }, (_, index) => ({
      id: `${batch.pointBatchId}:${index}`,
      update: (node: SVGCircleElement) => {
        const point = project(batch.coordinates[index * 2]!, batch.coordinates[index * 2 + 1]!, sourceViewport, this.size);
        node.dataset.pointBatchId = batch.pointBatchId; node.dataset.pointIndex = String(index);
        node.dataset.itemId = batch.itemId; setBranch(node, graphSceneBranchKey(batch.itemId, batch.pointBatchId));
        node.setAttribute('cx', String(point.x)); node.setAttribute('cy', String(point.y)); node.setAttribute('r', '5');
        node.dataset.marker = batch.marker ?? 'filled';
      },
    })));
    syncKeyed<SVGCircleElement>(this.points, pointValues, 'circle');
    this.geometrySvg?.setAttribute('data-scene-quality', policy.quality);
    this.applyPresentation();
    this.updateGeometryTransform();
  }

  setPresentation(frame: GraphRendererPresentationFrame) {
    this.presentation = new Map(frame.items.map((item) => [item.itemId, item.presentation]));
    this.branchPresentation = new Map(frame.items.flatMap((item) => (
      'branches' in item && item.branches ? Object.entries(item.branches).map(([key, style]) => [`${item.itemId}\u0000${key}`, style] as const) : []
    )));
    this.theme = frame.version === 2 ? frame.theme : 'technical';
    this.colorVisionMode = frame.version === 2 ? frame.colorVisionMode : 'standard';
    this.geometrySvg?.setAttribute('data-content-revision', String(frame.contentRevision));
    this.geometrySvg?.setAttribute('data-graph-theme', this.theme);
    this.applyPresentation();
  }

  private itemPresentation(itemId: string, branchKey?: string) {
    const branch = branchKey ? this.branchPresentation.get(`${itemId}\u0000${branchKey}`) : undefined;
    if (branch) return normalizeGraphItemPresentation(branch);
    const fallback = defaultGraphItemPresentation(itemId === 'graph.overlay.unit-circle' ? 2 : 0);
    return normalizeGraphItemPresentation(this.presentation.get(itemId) ?? fallback);
  }

  /** Element that hosts the GPU field canvas between grid and geometry. */
  getGpuSlot(): HTMLDivElement | null {
    return this.gpuSlot;
  }

  /**
   * Items drawn by the GPU field layer. Their CPU regions and boundaries stay
   * in the scene (trace and hit testing read the scene) but are not painted.
   */
  setSuppressedItems(itemIds: ReadonlySet<string>) {
    this.suppressedItems = itemIds;
    this.applyPresentation();
  }

  /**
   * Gesture-lane curves: preview-quality explicit/polar/parametric paths
   * sampled at the live viewport during a gesture. While present they replace
   * the stretched committed paths of the same items; the next committed scene
   * clears them. Visual only; trace keeps reading the committed scene.
   *
   * A live-value frame (a moving slider) also carries the regions and points of its items and names every
   * item it stands for, so an item whose curve has left the view shows nothing rather than its saved picture.
   */
  setGestureScene(frame: {
    paths: GraphScenePathRuntimeV2[];
    sourceViewport: GraphViewportV1;
    regions?: GraphSceneRegionRuntimeV2[];
    pointBatches?: GraphScenePointBatchRuntimeV2[];
    itemIds?: readonly string[];
  } | null) {
    if (!this.gesturePaths || !this.gestureRegions || !this.gesturePoints) return;
    if (!frame) {
      this.gestureFrame = null;
      this.gesturePaths.replaceChildren(); this.gestureRegions.replaceChildren(); this.gesturePoints.replaceChildren();
      this.applyPresentation();
      return;
    }
    this.gestureFrame = { sourceViewport: frame.sourceViewport, projectionSize: { ...this.size },
      itemIds: new Set([...frame.paths.map((path) => path.itemId), ...(frame.itemIds ?? [])]),
      replacesPoints: frame.pointBatches !== undefined };
    syncKeyed<SVGPathElement>(this.gestureRegions, (frame.regions ?? []).map((region) => ({ id: region.regionId, update: (node) => {
      node.dataset.regionId = region.regionId; node.dataset.itemId = region.itemId;
      const { size } = this; this.unwritten.set(node, () => regionData(region, frame.sourceViewport, size));
    } })), 'path');
    syncKeyed<SVGCircleElement>(this.gesturePoints, (frame.pointBatches ?? []).flatMap((batch) => Array.from(
      { length: batch.coordinates.length / 2 }, (_, index) => ({ id: `${batch.pointBatchId}:${index}`, update: (node: SVGCircleElement) => {
        const point = project(batch.coordinates[index * 2]!, batch.coordinates[index * 2 + 1]!, frame.sourceViewport, this.size);
        node.dataset.itemId = batch.itemId; setBranch(node, graphSceneBranchKey(batch.itemId, batch.pointBatchId));
        node.setAttribute('cx', String(point.x)); node.setAttribute('cy', String(point.y)); node.setAttribute('r', '5');
        node.dataset.marker = batch.marker ?? 'filled';
      } }))), 'circle');
    syncKeyed<SVGPathElement>(this.gesturePaths, frame.paths.map((path) => ({ id: path.pathId, update: (node) => {
      node.dataset.pathId = path.pathId; node.dataset.itemId = path.itemId;
      setBranch(node, graphSceneBranchKey(path.itemId, path.pathId));
      node.dataset.strokeRole = path.strokeRole ?? 'default';
      node.setAttribute('d', pathData(path, frame.sourceViewport, this.size));
      node.setAttribute('fill', 'none'); node.setAttribute('vector-effect', 'non-scaling-stroke');
    } })), 'path');
    this.applyPresentation();
    this.updateGeometryTransform();
  }

  private applyPresentation() {
    const suppressed = (node: SVGElement, committed = true) => {
      const itemId = node.dataset.itemId ?? '';
      node.style.display = this.suppressedItems.has(itemId)
        || (committed && this.gestureFrame?.itemIds.has(itemId)) ? 'none' : '';
      if (node.style.display === 'none') return;
      const shape = this.unwritten.get(node); if (!shape) return;
      this.unwritten.delete(node); node.setAttribute('d', shape());
    };
    // Surfaces drawn as a GPU heat map hide their SVG bands and contours.
    this.surfaces?.querySelectorAll<SVGPathElement>('[data-item-id]').forEach((node) => suppressed(node, false));
    [
      ...(this.regions?.querySelectorAll<SVGPathElement>('[data-item-id]') ?? []),
      ...(this.gestureRegions?.querySelectorAll<SVGPathElement>('[data-item-id]') ?? []),
    ].forEach((node) => {
      suppressed(node, node.parentNode === this.regions);
      const style = this.itemPresentation(node.dataset.itemId ?? '', node.dataset.branchId);
      setAttribute(node, 'fill', resolveGraphPresentationColor(style, this.colorVisionMode));
      setAttribute(node, 'fill-opacity', String(style.regionOpacity));
    });
    const pathNodes = [
      ...(this.paths?.querySelectorAll<SVGPathElement>('[data-item-id]') ?? []),
      ...(this.gesturePaths?.querySelectorAll<SVGPathElement>('[data-item-id]') ?? []),
    ];
    pathNodes.forEach((node) => {
      // A touching curve ((x − y)² = 0) has no sign change, so the GPU field cannot draw it: its CPU path always shows.
      if (node.dataset.pathId?.includes(':touching:') && this.suppressedItems.has(node.dataset.itemId ?? '')) node.style.display = '';
      else suppressed(node, node.parentNode === this.paths);
      const style = this.itemPresentation(node.dataset.itemId ?? '', node.dataset.branchId);
      const color = resolveGraphPresentationColor(style, this.colorVisionMode);
      setAttribute(node, 'stroke', color);
      node.style.color = color;
      setAttribute(node, 'stroke-opacity', String(style.strokeOpacity));
      // Re/Im value paths are thin companions of their curve; Im is always dashed.
      const valuePath = node.dataset.strokeRole === 'complex-real' || node.dataset.strokeRole === 'complex-imaginary';
      setAttribute(node, 'stroke-width', valuePath || style.strokeWidth === 'thin' ? '1.5' : style.strokeWidth === 'strong' ? '3' : '2.25');
      const dashed = style.stroke === 'dashed' || node.dataset.strokeRole === 'strict-boundary'
        || node.dataset.strokeRole === 'complex-imaginary';
      const dotted = style.stroke === 'dotted';
      if (dashed) setAttribute(node, 'stroke-dasharray', '8 6');
      else if (dotted) setAttribute(node, 'stroke-dasharray', '2 5');
      else node.removeAttribute('stroke-dasharray');
      node.dataset.halo = this.theme === 'luminous' && style.halo === 'soft' ? 'soft' : 'none';
    });
    [
      ...(this.points?.querySelectorAll<SVGCircleElement>('[data-item-id]') ?? []),
      ...(this.gesturePoints?.querySelectorAll<SVGCircleElement>('[data-item-id]') ?? []),
    ].forEach((node) => {
      const style = this.itemPresentation(node.dataset.itemId ?? '', node.dataset.branchId);
      const color = resolveGraphPresentationColor(style, this.colorVisionMode);
      setAttribute(node, 'fill', node.dataset.marker === 'open' ? '#071517' : color);
      setAttribute(node, 'stroke', color); setAttribute(node, 'stroke-width', '2');
      // Open circles keep the curve's colour over the stylesheet's light outline.
      node.style.stroke = node.dataset.marker === 'open' ? color : '';
      const replaced = node.parentNode === this.points && this.gestureFrame?.replacesPoints === true
        && this.gestureFrame.itemIds.has(node.dataset.itemId ?? '');
      node.style.display = style.markers === 'none' || replaced ? 'none' : '';
    });
  }

  private updateGeometryTransform() {
    this.updateGestureTransform();
    if (!this.geometry || !this.view || !this.scene) return;
    const source = this.scene.sourceViewport; const live = this.view.viewport;
    const sx = (source.xMax - source.xMin) / (live.xMax - live.xMin)
      * this.size.width / this.sceneProjectionSize.width;
    const sy = (source.yMax - source.yMin) / (live.yMax - live.yMin)
      * this.size.height / this.sceneProjectionSize.height;
    const tx = (source.xMin - live.xMin) / (live.xMax - live.xMin) * this.size.width;
    const ty = (live.yMax - source.yMax) / (live.yMax - live.yMin) * this.size.height;
    this.geometry.setAttribute('transform', `matrix(${sx} 0 0 ${sy} ${tx} ${ty})`);
  }

  private updateGestureTransform() {
    if (!this.gesturePaths || !this.view || !this.gestureFrame) return;
    const source = this.gestureFrame.sourceViewport; const live = this.view.viewport;
    const projection = this.gestureFrame.projectionSize;
    const sx = (source.xMax - source.xMin) / (live.xMax - live.xMin) * this.size.width / projection.width;
    const sy = (source.yMax - source.yMin) / (live.yMax - live.yMin) * this.size.height / projection.height;
    const tx = (source.xMin - live.xMin) / (live.xMax - live.xMin) * this.size.width;
    const ty = (live.yMax - source.yMax) / (live.yMax - live.yMin) * this.size.height;
    const transform = `matrix(${sx} 0 0 ${sy} ${tx} ${ty})`;
    [this.gesturePaths, this.gestureRegions, this.gesturePoints].forEach((group) => group?.setAttribute('transform', transform));
  }

  hitTest(clientX: number, clientY: number): GraphHitResult | null { void clientX; void clientY; return null; }
  handleContextRestored() {}
  clear() { this.setScene(null); }
  dispose() {
    if (this.fadeFrame !== null) { cancelAnimationFrame(this.fadeFrame); this.fadeFrame = null; }
    this.fade.reset(); this.numbersSvg?.remove(); this.numbersSvg = this.numbers = null;
    this.svg?.remove(); this.geometrySvg?.remove(); this.gpuSlot?.remove();
    this.geometrySvg = null; this.gpuSlot = null; this.gesturePaths = this.gestureRegions = this.gesturePoints = null; this.gestureFrame = null;
    this.svg = this.gridLines = this.geometry = this.surfaces = this.regions = this.paths = this.points = null;
    this.view = null; this.scene = null;
    this.presentation.clear();
  }
}
