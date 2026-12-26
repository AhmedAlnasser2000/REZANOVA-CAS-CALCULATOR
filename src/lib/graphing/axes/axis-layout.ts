// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphAxisNumberV3, GraphGridPolicyV1, GraphGridSceneV3, GraphGridStrokeV3, GraphViewportV1 } from '../contracts';
import { fadedNumbers, numberedAxis, NUMBER_WIDTH, textWidth, type AxisNumber } from './axis-numbers';
import { finerStep, linesBetween, type AxisStep } from './exact-lines';
import { polarScene } from './polar-lines';
import type { AxisUnits } from './units';

export type AxisSize = { readonly width: number; readonly height: number };
/** Units of the graph for each CSS pixel. */
export type AxisScale = { readonly x: number; readonly y: number };
/** A box in CSS pixels from the picture's upper left corner. */
export type AxisCover = { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number };
export type AxisInput = {
  readonly viewport: GraphViewportV1;
  readonly size: AxisSize;
  readonly policy: GraphGridPolicyV1;
  readonly units: AxisUnits;
  /** From `steadyScale`, so that moving never looks like zooming. */
  readonly scale: AxisScale;
  /** Parts of the picture that something else covers, such as a button: no number goes there. */
  readonly covered?: readonly AxisCover[];
  /** Zooming with motion allowed: the numbers get their shares for the fade. */
  readonly zooming?: boolean;
};

const EDGE = 6;
/** The baseline of numbers along the top and the bottom edge, and the height of a digit above it. */
const TOP = 15;
const BOTTOM = 7;
const DIGIT = 9;
/** How far the digits of a power stand above the others. */
const RAISED = 3;
const clamp = (value: number, least: number, most: number) => Math.max(least, Math.min(most, value));

export const zoomName = ({ x, y }: AxisScale) => `${x}|${y}`;

/** The distance from a number to the next double. */
const nextDouble = (value: number) => 2 ** (Math.floor(Math.log2(Math.max(Math.abs(value), 1e-290))) - 52);

/**
 * The scale of a view. The two ends of a view that only moved are rounded anew each time, so its width can differ in the
 * last digits, and very close in by much more. Within what rounding explains, the scale stays the one it was.
 */
export function steadyScale(previous: AxisScale | null, { xMin, xMax, yMin, yMax }: GraphViewportV1, { width, height }: AxisSize): AxisScale {
  const steady = (was: number | undefined, least: number, most: number, pixels: number) => {
    const now = (most - least) / pixels; const rounding = 4 * nextDouble(Math.max(Math.abs(least), Math.abs(most))) / pixels;
    return was !== undefined && Math.abs(now - was) <= rounding ? was : now;
  };
  const x = steady(previous?.x, xMin, xMax, width); const y = steady(previous?.y, yMin, yMax, height);
  return previous && x === previous.x && y === previous.y ? previous : { x, y };
}

/** Where a number stands in a view: its left end and its baseline. Numbers wait at the nearest edge for an axis out of view. */
export function placeAxisNumber(
  { stands, value, width }: Pick<GraphAxisNumberV3, 'stands' | 'value' | 'width'>, viewport: GraphViewportV1, size: AxisSize,
): { left: number; base: number } {
  if (typeof stands === 'object') return { left: stands.x, base: stands.y };
  const across = (x: number) => (x - viewport.xMin) / (viewport.xMax - viewport.xMin) * size.width;
  const down = (y: number) => (viewport.yMax - y) / (viewport.yMax - viewport.yMin) * size.height;
  const row = clamp(down(0) + 17, TOP, size.height - BOTTOM);
  if (stands === 'origin') return { left: clamp(across(0) - 7 - width, EDGE, size.width - EDGE - width), base: row };
  // A number whose line is near the edge is kept inside the picture, not cut in half by it (OFFLINE1 decision 20, G).
  if (stands === 'x') return { left: clamp(across(value), EDGE + width / 2, size.width - EDGE - width / 2) - width / 2, base: row };
  return { left: clamp(across(0) - 7, EDGE + width, size.width - EDGE) - width, base: clamp(down(value) + 4, TOP, size.height - BOTTOM) };
}

const stepMark = ({ m, e, q, pi }: AxisStep) => `${m}e${e}${pi ? `π/${q}` : ''}`;

function cartesianScene({ viewport, size, policy, units, scale, zooming }: AxisInput): GraphGridSceneV3 {
  const { xMin, xMax, yMin, yMax } = viewport; const { width, height } = size;
  const across = (x: number) => (x - xMin) / (xMax - xMin) * width; const down = (y: number) => (yMax - y) / (yMax - yMin) * height;
  const x = numberedAxis(xMin, xMax, scale.x, units.x, true); const y = numberedAxis(yMin, yMax, scale.y, units.y, false);
  const strokes: GraphGridStrokeV3[] = [];
  const upright = (value: number, role: GraphGridStrokeV3['role']) => { const at = across(value); strokes.push({ role, points: [at, 0, at, height] }); };
  const level = (value: number, role: GraphGridStrokeV3['role']) => { const at = down(value); strokes.push({ role, points: [0, at, width, at] }); };
  if (policy.minor) {
    const on = (axis: typeof x) => new Set(axis.lines.map((line) => line.value));
    const ofX = on(x); const ofY = on(y);
    for (const { value } of linesBetween(xMin, xMax, finerStep(x.step), 700)) if (!ofX.has(value)) upright(value, 'minor');
    for (const { value } of linesBetween(yMin, yMax, finerStep(y.step), 700)) if (!ofY.has(value)) level(value, 'minor');
  }
  if (policy.major) {
    for (const { value } of x.lines) upright(value, value === 0 ? 'axis' : 'major');
    for (const { value } of y.lines) level(value, value === 0 ? 'axis' : 'major');
  }
  const mark = `${stepMark(x.step)}|${stepMark(y.step)}`;
  if (!policy.axisNumbers) return { version: 3, kind: 'cartesian', strokes, numbers: [], mark, zoom: zoomName(scale) };

  // One 0 where the axes meet. An axis out of view leaves the 0 to the other one.
  const meet = xMin < 0 && xMax > 0 && yMin < 0 && yMax > 0; const numbers: GraphAxisNumberV3[] = [];
  if (meet) numbers.push({ key: 'origin', text: '0', faint: 0, width: NUMBER_WIDTH, stands: 'origin', value: 0, shown: true, share: 1 });
  const row = placeAxisNumber({ stands: 'x', value: 0, width: 0 }, viewport, size).base;
  const add = (stands: 'x' | 'y', { number, shown, share }: { number: AxisNumber; shown: boolean; share?: number }) => {
    const entry: GraphAxisNumberV3 = { key: `${stands}:${number.key}`, text: number.text, faint: number.faint, width: textWidth(number.text),
      stands, value: number.value, shown, ...(share === undefined ? {} : { share }) };
    // The numbers of the y axis leave before they reach the row of the x axis, so the two never meet, raised digits
    // included. Its 0 stands just above that row, and stays until the row reaches the lower edge.
    if (stands === 'y') {
      if (meet && number.value === 0) return;
      const { base } = placeAxisNumber(entry, viewport, size); if (Math.abs(base - row) < DIGIT + RAISED + (number.value === 0 ? 0.5 : 3)) return;
    }
    numbers.push(entry);
  };
  for (const [stands, axis, least, most, per, unit] of [['x', x, xMin, xMax, scale.x, units.x], ['y', y, yMin, yMax, scale.y, units.y]] as const) {
    if (zooming) for (const faded of fadedNumbers(axis, least, most, per, unit, stands === 'x')) add(stands, faded);
    else for (const number of axis.numbers) add(stands, { number, shown: true });
  }
  return { version: 3, kind: 'cartesian', strokes, numbers: withoutCrowding(numbers, viewport, size), mark, zoom: zoomName(scale) };
}

/**
 * Leaves out a number held inside the picture at its edge where another one stands, and a fading one where a settled one
 * does. The settled ones come first, so that they are the same with and without the fading ones.
 */
function withoutCrowding(numbers: readonly GraphAxisNumberV3[], viewport: GraphViewportV1, size: AxisSize): GraphAxisNumberV3[] {
  const placed = numbers.filter((number) => number.stands !== 'y').map((number) => {
    const { left } = placeAxisNumber(number, viewport, size);
    const own = number.stands === 'x' ? (number.value - viewport.xMin) / (viewport.xMax - viewport.xMin) * size.width - number.width / 2 : left;
    return { number, left, order: (Math.abs(own - left) > 1e-6 ? 1 : 0) + (number.shown ? 0 : 2) };
  }).sort((a, b) => a.order - b.order);
  const taken: (readonly [number, number])[] = []; const kept = new Set<GraphAxisNumberV3>();
  for (const { number, left } of placed) {
    const right = left + number.width; if (taken.some(([from, to]) => left - 8 < to && right + 8 > from)) continue;
    taken.push([left, right]); kept.add(number);
  }
  return numbers.filter((number) => number.stands === 'y' || kept.has(number));
}

/** The lines of the grid and the numbers of its axes, in CSS pixels, for one view. */
export function layOutAxes(input: AxisInput): GraphGridSceneV3 {
  const { x, y } = input.scale;
  // A view so wide or so narrow that its pixels have no size in the computer's numbers has no lines to count.
  if (input.policy.kind === 'none' || !(x > 0 && y > 0 && x < Infinity && y < Infinity)) return { version: 3, kind: 'none', strokes: [], numbers: [], mark: '', zoom: '' };
  const scene = input.policy.kind === 'polar' ? polarScene(input) : cartesianScene(input); const { covered, size, viewport } = input;
  if (!covered?.length) return scene;
  return { ...scene, numbers: scene.numbers.filter((number) => {
    const { left, base } = placeAxisNumber(number, viewport, size);
    return !covered.some((cover) => left < cover.right + 4 && left + number.width > cover.left - 4 && base - DIGIT < cover.bottom + 4 && base > cover.top - 4);
  }) };
}
