// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useMemo } from 'react';
import type { GraphDocumentV4, GraphPiecewiseConditionEvidenceV1, GraphSpatialSceneRuntimeV2, GraphViewportV1, InteractiveGraph3dRenderer, PtxPlaneFunction } from '../../../lib/graphing';
import { PTX_LABEL_DIGITS } from '../ptx/ptx-number-text';
import { ptxRealTraceSentence } from '../ptx/ptx-real-trace';
import { readFlat, type FlatReading } from './flat-pick';
import { meetDrawnNet, surfaceFunction, surfaceHeight, surfacePlace, surfacePointText, type DrawnMeeting, type DrawnSurface } from './surface-pick';
import { add, depthOf, middleOf, mul, openingDirection, reachOf, sightAt, unitsPerPixel, type Vec, type View, type ViewBox, type ViewSize } from './view-camera';

/** A point that was read: on a surface its height is worked out anew, so it follows a slider. */
export type PickedPoint = { itemId: string; x: number; y: number; flat: FlatReading | null };
type Surface = Pick<DrawnSurface, 'z' | 'parameters'> & { itemId: string; bounds: DrawnSurface['domain'] | undefined; f: () => PtxPlaneFunction | null };
type Met = DrawnMeeting & { itemId: string; surface: Surface | null };

const NO_CELL = { xMin: 0, xMax: 0, yMin: 0, yMax: 0 };
/** Whether something stands before the read point is judged on a net this fine: it only fades the label. */
const BEFORE_RESOLUTION = 96;

function extent(coordinates: Float64Array, step: 2 | 3, box: Array<[number, number]>) {
  for (let index = 0; index < coordinates.length; index += 1) {
    const value = coordinates[index]!; const side = box[index % step]!; if (!Number.isFinite(value)) continue;
    if (value < side[0]) side[0] = value; if (value > side[1]) side[1] = value;
  }
}
/** The extent of the surfaces (of one item when named), else of the floor in view. */
function boxOf(scene: GraphSpatialSceneRuntimeV2 | null, viewport: GraphViewportV1, itemId?: string): ViewBox {
  const box: Array<[number, number]> = [[Infinity, -Infinity], [Infinity, -Infinity], [Infinity, -Infinity]];
  for (const mesh of scene?.surfaceMeshes ?? []) if (itemId === undefined || mesh.itemId === itemId) extent(mesh.positions, 3, box);
  if (box.every(([low, high]) => low <= high)) return box as unknown as ViewBox;
  const flat: Array<[number, number]> = [[Infinity, -Infinity], [Infinity, -Infinity]];
  if (itemId !== undefined) for (const path of scene?.planarScene.paths ?? []) if (path.itemId === itemId) extent(path.coordinates, 2, flat);
  const [x, y] = flat.every(([low, high]) => low <= high) ? flat : [[viewport.xMin, viewport.xMax], [viewport.yMin, viewport.yMax]];
  return [x, y, [0, 0]] as unknown as ViewBox;
}
const stretched = ([x, y, [low, high]]: ViewBox, stretch: number): ViewBox => [x, y, [low * stretch, high * stretch]];

/** What lies under a point of a 3D picture, and what it reads. */
export function useSurfacePicking({ document, parameters, piecewiseConditions, scene, sceneViewport, stretch, viewport }: {
  document: GraphDocumentV4 | null;
  /** The sliders' values as drawn now, a moving one included. */
  parameters: Readonly<Record<string, number>>;
  piecewiseConditions: ReadonlyMap<string, GraphPiecewiseConditionEvidenceV1> | undefined;
  scene: GraphSpatialSceneRuntimeV2 | null;
  sceneViewport: GraphViewportV1 | null;
  stretch: number;
  viewport: GraphViewportV1;
}) {
  const surfaces = useMemo(() => new Map((document?.items ?? []).flatMap((item): Array<[string, Surface]> => {
    if (item.kind !== 'relation' || !item.visible || item.relation.kind !== 'real-surface') return [];
    let f: PtxPlaneFunction | null | undefined; const { z, bounds } = item.relation;
    return [[item.itemId, { itemId: item.itemId, z, bounds, parameters, f: () => (f === undefined ? f = surfaceFunction({ z, parameters }) : f) }]];
  })), [document, parameters]);
  const extentNow = useMemo(() => boxOf(scene, sceneViewport ?? viewport), [scene, sceneViewport, viewport]);
  const box = useMemo(() => stretched(extentNow, stretch), [extentNow, stretch]);

  return useMemo(() => {
    const domainOf = (surface: Surface) => surface.bounds ?? sceneViewport ?? viewport;
    /** The nearest thing drawn under a point of the picture. */
    const meet = (renderer: InteractiveGraph3dRenderer | null, host: Element | null, view: View, size: ViewSize, x: number, y: number): Met | null => {
      if (!renderer || !host) return null;
      const sight = sightAt(view, x, y, size); let nearest: Met | null = null;
      for (const surface of surfaces.values()) {
        // What the graphics card draws is followed on its own net; the renderer answers for everything else.
        const grid = renderer.getSurfaceGrid(surface.itemId); const f = grid && surface.f(); const met = f && meetDrawnNet(f, grid, sight, stretch);
        if (met && (!nearest || met.t < nearest.t)) nearest = { ...met, itemId: surface.itemId, surface };
      }
      const corner = host.getBoundingClientRect(); const hit = renderer.hitTest(corner.left + x, corner.top + y);
      if (hit?.depth !== undefined && (!nearest || hit.depth < nearest.t)) nearest = { t: hit.depth, cell: hit.cell ?? NO_CELL, itemId: hit.itemId, surface: surfaces.get(hit.itemId) ?? null };
      return nearest;
    };
    const placeAt = (view: View, size: ViewSize, met: Met, x: number, y: number): Vec => { const { o, d } = sightAt(view, x, y, size); return add(o, mul(d, met.t)); };
    return {
      box, meet, placeAt,
      /** Where the graph is first seen from. */
      from: () => openingDirection((scene?.surfaceMeshes ?? []).map((mesh) => mesh.positions), stretch),
      /** The point a click reads, or null when the place has no number. */
      read(view: View, size: ViewSize, met: Met, x: number, y: number): PickedPoint | null {
        const { itemId, surface } = met;
        if (surface) {
          const place = surfacePlace({ ...surface, domain: domainOf(surface), stretch }, met, sightAt(view, x, y, size), view, { x, y }, size);
          return place && { itemId, ...place, flat: null };
        }
        const at = placeAt(view, size, met, x, y); if (!scene) return null;
        const flat = readFlat({ document, parameters, conditionsOf: (id) => piecewiseConditions?.get(id), scene: scene.planarScene, itemId,
          at: { x: at[0], y: at[1] }, unitsPerPixel: unitsPerPixel(view, depthOf(view, at), size.height) });
        return flat && { itemId, x: flat.x, y: flat.y, flat };
      },
      /** The point as it is now: its place in the drawing and its text; null once its graph is gone or has no value there. */
      show(point: PickedPoint): { place: Vec; text: (digits?: number) => string; sentence: string } | null {
        if (point.flat) return { place: [point.x, point.y, 0], text: point.flat.text, sentence: point.flat.sentence };
        const surface = surfaces.get(point.itemId); if (!surface) return null; const domain = domainOf(surface);
        if (point.x < domain.xMin || point.x > domain.xMax || point.y < domain.yMin || point.y > domain.yMax) return null;
        const z = surfaceHeight(surface, point); if (!z) return null; const decimal = (value: number) => ({ value, status: 'exact' as const });
        return { place: [point.x, point.y, z.value * stretch], text: (digits = PTX_LABEL_DIGITS) => surfacePointText(point, z, digits),
          sentence: ptxRealTraceSentence({ dot: null, shown: { x: decimal(point.x), y: decimal(point.y), radius: z } }) };
      },
      /** Whether a surface stands before a place. */
      hidden(view: View, size: ViewSize, place: Vec, at: { x: number; y: number }) {
        const sight = sightAt(view, at.x, at.y, size); const away = Math.hypot(place[0] - sight.o[0], place[1] - sight.o[1], place[2] - sight.o[2]);
        return [...surfaces.values()].some((surface) => { const f = surface.f(); const met = f && meetDrawnNet(f, { domain: domainOf(surface), resolution: BEFORE_RESOLUTION }, sight, stretch); return met !== null && met.t < away - 0.02 * reachOf(box); });
      },
      middleOf: (itemId: string): Vec => middleOf(stretched(boxOf(scene, sceneViewport ?? viewport, itemId), stretch)),
    };
  }, [box, document, parameters, piecewiseConditions, scene, sceneViewport, stretch, surfaces, viewport]);
}
