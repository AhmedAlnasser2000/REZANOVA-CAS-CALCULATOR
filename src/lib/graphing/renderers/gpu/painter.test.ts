// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphGpuFieldLayer } from './field-layer';
import { createGraphGpuPainter, type GraphGpuPass } from './painter';

const CSS = { width: 1000, height: 800 };
const FULL = CSS.width * CSS.height;

/** A device that needs `fullMs` for a full picture of one pass, and the frames of a display. */
function device(fullMs: number, { compileMs = 0, requestMs = 0 } = {}) {
  let now = 0; let work = 0; let compiled = false; let handle = 0;
  const frames = new Map<number, () => void>();
  const draws: { width: number; height: number; rows?: { from: number; to: number }; target?: string; inputs?: Record<string, string>; picture?: string }[] = [];
  const log: string[] = [];
  const state = { latency: null as number | null, busy: 0, lost: false, failing: '' };
  const canvas = { width: 1, height: 1 };
  const layer = {
    lastError: null as string | null,
    gpuFrameMs: null,
    get presentLatencyMs() { return state.latency; },
    draw(program: { key: string }, _shading: unknown, _uniforms: unknown, size: { width: number; height: number }, options: (typeof draws)[number]) {
      if (state.failing === program.key) { layer.lastError = 'broken'; return false; }
      if (!compiled) { work += compileMs; compiled = true; }
      const rows = options.rows ? options.rows.to - options.rows.from : size.height;
      work += fullMs * (rows * size.width) / FULL;
      draws.push({ ...options, ...size });
      return true;
    },
    clear() { log.push('clear'); }, clearPicture() { log.push('clearPicture'); }, showPicture() { log.push('show'); },
    finish() { now += work + requestMs; work = 0; },
    whenDrawn() { let left = state.busy; return () => left-- <= 0; },
    beginFrame() {}, endFrame() {}, isContextLost: () => state.lost,
  };
  const painter = createGraphGpuPainter(canvas, layer as unknown as GraphGpuFieldLayer, {
    now: () => now, request: (callback) => { frames.set(++handle, callback); return handle; }, cancel: (id) => { frames.delete(id); },
  });
  const frame = () => { const due = [...frames.values()]; frames.clear(); due.forEach((run) => run()); return due.length > 0; };
  return { painter, canvas, draws, log, state, frame, settle: () => { let count = 0; while (frame()) count += 1; return count; }, waiting: () => frames.size };
}

const pass = (key: string, x: number, extra: Partial<GraphGpuPass> = {}): GraphGpuPass => ({
  key, program: { key } as GraphGpuPass['program'], shading: { id: 'one', body: '' },
  uniforms: (pixelRatio) => ({ viewport: { xMin: x, xMax: x + 1, yMin: 0, yMax: 1 }, parameters: [], extra: { uPixelRatio: pixelRatio } }), ...extra,
});
const picture = (x: number, moving: boolean, more: { atOnce?: boolean; passes?: GraphGpuPass[] } = {}) => ({
  passes: [pass('f', x)], cssSize: CSS, pixelRatio: 1, moving, ...more,
});

describe('the painter of GPU pictures', () => {
  it('draws at once and in full, moving or resting, where the picture fits into a frame', () => {
    const { painter, canvas, waiting } = device(1, { compileMs: 200, requestMs: 1 });
    painter.paint(picture(0, false));
    expect([canvas.width, painter.scale, waiting()]).toEqual([1000, 1, 0]);
    painter.paint(picture(1, true)); painter.paint(picture(1, false));
    expect([canvas.width, painter.scale, waiting()]).toEqual([1000, 1, 0]);
  });

  it('measures the drawing alone, not the first use of a formula or what each request costs', () => {
    const slow = device(40, { compileMs: 200 }); slow.painter.paint(picture(0, false));
    expect(slow.painter.scale).toBeCloseTo(Math.sqrt(1000 / 180 / 40), 1);
    const far = device(1, { requestMs: 5 }); far.painter.paint(picture(0, false));
    expect(far.painter.scale).toBe(1);
  });

  it('moves with a softer picture on a slow device, and shows the sharp one when it is complete', () => {
    const { painter, canvas, log, settle } = device(40);
    painter.paint(picture(0, false));
    expect(painter.scale).toBeCloseTo(Math.sqrt(1000 / 180 / 40), 1);
    expect(canvas.width).toBeLessThan(400);
    expect(log).not.toContain('show');
    expect(settle()).toBeGreaterThan(3);
    expect(log.filter((entry) => entry === 'show')).toHaveLength(1);
    expect([canvas.width, canvas.height, painter.scale]).toEqual([1000, 800, 1]);
  });

  it('keeps one sharpness over the notches of a mouse wheel, and draws none of the pictures between them in full', () => {
    const { painter, canvas, draws, frame, log } = device(40);
    painter.paint(picture(0, false)); while (frame());
    draws.length = 0; log.length = 0; const widths = new Set<number>();
    for (let notch = 1; notch <= 6; notch += 1) {
      painter.paint(picture(notch, true)); widths.add(canvas.width);
      painter.paint(picture(notch, false)); widths.add(canvas.width);
      frame(); frame();
    }
    expect(widths.size).toBe(1);
    expect(log).not.toContain('show');
    // The movement's last picture is not drawn a second time when it comes to rest.
    expect(draws.filter((draw) => !draw.picture)).toHaveLength(6);
  });

  it('covers every row once, and finishes what a pass reads before the pass begins', () => {
    const { painter, draws, settle } = device(40);
    const passes = [pass('f', 0, { target: 'field' }), pass('f', 0, { inputs: { uField: 'field' }, blend: true })];
    painter.paint(picture(0, false, { passes })); draws.length = 0; settle();
    const [read, shown] = [draws.filter((draw) => draw.target), draws.filter((draw) => !draw.target)];
    for (const group of [read, shown]) {
      expect(group[0]!.rows!.from).toBe(0); expect(group.at(-1)!.rows!.to).toBe(800);
      group.slice(1).forEach((draw, index) => expect(draw.rows!.from).toBe(group[index]!.rows!.to));
    }
    expect(draws.indexOf(shown[0]!)).toBe(read.length);
    // The sharp picture has targets of its own.
    expect(read[0]!.target).not.toBe('field'); expect(shown[0]!.inputs!.uField).toBe(read[0]!.target);
    expect(shown.every((draw) => draw.picture)).toBe(true);
  });

  it('asks for the next strip only when the last one is drawn', () => {
    const quick = device(40); quick.painter.paint(picture(0, false)); const frames = quick.settle();
    const busy = device(40); busy.state.busy = 2; busy.painter.paint(picture(0, false));
    expect(busy.settle()).toBeGreaterThan(frames * 2);
  });

  it('halves the pixels of a movement that still comes late, until it rests', () => {
    const { painter, state, settle } = device(12);
    painter.paint(picture(0, false)); settle();
    painter.paint(picture(1, true)); const first = painter.scale;
    state.latency = 33; painter.paint(picture(2, true)); const second = painter.scale;
    expect(second).toBeCloseTo(first * Math.SQRT1_2);
    state.latency = 16; painter.paint(picture(3, true)); expect(painter.scale).toBe(second);
    state.latency = 33; for (let x = 4; x < 9; x += 1) painter.paint(picture(x, true));
    expect(painter.scale).toBe(0.35);
    state.latency = 16; painter.paint(picture(8, false)); settle(); expect(painter.scale).toBe(1);
    painter.paint(picture(9, true)); expect(painter.scale).toBe(first);
  });

  it('leaves a picture alone that is on screen or being made sharp', () => {
    const { painter, draws, frame, settle, log } = device(40);
    painter.paint(picture(0, false)); frame(); const { length } = draws;
    painter.paint(picture(0, false)); expect(draws).toHaveLength(length);
    settle(); const done = draws.length;
    const strips = draws.filter((draw) => draw.picture).map((draw) => draw.rows!);
    expect(strips.reduce((sum, rows) => sum + rows.to - rows.from, 0)).toBe(800);
    painter.paint(picture(0, false)); expect(draws).toHaveLength(done);
    expect(log.filter((entry) => entry === 'show')).toHaveLength(1);
  });

  it('draws in full before it returns for a caller that copies the canvas', () => {
    const { painter, canvas, waiting } = device(40);
    painter.paint(picture(0, false, { atOnce: true }));
    expect([canvas.width, painter.scale, waiting()]).toEqual([1000, 1, 0]);
    painter.paint(picture(1, true, { atOnce: true })); expect(painter.scale).toBeLessThan(0.5);
    painter.paint(picture(1, false, { atOnce: true })); expect([canvas.width, waiting()]).toEqual([1000, 0]);
  });

  it('reports a pass that fails, draws the others, and measures again without it', () => {
    const { painter, state, draws } = device(1); state.failing = 'g';
    const passes = [pass('g', 0), pass('f', 0)];
    expect([...painter.paint(picture(0, false, { passes }))]).toEqual([['g', 'broken']]);
    expect(draws.at(-1)).toMatchObject({ width: 1000, height: 800, rows: undefined });
    expect(painter.paint(picture(0, false)).size).toBe(0);
  });

  it('stops when the picture is cleared, thrown away, or the device is lost', () => {
    for (const end of ['clear', 'dispose', 'lost'] as const) {
      const { painter, state, log, frame, settle } = device(40);
      painter.paint(picture(0, false)); frame();
      if (end === 'clear') painter.clear(CSS); else if (end === 'dispose') painter.dispose(); else state.lost = true;
      settle(); expect(log).not.toContain('show');
    }
  });
});
