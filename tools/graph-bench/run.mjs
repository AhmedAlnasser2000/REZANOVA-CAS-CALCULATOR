#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Graph benchmark harness (non-gating). Measures gesture responsiveness for
// Calcwiz and the local Equation.io mirror on identical cases.
//
//   node tools/graph-bench/run.mjs --target calcwiz --url http://127.0.0.1:4173/
//   node tools/graph-bench/run.mjs --target equation-io --url http://127.0.0.1:4177/
//   node tools/graph-bench/run.mjs --target geogebra --suite sliders --url http://127.0.0.1:8888/graphing.html
//
// Options: --gpu hardware|swiftshader, --cases id,id, --out <dir>, --chrome <path>,
//          --repeat <n>, --suite gestures|sliders|static|view|all (default gestures),
//          --headed (a visible window), --cpu-throttle <n> (the processor
//          slowed n times), --capture (also count what reaches the screen),
//          --capture-check (measure the capture itself on a page that
//          changes every frame, and exit). Calcwiz needs `npm run preview:test` (or any served
//          build); Equation.io commands live in playground/sources/metadata/equation-io.yaml.
//
// The slider suite (GRAPH-E0) drags a slider across its range and then plays
// it, and reports how often the value changed, how often a new picture was
// drawn, the longest wait for one, and, for the line y = a, how long each
// value took to appear.
//
// The static suite enters each scenario as a still graph (Calcwiz, and Equation.io under --capture) and
// reports the time to its first picture and to its finished one.
//
// --capture is the yardstick shared by every tool: the browser's own screen
// capture, with the moving controls made transparent so that only the graph
// changes the screen, counted whenever a captured frame differs from the one
// before. It costs some speed, so the other counts are taken without it.
import { createHash } from 'node:crypto';
import fs from 'node:fs/promises';
import path from 'node:path';
import { chromium } from '@playwright/test';
import { selectGraphBenchCases } from './cases.mjs';
import { installGraphBenchInstrumentation } from './instrument.mjs';
import {
  aggregateRuns, changedFrameTimes, levelFromPixel, markdownTable, pictureTimes, probeDelays, quantile, summarizeAfterInput, summarizeFrames, summarizeMotionWaits, summarizePictures,
  summarizeValueChanges,
} from './summary.mjs';

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : fallback;
};
const target = option('--target', 'calcwiz');
const url = option('--url', target === 'calcwiz' ? 'http://127.0.0.1:4173/' : 'http://127.0.0.1:4177/');
const gpu = option('--gpu', 'hardware');
const outDir = path.resolve(option('--out', '.task_tmp/graph-bench'));
const chromePath = option('--chrome', process.env.GRAPH_GPU_CHROME ?? '/usr/bin/google-chrome');
const repeat = Math.max(1, Number(option('--repeat', '1')));
const suite = option('--suite', 'gestures');
const headed = args.includes('--headed');
const cpuThrottle = Math.max(1, Number(option('--cpu-throttle', '1')));
const capture = args.includes('--capture');
const captureCheck = args.includes('--capture-check');
const cases = selectGraphBenchCases(option('--cases', '')?.split(',').filter(Boolean), suite);
if (!['calcwiz', 'equation-io', 'geogebra'].includes(target)) throw new Error(`Unknown --target ${target}`);
if (!['hardware', 'swiftshader'].includes(gpu)) throw new Error(`Unknown --gpu ${gpu}`);

const GPU_ARGS = {
  hardware: ['--enable-gpu', '--use-gl=angle', '--use-angle=gl', '--ignore-gpu-blocklist'],
  swiftshader: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
};

/** Types a row into the last (empty) expression row; a new empty row appears below it. */
async function enterCalcwizRow(page, row) {
  await page.locator('math-field').last().evaluate((element, value) => {
    element.setValue(value);
    element.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
  }, row);
}

async function prepareCalcwiz(page, entry, rows = entry.calcwizRows ?? [entry.calcwiz]) {
  await page.goto(url);
  // A build from before APP-FRAME1, measured for comparison, has "New Graph" in its other menu.
  await page.getByTestId('workspace-tab-add').click();
  if (await page.getByRole('menuitem', { name: 'Graphing', exact: true }).count() === 0) await page.getByTestId('workspace-tab-add-menu').click();
  await page.getByRole('menuitem', { name: /^(?:Graphing|New Graph)$/u }).click();
  await page.getByTestId('graph-page').waitFor();
  // Rows are entered in order; each one makes a new empty row below it.
  for (const row of rows) {
    await enterCalcwizRow(page, row);
    if (entry.calcwizRows) await page.waitForTimeout(400);
  }
  if (entry.slider && rows.length > 0) await page.getByTestId(`graph-parameter-${entry.slider}`).waitFor();
  if (entry.pane === 'complex') {
    const canvas = page.getByTestId('graph-complex-viewport').getByLabel('Complex mapping visualization');
    await canvas.waitFor();
    return canvas;
  }
  if (entry.pane === 'real-3d') {
    await page.getByRole('button', { name: '3D' }).first().click();
    const canvas = page.getByTestId('graph-three-viewport').locator('.graph-three-canvas');
    await canvas.waitFor();
    return canvas;
  }
  const viewport = page.getByTestId('graph-viewport');
  await viewport.waitFor();
  return viewport;
}

async function prepareEquationIo(page, entry) {
  // Rows travel in the link, separated by semicolons. The play case swaps the slider row for a time-driven one.
  const rows = entry.gesture === 'slider-play' ? entry.equationIoPlay : entry.equationIoRows ?? [entry.equationIo];
  await page.goto(`${url.replace(/\/$/, '')}/#${rows.map((row) => encodeURIComponent(row)).join(';')}`);
  const canvas = page.locator('#gl');
  await canvas.waitFor();
  return canvas;
}

async function runCase(page, entry, iteration) {
  const surface = target === 'calcwiz' ? await prepareCalcwiz(page, entry) : await prepareEquationIo(page, entry);
  await page.waitForTimeout(1200);
  const box = await surface.boundingBox();
  if (!box) throw new Error(`${entry.id}: gesture surface has no bounds`);
  const prefix = path.join(outDir, `${target}-${gpu}-${entry.id}-${iteration}`);
  await page.screenshot({ path: `${prefix}-before.png` });
  const frame = () => page.evaluate(() => new Promise(requestAnimationFrame));
  const mark = await page.evaluate(() => window.__graphBenchMark());
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.evaluate(() => window.__graphBenchStartFrames());
  if (entry.gesture === 'orbit') {
    if (target === 'calcwiz') await page.keyboard.down('Alt');
    await page.mouse.down();
    for (let step = 1; step <= 40; step += 1) {
      await page.mouse.move(box.x + box.width / 2 + step * 5.5, box.y + box.height / 2 + step * 3);
      await frame();
    }
    await page.mouse.up();
    if (target === 'calcwiz') await page.keyboard.up('Alt');
  } else {
    for (let step = 0; step < 12; step += 1) {
      await page.mouse.wheel(0, -60);
      await frame();
    }
  }
  const inputEnd = await page.evaluate(() => performance.now());
  const frames = await page.evaluate(() => window.__graphBenchStopFrames());
  await page.waitForTimeout(1500);
  const channels = await page.evaluate(({ mark, inputEnd }) => window.__graphBenchSince(mark, inputEnd), { mark, inputEnd });
  await page.screenshot({ path: `${prefix}-after.png` });
  const status = target === 'calcwiz'
    ? await page.locator('.graph-status').first().textContent().catch(() => null)
    : null;
  return { case: entry.id, iteration, gesture: entry.gesture, ...summarizeFrames(frames), ...channels,
    status: status?.trim() ?? null, screenshots: [`${prefix}-before.png`, `${prefix}-after.png`] };
}

// What moves on the page besides the graph while a slider moves: made transparent (still clickable) under --capture.
const MOVING_CONTROLS = {
  calcwiz: '.graph-expression-rail, .graph-toolbar, .graph-status, .graph-search-note',
  'equation-io': '#panel',
  geogebra: '.toolbar',
};

/** GeoGebra's Graphing app (the local mirror): commands through its applet, which loads some of them a moment late. */
async function prepareGeogebra(page, entry) {
  if (!entry.geogebraRows) throw new Error('GeoGebra Graphing cannot draw this scenario');
  await page.goto(url, { timeout: 120_000 });
  await page.waitForFunction(() => typeof window.ggbApplet?.evalCommand === 'function', null, { timeout: 480_000 });
  const rows = ['a = Slider(-3, 3, 0.1)', ...entry.geogebraRows];
  let refused = 'the applet never accepted commands';
  for (let attempt = 0; attempt < 60 && refused !== null; attempt += 1) {
    refused = await page.evaluate((commands) => {
      try {
        for (const name of window.ggbApplet.getAllObjectNames()) window.ggbApplet.deleteObject(name);
        for (const command of commands) if (!window.ggbApplet.evalCommand(command)) return `GeoGebra refused: ${command}`;
        window.ggbApplet.setValue('a', 1);
        return null;
      } catch (error) { return `not ready: ${String(error).slice(0, 80)}`; }
    }, rows);
    if (refused?.startsWith('GeoGebra refused')) throw new Error(refused);
    if (refused !== null) await page.waitForTimeout(1000);
  }
  if (refused !== null) throw new Error(refused);
  await page.evaluate(() => { window.__graphBench.countStrokes = true; });
  return page.locator('.EuclidianPanel canvas').first();
}

// How each tool's slider is found and played. `play: null` means the tool has no play control and the case's own
// rows move by themselves (Equation.io's time variable), so there are no value changes to count.
const SLIDER_TOOLS = {
  calcwiz: {
    prepare: (page, entry) => prepareCalcwiz(page, entry),
    range: (page, entry) => page.getByLabel(`${entry.slider} slider`),
    watch: (page, entry) => page.evaluate(([symbol, probe]) => window.__graphBenchWatchSlider(symbol, probe), [entry.slider, entry.probe === 'level']),
    play: { start: (page, entry) => page.getByLabel(`Play ${entry.slider}`).click(), stop: (page, entry) => page.getByLabel(`Pause ${entry.slider}`).click() },
    status: (page) => page.locator('.graph-status').first().textContent().catch(() => null),
  },
  geogebra: {
    prepare: (page, entry) => prepareGeogebra(page, entry),
    range: (page) => page.locator('.toolbar input[type=range]').first(),
    // The slider's value is read once every animation frame and recorded when it has changed.
    watch: (page) => page.evaluate(() => {
      let last = Number.NaN;
      const read = () => {
        const value = window.ggbApplet.getValue('a');
        if (value !== last) { last = value; window.__graphBench.sliderValues.push({ time: performance.now(), value }); }
        requestAnimationFrame(read);
      };
      read();
      return true;
    }),
    // The applet's own animation of the slider, the same as its play button.
    play: {
      start: (page) => page.evaluate(() => { window.ggbApplet.setAnimating('a', true); window.ggbApplet.startAnimation(); }),
      stop: (page) => page.evaluate(() => { window.ggbApplet.stopAnimation(); }),
    },
    status: async () => null,
  },
  'equation-io': {
    prepare: (page, entry) => prepareEquationIo(page, entry),
    range: (page) => page.locator('input.eq-slider-range').first(),
    watch: async () => true,
    play: null,
    status: async () => null,
  },
};

/**
 * Keeps the capture regular. Chrome's capture delivers a frame when the page's picture changes, and it samples
 * less evenly when the changed area keeps changing its size (an SVG curve flattening and steepening): on such a
 * page it skipped up to 16 frames in a row that the page did draw. This veil changes the whole window on every
 * animation frame by an amount below one pixel level, so every frame is delivered and none differs because of
 * it (`--capture-check` proves both).
 */
const STEADY_CAPTURE = () => {
  if (window.__graphBenchVeil) return;
  const veil = document.createElement('div');
  veil.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:2147483647;background:#000;opacity:0.0005';
  document.documentElement.append(veil);
  window.__graphBenchVeil = veil;
  let on = false;
  const tick = () => { on = !on; veil.style.opacity = on ? '0.001' : '0.0005'; requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
};

/** Records the browser's screen capture: a time (ms since the epoch) and a digest of every frame it delivers. */
async function startScreenCapture(page) {
  await page.evaluate(STEADY_CAPTURE);
  const session = await page.context().newCDPSession(page);
  const frames = [];
  session.on('Page.screencastFrame', (frame) => {
    frames.push({ time: frame.metadata.timestamp * 1000, digest: createHash('sha1').update(frame.data).digest('hex') });
    void session.send('Page.screencastFrameAck', { sessionId: frame.sessionId }).catch(() => {});
  });
  await session.send('Page.startScreencast', { format: 'jpeg', quality: 60, maxWidth: 720, maxHeight: 470, everyNthFrame: 1 });
  const stop = async () => { await session.send('Page.stopScreencast').catch(() => {}); return frames; };
  // The frames so far, for a caller that waits for the screen to come to rest.
  stop.frames = frames;
  return stop;
}

/** The page's performance clock as milliseconds since the epoch, the capture's clock. */
const wallClock = (page) => page.evaluate(() => performance.timeOrigin + performance.now());

const DRAG_MS = 3000;
const PLAY_MS = 6000;
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Drags the slider across its range at a steady pace, or plays it, and measures what the page drew meanwhile. */
async function runSliderCase(page, entry, iteration) {
  const tool = SLIDER_TOOLS[target];
  if (!tool) throw new Error(`${target} has no slider cases yet`);
  await tool.prepare(page, entry);
  await page.waitForTimeout(1500);
  const prefix = path.join(outDir, `${target}-${gpu}-x${cpuThrottle}-${entry.id}-${iteration}`);
  if (entry.select && target === 'calcwiz') {
    const host = page.getByTestId('graph-viewport');
    const hostBox = await host.boundingBox();
    const [xMin, xMax, yMin, yMax] = (await host.getAttribute('data-viewport')).split(',').map(Number);
    await page.mouse.click(hostBox.x + (entry.select[0] - xMin) / (xMax - xMin) * hostBox.width,
      hostBox.y + (yMax - entry.select[1]) / (yMax - yMin) * hostBox.height);
    await page.waitForTimeout(800);
  }
  const dragging = entry.gesture === 'slider-drag';
  const track = dragging || tool.play ? await tool.range(page, entry).boundingBox() : null;
  if ((dragging || tool.play) && !track) throw new Error(`${entry.id}: the slider has no bounds`);
  if (!await tool.watch(page, entry)) throw new Error(`${entry.id}: the slider's value is not shown`);
  const view = entry.probe === 'level' && target === 'calcwiz' ? await page.getByTestId('graph-viewport').evaluate((host) => {
    const [, , yMin, yMax] = host.getAttribute('data-viewport').split(',').map(Number);
    return { yMin, yMax, height: host.getBoundingClientRect().height };
  }) : null;
  await page.screenshot({ path: `${prefix}-before.png` });
  let stopCapture = null;
  if (capture) {
    await page.addStyleTag({ content: `${MOVING_CONTROLS[target]} { opacity: 0 !important; }` });
    await page.waitForTimeout(300);
    stopCapture = await startScreenCapture(page);
  }
  const mark = await page.evaluate(() => window.__graphBenchMark());
  await page.evaluate(() => window.__graphBenchStartFrames());
  const start = await page.evaluate(() => performance.now());
  const startWall = capture ? await wallClock(page) : 0;
  if (entry.gesture === 'slider-drag') {
    // One pointer move about every 16 ms of real time, whether or not the page keeps up.
    const y = track.y + track.height / 2;
    const from = track.x + 8; const to = track.x + track.width - 8;
    await page.mouse.move(from, y);
    await page.mouse.down();
    const began = Date.now();
    for (let elapsed = 0; elapsed < DRAG_MS; elapsed = Date.now() - began) {
      await page.mouse.move(from + (to - from) * (elapsed / DRAG_MS), y);
      await wait(Math.max(0, 16 - ((Date.now() - began) - elapsed)));
    }
    await page.mouse.move(to, y);
    await page.mouse.up();
  } else {
    if (tool.play) await tool.play.start(page, entry);
    await wait(PLAY_MS);
    if (tool.play) await tool.play.stop(page, entry);
  }
  const end = await page.evaluate(() => performance.now());
  const endWall = capture ? await wallClock(page) : 0;
  const frames = await page.evaluate(() => window.__graphBenchStopFrames());
  await page.waitForTimeout(1500);
  const screenChanges = stopCapture ? changedFrameTimes(await stopCapture()) : null;
  const screen = screenChanges ? summarizePictures(screenChanges, startWall, endWall) : null;
  // How long the screen went on changing after the hand let go (or Play was paused): 0 when it was already at rest.
  const afterEnd = screenChanges ? summarizeAfterInput(screenChanges, endWall).lastMs ?? 0 : undefined;
  const channels = await page.evaluate(({ mark, inputEnd }) => window.__graphBenchSince(mark, inputEnd), { mark, inputEnd: end });
  const data = await page.evaluate((mark) => window.__graphBenchSliderData(mark), mark);
  await page.screenshot({ path: `${prefix}-after.png` });
  const status = await tool.status(page);
  // A new picture is a frame in which sampled geometry, a GPU field, a complex tile or a canvas image was drawn.
  const drawn = {
    svg: pictureTimes(data.svgGeometryWrites, frames), webgl: pictureTimes(data.webglDraws, frames),
    tiles: pictureTimes(data.complexTileUpdates, frames), canvas: pictureTimes(data.canvasImageDraws, frames),
    strokes: pictureTimes(data.canvasStrokes, frames),
  };
  const pictures = [...new Set(Object.values(drawn).flat())].sort((a, b) => a - b);
  // A drag's values are the hand's (input events); play's are the page's own (the shown value).
  // A tool with no play control has no value to watch: its motion is whatever it draws.
  const changes = dragging ? data.sliderInputs : tool.play ? data.sliderValues : null;
  // The capture's clock is the wall clock; the page's marks are on its performance clock.
  const toWall = (time) => time + (startWall - start);
  const moves = changes?.filter((change) => change.time >= start && change.time <= end) ?? [];
  const waits = !screenChanges ? null : moves.length > 0
    ? summarizeMotionWaits(screenChanges, toWall(moves[0].time), toWall(moves.at(-1).time))
    : summarizeMotionWaits(screenChanges, startWall, endWall);
  // Jobs our sampling worker finished during the motion, at whatever quality the moving picture is drawn
  // (a stopped job reports no picture).
  const moving = (data.samplingJobs ?? []).filter((job) => job.time <= end && job.status !== 'cancelled');
  const sampling = moving.length > 0 ? {
    samplingRoundTripMs: Number(quantile(moving.map((job) => job.roundTripMs), 0.5).toFixed(2)),
    samplingComputeMs: Number(quantile(moving.map((job) => job.computeMs).filter((value) => value !== null), 0.5)?.toFixed(2) ?? Number.NaN),
  } : {};
  const probe = view ? probeDelays(changes, data.probeSamples.map((sample) => ({ time: sample.time, value: levelFromPixel(sample.y, view) })), 0.02) : {};
  return { case: entry.id, iteration, gesture: entry.gesture, cpuThrottle, durationMs: Math.round(end - start),
    ...(changes ? summarizeValueChanges(changes, start, end) : {}), ...summarizePictures(pictures, start, end),
    svgPictures: drawn.svg.filter((time) => time <= end).length, webglPictures: drawn.webgl.filter((time) => time <= end).length,
    tilePictures: drawn.tiles.filter((time) => time <= end).length, canvasPictures: drawn.canvas.filter((time) => time <= end).length,
    strokePictures: drawn.strokes.filter((time) => time <= end).length,
    ...(screen ? { screenPicturesPerSecond: screen.picturesPerSecond, screenLongestGapMs: screen.longestGapMs } : {}),
    ...(waits ? { screenFirstResponseMs: waits.firstResponseMs, screenLongestGapMovingMs: waits.longestGapMovingMs } : {}),
    ...(afterEnd === undefined ? {} : { screenSettleMs: afterEnd }),
    ...sampling,
    ...probe, ...summarizeFrames(frames), shaderCompiles: channels.shaderCompiles, longTaskCount: channels.longTaskCount,
    longestTaskMs: channels.longestTaskMs,
    settleMs: Math.max(channels.svgGeometry.lastAfterInputMs ?? 0, channels.webgl.lastAfterInputMs ?? 0,
      channels.complexTiles.lastAfterInputMs ?? 0, channels.canvasImage.lastAfterInputMs ?? 0),
    status: status?.trim() ?? null, screenshots: [`${prefix}-before.png`, `${prefix}-after.png`] };
}

const VIEW_MS = 3000;

/**
 * Moves the view steadily for three seconds, by a drag (pan) or by the wheel (zoom in, then out), and
 * measures what the screen showed meanwhile and how long it went on changing afterwards. For our own page
 * it also counts how often the sampled curves were drawn anew while the view moved.
 */
async function runViewCase(page, entry, iteration) {
  const ours = target === 'calcwiz';
  if (!ours && target !== 'equation-io') throw new Error(`${target} has no view cases`);
  if (!capture) throw new Error('view cases are measured from the screen: run them with --capture');
  const surface = ours ? await prepareCalcwiz(page, entry) : await prepareEquationIo(page, entry);
  await page.waitForTimeout(1500);
  const box = await surface.boundingBox();
  if (!box) throw new Error(`${entry.id}: the graph has no bounds`);
  const prefix = path.join(outDir, `${target}-${gpu}-x${cpuThrottle}-${entry.id}-${iteration}`);
  await page.addStyleTag({ content: `${MOVING_CONTROLS[target]} { opacity: 0 !important; }` });
  await page.waitForTimeout(300);
  const stopCapture = await startScreenCapture(page);
  const centre = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  await page.mouse.move(centre.x, centre.y);
  await page.waitForTimeout(300);
  const mark = await page.evaluate(() => window.__graphBenchMark());
  await page.evaluate(() => window.__graphBenchStartFrames());
  const start = await page.evaluate(() => performance.now());
  const startWall = await wallClock(page);
  const began = Date.now();
  if (entry.gesture === 'view-pan') {
    // One pointer move about every 16 ms of real time, a third of the graph's width in all.
    await page.mouse.down();
    for (let elapsed = 0; elapsed < VIEW_MS; elapsed = Date.now() - began) {
      const share = elapsed / VIEW_MS;
      await page.mouse.move(centre.x + box.width / 3 * share, centre.y + box.height / 6 * share);
      await wait(Math.max(0, 16 - ((Date.now() - began) - elapsed)));
    }
    await page.mouse.up();
  } else {
    // One small wheel step about every 16 ms: in for the first half (about four times), then out again.
    for (let elapsed = 0; elapsed < VIEW_MS; elapsed = Date.now() - began) {
      await page.mouse.wheel(0, elapsed < VIEW_MS / 2 ? -10 : 10);
      await wait(Math.max(0, 16 - ((Date.now() - began) - elapsed)));
    }
  }
  const end = await page.evaluate(() => performance.now());
  const endWall = await wallClock(page);
  const frames = await page.evaluate(() => window.__graphBenchStopFrames());
  await page.waitForTimeout(1500);
  const screenChanges = changedFrameTimes(await stopCapture());
  const screen = summarizePictures(screenChanges, startWall, endWall);
  const waits = summarizeMotionWaits(screenChanges, startWall, endWall);
  const channels = await page.evaluate(({ mark, inputEnd }) => window.__graphBenchSince(mark, inputEnd), { mark, inputEnd: end });
  // Our page only: the frames in which sampled geometry was written anew while the view moved.
  const data = ours ? await page.evaluate((mark) => window.__graphBenchSliderData(mark), mark) : null;
  const resampled = data ? summarizePictures(pictureTimes(data.svgGeometryWrites, frames), start, end) : null;
  await page.screenshot({ path: `${prefix}-after.png` });
  return { case: entry.id, iteration, gesture: entry.gesture, cpuThrottle, durationMs: Math.round(end - start),
    screenPicturesPerSecond: screen.picturesPerSecond, screenLongestGapMs: screen.longestGapMs,
    screenFirstResponseMs: waits.firstResponseMs, screenLongestGapMovingMs: waits.longestGapMovingMs,
    screenSettleMs: summarizeAfterInput(screenChanges, endWall).lastMs ?? 0,
    ...(resampled ? { resampledPerSecond: resampled.picturesPerSecond, resampleLongestGapMs: resampled.longestGapMs } : {}),
    ...summarizeFrames(frames), longTaskCount: channels.longTaskCount, longestTaskMs: channels.longestTaskMs,
    status: ours ? (await page.locator('.graph-status').first().textContent().catch(() => null))?.trim() ?? null : null,
    screenshots: [`${prefix}-after.png`] };
}

/** Replaces Equation.io's rows by typing into its editor in one step, as a paste would. */
async function enterEquationIoRows(page, rows) {
  await page.locator('#equations').click();
  await page.keyboard.press('Control+A');
  await page.keyboard.insertText(rows.join('\n'));
}

/**
 * Enters a scenario as a still graph and times its first and its finished picture. Under --capture the times
 * are read from the screen (the first and the last change after the typed row), which is the same measure
 * for every tool; our own page's marks are reported beside them.
 */
async function runStaticCase(page, entry, iteration) {
  const ours = target === 'calcwiz';
  if (!ours && (target !== 'equation-io' || !capture)) throw new Error(`${target} has static cases only as equation-io under --capture`);
  // Everything but the graph itself first (the slider rows), so the clock covers the graph alone.
  // (Our complex pane only exists once its function is entered, so the wait is for the real viewport.)
  const rows = ours ? entry.calcwizRows : entry.equationIoRows;
  if (ours) await prepareCalcwiz(page, { ...entry, pane: 'real' }, rows.slice(0, -1));
  else await prepareEquationIo(page, { ...entry, equationIoRows: ['y = 99'] });
  await page.waitForTimeout(1500);
  const prefix = path.join(outDir, `${target}-${gpu}-x${cpuThrottle}-${entry.id}-${iteration}`);
  let stopCapture = null;
  if (capture) {
    // Carets and status texts are not the graph: made transparent, still usable.
    await page.addStyleTag({ content: `${MOVING_CONTROLS[target]} { opacity: 0 !important; }` });
    await page.waitForTimeout(300);
    stopCapture = await startScreenCapture(page);
    await page.waitForTimeout(300);
  }
  const mark = ours ? await page.evaluate(() => window.__graphBenchMark()) : null;
  const inputWall = capture ? await wallClock(page) : 0;
  if (ours) await enterCalcwizRow(page, rows.at(-1));
  else await enterEquationIoRows(page, rows);
  const drawnSoFar = () => (ours ? page.evaluate((mark) => {
    const since = window.__graphBenchSince(mark, mark.time);
    return since.svgGeometry.count + since.webgl.count + since.complexTiles.count + since.canvasImage.count;
  }, mark) : 0);
  const screenChangesSoFar = () => (stopCapture ? changedFrameTimes(stopCapture.frames).filter((time) => time >= inputWall).length : 0);
  // Finished: nothing new has come for 1.2 s (30 s at most), on the screen and in our page's own counts, and
  // our status reads Ready.
  let previous = ''; let quietSince = Date.now(); const began = Date.now();
  while (Date.now() - began < 30_000) {
    const status = ours ? (await page.locator('.graph-status').first().textContent().catch(() => ''))?.trim() : 'Ready';
    const seen = `${await drawnSoFar()}:${screenChangesSoFar()}`;
    if (seen !== previous || status !== 'Ready') { previous = seen; quietSince = Date.now(); }
    if (seen !== '0:0' && Date.now() - quietSince >= 1200) break;
    await wait(100);
  }
  const screen = stopCapture ? summarizeAfterInput(changedFrameTimes(await stopCapture()), inputWall) : null;
  const channels = ours ? await page.evaluate((mark) => window.__graphBenchSince(mark, mark.time), mark) : null;
  await page.screenshot({ path: `${prefix}-after.png` });
  const drawn = channels ? [channels.svgGeometry, channels.webgl, channels.complexTiles, channels.canvasImage].filter((channel) => channel.count > 0) : [];
  if (ours && drawn.length === 0) throw new Error(`${entry.id}: nothing was drawn`);
  if (screen && screen.firstMs === null) throw new Error(`${entry.id}: the screen did not change`);
  return { case: entry.id, iteration, gesture: entry.gesture, cpuThrottle,
    ...(ours ? { firstPictureMs: Math.min(...drawn.map((channel) => channel.firstMs)), finishedMs: Math.max(...drawn.map((channel) => channel.lastAfterInputMs)),
      longTaskCount: channels.longTaskCount, longestTaskMs: channels.longestTaskMs, shaderCompiles: channels.shaderCompiles } : {}),
    ...(screen ? { screenFirstMs: screen.firstMs, screenFinishedMs: screen.lastMs } : {}),
    status: ours ? (await page.locator('.graph-status').first().textContent().catch(() => null))?.trim() ?? null : null,
    screenshots: [`${prefix}-after.png`] };
}

await fs.mkdir(outDir, { recursive: true });
// A visible window must keep its full speed when another window covers it or takes the focus.
const HEADED_ARGS = ['--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling'];
const browser = await chromium.launch({ headless: !headed, executablePath: chromePath, args: [...GPU_ARGS[gpu], ...(headed ? HEADED_ARGS : [])] });
if (captureCheck) {
  // Three questions about the capture itself, three seconds each:
  // does it count every change of a page that changes wholly on every frame; does it count nothing on a page
  // that stands still; does it count every change of a small moving part (the case of a thin curve).
  const pages = {
    'whole page changing': '<div id="box" style="width:100vw;height:100vh"></div><script>let n = 0; const tick = () => { n += 1; box.style.background = `rgb(${n % 256}, ${(n * 7) % 256}, ${(n * 13) % 256})`; requestAnimationFrame(tick); }; requestAnimationFrame(tick);</script>',
    'still page': '<div style="width:100vw;height:100vh;background:linear-gradient(90deg,#123,#fed)"></div><script>let n = 0; const tick = () => { n += 1; requestAnimationFrame(tick); }; requestAnimationFrame(tick);</script>',
    'thin line whose length keeps changing': '<svg width="1440" height="940" style="background:#111"><path id="line" stroke="#6f6" stroke-width="2" fill="none"/></svg><script>let n = 0; const tick = () => { n += 1; const h = 200 * Math.sin(n / 29); line.setAttribute("d", `M0 ${470 - h}L${200 + (n * 37) % 1200} ${470 + h}`); requestAnimationFrame(tick); }; requestAnimationFrame(tick);</script>',
  };
  for (const [name, body] of Object.entries(pages)) {
    const page = await browser.newPage({ viewport: { width: 1440, height: 940 }, deviceScaleFactor: 1 });
    await page.setContent(`<body style="margin:0">${body}`);
    await page.waitForTimeout(500);
    const stop = await startScreenCapture(page);
    const startWall = await wallClock(page);
    const firstFrame = await page.evaluate(() => n);
    await wait(3000);
    const lastFrame = await page.evaluate(() => n);
    const endWall = await wallClock(page);
    const counted = summarizePictures(changedFrameTimes(await stop()), startWall, endWall);
    const made = name === 'still page' ? 0 : (lastFrame - firstFrame) / ((endWall - startWall) / 1000);
    process.stdout.write(`capture check (${headed ? 'visible window' : 'headless'}), ${name}: the page changed ${made.toFixed(1)} times a second (${((lastFrame - firstFrame) / ((endWall - startWall) / 1000)).toFixed(1)} animation frames a second); the capture counted ${counted.picturesPerSecond}, longest wait ${counted.longestGapMs} ms\n`);
    await page.close();
  }
  await browser.close();
  process.exit(0);
}
const results = [];
let renderer = null;
try {
  for (let iteration = 1; iteration <= repeat; iteration += 1) {
    for (const entry of cases) {
      const page = await browser.newPage({ viewport: { width: 1440, height: 940 }, deviceScaleFactor: 1 });
      const errors = [];
      page.on('pageerror', (error) => errors.push(error.message));
      await page.addInitScript(`(${installGraphBenchInstrumentation.toString()})()`);
      if (cpuThrottle > 1) {
        const session = await page.context().newCDPSession(page);
        await session.send('Emulation.setCPUThrottlingRate', { rate: cpuThrottle });
      }
      try {
        const run = entry.gesture.startsWith('slider-') ? runSliderCase : entry.gesture === 'static' ? runStaticCase
          : entry.gesture.startsWith('view-') ? runViewCase : runCase;
        const result = await run(page, entry, iteration);
        renderer ??= await page.evaluate(() => {
          const gl = document.createElement('canvas').getContext('webgl2');
          const info = gl?.getExtension('WEBGL_debug_renderer_info');
          return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : null;
        });
        results.push({ ...result, errors });
      } catch (error) {
        results.push({ case: entry.id, iteration, error: error instanceof Error ? error.message.split('\n')[0] : String(error), errors });
      } finally {
        await page.close();
      }
      process.stderr.write(`[graph-bench] ${target} ${entry.id} #${iteration} done\n`);
    }
  }
} finally {
  await browser.close();
}
const report = { target, url, gpu, renderer, headed, cpuThrottle, suite, browserVersion: browser.version(), capturedAt: new Date().toISOString(), results };
const label = suite === 'gestures' && cpuThrottle === 1 ? `${target}-${gpu}` : `${target}-${gpu}-${suite}-x${cpuThrottle}${capture ? '-capture' : ''}`;
const reportPath = path.join(outDir, `${label}-report.json`);
await fs.writeFile(reportPath, `${JSON.stringify(report, null, 2)}\n`);
const heading = `${target}, ${renderer ?? 'renderer unknown'}, ${headed ? 'visible window' : 'headless'}, processor slowed ${cpuThrottle}x, ${repeat} repeat(s)`;
if (results.some((result) => result.case?.startsWith('view-'))) {
  const table = markdownTable(aggregateRuns(results), [
    { key: 'screenPicturesPerSecond', title: 'On screen/s' }, { key: 'screenLongestGapMovingMs', title: 'Longest wait while moving (ms)' },
    { key: 'screenSettleMs', title: 'Last screen change after the end (ms)' },
    ...(target === 'calcwiz' ? [{ key: 'resampledPerSecond', title: 'Curves drawn anew/s' }, { key: 'resampleLongestGapMs', title: 'Longest wait for a new curve (ms)' },
      { key: 'longestTaskMs', title: 'Longest task (ms)' }] : []),
  ]);
  await fs.writeFile(path.join(outDir, `${label}-summary.md`), `${heading}\n\n${table}\n`);
  process.stdout.write(`${heading}\n\n${table}\n`);
} else if (results.some((result) => result.case?.startsWith('static-'))) {
  const table = markdownTable(aggregateRuns(results), [
    ...(capture ? [{ key: 'screenFirstMs', title: 'First change on screen (ms)' }, { key: 'screenFinishedMs', title: 'Last change on screen (ms)' }] : []),
    ...(target === 'calcwiz' ? [{ key: 'firstPictureMs', title: 'First picture (ms)' }, { key: 'finishedMs', title: 'Finished picture (ms)' },
      { key: 'longestTaskMs', title: 'Longest task (ms)' }] : []),
  ]);
  await fs.writeFile(path.join(outDir, `${label}-summary.md`), `${heading}\n\n${table}\n`);
  process.stdout.write(`${heading}\n\n${table}\n`);
} else if (results.some((result) => result.gesture?.startsWith('slider-') || result.case?.startsWith('slider-'))) {
  // The slider suite's table: medians over the repeats, with the range in brackets.
  const table = markdownTable(aggregateRuns(results), [
    { key: 'valueChangesPerSecond', title: 'Value changes/s' }, { key: 'picturesPerSecond', title: 'Pictures/s' },
    { key: 'longestGapMs', title: 'Longest wait (ms)' },
    ...(capture ? [{ key: 'screenPicturesPerSecond', title: 'On screen/s' }, { key: 'screenLongestGapMs', title: 'Longest wait on screen (ms)' },
      { key: 'screenFirstResponseMs', title: 'First move to picture (ms)' }, { key: 'screenLongestGapMovingMs', title: 'Longest wait while moving (ms)' }] : []), { key: 'probeMedianDelayMs', title: 'Value to picture, median (ms)' },
    { key: 'probeShownShare', title: 'Values shown' }, { key: 'longestTaskMs', title: 'Longest task (ms)' },
    { key: 'settleMs', title: 'Last picture after the end (ms)' },
    ...(capture ? [{ key: 'screenSettleMs', title: 'Last screen change after the end (ms)' }] : []),
    ...(target === 'calcwiz' ? [{ key: 'samplingRoundTripMs', title: 'Sampling job, request to result (ms)' },
      { key: 'samplingComputeMs', title: 'Sampling job, worker time (ms)' }] : []),
  ]);
  await fs.writeFile(path.join(outDir, `${label}-summary.md`), `${heading}\n\n${table}\n`);
  process.stdout.write(`${heading}\n\n${table}\n`);
} else {
  process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
}
