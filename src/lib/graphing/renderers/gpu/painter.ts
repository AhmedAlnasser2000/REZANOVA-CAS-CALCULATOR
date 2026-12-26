// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphGpuFieldLayer, GraphGpuFieldUniforms, GraphGpuProgram, GraphGpuShading } from './field-layer';
import { GRAPH_GPU_MIN_RENDER_SCALE, graphGpuFrameCostMs, nextGraphGpuRenderScale } from './policy';

// Draws a picture of several passes so that the page keeps up with the hand on every device (APP-FRAME1, F9).
//
// The cost of each new picture is measured once, while it rests. Where the picture fits into its share of a display
// frame, as on any graphics card made for it, it is drawn at once and in full. Where it does not (no graphics card,
// or a weak one), a moving picture is softer, at the sharpness that fits, and softer still if it comes late, since
// a movement also keeps the processor busy. It is not raised again between two notches of a mouse wheel. A resting
// picture is drawn in full out of sight, one strip a frame, and shown when it is complete; that ends the movement,
// and a new one before it stops it.

type Size = { width: number; height: number };
type Rows = { from: number; to: number };

export type GraphGpuPass = {
  /** Names the pass in the list of failures. */
  key: string;
  program: GraphGpuProgram;
  shading: GraphGpuShading;
  /** The uniforms for a picture with this many pixels to one CSS pixel. */
  uniforms(pixelRatio: number): GraphGpuFieldUniforms;
  target?: string;
  inputs?: Record<string, string>;
  blend?: boolean;
};

export type GraphGpuPicture = {
  passes: readonly GraphGpuPass[];
  cssSize: Size;
  /** Pixels to one CSS pixel at full sharpness. */
  pixelRatio: number;
  moving: boolean;
  /** The caller copies the canvas at once, so a resting picture is drawn in full before `paint` returns. */
  atOnce?: boolean;
};

export type GraphGpuPainter = {
  /** Draws the picture; the passes that failed, with the reason. */
  paint(picture: GraphGpuPicture): ReadonlyMap<string, string>;
  /** Shows nothing. */
  clear(cssSize: Size): void;
  /** The sharpness of the picture on screen, from 0.35 to 1. */
  readonly scale: number;
  dispose(): void;
};

type Clock = { now(): number; request(callback: () => void): number; cancel(handle: number): void };

/** The share of a 60 Hz display frame that a moving picture may take; the page needs the rest. */
const PICTURE_BUDGET_MS = 1000 / 60 / 3;
/** What a strip of the sharp picture may take. The page does not wait for it, but the next movement might. */
const STRIP_BUDGET_MS = 1000 / 60 * 2 / 3;
/** The cost is measured on a part of the picture: the smallest, of 1/64 and its doubles, that takes this long. */
const MEASURED_MS = 2;
/** Out of sight, the full picture has its own targets, so that the softer picture keeps its own. */
const SHARP = 'sharp:';

const browserClock: Clock = {
  now: () => performance.now(),
  request: (callback) => requestAnimationFrame(callback),
  cancel: (handle) => cancelAnimationFrame(handle),
};

export function createGraphGpuPainter(
  canvas: { width: number; height: number },
  layer: GraphGpuFieldLayer,
  clock: Clock = browserClock,
): GraphGpuPainter {
  /** The picture whose cost is known (its programs and its size), and the sharpness at which it fits. */
  let measured = { key: '', costMs: 0, scale: 1 };
  /** The sharpness of the movement under way. */
  let movingScale = 1;
  let shown = { picture: '', scale: 1 };
  let frame = 0;

  const stop = () => { if (frame) clock.cancel(frame); frame = 0; };
  const pixels = (cssSize: Size, ratio: number): Size => ({
    width: Math.max(1, Math.round(cssSize.width * ratio)), height: Math.max(1, Math.round(cssSize.height * ratio)),
  });
  const resize = (size: Size) => {
    if (canvas.width !== size.width) canvas.width = size.width;
    if (canvas.height !== size.height) canvas.height = size.height;
  };
  const run = (passes: readonly GraphGpuPass[], ratio: number, size: Size, options: { rows?: Rows; picture?: string } = {}) => {
    const failures = new Map<string, string>();
    for (const pass of passes) {
      if (failures.has(pass.key)) continue;
      const drawn = layer.draw(pass.program, pass.shading, pass.uniforms(ratio), size, {
        target: pass.target, inputs: pass.inputs, blend: pass.blend, rows: options.rows,
        ...(pass.target ? {} : { picture: options.picture }),
      });
      if (!drawn) failures.set(pass.key, layer.lastError ?? 'unknown');
    }
    return failures;
  };
  const drawNow = (picture: GraphGpuPicture, scale: number, content: string) => {
    const ratio = picture.pixelRatio * scale; const size = pixels(picture.cssSize, ratio);
    resize(size); layer.clear(size); layer.beginFrame();
    const failures = run(picture.passes, ratio, size);
    layer.endFrame();
    shown = { picture: content, scale };
    return failures;
  };

  /** Ms for the whole picture at full sharpness, without what every request to the device costs. */
  const measure = (picture: GraphGpuPicture, size: Size) => {
    const time = (rows: number) => {
      const started = clock.now();
      const failures = run(picture.passes, picture.pixelRatio, size, { rows: { from: 0, to: rows } });
      layer.finish();
      return { ms: clock.now() - started, failed: failures.size > 0 };
    };
    resize(size);
    // The first use of a program also compiles it.
    if (time(1).failed) return null;
    const request = time(1).ms;
    for (let part = 1 / 64; ; part *= 2) {
      const ms = Math.max(0, time(Math.ceil(size.height * part)).ms - request);
      if (ms >= MEASURED_MS || part >= 1) return ms / Math.min(1, part);
    }
  };

  /** Draws `picture` in full out of sight, one strip a frame, then shows it. */
  const sharpen = (picture: GraphGpuPicture, size: Size) => {
    const strip = Math.max(1, Math.floor(size.height * Math.min(1, STRIP_BUDGET_MS / measured.costMs)));
    const passes = picture.passes.map((pass) => ({
      ...pass, target: pass.target && SHARP + pass.target,
      inputs: pass.inputs && Object.fromEntries(Object.entries(pass.inputs).map(([name, key]) => [name, SHARP + key])),
    }));
    // A pass reads its neighbours' pixels, so what it reads is finished before it begins.
    const steps = [passes.filter((pass) => pass.target), passes.filter((pass) => !pass.target)]
      .filter((group) => group.length > 0)
      .flatMap((group) => Array.from({ length: Math.ceil(size.height / strip) }, (_, index) => ({
        group, rows: { from: index * strip, to: Math.min(size.height, (index + 1) * strip) },
      })));
    let drawn: () => boolean = () => true; let begun = false;
    const next = () => {
      frame = 0;
      if (layer.isContextLost()) return;
      if (drawn()) {
        if (!begun) { begun = true; layer.clearPicture(SHARP, size); }
        const step = steps.shift();
        if (!step) {
          resize(size); layer.showPicture(SHARP, size); shown = { ...shown, scale: 1 };
          movingScale = measured.scale;
          return;
        }
        // What cannot be drawn in full stays as it is on screen.
        if (run(step.group, picture.pixelRatio, size, { rows: step.rows, picture: SHARP }).size > 0) return;
        drawn = layer.whenDrawn();
      }
      frame = clock.request(next);
    };
    frame = clock.request(next);
  };

  return {
    paint(picture) {
      const { cssSize, moving, passes, pixelRatio } = picture;
      const full = pixels(cssSize, pixelRatio);
      const key = JSON.stringify([passes.map((pass) => [pass.program.key, pass.shading.id]), full.width, full.height]);
      const content = JSON.stringify([key, passes.map((pass) => pass.uniforms(pixelRatio))]);
      // A resting picture that is on screen already, or being made sharp, needs nothing more.
      if (!moving && shown.picture === content && (frame || shown.scale === 1)) return new Map();
      stop();
      if (!moving && measured.key !== key) {
        const costMs = passes.length > 0 ? measure(picture, full) : 0;
        // A picture that fails is drawn as far as it can be, and measured again without what failed.
        if (costMs === null) return drawNow(picture, 1, '');
        measured = { key, costMs, scale: costMs <= PICTURE_BUDGET_MS ? 1
          : Math.max(GRAPH_GPU_MIN_RENDER_SCALE, Math.sqrt(PICTURE_BUDGET_MS / costMs)) };
        shown = { picture: '', scale: 1 };
        movingScale = measured.scale;
      }
      if (!moving && (measured.scale === 1 || picture.atOnce)) {
        movingScale = measured.scale;
        return drawNow(picture, 1, content);
      }
      if (moving) {
        const next = nextGraphGpuRenderScale({ scale: movingScale, interacting: true },
          graphGpuFrameCostMs(layer.gpuFrameMs, layer.presentLatencyMs, 12), 12);
        if (measured.scale === 1) return drawNow(picture, movingScale = next, content);
        // Late although it should fit: half the pixels, so that one or two late pictures are all there are.
        if (next < movingScale) movingScale = Math.max(GRAPH_GPU_MIN_RENDER_SCALE, movingScale * Math.SQRT1_2);
      }
      // The movement's last picture is on screen when it comes to rest.
      const failures = shown.picture === content ? new Map<string, string>() : drawNow(picture, movingScale, content);
      if (!moving && failures.size === 0) sharpen(picture, full);
      return failures;
    },
    clear(cssSize) {
      stop(); shown = { picture: '', scale: 1 }; layer.clear(pixels(cssSize, 1));
    },
    get scale() { return shown.scale; },
    dispose: stop,
  };
}
