// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphExpressionIR } from '../../../lib/graphing';
import { meetDrawnNet, surfaceFunction, surfaceHeight, surfacePlace, surfacePointText, type DrawnSurface } from './surface-pick';
import { fit, project, sightAt, type ViewBox } from './view-camera';

const SIZE = { width: 1000, height: 600 };
const LENS = { tan: Math.tan(Math.PI / 8) };
type Plain = (x: number, y: number) => number;
type Case = { name: string; mathJson: unknown; f: Plain; half: number; z: readonly [number, number] };

const SMOOTH: Case[] = [
  { name: 'waves', mathJson: ['Multiply', 2, ['Sin', 'x'], ['Cos', 'y']], f: (x, y) => 2 * Math.sin(x) * Math.cos(y), half: 5, z: [-2, 2] },
  { name: 'steep', mathJson: ['Add', ['Power', 'x', 3], ['Multiply', -3, 'x', ['Power', 'y', 2]]], f: (x, y) => x ** 3 - 3 * x * y * y, half: 2, z: [-16, 16] },
  { name: 'peak', mathJson: ['Divide', 4, ['Add', 1, ['Power', 'x', 2], ['Power', 'y', 2]]], f: (x, y) => 4 / (1 + x * x + y * y), half: 4, z: [0, 4] },
];
const used = (mathJson: unknown, name: string): boolean => mathJson === name || (Array.isArray(mathJson) && mathJson.some((part) => used(part, name)));
const surfaceOf = (mathJson: unknown, half: number, stretch: number, parameters = {}): DrawnSurface => ({
  z: { mathJson, freeSymbols: ['x', 'y', ...Object.keys(parameters)].filter((name) => used(mathJson, name)) } as GraphExpressionIR, parameters, stretch,
  domain: { xMin: -half, xMax: half, yMin: -half, yMax: half } });
const viewOf = (half: number, z: readonly [number, number], stretch: number, flat: boolean, el = 0.5) => (
  fit([[-half, half], [-half, half], [z[0] * stretch, z[1] * stretch]] as ViewBox, -1, el, SIZE, { flat, ...LENS }));

/** Clicks one pixel, on a net of `resolution` points a side. */
function click(surface: DrawnSurface, view: ReturnType<typeof viewOf>, x: number, y: number, resolution = 384) {
  const sight = sightAt(view, x, y, SIZE);
  const drawn = meetDrawnNet(surfaceFunction(surface)!, { domain: surface.domain, resolution }, sight, surface.stretch);
  return { sight, drawn, place: drawn && surfacePlace(surface, drawn, sight, view, { x, y }, SIZE) };
}

/** The first crossing found by plain small steps and halving: another way to the same point. */
function marched(f: Plain, half: number, stretch: number, view: ReturnType<typeof viewOf>, x: number, y: number) {
  const { o, d } = sightAt(view, x, y, SIZE); const gap = (t: number) => o[2] + d[2] * t - stretch * f(o[0] + d[0] * t, o[1] + d[1] * t);
  let near = 0; let far = Infinity;
  for (const axis of [0, 1] as const) { const a = (-half - o[axis]) / d[axis]; const b = (half - o[axis]) / d[axis]; near = Math.max(near, Math.min(a, b)); far = Math.min(far, Math.max(a, b)); }
  if (!(near < far)) return null;
  for (let step = 1, before = near; step <= 4000; step += 1) {
    const t = near + (far - near) * step / 4000;
    if (gap(before) * gap(t) <= 0) {
      let [a, b] = [before, t];
      for (let pass = 0; pass < 60; pass += 1) { const middle = (a + b) / 2; if (gap(a) * gap(middle) <= 0) b = middle; else a = middle; }
      return { x: o[0] + d[0] * a, y: o[1] + d[1] * a };
    }
    before = t;
  }
  return null;
}

describe('the point a click on a surface means', () => {
  it.each(SMOOTH.flatMap((entry) => [1, 2, 5].flatMap((stretch) => [false, true].map((flat) => ({ ...entry, stretch, flat })))))(
    '$name at height $stretch, no perspective: $flat', ({ mathJson, f, half, z, stretch, flat }) => {
      const surface = surfaceOf(mathJson, half, stretch); const view = viewOf(half, z, stretch, flat); let read = 0; let empty = 0; let other = 0;
      for (let x = 20; x < SIZE.width; x += 40) for (let y = 20; y < SIZE.height; y += 26) {
        const { drawn, place } = click(surface, view, x, y); const expected = marched(f, half, stretch, view, x, y);
        if (!drawn) { empty += 1; continue; }
        expect(place, `${x}, ${y}`).not.toBeNull();
        const height = surfaceHeight(surface, place!)!;
        // The height is the formula's own, whatever Height stretches, and the point stays under the click.
        expect(Math.abs(height.value - f(place!.x, place!.y))).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(height.value)));
        const shown = project(view, [place!.x, place!.y, height.value * stretch], SIZE);
        expect(Math.hypot(shown.x - x, shown.y - y)).toBeLessThanOrEqual(1);
        if (expected && Math.hypot(expected.x - place!.x, expected.y - place!.y) < 0.02 * half) read += 1; else other += 1;
      }
      // Only a click right on an outline may differ, where one step more or less meets the next fold.
      expect(read).toBeGreaterThan(12); expect(other).toBeLessThanOrEqual(1); expect(empty).toBeGreaterThan(0);
    });

  it('reads the same place through a coarse net as through a fine one', () => {
    const { mathJson, half, z } = SMOOTH[0]!; const surface = surfaceOf(mathJson, half, 1); const view = viewOf(half, z, 1, false, 1.2); let same = 0; let apart = 0;
    for (let x = 300; x < 720; x += 30) for (let y = 120; y < 500; y += 30) {
      const fine = click(surface, view, x, y); const coarse = click(surface, view, x, y, 21); if (!fine.drawn || !coarse.drawn) continue;
      if (Math.abs(coarse.drawn.t - fine.drawn.t) > 0.01) apart += 1;
      expect(coarse.place, `${x}, ${y}`).toEqual(fine.place); same += 1;
    }
    // The two nets really differ, so agreeing is the work of the formula.
    expect(same).toBeGreaterThan(60); expect(apart).toBeGreaterThan(30);
  });

  it('reads nothing on a wall drawn across a break', () => {
    const tangent = surfaceOf(['Tan', 'x'], 3, 1); const view = { ...viewOf(3, [-3, 3], 1, false), az: -1.2 }; let walls = 0; let points = 0;
    for (let x = 200; x < 800; x += 3) {
      const { drawn, place, sight } = click(tangent, view, x, 300); if (!drawn) continue;
      const across = sight.o[0] + sight.d[0] * drawn.t; const height = sight.o[2] + sight.d[2] * drawn.t;
      const onWall = Math.abs(Math.abs(across) - Math.PI / 2) < 0.016 && Math.abs(height) < 20;
      if (onWall) { walls += 1; expect(place, `${x}`).toBeNull(); } else { points += 1; expect(place, `${x}`).not.toBeNull(); expect(Math.abs(Math.tan(place!.x) - height)).toBeLessThan(1); }
    }
    expect(walls).toBeGreaterThan(3); expect(points).toBeGreaterThan(10);
  });

  it('from straight above, reads a step only on the step itself', () => {
    const steps = surfaceOf(['Floor', 'x'], 3, 1); const view = fit([[-3, 3], [-3, 3], [-3, 3]], -Math.PI / 2, Math.PI / 2, SIZE, { flat: true, ...LENS });
    const onStep = project(view, [1.5, 0.5, 1], SIZE); const atEdge = project(view, [1.998, 0.5, 1], SIZE);
    const step = click(steps, view, onStep.x, onStep.y); expect(step.place).toEqual({ x: 1.5, y: 0.5 });
    expect(surfacePointText(step.place!, surfaceHeight(steps, step.place!)!)).toBe('(1.5, 0.5, 1)');
    const edge = click(steps, view, atEdge.x, atEdge.y); expect(edge.drawn).not.toBeNull(); expect(edge.place).toBeNull();
  });

  it('meets nothing where the surface has no value, and stays inside the domain', () => {
    const root = surfaceOf(['Sqrt', 'x'], 3, 1); const view = viewOf(3, [0, 2], 1, false, 1.1);
    const hole = project(view, [-1.5, 0, 0], SIZE); expect(click(root, view, hole.x, hole.y).drawn).toBeNull();
    const rim = project(view, [2.9999, 1, Math.sqrt(2.9999)], SIZE); const { place } = click(root, view, rim.x, rim.y);
    expect(place!.x).toBeLessThanOrEqual(3);
  });

  it('takes the crossing nearest to the drawing, and never one beside the surface', () => {
    // Nearly along the floor, a coarse net and the surface are met far apart. The line z = −0.01 comes from x = −1 and
    // crosses z = −x² at ±0.1; the net of half-unit cells is met at −0.02.
    const along = (z: number, fall: number) => { const down = Math.atan(fall); return { ...viewOf(1, [0, 0], 1, true), target: [-1, 0, z] as const, az: Math.PI, el: down }; };
    const read = (mathJson: unknown, view: ReturnType<typeof along>) => click(surfaceOf(mathJson, 1, 1), view, SIZE.width / 2, SIZE.height / 2, 5);
    const dome = read(['Negate', ['Power', 'x', 2]], along(-0.01, 0)); expect(dome.drawn).not.toBeNull(); expect(dome.place!.x).toBeCloseTo(-0.1, 2);
    // z = x² under a line falling 1.6 in 1 from 1.01 at the rim: crossed at −0.576, and at −1.024 where nothing is drawn.
    const bowl = read(['Power', 'x', 2], along(1.01, 1.6)); expect(bowl.drawn).not.toBeNull(); expect(bowl.place!.x).toBeCloseTo(-0.576, 2);
  });

  it('meets nothing above the height where the drawing ends', () => {
    const f = surfaceFunction(surfaceOf(['Multiply', 1e9, 'x'], 1, 1))!; const grid = { domain: { xMin: -1, xMax: 1, yMin: -1, yMax: 1 }, resolution: 201 };
    const down = (x: number) => meetDrawnNet(f, grid, { o: [x, 0.123, 2e9], d: [0, 0, -1] }, 1);
    expect(down(0.0523)?.t).toBeCloseTo(2e9 - 5.23e7, 0); expect(down(0.5)).toBeNull();
  });

  it('writes the height as well as it is known', () => {
    const text = (mathJson: unknown, place: { x: number; y: number }, parameters = {}) => {
      const height = surfaceHeight(surfaceOf(mathJson, 5, 1, parameters), place); return height && surfacePointText(place, height); };
    expect(text(['Add', 'x', 'y'], { x: 0.72, y: -1.58 })).toBe('(0.72, −1.58, −0.86)');
    expect(text(['Multiply', 2, ['Sin', 'x'], ['Cos', 'y']], { x: 0.72, y: -1.58 })).toBe('(0.72, −1.58, −0.0121373…)');
    expect(text(['Multiply', 'a', 'x'], { x: 0.5, y: 0 }, { a: 3 })).toBe('(0.5, 0, 1.5)');
    expect(text(['Sqrt', 'x'], { x: 0, y: 2 })).toBe('(0, 2, 0.00000)');
    expect(text(['Sqrt', 'x'], { x: -1, y: 2 })).toBeNull();
  });
});
