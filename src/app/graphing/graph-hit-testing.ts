// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  GraphHitResult,
  GraphScenePathRuntimeV2,
  GraphViewportV1,
  SampledSceneRuntimeV2,
} from '../../lib/graphing';

const UNTRACEABLE_ROLES = new Set(['teaching-overlay', 'complex-real', 'complex-imaginary']);

/** A real curve's opt-in Re/Im path (ℂ toggle); `complexPart` names which part. */
export function graphComplexValuePart(pathId: string | undefined): 'real' | 'imaginary' | null {
  if (!pathId?.includes(':complex-values-')) return null;
  return pathId.endsWith('-imaginary') ? 'imaginary' : 'real';
}

/**
 * Teaching overlays and a z-map's real-axis slices are pictures, never trace
 * targets. A real curve's Re/Im paths are traceable: the callout labels them as
 * the complex part and shows the exact complex value.
 */
function traceable(path: { itemId: string; pathId?: string; strokeRole?: string }) {
  if (path.itemId.startsWith('graph-overlay.')) return false;
  return graphComplexValuePart(path.pathId) !== null || !UNTRACEABLE_ROLES.has(path.strokeRole ?? 'default');
}

/** Real paths come first: a Re/Im path is reached only by clicking it. */
function primaryTraceable(path: { itemId: string; pathId?: string; strokeRole?: string }) {
  return traceable(path) && graphComplexValuePart(path.pathId) === null;
}

export type GraphTraceTarget = GraphHitResult & {
  kind: 'path' | 'point' | 'surface';
  pathId?: string;
  pointBatchId?: string;
  vertexIndex?: number;
  screen: { x: number; y: number };
};

type ViewportSize = { width: number; height: number };

type TraceIndexSegment = {
  pathIndex: number;
  vertexIndex: number;
  previous: { x: number; y: number };
  next: { x: number; y: number };
};

type TraceIndexPoint = { batchIndex: number; pointIndex: number; screen: { x: number; y: number } };

export type GraphTraceIndex = {
  sceneRevision: number;
  cellSize: number;
  segments: TraceIndexSegment[];
  points: TraceIndexPoint[];
  cells: ReadonlyMap<string, { segments: number[]; points: number[] }>;
};

function screenPoint(
  x: number,
  y: number,
  viewport: GraphViewportV1,
  size: ViewportSize,
) {
  return {
    x: (x - viewport.xMin) / (viewport.xMax - viewport.xMin) * size.width,
    y: (viewport.yMax - y) / (viewport.yMax - viewport.yMin) * size.height,
  };
}

function distance(leftX: number, leftY: number, rightX: number, rightY: number) {
  return Math.hypot(leftX - rightX, leftY - rightY);
}

function pathTarget(
  path: GraphScenePathRuntimeV2,
  pathIndex: number,
  vertexIndex: number,
  world: { x: number; y: number },
  parameterValue: number | undefined,
  screen: { x: number; y: number },
  distancePixels: number,
): GraphTraceTarget {
  return {
    kind: 'path',
    itemId: path.itemId,
    sceneRevision: 0,
    pathId: path.pathId,
    pathIndex,
    vertexIndex,
    ...(parameterValue === undefined ? {} : { parameterValue }),
    world,
    screen,
    distancePixels,
  };
}

function pointTarget(input: {
  scene: SampledSceneRuntimeV2;
  pointBatchIndex: number;
  pointIndex: number;
  world: { x: number; y: number };
  screen: { x: number; y: number };
  distancePixels: number;
}): GraphTraceTarget {
  const batch = input.scene.pointBatches[input.pointBatchIndex];
  return {
    kind: 'point',
    itemId: batch.itemId,
    sceneRevision: input.scene.sceneRevision,
    pointBatchId: batch.pointBatchId,
    pointIndex: input.pointIndex,
    world: input.world,
    screen: input.screen,
    distancePixels: input.distancePixels,
  };
}

function cellKey(x: number, y: number, cellSize: number) {
  return `${Math.floor(x / cellSize)}:${Math.floor(y / cellSize)}`;
}

/** How far from the pointer an indexed curve or point is still found. */
const INDEX_REACH = 30;

/**
 * The curves and points near each 32 px square of the view. Only squares inside the view are filled: the pointer is
 * never elsewhere, and zoomed far in the rest of a curve is millions of pixels long.
 */
export function buildGraphTraceIndex(
  scene: SampledSceneRuntimeV2,
  viewport: GraphViewportV1,
  size: ViewportSize,
): GraphTraceIndex {
  const cellSize = 32;
  const segments: TraceIndexSegment[] = [];
  const points: TraceIndexPoint[] = [];
  const cells = new Map<string, { segments: number[]; points: number[] }>();
  const cell = (key: string) => {
    const existing = cells.get(key);
    if (existing) return existing;
    const created = { segments: [] as number[], points: [] as number[] };
    cells.set(key, created);
    return created;
  };
  /** The squares within reach of a stretch from `low` to `high`, kept inside the view of this length. */
  const squares = (low: number, high: number, length: number) => ({
    first: Math.max(0, Math.floor((low - INDEX_REACH) / cellSize)),
    last: Math.min(Math.floor(length / cellSize), Math.floor((high + INDEX_REACH) / cellSize)),
  });
  scene.pointBatches.forEach((batch, batchIndex) => {
    for (let pointIndex = 0; pointIndex * 2 + 1 < batch.coordinates.length; pointIndex += 1) {
      const screen = screenPoint(batch.coordinates[pointIndex * 2]!, batch.coordinates[pointIndex * 2 + 1]!, viewport, size);
      const columns = squares(screen.x, screen.x, size.width);
      const rows = squares(screen.y, screen.y, size.height);
      if (!(columns.first <= columns.last && rows.first <= rows.last)) continue;
      const index = points.push({ batchIndex, pointIndex, screen }) - 1;
      for (let x = columns.first; x <= columns.last; x += 1) for (let y = rows.first; y <= rows.last; y += 1) {
        cell(`${x}:${y}`).points.push(index);
      }
    }
  });
  scene.paths.forEach((path, pathIndex) => {
    if (!traceable(path)) return;
    const starts = new Set(path.segmentOffsets);
    for (let vertexIndex = 1; vertexIndex * 2 + 1 < path.coordinates.length; vertexIndex += 1) {
      if (starts.has(vertexIndex)) continue;
      const previous = screenPoint(path.coordinates[(vertexIndex - 1) * 2]!, path.coordinates[(vertexIndex - 1) * 2 + 1]!, viewport, size);
      const next = screenPoint(path.coordinates[vertexIndex * 2]!, path.coordinates[vertexIndex * 2 + 1]!, viewport, size);
      const dx = next.x - previous.x;
      const dy = next.y - previous.y;
      const columns = squares(Math.min(previous.x, next.x), Math.max(previous.x, next.x), size.width);
      let index = -1;
      for (let x = columns.first; x <= columns.last; x += 1) {
        // The part of the segment within reach of this column, then the rows within reach of that part.
        const along = (edge: number) => Math.max(0, Math.min(1, (edge - previous.x) / dx));
        const enters = dx === 0 ? 0 : along(x * cellSize - INDEX_REACH);
        const leaves = dx === 0 ? 1 : along((x + 1) * cellSize + INDEX_REACH);
        const oneEnd = previous.y + dy * enters;
        const otherEnd = previous.y + dy * leaves;
        const rows = squares(Math.min(oneEnd, otherEnd), Math.max(oneEnd, otherEnd), size.height);
        for (let y = rows.first; y <= rows.last; y += 1) {
          if (index < 0) index = segments.push({ pathIndex, vertexIndex, previous, next }) - 1;
          cell(`${x}:${y}`).segments.push(index);
        }
      }
    }
  });
  return { sceneRevision: scene.sceneRevision, cellSize, segments, points, cells };
}

export function hitTestGraphTraceIndex(input: {
  index: GraphTraceIndex;
  scene: SampledSceneRuntimeV2;
  screen: { x: number; y: number };
  maximumDistancePixels: number;
  itemId?: string;
  pathId?: string;
  pointBatchId?: string;
}): GraphTraceTarget | null {
  const candidates = input.index.cells.get(cellKey(input.screen.x, input.screen.y, input.index.cellSize));
  if (!candidates) return null;
  let best: GraphTraceTarget | null = null;
  for (const pointCandidate of candidates.points) {
    const indexed = input.index.points[pointCandidate]!;
    const batch = input.scene.pointBatches[indexed.batchIndex]!;
    if (input.itemId && batch.itemId !== input.itemId) continue;
    if (input.pointBatchId && batch.pointBatchId !== input.pointBatchId) continue;
    const candidateDistance = distance(indexed.screen.x, indexed.screen.y, input.screen.x, input.screen.y);
    if (candidateDistance > input.maximumDistancePixels || (best && candidateDistance >= best.distancePixels)) continue;
    const world = { x: batch.coordinates[indexed.pointIndex * 2]!, y: batch.coordinates[indexed.pointIndex * 2 + 1]! };
    best = pointTarget({ scene: input.scene, pointBatchIndex: indexed.batchIndex, pointIndex: indexed.pointIndex, world, screen: indexed.screen, distancePixels: candidateDistance });
  }
  for (const segmentCandidate of new Set(candidates.segments)) {
    const indexed = input.index.segments[segmentCandidate]!;
    const path = input.scene.paths[indexed.pathIndex]!;
    if (input.itemId && path.itemId !== input.itemId) continue;
    if (input.pathId && path.pathId !== input.pathId) continue;
    const dx = indexed.next.x - indexed.previous.x; const dy = indexed.next.y - indexed.previous.y;
    const denominator = dx * dx + dy * dy;
    const ratio = denominator === 0 ? 0 : Math.max(0, Math.min(1, ((input.screen.x - indexed.previous.x) * dx + (input.screen.y - indexed.previous.y) * dy) / denominator));
    const projected = { x: indexed.previous.x + dx * ratio, y: indexed.previous.y + dy * ratio };
    const candidateDistance = distance(projected.x, projected.y, input.screen.x, input.screen.y);
    if (candidateDistance > input.maximumDistancePixels || (best && candidateDistance >= best.distancePixels)) continue;
    const previousIndex = indexed.vertexIndex - 1;
    const world = {
      x: path.coordinates[previousIndex * 2]! + (path.coordinates[indexed.vertexIndex * 2]! - path.coordinates[previousIndex * 2]!) * ratio,
      y: path.coordinates[previousIndex * 2 + 1]! + (path.coordinates[indexed.vertexIndex * 2 + 1]! - path.coordinates[previousIndex * 2 + 1]!) * ratio,
    };
    const leftParameter = path.parameterValues?.[previousIndex]; const rightParameter = path.parameterValues?.[indexed.vertexIndex];
    const parameter = leftParameter === undefined || rightParameter === undefined ? undefined : leftParameter + (rightParameter - leftParameter) * ratio;
    best = pathTarget(path, indexed.pathIndex, ratio < 0.5 ? previousIndex : indexed.vertexIndex, world, parameter, projected, candidateDistance);
    best.sceneRevision = input.scene.sceneRevision;
  }
  return best;
}

export function hitTestGraphScene(input: {
  scene: SampledSceneRuntimeV2;
  viewport: GraphViewportV1;
  size: ViewportSize;
  screen: { x: number; y: number };
  maximumDistancePixels?: number;
  itemId?: string;
}): GraphTraceTarget | null {
  const maximumDistance = input.maximumDistancePixels ?? 12;
  let best: GraphTraceTarget | null = null;
  for (let batchIndex = 0; batchIndex < input.scene.pointBatches.length; batchIndex += 1) {
    const batch = input.scene.pointBatches[batchIndex];
    if (input.itemId && batch.itemId !== input.itemId) continue;
    for (let pointIndex = 0; pointIndex * 2 + 1 < batch.coordinates.length; pointIndex += 1) {
      const world = {
        x: batch.coordinates[pointIndex * 2],
        y: batch.coordinates[pointIndex * 2 + 1],
      };
      const projected = screenPoint(world.x, world.y, input.viewport, input.size);
      const candidateDistance = distance(projected.x, projected.y, input.screen.x, input.screen.y);
      if (candidateDistance <= maximumDistance
        && (!best || candidateDistance < best.distancePixels)) {
        best = pointTarget({
          scene: input.scene,
          pointBatchIndex: batchIndex,
          pointIndex,
          world,
          screen: projected,
          distancePixels: candidateDistance,
        });
      }
    }
  }

  for (let pathIndex = 0; pathIndex < input.scene.paths.length; pathIndex += 1) {
    const path = input.scene.paths[pathIndex];
    if (!traceable(path)) continue;
    if (input.itemId && path.itemId !== input.itemId) continue;
    const segmentStarts = new Set(path.segmentOffsets);
    for (let vertexIndex = 1; vertexIndex * 2 + 1 < path.coordinates.length; vertexIndex += 1) {
      if (segmentStarts.has(vertexIndex)) continue;
      const previousWorld = {
        x: path.coordinates[(vertexIndex - 1) * 2],
        y: path.coordinates[(vertexIndex - 1) * 2 + 1],
      };
      const nextWorld = {
        x: path.coordinates[vertexIndex * 2],
        y: path.coordinates[vertexIndex * 2 + 1],
      };
      const previous = screenPoint(previousWorld.x, previousWorld.y, input.viewport, input.size);
      const next = screenPoint(nextWorld.x, nextWorld.y, input.viewport, input.size);
      const dx = next.x - previous.x;
      const dy = next.y - previous.y;
      const denominator = dx * dx + dy * dy;
      const ratio = denominator === 0 ? 0 : Math.max(0, Math.min(1,
        ((input.screen.x - previous.x) * dx + (input.screen.y - previous.y) * dy) / denominator,
      ));
      const projected = { x: previous.x + dx * ratio, y: previous.y + dy * ratio };
      const candidateDistance = distance(projected.x, projected.y, input.screen.x, input.screen.y);
      if (candidateDistance > maximumDistance
        || (best && candidateDistance >= best.distancePixels)) continue;
      const world = {
        x: previousWorld.x + (nextWorld.x - previousWorld.x) * ratio,
        y: previousWorld.y + (nextWorld.y - previousWorld.y) * ratio,
      };
      const previousParameter = path.parameterValues?.[vertexIndex - 1];
      const nextParameter = path.parameterValues?.[vertexIndex];
      const parameterValue = previousParameter === undefined || nextParameter === undefined
        ? undefined
        : previousParameter + (nextParameter - previousParameter) * ratio;
      best = pathTarget(
        path,
        pathIndex,
        ratio < 0.5 ? vertexIndex - 1 : vertexIndex,
        world,
        parameterValue,
        projected,
        candidateDistance,
      );
      best.sceneRevision = input.scene.sceneRevision;
    }
  }
  return best;
}

function targetAtPathVertex(
  scene: SampledSceneRuntimeV2,
  viewport: GraphViewportV1,
  size: ViewportSize,
  pathIndex: number,
  vertexIndex: number,
) {
  const path = scene.paths[pathIndex];
  if (!path || vertexIndex < 0 || vertexIndex * 2 + 1 >= path.coordinates.length) return null;
  const world = {
    x: path.coordinates[vertexIndex * 2],
    y: path.coordinates[vertexIndex * 2 + 1],
  };
  const result = pathTarget(
    path,
    pathIndex,
    vertexIndex,
    world,
    path.parameterValues?.[vertexIndex],
    screenPoint(world.x, world.y, viewport, size),
    0,
  );
  result.sceneRevision = scene.sceneRevision;
  return result;
}

export function traceGraphPathAtPointer(input: {
  scene: SampledSceneRuntimeV2;
  viewport: GraphViewportV1;
  size: ViewportSize;
  itemId: string;
  relationKind: 'explicit-y' | 'explicit-x';
  screen: { x: number; y: number };
  maximumDistancePixels?: number;
  pathId?: string;
}): GraphTraceTarget | null {
  const targetParameter = input.relationKind === 'explicit-y'
    ? input.viewport.xMin + input.screen.x / input.size.width
      * (input.viewport.xMax - input.viewport.xMin)
    : input.viewport.yMax - input.screen.y / input.size.height
      * (input.viewport.yMax - input.viewport.yMin);
  // A piecewise item has one path per branch: the sweep moves onto whichever branch covers the input.
  // A Re/Im path of a complex-valued curve stays on itself.
  const lockedIndex = input.pathId ? input.scene.paths.findIndex((path) => path.pathId === input.pathId && traceable(path)) : -1;
  const covers = (path: SampledSceneRuntimeV2['paths'][number]) => {
    const values = path.parameterValues;
    if (!values || values.length === 0) return false;
    let low = Infinity; let high = -Infinity;
    for (const value of values) { if (value < low) low = value; if (value > high) high = value; }
    return targetParameter >= low && targetParameter <= high;
  };
  const siblings = input.scene.paths.map((path, index) => ({ path, index }))
    .filter(({ path }) => path.itemId === input.itemId && primaryTraceable(path));
  const lockedPath = lockedIndex >= 0 ? input.scene.paths[lockedIndex] : undefined;
  const pathIndex = lockedPath && (graphComplexValuePart(lockedPath.pathId) !== null || covers(lockedPath)) ? lockedIndex
    : siblings.find(({ path }) => covers(path))?.index ?? (lockedIndex >= 0 ? lockedIndex : siblings[0]?.index ?? -1);
  const path = input.scene.paths[pathIndex];
  const parameters = path?.parameterValues;
  if (!path || !parameters || parameters.length === 0) return null;
  let lower = 0;
  let upper = parameters.length - 1;
  while (lower < upper) {
    const middle = Math.floor((lower + upper) / 2);
    if (parameters[middle] < targetParameter) lower = middle + 1;
    else upper = middle;
  }
  const right = lower;
  const left = Math.max(0, right - 1);
  if (left === right) {
    const result = targetAtPathVertex(input.scene, input.viewport, input.size, pathIndex, right);
    if (result && input.maximumDistancePixels !== undefined
      && distance(result.screen.x, result.screen.y, input.screen.x, input.screen.y) > input.maximumDistancePixels) return null;
    return result;
  }
  const segmentStarts = new Set(path.segmentOffsets);
  if (segmentStarts.has(right)) {
    const index = Math.abs(parameters[left] - targetParameter)
      <= Math.abs(parameters[right] - targetParameter) ? left : right;
    const result = targetAtPathVertex(input.scene, input.viewport, input.size, pathIndex, index);
    if (result && input.maximumDistancePixels !== undefined
      && distance(result.screen.x, result.screen.y, input.screen.x, input.screen.y) > input.maximumDistancePixels) return null;
    return result;
  }
  const span = parameters[right] - parameters[left];
  const ratio = span === 0 ? 0 : Math.max(0, Math.min(1,
    (targetParameter - parameters[left]) / span,
  ));
  const world = {
    x: path.coordinates[left * 2]
      + (path.coordinates[right * 2] - path.coordinates[left * 2]) * ratio,
    y: path.coordinates[left * 2 + 1]
      + (path.coordinates[right * 2 + 1] - path.coordinates[left * 2 + 1]) * ratio,
  };
  const result = pathTarget(
    path,
    pathIndex,
    ratio < 0.5 ? left : right,
    world,
    targetParameter,
    screenPoint(world.x, world.y, input.viewport, input.size),
    0,
  );
  result.sceneRevision = input.scene.sceneRevision;
  result.distancePixels = distance(result.screen.x, result.screen.y, input.screen.x, input.screen.y);
  if (input.maximumDistancePixels !== undefined
    && result.distancePixels > input.maximumDistancePixels) return null;
  return result;
}

export function firstGraphTraceTarget(
  scene: SampledSceneRuntimeV2,
  viewport: GraphViewportV1,
  size: ViewportSize,
) {
  const batch = scene.pointBatches[0];
  if (batch && batch.coordinates.length >= 2) {
    const world = { x: batch.coordinates[0], y: batch.coordinates[1] };
    return pointTarget({
      scene,
      pointBatchIndex: 0,
      pointIndex: 0,
      world,
      screen: screenPoint(world.x, world.y, viewport, size),
      distancePixels: 0,
    });
  }
  const pathIndex = scene.paths.findIndex(primaryTraceable);
  return targetAtPathVertex(scene, viewport, size, pathIndex, 0);
}

export function stepGraphTraceTarget(input: {
  scene: SampledSceneRuntimeV2;
  viewport: GraphViewportV1;
  size: ViewportSize;
  current: GraphTraceTarget;
  delta: number;
}) {
  if (input.current.kind === 'point') {
    const batchIndex = input.scene.pointBatches.findIndex(
      (batch) => batch.pointBatchId === input.current.pointBatchId,
    );
    const batch = input.scene.pointBatches[batchIndex];
    if (!batch) return null;
    const count = batch.coordinates.length / 2;
    const pointIndex = Math.max(0, Math.min(count - 1, (input.current.pointIndex ?? 0) + input.delta));
    const world = {
      x: batch.coordinates[pointIndex * 2],
      y: batch.coordinates[pointIndex * 2 + 1],
    };
    return pointTarget({
      scene: input.scene,
      pointBatchIndex: batchIndex,
      pointIndex,
      world,
      screen: screenPoint(world.x, world.y, input.viewport, input.size),
      distancePixels: 0,
    });
  }
  const pathIndex = input.scene.paths.findIndex((path) => path.pathId === input.current.pathId);
  const path = input.scene.paths[pathIndex];
  if (!path) return null;
  const count = path.coordinates.length / 2;
  const vertexIndex = Math.max(0, Math.min(count - 1, (input.current.vertexIndex ?? 0) + input.delta));
  return targetAtPathVertex(input.scene, input.viewport, input.size, pathIndex, vertexIndex);
}
