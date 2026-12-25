// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphViewportV1 } from '../../lib/graphing';

// Equal axes: one unit is the same number of pixels along x and y, so circles
// are round. Zoom and pan are uniform already; only resize, mode changes and
// content fitting need to re-square the viewport.

export type GraphPaneSize = { width: number; height: number };

const TOLERANCE = 0.002;
const MIN_PANE_PIXELS = 40;

/** False for a pane too small to measure (hidden, collapsing, or not laid out yet). */
export function isMeasurableGraphPane(size: GraphPaneSize | null): size is GraphPaneSize {
  return size !== null && size.width >= MIN_PANE_PIXELS && size.height >= MIN_PANE_PIXELS;
}

function unitsPerPixel(viewport: GraphViewportV1, size: GraphPaneSize) {
  return { x: (viewport.xMax - viewport.xMin) / size.width, y: (viewport.yMax - viewport.yMin) / size.height };
}

/** How far the units of the two axes differ, as a share of the coarser one. */
function offSquare(viewport: GraphViewportV1, size: GraphPaneSize) {
  const scale = unitsPerPixel(viewport, size); return Math.abs(scale.x - scale.y) / Math.max(scale.x, scale.y);
}

/**
 * Whether the view is square, or as square as it gets: at the closest zoom its ends are rounded to the computer's
 * numbers, and on a low graph one step between them is more than the tolerance.
 */
export function isSquareGraphViewport(viewport: GraphViewportV1, size: GraphPaneSize) {
  const off = offSquare(viewport, size);
  return off <= TOLERANCE || offSquare(squareGraphViewport(viewport, size), size) >= off;
}

/**
 * The viewport with equal units per pixel: it keeps the centre and the coarser
 * scale, so nothing that was visible is cropped (a wider window shows more).
 */
export function squareGraphViewport(viewport: GraphViewportV1, size: GraphPaneSize): GraphViewportV1 {
  const scale = unitsPerPixel(viewport, size);
  const units = Math.max(scale.x, scale.y);
  const centerX = (viewport.xMin + viewport.xMax) / 2; const centerY = (viewport.yMin + viewport.yMax) / 2;
  const halfX = units * size.width / 2; const halfY = units * size.height / 2;
  return { ...viewport, xMin: centerX - halfX, xMax: centerX + halfX, yMin: centerY - halfY, yMax: centerY + halfY };
}

/** `asked` after the move or zoom that led from `shown` to `now`. All three have their middle in common before it. */
export function carriedGraphViewport(asked: GraphViewportV1, shown: GraphViewportV1, now: GraphViewportV1): GraphViewportV1 {
  const x = (asked.xMax - asked.xMin) / (shown.xMax - shown.xMin); const y = (asked.yMax - asked.yMin) / (shown.yMax - shown.yMin);
  // A view that is shown as it was asked for stays exactly itself.
  if (x === 1 && y === 1) return now;
  const centerX = (now.xMin + now.xMax) / 2; const centerY = (now.yMin + now.yMax) / 2;
  const halfX = (now.xMax - now.xMin) / 2 * x; const halfY = (now.yMax - now.yMin) / 2 * y;
  return { ...now, xMin: centerX - halfX, xMax: centerX + halfX, yMin: centerY - halfY, yMax: centerY + halfY };
}
