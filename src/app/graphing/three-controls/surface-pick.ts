// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  defaultPtxSolverPort,
  graphValueAtPlace,
  ptxIsolateRealZeros,
  type GraphDrawnSurfaceGridV1,
  type GraphExpressionIR,
  type PtxPlaneFunction,
} from '../../../lib/graphing';
import { ptxShortestDecimal, ptxShownText, type PtxShown } from '../ptx/ptx-number-text';
import { ptxShownKnown } from '../ptx/ptx-real-trace';
import { depthOf, project, unitsPerPixel, type Sight, type Vec, type View, type ViewSize } from './view-camera';

// The point a click on a surface means (GRAPH-TRUTH1 T2). The picture is a net of small triangles, so its height is
// never the surface's own. Three steps:
//   1. where the line of sight meets the net that is drawn;
//   2. where it crosses z = f(x, y) itself, proved, within one cell of that net;
//   3. a number only when the two are the same place. The wall drawn across a break (z = tan x) is no part of the
//      surface, so a click on it selects the graph and reads nothing.
// Lengths along a line of sight are drawn lengths; places are in the graph's own numbers, before Height stretches z.

type Parameters = Readonly<Record<string, number>>;
type Box = { xMin: number; xMax: number; yMin: number; yMax: number };
/** Where the drawn net is met: how far along the line of sight, and the cell of the net. */
export type DrawnMeeting = { t: number; cell: Box };
/** A surface as it is drawn now. */
export type DrawnSurface = {
  z: GraphExpressionIR;
  parameters: Parameters;
  /** The part of the floor it covers. */
  domain: Box;
  /** How much Height stretches z. */
  stretch: number;
};

/** The renderer leaves out heights above this, so nothing is drawn there. */
const DRAWN_LIMIT = 1e8;
const ZERO = { mathJson: 0, freeSymbols: [] } as unknown as GraphExpressionIR;

/** f(x, y) with its guaranteed ranges, or null when it cannot be computed. */
export const surfaceFunction = (surface: Pick<DrawnSurface, 'z' | 'parameters'>) => defaultPtxSolverPort().planeFunction(surface.z, ZERO, surface.parameters);

const at = ({ o, d }: Sight, t: number): Vec => [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
/** The same line in the graph's own numbers. */
const unstretched = ({ o, d }: Sight, stretch: number): Sight => ({ o: [o[0], o[1], o[2] / stretch], d: [d[0], d[1], d[2] / stretch] });

/** The part of a line above the domain, from `from` on; null when it passes beside it. */
function over({ o, d }: Sight, domain: Box, from: number): [number, number] | null {
  let near = from; let far = Infinity;
  for (const [axis, low, high] of [[0, domain.xMin, domain.xMax], [1, domain.yMin, domain.yMax]] as const) {
    if (d[axis] === 0) { if (o[axis] < low || o[axis] > high) return null; continue; }
    const a = (low - o[axis]) / d[axis]; const b = (high - o[axis]) / d[axis];
    near = Math.max(near, Math.min(a, b)); far = Math.min(far, Math.max(a, b));
  }
  return near <= far ? [near, far] : null;
}

/**
 * Where a line of sight first meets the net the graphics card draws: `resolution` points a side, each cell cut into
 * the same two triangles, and no triangle where a corner has no height. The line is followed from cell to cell.
 */
export function meetDrawnNet(f: PtxPlaneFunction, grid: GraphDrawnSurfaceGridV1, drawnSight: Sight, stretch: number): DrawnMeeting | null {
  const { domain, resolution } = grid; const sight = unstretched(drawnSight, stretch); const { o, d } = sight;
  const range = over(sight, domain, 0); const cells = resolution - 1;
  if (!range || cells < 1) return null;
  const step = [(domain.xMax - domain.xMin) / cells, (domain.yMax - domain.yMin) / cells] as const;
  const low = [domain.xMin, domain.yMin] as const;
  const heights = new Map<number, number | undefined>();
  const height = (column: number, row: number) => {
    const key = row * resolution + column;
    if (!heights.has(key)) {
      const value = f(domain.xMin + column * step[0], domain.yMin + row * step[1]);
      heights.set(key, value !== undefined && Math.abs(value) <= DRAWN_LIMIT ? value : undefined);
    }
    return heights.get(key);
  };
  const start = at(sight, range[0]);
  const index = [0, 1].map((axis) => Math.min(cells - 1, Math.max(0, Math.floor((start[axis]! - low[axis]!) / step[axis]!)))) as [number, number];
  /** Where the line leaves the present cell along one axis. */
  const leaves = (axis: 0 | 1) => (d[axis] === 0 ? Infinity : (low[axis] + (index[axis] + (d[axis] > 0 ? 1 : 0)) * step[axis] - o[axis]) / d[axis]);
  for (let t = range[0]; ;) {
    const [column, row] = index; const until = Math.min(leaves(0), leaves(1), range[1]);
    const [a, b, c, e] = [height(column, row), height(column + 1, row), height(column + 1, row + 1), height(column, row + 1)];
    // Inside the cell, u and v go from 0 to 1 along x and y. Each triangle is a plane: a height at the corner (0, 0) and a rise along u and v.
    const u = (s: number) => (o[0] + d[0] * s - low[0]) / step[0] - column; const v = (s: number) => (o[1] + d[1] * s - low[1]) / step[1] - row;
    let met = Infinity;
    const meet = (riseU: number, riseV: number, holds: (side: number) => boolean) => {
      const s = (a! + riseU * u(0) + riseV * v(0) - o[2]) / (d[2] - riseU * d[0] / step[0] - riseV * d[1] / step[1]);
      const slack = 1e-9 * (1 + Math.abs(s));
      if (s >= t - slack && s <= until + slack && s < met && holds(u(s) - v(s))) met = s;
    };
    if (a !== undefined && b !== undefined && c !== undefined) meet(b - a, c - b, (side) => side >= -1e-9);
    if (a !== undefined && c !== undefined && e !== undefined) meet(c - e, e - a, (side) => side <= 1e-9);
    if (met < Infinity) {
      return { t: met, cell: { xMin: low[0] + column * step[0], xMax: low[0] + (column + 1) * step[0], yMin: low[1] + row * step[1], yMax: low[1] + (row + 1) * step[1] } };
    }
    if (until >= range[1]) return null;
    const axis = leaves(0) <= leaves(1) ? 0 : 1;
    index[axis] += d[axis] > 0 ? 1 : -1; t = until;
    if (index[axis] < 0 || index[axis] >= cells) return null;
  }
}

function replaced(node: unknown, values: Readonly<Record<string, unknown>>): unknown {
  if (typeof node === 'string') return Object.hasOwn(values, node) ? values[node] : node;
  return Array.isArray(node) ? node.map((child, index) => (index === 0 ? child : replaced(child, values))) : node;
}

/** Every place the line of sight crosses the surface itself, no further than `reach` from `from`: as distances from `from`. */
function crossings(surface: DrawnSurface, sight: Sight, from: number, reach: number): number[] {
  const { z, parameters } = surface; const start = at(sight, from);
  let along = 't'; while (z.freeSymbols.includes(along) || along in parameters) along += '1';
  const line = (axis: 0 | 1 | 2) => ['Add', start[axis], ['Multiply', sight.d[axis], along]];
  const gap = defaultPtxSolverPort().realFunction({ freeSymbols: [...z.freeSymbols.filter((name) => name !== 'x' && name !== 'y'), along],
    mathJson: ['Add', line(2), ['Negate', replaced(z.mathJson, { x: line(0), y: line(1) })]] } as unknown as GraphExpressionIR, along, parameters);
  return (gap && ptxIsolateRealZeros(gap, -reach, reach, { budget: 1500 })?.zeros.map((zero) => zero.x)) ?? [];
}

/** Whether f is proved to have a value and no break anywhere in a box, looked at in ever smaller parts. */
function unbroken(f: PtxPlaneFunction, box: Box, depth = 5): boolean {
  const value = f.enclose?.(box).value;
  if (value?.defined === 2 && value.continuous) return true;
  if (!value || depth === 0) return false;
  const x = (box.xMin + box.xMax) / 2; const y = (box.yMin + box.yMax) / 2;
  return [{ ...box, xMax: x, yMax: y }, { ...box, xMin: x, yMax: y }, { ...box, xMax: x, yMin: y }, { ...box, xMin: x, yMin: y }]
    .every((part) => unbroken(f, part, depth - 1));
}

/**
 * The place on the surface that a drawn place stands for, or null when the picture is not the surface there. Its x
 * and y are the shortest decimals that stay within a pixel of the click, as for a traced point of a plane curve.
 */
export function surfacePlace(surface: DrawnSurface, drawn: DrawnMeeting, drawnSight: Sight, view: View, screen: { x: number; y: number }, size: ViewSize): { x: number; y: number } | null {
  const f = surfaceFunction(surface); if (!f) return null;
  const { domain, stretch } = surface; const { cell } = drawn; const sight = unstretched(drawnSight, stretch);
  // One cell of the net along the floor; straight down, no more than the drawing is wide.
  const reach = Math.min((cell.xMax - cell.xMin) / Math.abs(sight.d[0]), (cell.yMax - cell.yMin) / Math.abs(sight.d[1]),
    Math.hypot(domain.xMax - domain.xMin, domain.yMax - domain.yMin));
  const inside = (x: number, y: number) => x >= domain.xMin && x <= domain.xMax && y >= domain.yMin && y <= domain.yMax;
  const found = crossings(surface, sight, drawn.t, reach).map((away) => ({ away, place: at(sight, drawn.t + away) }))
    .filter(({ place }) => inside(place[0], place[1]))
    .sort((left, right) => Math.abs(left.away) - Math.abs(right.away))[0];
  if (!found) return null;
  const placeOf = (x: number, y: number) => { const z = f(x, y); return z === undefined ? null : project(view, [x, y, z * stretch], size); };
  const pixel = unitsPerPixel(view, depthOf(view, at(drawnSight, drawn.t)), size.height);
  if (Math.abs(found.away) > pixel && !unbroken(f, cell)) return null;
  const [x, y] = found.place;
  for (const share of [0.5, 0.05, 0.005, 0.0005]) {
    const near = { x: ptxShortestDecimal(x, share * pixel), y: ptxShortestDecimal(y, share * pixel) };
    const shown = inside(near.x, near.y) ? placeOf(near.x, near.y) : null;
    if (shown && Math.hypot(shown.x - screen.x, shown.y - screen.y) <= 1) return near;
  }
  return placeOf(x, y) ? { x, y } : null;
}

/** z = f(x, y) at a place, as well as it is known; null where the surface has no value. */
export function surfaceHeight(surface: Pick<DrawnSurface, 'z' | 'parameters'>, place: { x: number; y: number }): PtxShown | null {
  const known = graphValueAtPlace(surface.z, place, surface.parameters);
  return known && ptxShownKnown(known, false);
}

/** "(0.72, −1.58, −0.0121373…)" */
export function surfacePointText(place: { x: number; y: number }, z: PtxShown, digits?: number) {
  const decimal = (value: number) => ptxShownText({ value, status: 'exact' }, digits);
  return `(${decimal(place.x)}, ${decimal(place.y)}, ${ptxShownText(z, digits)})`;
}
