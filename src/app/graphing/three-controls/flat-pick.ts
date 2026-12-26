// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphDocumentV4, SampledSceneRuntimeV2 } from '../../../lib/graphing';
import { graphComplexValuePart, hitTestGraphScene } from '../graph-hit-testing';
import { ptxShortestDecimal, ptxShownText } from '../ptx/ptx-number-text';
import { ptxParameterSpan, ptxRealRefiners, ptxRealTraceSentence, ptxRealTraceText, ptxRefineRealTrace, ptxTypedPoint } from '../ptx/ptx-real-trace';
import { ptxRegionAt, ptxRegions } from '../ptx/ptx-region-trace';

export type FlatReading = { x: number; y: number; text: (digits?: number) => string; sentence: string };

/** A square picture of the floor around the click, at the scale the click sees it: a plane graph like any other. */
const SIDE = 1024;

/** Reads a curve, a point or a region drawn on the floor of a 3D graph as a 2D graph reads it; null when it has no such reading. */
export function readFlat(input: {
  document: GraphDocumentV4 | null;
  parameters: Readonly<Record<string, number>>;
  conditionsOf: Parameters<typeof ptxRealRefiners>[2];
  scene: SampledSceneRuntimeV2;
  itemId: string;
  at: { x: number; y: number };
  unitsPerPixel: number;
}): FlatReading | null {
  const { document, parameters, scene, itemId, at, unitsPerPixel } = input; const half = SIDE / 2 * unitsPerPixel; const size = { width: SIDE, height: SIDE };
  const viewport = { coordinateSystem: 'cartesian' as const, xMin: at.x - half, xMax: at.x + half, yMin: at.y - half, yMax: at.y + half };
  const target = hitTestGraphScene({ scene, viewport, size, screen: { x: SIDE / 2, y: SIDE / 2 }, maximumDistancePixels: 28, itemId });
  if (target && graphComplexValuePart(target.pathId) === null) {
    const refiner = ptxRealRefiners(document, parameters, input.conditionsOf).get(itemId); const path = scene.paths.find((entry) => entry.pathId === target.pathId);
    const point = target.kind === 'point' ? ptxTypedPoint(refiner, target.world) : ptxRefineRealTrace(refiner, itemId, target.world, viewport, size, [],
      target.parameterValue === undefined ? undefined : { value: target.parameterValue, span: ptxParameterSpan(path?.parameterValues) }, undefined, target.pathId);
    return { x: point.x, y: point.y, text: (digits) => ptxRealTraceText(point, digits), sentence: ptxRealTraceSentence(point) };
  }
  const [x, y] = [ptxShortestDecimal(at.x, unitsPerPixel / 2), ptxShortestDecimal(at.y, unitsPerPixel / 2)];
  const region = ptxRegionAt(ptxRegions(document, parameters).filter((entry) => entry.itemId === itemId), x, y);
  const decimal = (value: number, digits?: number) => ptxShownText({ value, status: 'exact' }, digits);
  return region ? { x, y, text: (digits) => `(${decimal(x, digits)}, ${decimal(y, digits)}) · ${region.text}`, sentence: 'Checked numerically, not proved.' } : null;
}
