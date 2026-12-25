// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphAxisNumberV3, GraphGridSceneV3, GraphGridStrokeV3, GraphViewportV1 } from '../contracts';
import { zoomName, type AxisInput } from './axis-layout';
import { lineText, piRoom, plainOwnStep, textWidth, LEAST_ACROSS } from './axis-numbers';
import { finerStep, fullText, linesBetween, niceStep, piText } from './exact-lines';

// Polar paper (GRAPH-TRUTH1 T3). The rings follow the zoom. Between two lines a finer angle begins where its neighbours
// are far enough apart, at a distance from the pole that the zoom alone decides: so moving never changes the grid.

/** The parts of a half turn, each containing the one before, and the same from the finest on. */
const TURNS = [6, 12, 36, 180, 900, 1800, 9000, 18000, 90000, 180000];
const FINEST_FIRST = [...TURNS].reverse();
const EDGE = 6;
/** The least distance between two rows of numbers. */
const ROW = 22;
const clamp = (value: number, least: number, most: number) => Math.max(least, Math.min(most, value));

/** The distances and angles a view covers, seen from the pole. */
function seenFromPole({ xMin, xMax, yMin, yMax }: GraphViewportV1) {
  const corners = [[xMin, yMin], [xMax, yMin], [xMax, yMax], [xMin, yMax]] as const;
  const far = Math.max(...corners.map(([x, y]) => Math.hypot(x, y)));
  const near = Math.hypot(clamp(0, xMin, xMax), clamp(0, yMin, yMax));
  const middle = Math.atan2((yMin + yMax) / 2, (xMin + xMax) / 2);
  if (near === 0) return { near, far, from: 0, to: 2 * Math.PI, middle };
  const off = corners.map(([x, y]) => { const angle = Math.atan2(y, x) - middle; return Math.atan2(Math.sin(angle), Math.cos(angle)); });
  return { near, far, from: middle + Math.min(...off), to: middle + Math.max(...off), middle };
}

export function polarScene({ viewport, size, policy, scale }: AxisInput): GraphGridSceneV3 {
  const { width, height } = size; const per = Math.max(scale.x, scale.y);
  const { near, far, from, to, middle } = seenFromPole(viewport); const step = niceStep(per * LEAST_ACROSS);
  /** The place at this angle and distance; `on` goes on from there along the ring's tangent, in shares of the distance. */
  const place = (distance: number, angle: number, on = 0) => {
    const cos = Math.cos(angle); const sin = Math.sin(angle);
    return {
      x: (distance * (cos - on * sin) - viewport.xMin) / (viewport.xMax - viewport.xMin) * width,
      y: (viewport.yMax - distance * (sin + on * cos)) / (viewport.yMax - viewport.yMin) * height,
    };
  };
  const strokes: GraphGridStrokeV3[] = [];
  /**
   * The part of a ring in view, in cubic pieces. One over the angle t leaves a circle of radius r by 2r/27·(t/4)⁶ to first
   * order: at most a fiftieth of a pixel here, unless one axis is stretched more than 10¹⁰ times as much as the other.
   */
  const ring = (distance: number, role: GraphGridStrokeV3['role']) => {
    const longest = Math.max(0.01, Math.min(Math.PI / 2, (1100 * Math.min(scale.x, scale.y) / distance) ** (1 / 6)));
    const pieces = Math.ceil((to - from) / longest); const each = (to - from) / pieces; const on = 4 / 3 * Math.tan(each / 4);
    const start = place(distance, from); const points = [start.x, start.y];
    for (let piece = 0; piece < pieces; piece += 1) {
      const angle = from + each * piece; const [a, b, end] = [place(distance, angle, on), place(distance, angle + each, -on), place(distance, angle + each)];
      points.push(a.x, a.y, b.x, b.y, end.x, end.y);
    }
    strokes.push({ role, points, curved: true });
  };
  const rings = linesBetween(near, far, step, 200).filter((line) => line.value > 0); const onRing = new Set(rings.map((line) => line.value));
  if (policy.minor) for (const { value } of linesBetween(near, far, finerStep(step), 700)) if (value > 0 && !onRing.has(value)) ring(value, 'minor');
  if (policy.major) for (const { value } of rings) ring(value, 'major');

  const begins = (parts: number) => (parts === 6 ? 0 : LEAST_ACROSS * parts / Math.PI * per);
  const finest = FINEST_FIRST.find((parts) => begins(parts) < far) ?? 6;
  const angles: { angle: number; count: number; parts: number; begin: number }[] = [];
  for (let count = Math.ceil(from / Math.PI * finest - 1e-9); angles.length < 3000; count += 1) {
    const angle = count / finest * Math.PI; if (angle > to || (near === 0 && angle > to - 1e-9)) break;
    const parts = TURNS.find((each) => finest % each === 0 && count % (finest / each) === 0) ?? finest;
    if (begins(parts) < far) angles.push({ angle, count, parts, begin: begins(parts) });
  }
  for (const { angle, count, begin } of angles) {
    const start = place(Math.max(near * 0.98, begin), angle); const end = place(far, angle);
    strokes.push({ role: 2 * count % finest === 0 ? 'axis' : 'major', points: [start.x, start.y, end.x, end.y] });
  }

  const pole = place(0, 0); const numbers: GraphAxisNumberV3[] = []; const taken: (readonly [number, number, number, number])[] = [];
  /** Where a number with its middle at (x, y) stands, kept inside the picture. */
  const spot = (text: string, x: number, y: number) => {
    const wide = textWidth(text); return { wide, left: clamp(x - wide / 2, EDGE, width - EDGE - wide), base: clamp(y + 4, 15, height - 7) };
  };
  /** Left out where another one stands already. */
  const write = (key: string, text: string, x: number, y: number, value: number) => {
    const { wide, left, base } = spot(text, x, y);
    if (taken.some(([l, t, r, b]) => left - 8 < r && left + wide + 8 > l && base - 14 < b && base + 7 > t)) return;
    taken.push([left, base - 11, left + wide, base + 4]);
    numbers.push({ key, text, faint: 0, width: wide, stands: { x: left, y: base }, value, shown: true });
  };
  if (policy.angleLabels) {
    // Where each line leaves the picture. An angle is written where the lines of its kind are far enough apart there, so
    // each decides for itself. Rounder angles come first: they are the ones that stay when two meet in a corner.
    const turn = 2 * finest;
    for (const { angle, count, parts, begin } of [...angles].sort((a, b) => a.parts - b.parts)) {
      const ahead = { x: Math.cos(angle) / scale.x, y: -Math.sin(angle) / scale.y };
      const reach = (at: number, by: number, least: number, most: number) => (Math.abs(by) * per < 1e-12 ? Infinity : ((by > 0 ? most : least) - at) / by);
      const [aside, upright] = [reach(pole.x, ahead.x, 14, width - 14), reach(pole.y, ahead.y, 11, height - 11)]; const out = Math.min(aside, upright);
      const x = pole.x + ahead.x * out; const y = pole.y + ahead.y * out;
      if (!(out > 0 && out >= begin) || x < 1 || x > width - 1 || y < 1 || y > height - 1) continue;
      const own = (count % turn + turn) % turn;
      if (out * Math.PI / parts / per < (upright < aside ? piRoom(BigInt(Math.round(own * parts / finest) + 1), parts) : ROW)) continue;
      const text = piText(BigInt(own), { m: 1, e: 0, q: finest, pi: true });
      write(`angle:${text}`, text, x, y, angle);
    }
  }
  // Distances stand on the axis to the right, and to the left once the right side is too short for them. With the pole out
  // of view they stand on the line from it through the middle of the picture, so that they move with the graph and do not
  // jump. That line may have any slope, so there a number needs its room in every direction.
  const where = near > 0 ? 'middle' : pole.x > width * 0.8 ? 'left' : 'right'; const along = { middle, left: Math.PI, right: 0 }[where];
  /** From the line to the row of its numbers: under the axis, or above it where the picture ends. */
  const under = where === 'middle' ? 0 : pole.y > height - 24 ? -13 : 13;
  const room = where === 'middle' ? (wide: number) => Math.hypot(wide + 8, ROW) : undefined;
  if (policy.axisNumbers) {
    const placed = rings.filter((line) => line.digits % plainOwnStep(line, step, per, room) === 0n).map((line) => {
      const { x, y } = place(line.value, along); const text = lineText(line, step); const { wide, left, base } = spot(text, x, y + under);
      return { line, text, x, y: y + under, held: Math.abs(left + wide / 2 - x) > 1e-6 || Math.abs(base - 4 - y - under) > 1e-6 };
    }).filter(({ x, y }) => x >= 1 && x <= width - 1 && y >= 1 && y <= height - 1);
    // A number held inside the picture at its edge gives way to the others.
    for (const { line, text, x, y } of [...placed.filter(({ held }) => !held), ...placed.filter(({ held }) => held)]) {
      write(`distance:${where}:${fullText(line.digits, step.e)}`, text, x, y, line.value);
    }
  }
  return { version: 3, kind: 'polar', strokes, numbers, mark: `${step.m}e${step.e}|${where}`, zoom: zoomName(scale) };
}
