// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { GRAPH_FLAT_SIGHT_START, type GraphCameraStateV1, type GraphVector3V1 } from '../../../lib/graphing';

// The camera of a 3D graph, in plain numbers (GRAPH-TRUTH1 T2). z is up. It stands at
// target + dist · back(az, el), in the space that is drawn, where Height has already stretched z.

export type Vec = readonly [number, number, number];
/** The drawn extent of the graph along x, y and z. */
export type ViewBox = readonly [readonly [number, number], readonly [number, number], readonly [number, number]];
export type ViewSize = { readonly width: number; readonly height: number };
export type View = {
  readonly target: Vec;
  /** Where the camera stands around the z axis, and how far above the floor, in radians. */
  readonly az: number;
  readonly el: number;
  readonly dist: number;
  /** Without perspective: things keep their size however far away they are. */
  readonly flat: boolean;
  /** The tangent of half the angle seen from top to bottom. */
  readonly tan: number;
};
export type Sight = { readonly o: Vec; readonly d: Vec };

const POLE = Math.PI / 2;
/** Two directions closer than this are the same one; rounding in a saved view stays far below it. */
const SAME = 1e-6;

export const add = (a: Vec, b: Vec): Vec => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a: Vec, b: Vec): Vec => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const mul = (a: Vec, k: number): Vec => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a: Vec, b: Vec) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const length = (a: Vec) => Math.hypot(a[0], a[1], a[2]);
const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** Right, up and back (toward the camera). Right depends on `az` alone, so they are defined straight above too. */
export function basis({ az, el }: Pick<View, 'az' | 'el'>) {
  const [ca, sa, ce, se] = [Math.cos(az), Math.sin(az), Math.cos(el), Math.sin(el)];
  return { r: [-sa, ca, 0] as Vec, u: [-se * ca, -se * sa, ce] as Vec, b: [ce * ca, ce * sa, se] as Vec };
}
export const eye = (view: View): Vec => add(view.target, mul(basis(view).b, view.dist));
/** How far in front of the camera a point is. */
export const depthOf = (view: View, point: Vec) => dot(sub(eye(view), point), basis(view).b);
/** Drawn units per screen pixel at a depth. */
export const unitsPerPixel = (view: View, depth: number, height: number) => 2 * view.tan * (view.flat ? view.dist : depth) / height;

/** The line of sight through a screen pixel; `d` has length 1. Without perspective it starts far behind the camera. */
export function sightAt(view: View, x: number, y: number, { width, height }: ViewSize): Sight {
  const { r, u, b } = basis(view);
  const across = (2 * x - width) / height * view.tan; const above = (height - 2 * y) / height * view.tan;
  if (view.flat) {
    const start = add(eye(view), mul(b, GRAPH_FLAT_SIGHT_START * view.dist));
    return { o: add(start, add(mul(r, across * view.dist), mul(u, above * view.dist))), d: mul(b, -1) };
  }
  const d = add(mul(b, -1), add(mul(r, across), mul(u, above)));
  return { o: eye(view), d: mul(d, 1 / length(d)) };
}

/** Where a point is on the screen, and how far in front of the camera. */
export function project(view: View, point: Vec, { width, height }: ViewSize) {
  const { r, u } = basis(view); const from = sub(point, eye(view)); const depth = depthOf(view, point);
  const scale = 1 / unitsPerPixel(view, depth, height);
  return { x: width / 2 + dot(from, r) * scale, y: height / 2 - dot(from, u) * scale, depth };
}

/** Turns about a point, which keeps its place on the screen. */
export function turn(view: View, pivot: Vec, dAz: number, dEl: number): View {
  const from = basis(view); const offset = sub(eye(view), pivot);
  const next = { ...view, az: view.az + dAz, el: clamp(view.el + dEl, -POLE, POLE) };
  const to = basis(next);
  const at = add(pivot, add(add(mul(to.r, dot(offset, from.r)), mul(to.u, dot(offset, from.u))), mul(to.b, dot(offset, from.b))));
  return { ...next, target: sub(at, mul(to.b, view.dist)) };
}

/** Moves the picture by pixels: a point at `depth` stays exactly under the hand. */
export function move(view: View, dx: number, dy: number, depth: number, height: number): View {
  const { r, u } = basis(view); const units = unitsPerPixel(view, depth, height);
  return { ...view, target: add(view.target, add(mul(r, -dx * units), mul(u, dy * units))) };
}

/** Zooms by a factor (below 1 is closer) about a point, which keeps its place on the screen. */
export function zoom(view: View, factor: number, anchor: Vec, [nearest, farthest]: readonly [number, number]): View {
  const dist = clamp(view.dist * factor, nearest, farthest);
  return { ...view, dist, target: add(anchor, mul(sub(view.target, anchor), dist / view.dist)) };
}

/** Looks around from where the camera stands. */
export function look(view: View, dAz: number, dEl: number): View {
  const next = { ...view, az: view.az + dAz, el: clamp(view.el + dEl, -POLE, POLE) };
  return { ...next, target: sub(eye(view), mul(basis(next).b, view.dist)) };
}

/** Walks forward, to the right and up, in drawn units. */
export function walk(view: View, forward: number, right: number, up: number): View {
  const { r, b } = basis(view);
  return { ...view, target: add(view.target, add(add(mul(b, -forward), mul(r, right)), [0, 0, up])) };
}

export const cornersOf = (box: ViewBox): Vec[] => [0, 1, 2, 3, 4, 5, 6, 7]
  .map((n) => [box[0][n & 1]!, box[1][(n >> 1) & 1]!, box[2][(n >> 2) & 1]!]);
export const middleOf = (box: ViewBox): Vec => [(box[0][0] + box[0][1]) / 2, (box[1][0] + box[1][1]) / 2, (box[2][0] + box[2][1]) / 2];
/** The longest side of the box. */
export const reachOf = (box: ViewBox) => Math.max(...box.map(([low, high]) => high - low), Number.MIN_VALUE);

/** The shorter and the longer side of the floor, without the height. */
export function floorOf([[xMin, xMax], [yMin, yMax]]: ViewBox): readonly [number, number] {
  const [x, y] = [xMax - xMin, yMax - yMin]; const long = Math.max(x, y, Number.MIN_VALUE); return [Math.min(x, y) || long, long];
}

/** The view from a direction that shows the whole box, its corners inside `share` of the picture. */
export function fit(box: ViewBox, az: number, el: number, size: ViewSize, lens: Pick<View, 'flat' | 'tan'>, share = 0.86): View {
  const view = { target: middleOf(box), az, el, flat: lens.flat, tan: lens.tan }; const corners = cornersOf(box); const reach = reachOf(box);
  const inside = (dist: number) => corners.every((corner) => {
    const at = project({ ...view, dist }, corner, size);
    return at.depth > 0 && Math.abs(2 * at.x / size.width - 1) <= share && Math.abs(2 * at.y / size.height - 1) <= share;
  });
  let low = reach * 1e-3; let high = reach * 1e4;
  for (let step = 0; step < 60; step += 1) { const middle = Math.sqrt(low * high); if (inside(middle)) high = middle; else low = middle; }
  return { ...view, dist: high };
}

/** Between two views, turning the short way round. */
export function between(from: View, to: View, t: number): View {
  const mix = (a: number, b: number) => a + (b - a) * t;
  const turned = Math.atan2(Math.sin(to.az - from.az), Math.cos(to.az - from.az));
  return { ...to, target: [mix(from.target[0], to.target[0]), mix(from.target[1], to.target[1]), mix(from.target[2], to.target[2])],
    az: from.az + turned * t, el: mix(from.el, to.el), dist: Math.exp(mix(Math.log(from.dist), Math.log(to.dist))) };
}

export type ViewSide = 'top' | 'bottom' | 'front' | 'back' | 'right' | 'left';
/** The six straight views: where the camera stands. */
export const SIDES: Readonly<Record<ViewSide, readonly [number, number]>> = {
  top: [-POLE, POLE], bottom: [-POLE, -POLE], front: [-POLE, 0], back: [POLE, 0], right: [0, 0], left: [Math.PI, 0],
};
export const OPPOSITE: Readonly<Record<ViewSide, ViewSide>> = { top: 'bottom', bottom: 'top', front: 'back', back: 'front', right: 'left', left: 'right' };
/**
 * The direction of the first view: over the same corner of the floor as a new graph's saved camera (8, −10, 8), and low
 * enough, at 14.4°, to show the horizon and the sky (APP-FRAME1 F3b).
 */
export const FIRST_DIRECTION = [Math.atan2(-10, 8), Math.atan2(0.42 * 8, 1.02 * Math.hypot(8, 10))] as const;

/** How large a cloud of points looks from a direction: 0 for a plane seen from its edge, and for any plane exactly as steeply as it is seen. */
function sizeSeen(cloud: Float64Array, stretch: number, az: number, el: number) {
  const { r, u } = basis({ az, el }); let [n, x, y, xx, xy, yy] = [0, 0, 0, 0, 0, 0];
  for (let at = 0; at + 2 < cloud.length; at += 3) {
    const point: Vec = [cloud[at]!, cloud[at + 1]!, cloud[at + 2]! * stretch]; const a = dot(point, r); const b = dot(point, u); if (!Number.isFinite(a + b)) continue;
    n += 1; const [da, db] = [a - x, b - y]; x += da / n; y += db / n; xx += da * (a - x); xy += da * (b - y); yy += db * (b - y);
  }
  return Math.sqrt(Math.max(0, xx * yy - xy * xy));
}
/** How a cloud of points rises along x and along y: the plane nearest to it, by least squares. */
function slopeOf(cloud: Float64Array, stretch: number): readonly [number, number] {
  let [n, x, y, z, xx, xy, yy, xz, yz] = [0, 0, 0, 0, 0, 0, 0, 0, 0];
  for (let at = 0; at + 2 < cloud.length; at += 3) {
    const [px, py, pz] = [cloud[at]!, cloud[at + 1]!, cloud[at + 2]! * stretch]; if (!Number.isFinite(px + py + pz)) continue;
    n += 1; const [dx, dy, dz] = [px - x, py - y, pz - z]; x += dx / n; y += dy / n; z += dz / n;
    xx += dx * (px - x); xy += dx * (py - y); yy += dy * (py - y); xz += dx * (pz - z); yz += dy * (pz - z);
  }
  const whole = xx * yy - xy * xy; return whole > 0 ? [(xz * yy - yz * xy) / whole, (yz * xx - xz * xy) / whole] : [0, 0];
}
/**
 * Where a graph is first seen from: the usual direction. Every direction lies in some plane, which it shows as a line,
 * and near it others, such as z = x, as a narrow strip. Where a surface is seen from its edge there (under a third of what
 * a turn about z can show of it), the graph is seen from the nearest direction, in steps of 30°, that does at least half
 * as well as the best one for the surface it shows worst, and that shows the lit upper side of such surfaces if one does.
 */
export function openingDirection(clouds: readonly Float64Array[], stretch: number): readonly [number, number] {
  const [az, el] = FIRST_DIRECTION; const turns = [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6].map((step) => az + step * Math.PI / 6);
  // For each surface, what each direction shows of it, as a share of the most that one shows.
  const surfaces = clouds.map((cloud) => { const seen = turns.map((turned) => sizeSeen(cloud, stretch, turned, el)); const most = Math.max(...seen); return { cloud, shares: seen.map((size) => most > 0 ? size / most : 1) }; });
  const thin = surfaces.filter(({ shares }) => shares[0]! < 1 / 3); if (thin.length === 0) return FIRST_DIRECTION;
  const worst = turns.map((_, at) => Math.min(...surfaces.map(({ shares }) => shares[at]!))); const best = Math.max(...worst);
  const wide = turns.filter((_, at) => worst[at]! >= best / 2); const slopes = thin.map(({ cloud }) => slopeOf(cloud, stretch));
  return [wide.find((turned) => slopes.every(([a, b]) => dot(basis({ az: turned, el }).b, [-a, -b, 1]) > 0)) ?? wide[0]!, el];
}

const looksFrom = ({ az, el }: Pick<View, 'az' | 'el'>, [toAz, toEl]: readonly [number, number]) => (
  Math.abs(el - toEl) < SAME && Math.cos(az - toAz) > 1 - SAME * SAME);
export const isFrom = (view: View, side: ViewSide) => looksFrom(view, SIDES[side]);

const toVec = ({ x, y, z }: GraphVector3V1): Vec => [x, y, z];
const toPoint = ([x, y, z]: Vec): GraphVector3V1 => ({ x, y, z });

/** What a saved graph may hold as the height of a picture without perspective. */
const SAVED_SCALE = [1e-9, 1_000_000] as const;

/** The view a saved camera shows. */
export function viewOfCamera(camera: GraphCameraStateV1): View {
  const target = toVec(camera.target); const offset = sub(toVec(camera.position), target);
  const tan = Math.tan(camera.perspectiveFovDegrees * Math.PI / 360); const away = Math.max(length(offset), Number.MIN_VALUE);
  const flat = camera.projection === 'orthographic'; const wide = camera.orthographicScale / (2 * tan);
  // At its limit the saved height only says "at least this much"; the camera's own distance says how much.
  const dist = !flat ? away : camera.orthographicScale >= SAVED_SCALE[1] ? Math.max(wide, away) : camera.orthographicScale <= SAVED_SCALE[0] ? Math.min(wide, away) : wide;
  const el = Math.asin(clamp(offset[2] / away, -1, 1)); const level = Math.hypot(offset[0], offset[1]);
  // Straight above or below, only the picture's up says how it is turned.
  const az = level > SAME * away ? Math.atan2(offset[1], offset[0])
    : el > 0 ? Math.atan2(-camera.up.y, -camera.up.x) : Math.atan2(camera.up.y, camera.up.x);
  return { target, az, el: level > SAME * away ? el : Math.sign(el) * POLE, dist, flat, tan };
}

/** The saved form of a view. Both lenses are saved for the same picture, so changing the lens keeps its size. */
export function cameraOfView(view: View): GraphCameraStateV1 {
  const orientation = isFrom(view, 'top') ? 'top' : isFrom(view, 'front') ? 'front' : isFrom(view, 'right') ? 'right'
    : looksFrom(view, FIRST_DIRECTION) ? 'isometric' : 'free';
  return { version: 1, projection: view.flat ? 'orthographic' : 'perspective', orientation,
    position: toPoint(eye(view)), target: toPoint(view.target), up: toPoint(basis(view).u),
    perspectiveFovDegrees: Math.round(Math.atan(view.tan) * 360 / Math.PI * 1e9) / 1e9,
    orthographicScale: clamp(2 * view.tan * view.dist, ...SAVED_SCALE) };
}
/** The camera that draws a view, which has no limits. */
export const drawnCamera = (view: View, saved = cameraOfView(view)): GraphCameraStateV1 => ({ ...saved, orthographicScale: 2 * view.tan * view.dist });
