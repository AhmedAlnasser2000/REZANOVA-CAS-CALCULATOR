// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphCameraStateV1 } from '../../../lib/graphing';
import { add, basis, between, cameraOfView, cornersOf, depthOf, dot, drawnCamera, eye, floorOf, FIRST_DIRECTION, fit, isFrom, look, move, mul, openingDirection, project, sightAt, sub, turn, viewOfCamera, walk, zoom, type Vec, type View, type ViewBox } from './view-camera';

const SIZE = { width: 1000, height: 600 }; const TAN = Math.tan(Math.PI / 8); const FREE = [0, Infinity] as const;
const view: View = { target: [0.3, -0.2, 0.5], az: -1, el: 0.4, dist: 9, flat: false, tan: TAN };
const near = (left: Vec, right: Vec, digits = 6) => left.forEach((value, axis) => expect(value).toBeCloseTo(right[axis]!, digits));
const at = (v: View, point: Vec) => project(v, point, SIZE);

describe('the camera of a 3D graph', () => {
  it.each([false, true])('keeps a point where it belongs on the screen (no perspective: %s)', (flat) => {
    const v = { ...view, flat }; const point: Vec = [1.2, 0.7, -0.4]; const seen = at(v, point);
    const { o, d } = sightAt(v, seen.x, seen.y, SIZE); near(add(o, mul(d, dot(sub(point, o), d))), point);
    const stays = (next: View, dx = 0, dy = 0) => { const now = at(next, point); expect(now.x).toBeCloseTo(seen.x + dx, 6); expect(now.y).toBeCloseTo(seen.y + dy, 6); };
    stays(zoom(v, 0.4, point, FREE)); stays(move(v, 37, -21, depthOf(v, point), SIZE.height), 37, -21);
    stays(turn(v, point, 0.8, -0.3)); stays(turn(v, point, 0.8, 9));
    // It ends straight above or below, never upside down.
    expect(turn(v, point, 0.8, 9).el).toBeCloseTo(Math.PI / 2, 9); expect(turn(v, point, 0.8, -9).el).toBeCloseTo(-Math.PI / 2, 9);
  });

  it('turns with the hand: the near side follows it', () => {
    const v = fit([[-3, 3], [-3, 3], [-1, 1]], -Math.PI / 2, 0, SIZE, { flat: false, tan: TAN }); const front: Vec = [0, -3, 0]; const seen = at(v, front);
    expect(at(turn(v, v.target, -0.2, 0), front).x).toBeGreaterThan(seen.x); expect(at(turn(v, v.target, 0, 0.2), front).y).toBeGreaterThan(seen.y);
  });

  it('draws and saves a view of any size as it is, though a saved height has its limits', () => {
    for (const dist of [3e8, 9, 2e-10]) for (const flat of [true, false]) {
      const wide = { ...view, dist, flat }; const saved = cameraOfView(wide); expect(saved.orthographicScale).toBeLessThanOrEqual(1e6); expect(saved.orthographicScale).toBeGreaterThanOrEqual(1e-9);
      expect(drawnCamera(wide).orthographicScale).toBeCloseTo(2 * TAN * dist, 6); expect(viewOfCamera(saved).dist / dist).toBeCloseTo(1, 5);
    }
  });

  it('first sees a surface from the usual direction, unless that is along the surface', () => {
    const cloud = (f: (x: number, y: number) => number) => { const points: number[] = []; for (let x = -10; x <= 10; x += 0.5) for (let y = -6; y <= 6; y += 0.5) points.push(x, y, f(x, y)); return [new Float64Array(points)]; };
    for (const f of [() => 0, (x: number, y: number) => Math.sin(x) * Math.cos(y), (x: number, y: number) => x * x + y * y, (x: number, y: number) => x * x - y * y, (x: number, y: number) => x * y, (x: number, y: number) => 100 * x * x + y, (x: number, y: number) => x - y, (_x: number, y: number) => y, (x: number) => Math.exp(x), (x: number, y: number) => Math.sqrt(Math.max(0, 9 - x * x - y * y)), (x: number) => 1 / x, () => NaN]) {
      expect(openingDirection(cloud(f), 1), String(f)).toBe(FIRST_DIRECTION);
    }
    expect(openingDirection([], 1)).toBe(FIRST_DIRECTION);
    // Each of these holds the usual direction: a plane, steps along one, a plane that Height tilts into it.
    const slope = (a: number, b: number, [az, el]: readonly [number, number]) => { const { b: back } = basis({ az, el }); return Math.asin(Math.abs(dot(back, [-a, -b, 1])) / Math.hypot(a, b, 1)); };
    const edge = Math.tan(FIRST_DIRECTION[1]) / Math.cos(FIRST_DIRECTION[0]); expect(slope(edge, 0, FIRST_DIRECTION)).toBeLessThan(1e-9);
    for (const [f, stretch, a, b] of [[(x: number) => edge * x, 1, edge, 0], [(x: number) => edge * Math.floor(x), 1, edge, 0], [(x: number) => edge * x / 5, 5, edge, 0], [(x: number, y: number) => x + y, 1, 1, 1], [(x: number) => x, 1, 1, 0]] as const) {
      const from = openingDirection(cloud(f), stretch); expect(from[1]).toBe(FIRST_DIRECTION[1]); expect(slope(a, b, from), String(f)).toBeGreaterThan(0.35);
      // Its upper side, which the light falls on.
      expect(dot(basis({ az: from[0], el: from[1] }).b, [-a, -b, 1]), String(f)).toBeGreaterThan(0);
    }
    // Beside a surface that looks well from everywhere, a plane is not left on its edge; two planes are both shown.
    const cone = (x: number, y: number) => Math.hypot(x, y);
    for (const [others, planes] of [[[cone], [[0.5, 0]]], [[], [[1, 0], [0, -1]]]] as const) {
      const from = openingDirection([...others.flatMap(cloud), ...planes.flatMap(([a, b]) => cloud((x, y) => a * x + b * y + 4))], 1);
      for (const [a, b] of planes) { expect(slope(a, b, from), `${a}x + ${b}y`).toBeGreaterThan(0.25); }
    }
    expect(slope(0.5, 0, FIRST_DIRECTION)).toBeLessThan(0.1); expect(openingDirection([...cloud(cone), ...cloud((x, y) => 9 - cone(x, y))], 1)).toBe(FIRST_DIRECTION);
  });

  it('measures the floor without the height', () => {
    expect(floorOf([[-10, 10], [-6, 6], [0, 1e6]])).toEqual([12, 20]); expect(floorOf([[-2, 2], [1, 1], [0, 0]])).toEqual([4, 4]);
  });

  it('looks around from where it stands, and walks where it looks', () => {
    near(eye(look(view, 0.5, 0.2)), eye(view), 9);
    const ahead = walk({ ...view, el: 0 }, 2, 0, 0); near(sub(eye(ahead), eye({ ...view, el: 0 })), mul([Math.cos(-1), Math.sin(-1), 0], -2), 9);
    near(sub(eye(walk(view, 0, 0, 1)), eye(view)), [0, 0, 1], 9);
  });

  it('stops zooming at its limits without sliding away', () => {
    const point: Vec = [1, 1, 0]; const close = zoom(view, 1e-9, point, [2, 50]); expect(close.dist).toBe(2); expect(at(close, point).x).toBeCloseTo(at(view, point).x, 6);
    expect(zoom(close, 0.5, point, [2, 50])).toEqual(close);
  });

  it.each([[1000, 600], [390, 640]])('fits the whole box into a picture of %i by %i', (width, height) => {
    for (const box of [[[-3, 3], [-2, 2], [0, 9]], [[0, 1e-6], [0, 1e-6], [0, 0]], [[-1e5, 1e5], [-1, 1], [0, 0]]] as ViewBox[]) {
      const v = fit(box, ...FIRST_DIRECTION, { width, height }, { flat: false, tan: TAN }); let widest = 0;
      for (const corner of cornersOf(box)) { const { x, y } = project(v, corner, { width, height }); widest = Math.max(widest, Math.abs(2 * x / width - 1), Math.abs(2 * y / height - 1)); }
      expect(widest).toBeGreaterThan(0.85); expect(widest).toBeLessThanOrEqual(0.8601);
    }
  });

  it('blends two views the short way round', () => expect(between({ ...view, az: 3 }, { ...view, az: -3 }, 0.5).az).toBeCloseTo(Math.PI, 9));
});

describe('the saved camera', () => {
  const saved: GraphCameraStateV1 = { version: 1, projection: 'perspective', orientation: 'isometric', position: { x: 8, y: -10, z: 8 }, target: { x: 0, y: 0, z: 0 },
    up: { x: 0, y: 0, z: 1 }, perspectiveFovDegrees: 45, orthographicScale: 12 };

  it('opens an old saved view as it was', () => {
    const v = viewOfCamera(saved); near(eye(v), [8, -10, 8], 9); const steep = Math.asin(8 / Math.hypot(8, 10, 8)); expect([v.az, v.el]).toEqual([expect.closeTo(FIRST_DIRECTION[0], 12), expect.closeTo(steep, 12)]);
    // It stands higher than a new graph's first view does, so it is a view of its own.
    expect(cameraOfView(v)).toMatchObject({ projection: 'perspective', orientation: 'free', perspectiveFovDegrees: 45, position: { x: expect.closeTo(8, 9), y: expect.closeTo(-10, 9), z: expect.closeTo(8, 9) } });
    expect(cameraOfView({ ...v, el: FIRST_DIRECTION[1] }).orientation).toBe('isometric');
    // An old view from the top says only by its up which way the picture is turned.
    const top = viewOfCamera({ ...saved, orientation: 'top', position: { x: 1, y: 2, z: 9 }, target: { x: 1, y: 2, z: 0 }, up: { x: 0, y: 1, z: 0 } });
    expect(isFrom(top, 'top')).toBe(true); expect(cameraOfView(top).orientation).toBe('top');
    // Without perspective the saved size counts, not how far the camera stood.
    const flat = viewOfCamera({ ...saved, projection: 'orthographic' }); expect(at(flat, [0, 0, 6 / Math.cos(steep)]).y).toBeCloseTo(0, 6);
  });

  it.each([[view], [{ ...view, flat: true }], [{ ...view, el: Math.PI / 2 }], [{ ...view, el: -Math.PI / 2, az: 2 }], [{ ...view, dist: 1e-4 }]])('comes back as the same view', (v) => {
    const back = viewOfCamera(cameraOfView(v)); near(back.target, v.target, 9); near(eye(back), eye(v), 9); expect(back.flat).toBe(v.flat);
    expect(Math.cos(back.az - v.az)).toBeCloseTo(1, 9); expect(back.dist / v.dist).toBeCloseTo(1, 9);
  });
});
