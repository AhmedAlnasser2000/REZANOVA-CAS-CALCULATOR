// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphViewportV1 } from '../../lib/graphing';

/**
 * Fingers (and a mouse) on a graph view: OFFLINE1 phone pass, docs/architecture/app-shell/offline1-spec.md §6.
 * One pointer pans; two pan by the point between them and pinch-zoom about it. Positions are in the view's own pixels.
 * When a finger is added or lifted the gesture starts a new segment from where the view is now, so the view never
 * jumps. A gesture that ever had two fingers down, or moved, ends without a tap.
 */

export interface GesturePoint {
  readonly x: number;
  readonly y: number;
}

export interface GestureFrame {
  /** Since the segment began: the move of the point between the fingers, and the pinch (above 1 is apart, zoom in). */
  readonly dx: number;
  readonly dy: number;
  readonly scale: number;
  /** Where the segment began: the point the pinch zooms about. */
  readonly originX: number;
  readonly originY: number;
  /** Since the previous move, for views that apply small steps (the 3D camera). */
  readonly stepX: number;
  readonly stepY: number;
  readonly stepScale: number;
  readonly pointers: number;
}

interface Measure {
  readonly centroid: GesturePoint;
  readonly spread: number;
}

/** A pinch never zooms by more than this per segment, so a jittery finger cannot fling the view away. */
const MAX_SEGMENT_SCALE = 40;

function measure(points: Iterable<GesturePoint>): Measure | null {
  const list = [...points];
  if (list.length === 0) return null;
  const centroid = {
    x: list.reduce((sum, point) => sum + point.x, 0) / list.length,
    y: list.reduce((sum, point) => sum + point.y, 0) / list.length,
  };
  const spread = list.length < 2 ? 0
    : list.reduce((sum, point) => sum + Math.hypot(point.x - centroid.x, point.y - centroid.y), 0) / list.length;
  return { centroid, spread };
}

function ratio(now: number, before: number) {
  if (!(now > 0) || !(before > 0)) return 1;
  return Math.min(MAX_SEGMENT_SCALE, Math.max(1 / MAX_SEGMENT_SCALE, now / before));
}

export class GraphPointerGesture {
  private readonly points = new Map<number, GesturePoint>();
  private start: Measure | null = null;
  private last: Measure | null = null;
  /** Two fingers were down at some point of this gesture. */
  multiTouch = false;

  get count(): number {
    return this.points.size;
  }

  has(pointerId: number): boolean {
    return this.points.has(pointerId);
  }

  down(pointerId: number, point: GesturePoint): void {
    if (this.points.size === 0) this.multiTouch = false;
    this.points.set(pointerId, point);
    if (this.points.size > 1) this.multiTouch = true;
    this.rebase();
  }

  move(pointerId: number, point: GesturePoint): GestureFrame | null {
    if (!this.points.has(pointerId)) return null;
    this.points.set(pointerId, point);
    const now = measure(this.points.values());
    const start = this.start; const last = this.last;
    if (!now || !start || !last) return null;
    this.last = now;
    const pinching = this.points.size > 1;
    return {
      dx: now.centroid.x - start.centroid.x,
      dy: now.centroid.y - start.centroid.y,
      scale: pinching ? ratio(now.spread, start.spread) : 1,
      originX: start.centroid.x,
      originY: start.centroid.y,
      stepX: now.centroid.x - last.centroid.x,
      stepY: now.centroid.y - last.centroid.y,
      stepScale: pinching ? ratio(now.spread, last.spread) : 1,
      pointers: this.points.size,
    };
  }

  /** Returns how many pointers are still down. */
  up(pointerId: number): number {
    this.points.delete(pointerId);
    this.rebase();
    return this.points.size;
  }

  reset(): void {
    this.points.clear();
    this.start = null;
    this.last = null;
    this.multiTouch = false;
  }

  private rebase() {
    this.start = measure(this.points.values());
    this.last = this.start;
  }
}

/** A finger or a stylus: no hover and no extra buttons, so a press on a curve traces and a drag in 3D orbits. */
export function isFinger(pointerType: string): boolean {
  return pointerType === 'touch' || pointerType === 'pen';
}

type Size = { readonly width: number; readonly height: number };

/** The distance from a number to the next double. */
const nextDouble = (value: number) => 2 ** (Math.floor(Math.log2(Math.max(Math.abs(value), 1e-290))) - 52);
/** The widest a view may get: its ends, and the distance between them, stay ordinary numbers. */
const WIDEST = 1e300;

/**
 * How far `base` can be zoomed in about the view pixel (x, y): until one pixel is as small as the step between two
 * neighbouring numbers of the computer. Any closer, different points of a curve would get the same number.
 */
export function mostZoom(base: GraphViewportV1, x: number, y: number, size: Size): number {
  const along = (least: number, most: number, ratio: number, pixels: number) => {
    const span = most - least; const middle = least + ratio * span; const width = Math.max(1, pixels);
    // The picture still shows `width` steps to each side of the point, and those are the numbers that must differ.
    const step = nextDouble(Math.abs(middle) + width * nextDouble(middle));
    return span / width / step;
  };
  return Math.max(1, Math.min(
    along(base.xMin, base.xMax, x / Math.max(1, size.width), size.width),
    along(base.yMin, base.yMax, 1 - y / Math.max(1, size.height), size.height)));
}

/** The view scaled by `wished` (above 1 zooms in) about the view pixel (x, y), which stays put; never beyond `mostZoom`. */
export function zoomViewport(base: GraphViewportV1, wished: number, x: number, y: number, size: Size): GraphViewportV1 {
  const least = Math.max(base.xMax - base.xMin, base.yMax - base.yMin, Math.abs(base.xMin), Math.abs(base.xMax), Math.abs(base.yMin), Math.abs(base.yMax)) / WIDEST;
  const scale = Math.max(Math.min(1, least), Math.min(wished, mostZoom(base, x, y, size)));
  const xRatio = x / Math.max(1, size.width); const yRatio = y / Math.max(1, size.height);
  const centerX = base.xMin + xRatio * (base.xMax - base.xMin);
  const centerY = base.yMax - yRatio * (base.yMax - base.yMin);
  const xSpan = (base.xMax - base.xMin) / scale; const ySpan = (base.yMax - base.yMin) / scale;
  return { coordinateSystem: base.coordinateSystem,
    xMin: centerX - xRatio * xSpan, xMax: centerX + (1 - xRatio) * xSpan,
    yMin: centerY - (1 - yRatio) * ySpan, yMax: centerY + yRatio * ySpan };
}

/**
 * The same limit for a view that did not come from zooming, such as Auto-Fit on a flat curve far from 0: a side that is
 * too narrow for its numbers gets wider about its middle. A view within the limit comes back as it is.
 */
export function withinZoomLimit(view: GraphViewportV1, size: Size): GraphViewportV1 {
  const side = (least: number, most: number, pixels: number): readonly [number, number] | null => {
    const step = nextDouble(least < 0 && most > 0 ? 0 : Math.min(Math.abs(least), Math.abs(most))); const wide = Math.max(1, pixels) * step;
    // Both ends are rounded, so a view at the limit may be two steps short.
    if (most - least >= wide - 2 * step) return null;
    const middle = least + (most - least) / 2; return [middle - wide / 2, middle + wide / 2];
  };
  const x = side(view.xMin, view.xMax, size.width); const y = side(view.yMin, view.yMax, size.height); if (!x && !y) return view;
  return { ...view, ...(x ? { xMin: x[0], xMax: x[1] } : {}), ...(y ? { yMin: y[0], yMax: y[1] } : {}) };
}

/** The view moved with a finger that moved (dx, dy) view pixels. */
export function panViewport(base: GraphViewportV1, dx: number, dy: number, size: Size): GraphViewportV1 {
  const xShift = -dx / Math.max(1, size.width) * (base.xMax - base.xMin);
  const yShift = dy / Math.max(1, size.height) * (base.yMax - base.yMin);
  return { coordinateSystem: base.coordinateSystem,
    xMin: base.xMin + xShift, xMax: base.xMax + xShift,
    yMin: base.yMin + yShift, yMax: base.yMax + yShift };
}

/** The view a gesture segment has reached from `base`: zoomed about where the pinch began, then moved with it. */
export function gestureViewport(base: GraphViewportV1, frame: GestureFrame, size: Size): GraphViewportV1 {
  const zoomed = frame.scale === 1 ? base : zoomViewport(base, frame.scale, frame.originX, frame.originY, size);
  return panViewport(zoomed, frame.dx, frame.dy, size);
}
