// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { GraphPointerGesture, gestureViewport, pinchCameraDelta, zoomViewport } from './graph-pointer-gesture';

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

  it('ignores pointers it does not track, and caps a runaway pinch', () => {
    const gesture = new GraphPointerGesture();
    expect(gesture.move(9, { x: 1, y: 1 })).toBeNull();
    gesture.down(1, { x: 100, y: 100 });
    gesture.down(2, { x: 101, y: 100 });
    const frame = gesture.move(2, { x: 10_000, y: 100 })!;
    expect(frame.scale).toBe(40);
  });

  it('turns pinch steps into camera zoom steps: apart zooms in, together zooms out', () => {
    expect(pinchCameraDelta(1)).toBe(0);
    expect(pinchCameraDelta(2)).toBeLessThan(0);
    expect(pinchCameraDelta(0.5)).toBeGreaterThan(0);
    expect(Math.exp(pinchCameraDelta(2) * 0.0015)).toBeCloseTo(0.5, 9);
  });
});
