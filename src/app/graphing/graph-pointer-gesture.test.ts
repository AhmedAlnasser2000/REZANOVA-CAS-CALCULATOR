// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { GraphPointerGesture, gestureViewport, mostZoom, panViewport, withinZoomLimit, zoomViewport } from './graph-pointer-gesture';

const VIEW = { coordinateSystem: 'cartesian', xMin: -10, xMax: 10, yMin: -10, yMax: 10 } as const;
const SIZE = { width: 200, height: 200 };

/** The plot point under view pixel (x, y). */
function at(view: typeof VIEW | ReturnType<typeof zoomViewport>, x: number, y: number) {
  return {
    x: view.xMin + x / SIZE.width * (view.xMax - view.xMin),
    y: view.yMax - y / SIZE.height * (view.yMax - view.yMin),
  };
}

describe('GraphPointerGesture', () => {
  it('pans with one finger and never pinches', () => {
    const gesture = new GraphPointerGesture();
    gesture.down(1, { x: 100, y: 100 });
    const frame = gesture.move(1, { x: 130, y: 90 });
    expect(frame).toMatchObject({ dx: 30, dy: -10, scale: 1, pointers: 1 });
    expect(gesture.multiTouch).toBe(false);
  });

  it('pinches about the point between two fingers, and the point under them stays put', () => {
    const gesture = new GraphPointerGesture();
    gesture.down(1, { x: 80, y: 100 });
    gesture.down(2, { x: 120, y: 100 });
    const frame = gesture.move(2, { x: 160, y: 100 });
    gesture.move(1, { x: 40, y: 100 });
    const last = gesture.move(2, { x: 160, y: 100 })!;
    expect(frame?.pointers).toBe(2);
    expect(last.scale).toBeCloseTo(3, 6);
    expect(last.dx).toBeCloseTo(0, 6);
    const next = gestureViewport(VIEW, last, SIZE);
    const before = at(VIEW, 100, 100); const after = at(next, 100, 100);
    expect(after.x).toBeCloseTo(before.x, 9);
    expect(after.y).toBeCloseTo(before.y, 9);
    expect(next.xMax - next.xMin).toBeCloseTo((VIEW.xMax - VIEW.xMin) / 3, 9);
    expect(gesture.multiTouch).toBe(true);
  });

  it('starts a new segment when a finger lifts, so the view does not jump', () => {
    const gesture = new GraphPointerGesture();
    gesture.down(1, { x: 50, y: 50 });
    gesture.down(2, { x: 150, y: 150 });
    gesture.move(2, { x: 170, y: 170 });
    expect(gesture.up(2)).toBe(1);
    const frame = gesture.move(1, { x: 50, y: 50 });
    expect(frame).toMatchObject({ dx: 0, dy: 0, scale: 1, pointers: 1 });
    expect(gesture.multiTouch).toBe(true);
    expect(gesture.up(1)).toBe(0);
    gesture.down(3, { x: 10, y: 10 });
    expect(gesture.multiTouch).toBe(false);
  });

  it('zooms in only as far as the numbers of the computer can tell two pixels apart, and out only to ordinary numbers', () => {
    for (const middle of [0, 1, -1234.567, 1e9]) for (const [x, y] of [[100, 100], [13, 190]] as const) {
      let view: ReturnType<typeof zoomViewport> = { ...VIEW, xMin: middle - 10, xMax: middle + 10 }; let least = Infinity;
      for (let step = 0; step < 400; step += 1) {
        const next = zoomViewport(view, 1.7, x, y, SIZE); expect(next.xMax - next.xMin).toBeLessThanOrEqual(view.xMax - view.xMin); view = next;
        // Every pixel's column keeps a number of its own.
        const columns = new Set(Array.from({ length: SIZE.width }, (_, pixel) => view.xMin + pixel / SIZE.width * (view.xMax - view.xMin)));
        least = Math.min(least, columns.size);
      }
      expect(least).toBeGreaterThan(SIZE.width * 0.98);
      // Around 0 itself the numbers get finer without end, so there is no limit to reach.
      if (middle !== 0) expect(mostZoom(view, x, y, SIZE)).toBeLessThan(1.01);
      // And back out again at once.
      expect(zoomViewport(view, 0.5, x, y, SIZE).xMax - zoomViewport(view, 0.5, x, y, SIZE).xMin).toBeCloseTo((view.xMax - view.xMin) * 2, 9);
      for (let step = 0; step < 3000; step += 1) view = zoomViewport(view, 0.5, x, y, SIZE);
      expect([view.xMin, view.xMax, view.yMin, view.yMax, view.xMax - view.xMin].every((end) => Number.isFinite(end) && Math.abs(end) <= 1.01e300)).toBe(true);
    }
  });

  it('keeps a view that did not come from zooming inside the same limit, and leaves every zoomed and moved one alone', () => {
    let state = 7; const random = () => { state = (state * 1_103_515_245 + 12_345) % 2_147_483_648; return state / 2_147_483_648; };
    for (let run = 0; run < 400; run += 1) {
      const size = { width: 300 + Math.round(random() * 1300), height: 180 + Math.round(random() * 800) }; const far = 10 ** (random() * 8 - 2) * (random() < 0.5 ? -1 : 1);
      let view: ReturnType<typeof zoomViewport> = { ...VIEW, xMin: far - 10, xMax: far + 10, yMin: far / 3 - 10, yMax: far / 3 + 10 };
      for (let step = 0; step < 60; step += 1) {
        view = zoomViewport(view, 2.1, random() * size.width, random() * size.height, size); expect(withinZoomLimit(view, size)).toBe(view);
        view = panViewport(view, (random() - 0.5) * 300, (random() - 0.5) * 300, size); expect(withinZoomLimit(view, size)).toBe(view);
      }
    }
    // Auto-Fit on the curve y = 4·10¹⁵ asks for a view two units high.
    const flat = withinZoomLimit({ ...VIEW, yMin: 4e15 - 1, yMax: 4e15 + 1 }, SIZE); expect([flat.xMin, flat.xMax]).toEqual([-10, 10]);
    expect(flat.yMax - flat.yMin).toBe(SIZE.height / 2); expect((flat.yMax + flat.yMin) / 2).toBe(4e15); expect(withinZoomLimit(flat, SIZE)).toBe(flat);
  });

  it('ignores pointers it does not track, and caps a runaway pinch', () => {
    const gesture = new GraphPointerGesture();
    expect(gesture.move(9, { x: 1, y: 1 })).toBeNull();
    gesture.down(1, { x: 100, y: 100 });
    gesture.down(2, { x: 101, y: 100 });
    const frame = gesture.move(2, { x: 10_000, y: 100 })!;
    expect(frame.scale).toBe(40);
  });
});
