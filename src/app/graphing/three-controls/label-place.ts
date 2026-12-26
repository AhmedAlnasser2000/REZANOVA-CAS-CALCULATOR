// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

export type Box = { left: number; top: number; right: number; bottom: number };

const EDGE = 8;
const covered = (a: Box, b: Box) => Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left)) * Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));

/**
 * Where the label of a point goes: beside it, above and to the right when there is room, else at the first other corner
 * where it covers neither a control nor the point. With no free corner, where it covers least.
 */
export function placeBeside(point: { x: number; y: number }, label: { width: number; height: number }, picture: { width: number; height: number }, taken: readonly Box[]) {
  const dot = { left: point.x - 6, top: point.y - 6, right: point.x + 6, bottom: point.y + 6 };
  let best = { left: EDGE, top: EDGE }; let least = Infinity;
  for (const [x, y] of [[point.x + 14, point.y - label.height - 10], [point.x - label.width - 14, point.y - label.height - 10],
    [point.x + 14, point.y + 10], [point.x - label.width - 14, point.y + 10]] as const) {
    const left = Math.max(EDGE, Math.min(picture.width - label.width - EDGE, x)); const top = Math.max(EDGE, Math.min(picture.height - label.height - EDGE, y));
    const box = { left, top, right: left + label.width, bottom: top + label.height };
    const over = [dot, ...taken].reduce((sum, other) => sum + covered(box, other), 0);
    if (over < least) { best = { left, top }; least = over; } if (over === 0) break;
  }
  return best;
}
