// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { PtxDot } from './usePtxPointsOfInterest';

/** Dots hold a trace only while it is on them: the lock radius is the dot's own size, never a pull from afar. */
export const PTX_SNAP_RADIUS_PIXELS = 6;

/** A click this near a named point takes the point; a finger gets more room. */
export const PTX_PICK_RADIUS_PIXELS = 12;
export const PTX_PICK_RADIUS_FINGER_PIXELS = 20;

/** The named point nearest a click, with its distance on screen. */
export function ptxDotNear(screen: { x: number; y: number }, dots: readonly PtxDot[],
  toScreen: (x: number, y: number) => { x: number; y: number }, radius: number) {
  let best: { dot: PtxDot; distance: number } | null = null;
  for (const dot of dots) {
    const at = toScreen(dot.x, dot.y); const distance = Math.hypot(at.x - screen.x, at.y - screen.y);
    if (distance <= (best?.distance ?? radius)) best = { dot, distance };
  }
  return best;
}

/** The dot the traced point has arrived at, if any, measured on screen. */
export function ptxSnapOnArrival(point: { x: number; y: number }, dots: readonly PtxDot[],
  toScreen: (x: number, y: number) => { x: number; y: number }, itemId: string, radius = PTX_SNAP_RADIUS_PIXELS): PtxDot | null {
  const at = toScreen(point.x, point.y);
  let best: PtxDot | null = null; let bestDistance = radius;
  for (const dot of dots) {
    if (!dot.itemIds.includes(itemId)) continue;
    const screen = toScreen(dot.x, dot.y);
    const distance = Math.hypot(screen.x - at.x, screen.y - at.y);
    if (distance <= bestDistance) { best = dot; bestDistance = distance; }
  }
  return best;
}
