#!/usr/bin/env node
// Graph benchmark harness (non-gating). Measures gesture responsiveness for
// Calcwiz and the local Equation.io mirror on identical cases.
//
//   node tools/graph-bench/run.mjs --target calcwiz --url http://127.0.0.1:4173/
//   node tools/graph-bench/run.mjs --target equation-io --url http://127.0.0.1:4177/
//
// Options: --gpu hardware|swiftshader, --cases id,id, --out <dir>, --chrome <path>,
//          --repeat <n>, --suite gestures|sliders|all (default gestures),
//          --headed (a visible window), --cpu-throttle <n> (the processor
//          slowed n times). Calcwiz needs `npm run preview:test` (or any served
//          build); Equation.io commands live in playground/sources/metadata/equation-io.yaml.
//
// The slider suite (GRAPH-E0) drags a slider across its range and then plays
// it, and reports how often the value changed, how often a new picture was
// drawn, the longest wait for one, and, for the line y = a, how long each
// value took to appear.
import fs from 'node:fs/promises';
import path from 'node:path';
import { chromium } from '@playwright/test';
import { selectGraphBenchCases } from './cases.mjs';
import { installGraphBenchInstrumentation } from './instrument.mjs';
import {
  aggregateRuns, levelFromPixel, markdownTable, pictureTimes, probeDelays, summarizeFrames, summarizePictures, summarizeValueChanges,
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
const cases = selectGraphBenchCases(option('--cases', '')?.split(',').filter(Boolean), suite);
if (!['calcwiz', 'equation-io'].includes(target)) throw new Error(`Unknown --target ${target}`);
if (!['hardware', 'swiftshader'].includes(gpu)) throw new Error(`Unknown --gpu ${gpu}`);

const GPU_ARGS = {
  hardware: ['--enable-gpu', '--use-gl=angle', '--use-angle=gl', '--ignore-gpu-blocklist'],
  swiftshader: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
};

async function prepareCalcwiz(page, entry) {
  await page.goto(url);
  await page.getByTestId('workspace-tab-add-menu').click();
  await page.getByRole('menuitem', { name: 'New Graph' }).click();
  await page.getByTestId('graph-page').waitFor();
  // Rows are entered in order; each one makes a new empty row below it.
  for (const row of entry.calcwizRows ?? [entry.calcwiz]) {
    await page.locator('math-field').last().evaluate((element, value) => {
      element.setValue(value);
      element.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    }, row);
    if (entry.calcwizRows) await page.waitForTimeout(400);
  }
  if (entry.slider) await page.getByTestId(`graph-parameter-${entry.slider}`).waitFor();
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
  await page.goto(`${url.replace(/\/$/, '')}/#${encodeURIComponent(entry.equationIo)}`);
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

const DRAG_MS = 3000;
const PLAY_MS = 6000;
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Drags the slider across its range at a steady pace, or plays it, and measures what the page drew meanwhile. */
async function runSliderCase(page, entry, iteration) {
  if (target !== 'calcwiz') throw new Error(`${target} has no slider cases yet`);
  const surface = await prepareCalcwiz(page, entry);
  await page.waitForTimeout(1500);
  const prefix = path.join(outDir, `${target}-${gpu}-x${cpuThrottle}-${entry.id}-${iteration}`);
  if (entry.select) {
    const host = page.getByTestId('graph-viewport');
    const hostBox = await host.boundingBox();
    const [xMin, xMax, yMin, yMax] = (await host.getAttribute('data-viewport')).split(',').map(Number);
    await page.mouse.click(hostBox.x + (entry.select[0] - xMin) / (xMax - xMin) * hostBox.width,
      hostBox.y + (yMax - entry.select[1]) / (yMax - yMin) * hostBox.height);
    await page.waitForTimeout(800);
  }
  const range = page.getByLabel(`${entry.slider} slider`);
  const track = await range.boundingBox();
  if (!track) throw new Error(`${entry.id}: the slider has no bounds`);
  if (!await page.evaluate(([symbol, probe]) => window.__graphBenchWatchSlider(symbol, probe), [entry.slider, entry.probe === 'level'])) {
    throw new Error(`${entry.id}: the slider's value is not shown`);
  }
  const view = entry.probe === 'level' ? await page.getByTestId('graph-viewport').evaluate((host) => {
    const [, , yMin, yMax] = host.getAttribute('data-viewport').split(',').map(Number);
    return { yMin, yMax, height: host.getBoundingClientRect().height };
  }) : null;
  await page.screenshot({ path: `${prefix}-before.png` });
  const mark = await page.evaluate(() => window.__graphBenchMark());
  await page.evaluate(() => window.__graphBenchStartFrames());
  const start = await page.evaluate(() => performance.now());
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
    await page.getByLabel(`Play ${entry.slider}`).click();
    await wait(PLAY_MS);
    await page.getByLabel(`Pause ${entry.slider}`).click();
  }
  const end = await page.evaluate(() => performance.now());
  const frames = await page.evaluate(() => window.__graphBenchStopFrames());
  await page.waitForTimeout(1500);
  const channels = await page.evaluate(({ mark, inputEnd }) => window.__graphBenchSince(mark, inputEnd), { mark, inputEnd: end });
  const data = await page.evaluate((mark) => window.__graphBenchSliderData(mark), mark);
  await page.screenshot({ path: `${prefix}-after.png` });
  const status = await page.locator('.graph-status').first().textContent().catch(() => null);
  // A new picture is a frame in which sampled geometry, a GPU field, a complex tile or a canvas image was drawn.
  const drawn = {
    svg: pictureTimes(data.svgGeometryWrites, frames), webgl: pictureTimes(data.webglDraws, frames),
    tiles: pictureTimes(data.complexTileUpdates, frames), canvas: pictureTimes(data.canvasImageDraws, frames),
  };
  const pictures = [...new Set(Object.values(drawn).flat())].sort((a, b) => a - b);
  // A drag's values are the hand's (input events); play's are the page's own (the shown value).
  const changes = entry.gesture === 'slider-drag' ? data.sliderInputs : data.sliderValues;
  const probe = view ? probeDelays(changes, data.probeSamples.map((sample) => ({ time: sample.time, value: levelFromPixel(sample.y, view) })), 0.02) : {};
  return { case: entry.id, iteration, gesture: entry.gesture, cpuThrottle, durationMs: Math.round(end - start),
    ...summarizeValueChanges(changes, start, end), ...summarizePictures(pictures, start, end),
    svgPictures: drawn.svg.filter((time) => time <= end).length, webglPictures: drawn.webgl.filter((time) => time <= end).length,
    tilePictures: drawn.tiles.filter((time) => time <= end).length, canvasPictures: drawn.canvas.filter((time) => time <= end).length,
    ...probe, ...summarizeFrames(frames), shaderCompiles: channels.shaderCompiles, longTaskCount: channels.longTaskCount,
    longestTaskMs: channels.longestTaskMs,
    settleMs: Math.max(channels.svgGeometry.lastAfterInputMs ?? 0, channels.webgl.lastAfterInputMs ?? 0,
      channels.complexTiles.lastAfterInputMs ?? 0, channels.canvasImage.lastAfterInputMs ?? 0),
    status: status?.trim() ?? null, screenshots: [`${prefix}-before.png`, `${prefix}-after.png`] };
}

await fs.mkdir(outDir, { recursive: true });
// A visible window must keep its full speed when another window covers it or takes the focus.
const HEADED_ARGS = ['--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling'];
const browser = await chromium.launch({ headless: !headed, executablePath: chromePath, args: [...GPU_ARGS[gpu], ...(headed ? HEADED_ARGS : [])] });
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
        const result = await (entry.gesture.startsWith('slider-') ? runSliderCase(page, entry, iteration) : runCase(page, entry, iteration));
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
const label = suite === 'gestures' && cpuThrottle === 1 ? `${target}-${gpu}` : `${target}-${gpu}-${suite}-x${cpuThrottle}`;
const reportPath = path.join(outDir, `${label}-report.json`);
await fs.writeFile(reportPath, `${JSON.stringify(report, null, 2)}\n`);
if (results.some((result) => result.gesture?.startsWith('slider-') || result.case?.startsWith('slider-'))) {
  // The slider suite's table: medians over the repeats, with the range in brackets.
  const table = markdownTable(aggregateRuns(results), [
    { key: 'valueChangesPerSecond', title: 'Value changes/s' }, { key: 'picturesPerSecond', title: 'Pictures/s' },
    { key: 'longestGapMs', title: 'Longest wait (ms)' }, { key: 'probeMedianDelayMs', title: 'Value to picture, median (ms)' },
    { key: 'probeShownShare', title: 'Values shown' }, { key: 'longestTaskMs', title: 'Longest task (ms)' },
    { key: 'settleMs', title: 'Last picture after the end (ms)' },
  ]);
  const heading = `${target}, ${renderer ?? 'renderer unknown'}, ${headed ? 'visible window' : 'headless'}, processor slowed ${cpuThrottle}x, ${repeat} repeat(s)`;
  await fs.writeFile(path.join(outDir, `${label}-summary.md`), `${heading}\n\n${table}\n`);
  process.stdout.write(`${heading}\n\n${table}\n`);
} else {
  process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
}
