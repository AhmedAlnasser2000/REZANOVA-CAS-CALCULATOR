#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Packaged-desktop WebGL2 probe: drives the built Tauri binary through
// `tauri-driver` + WebKitWebDriver (raw W3C WebDriver over fetch, no client
// dependency) and injects the shared WebGL2 probe into the WebKitGTK webview.
//
// Usage: node tools/graph-gpu/desktop-probe.mjs [--binary <path>] [--out <file>]
//   [--native-driver <WebKitWebDriver path>] [--env KEY=VALUE ...] [--verbose] [--smoke]
// `--smoke` also opens a Graph through the UI, switches `z=x^2+y^2` to 3D,
// asserts the Three viewport mounts with a surface mesh, and fails the process
// when WebGL2, float render targets, field precision, or the 3D mount fail.
// WebKit automation is only enabled in debug Tauri builds, and WebKitWebDriver
// must match the installed WebKitGTK version.
import { spawn } from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { runWebglProbe } from '../../src/lib/graphing/renderers/gpu/probe.ts';

const repoRoot = path.resolve(import.meta.dirname, '../..');
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : fallback;
};
const binary = path.resolve(option('--binary', path.join(repoRoot, 'src-tauri/target/debug/calcwiz_desktop')));
const smoke = args.includes('--smoke');
const outFile = option('--out', null);
const port = Number(option('--port', '4444'));
const nativeDriver = option('--native-driver', null);
const extraEnv = Object.fromEntries(args
  .flatMap((value, index) => (args[index - 1] === '--env' ? [value.split('=')] : [])));

// Snap-hosted parents leak SNAP*/LD_LIBRARY_PATH, which previously crashed the
// packaged app in libpthread; the driver and app run from a clean environment.
const cleanEnv = Object.fromEntries(Object.entries(process.env)
  .filter(([key]) => !key.startsWith('SNAP') && key !== 'LD_LIBRARY_PATH' && key !== 'LD_PRELOAD'));
Object.assign(cleanEnv, extraEnv);

const base = `http://127.0.0.1:${port}`;
const verbose = args.includes('--verbose');
const log = (message) => { if (verbose) process.stderr.write(`[desktop-probe] ${message}\n`); };
async function webdriver(method, route, body, timeoutMs = 60_000) {
  log(`${method} ${route}${typeof body?.script === 'string' ? ` ${body.script.trim().slice(0, 60).replace(/\s+/gu, ' ')}` : ''}`);
  const response = await fetch(`${base}${route}`, {
    method,
    signal: AbortSignal.timeout(timeoutMs),
    headers: { 'content-type': 'application/json' },
    ...(body === undefined ? {} : { body: JSON.stringify(body) }),
  });
  const payload = await response.json();
  if (!response.ok || payload.value?.error) {
    throw new Error(`${method} ${route}: ${JSON.stringify(payload.value ?? payload)}`);
  }
  return payload.value;
}

async function waitForDriver() {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    try {
      const response = await fetch(`${base}/status`, { signal: AbortSignal.timeout(1_000) });
      if (response.ok) return;
    } catch { /* driver still starting */ }
    await delay(100);
  }
  throw new Error('tauri-driver did not become ready');
}

async function waitFor(label, predicate, timeoutMs = 15_000) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    const value = await predicate().catch(() => null);
    if (value) return value;
    await delay(200);
  }
  throw new Error(`timed out waiting for ${label}`);
}

async function findElement(session, using, value) {
  const element = await webdriver('POST', `/session/${session}/element`, { using, value });
  return Object.values(element)[0];
}

async function click(session, using, value) {
  const id = await waitFor(`${using} ${value}`, () => findElement(session, using, value));
  await webdriver('POST', `/session/${session}/element/${id}/click`, {});
}

// Screenshots are evidence, not assertions: WebKit paints no frame while the desktop is locked,
// so a screenshot that does not arrive is recorded as missing instead of failing the smoke.
let screenshotsMissing = 0;
async function screenshot(session) {
  try {
    return await webdriver('GET', `/session/${session}/screenshot`, undefined, 15_000);
  } catch {
    screenshotsMissing += 1;
    return null;
  }
}

const execute = (session, script, scriptArgs = []) => webdriver('POST', `/session/${session}/execute/sync`, { script, args: scriptArgs });

async function runGraphThreeSmoke(session) {
  await click(session, 'css selector', '[data-testid="workspace-tab-add-menu"]');
  await click(session, 'xpath', "//*[@role='menuitem'][contains(normalize-space(.), 'New Graph')]");
  await waitFor('graph page', () => execute(session, "return Boolean(document.querySelector('[data-testid=\"graph-page\"]'));"));
  await waitFor('expression field', () => execute(session, `
    const fields = document.querySelectorAll('math-field');
    const field = fields[fields.length - 1];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue('z=x^2+y^2');
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  await click(session, 'xpath', "//button[normalize-space(.)='3D']");
  const mounted = await waitFor('three viewport with surface', () => execute(session, `
    const viewport = document.querySelector('[data-testid="graph-three-viewport"]');
    if (!viewport || viewport.dataset.ready !== 'true') return null;
    const meshes = Number(viewport.dataset.surfaceMeshCount ?? 0);
    const fallback = document.querySelector('.graph-renderer-fallback');
    return meshes > 0 ? { ready: true, surfaceMeshCount: meshes, fallbackVisible: Boolean(fallback) } : null;`), 30_000);
  // The vertex-shader surface draws once the CPU mesh has supplied its height range.
  const chip = await waitFor('surface renderer chip', () => execute(session, `
    const chip = document.querySelector('[data-testid="graph-surface-renderer"]');
    const viewport = document.querySelector('[data-testid="graph-three-viewport"]');
    return chip ? { text: chip.textContent, title: chip.title, gpuSurfaces: Number(viewport?.dataset.gpuSurfaces ?? 0),
      resolution: document.querySelector('canvas.graph-three-canvas')?.dataset.gpuSurfaceResolution ?? '' } : null;`), 30_000);
  await delay(1000);
  const image = await screenshot(session);
  return { ...mounted, chip, screenshot: image };
}

async function runComplexGpuSmoke(session) {
  // Continue in the same Graph tab: switch the expression to a complex mapping.
  await waitFor('complex expression', () => execute(session, `
    const fields = document.querySelectorAll('math-field');
    const field = fields[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue('f(z)=\\\\frac{z^3}{z^2+1}');
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  const chip = await waitFor('complex renderer chip', () => execute(session, `
    const chip = document.querySelector('[data-testid="graph-complex-renderer"]');
    return chip && !/starting/u.test(chip.title) ? { text: chip.textContent, title: chip.title } : null;`), 30_000);
  await delay(1500);
  const image = await screenshot(session);
  return { chip, screenshot: image };
}

async function runRealFieldGpuSmoke(session) {
  await waitFor('implicit expression', () => execute(session, `
    const fields = document.querySelectorAll('math-field');
    const field = fields[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue('x^2+y^2=9');
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  const chip = await waitFor('real renderer chip', () => execute(session, `
    const chip = document.querySelector('[data-testid="graph-real-renderer"]');
    return chip && !/starting/u.test(chip.title) ? { text: chip.textContent, title: chip.title } : null;`), 30_000);
  await delay(1000);
  const image = await screenshot(session);
  return { chip, screenshot: image };
}

async function runSurfaceHeatSmoke(session) {
  // Same row, now a real surface: 2D draws it as a GPU height map over the hidden SVG bands.
  await waitFor('surface expression', () => execute(session, `
    const field = document.querySelectorAll('math-field')[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue('z=x^2-y^2');
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  const heat = await waitFor('surface height map', () => execute(session, `
    const chip = document.querySelector('[data-testid="graph-real-renderer"]');
    const bands = [...document.querySelectorAll('[data-testid="graph-scene-surfaces"] path')];
    if (!chip || /starting/u.test(chip.title) || bands.length === 0) return null;
    return { chip: { text: chip.textContent, title: chip.title },
      visibleSvgBands: bands.filter((band) => band.style.display !== 'none').length };`), 30_000);
  await delay(1000);
  const image = await screenshot(session);
  return { ...heat, screenshot: image };
}

async function runComplexLocusSmoke(session) {
  // Same row, now a locus in z: the view opens Complex and draws it on the Argand plane.
  await waitFor('locus expression', () => execute(session, `
    const field = document.querySelectorAll('math-field')[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue('|z-1|=2');
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  const locus = await waitFor('complex locus', () => execute(session, `
    const pressed = document.querySelector('.graph-domain-switch [aria-pressed="true"]')?.textContent ?? '';
    const status = document.querySelector('.graph-complex-toolbar > span')?.textContent ?? '';
    return /locus/u.test(status) ? { mode: pressed, status } : null;`), 30_000);
  await delay(1000);
  // The locus is drawn by the GPU and composited into the Complex pane's canvas: the circle |z-1| = 2 must show
  // as coloured pixels at 3, -1, 1+2i and 1-2i (the Argand plane itself is grey or near black).
  const painted = await execute(session, `
    const canvas = document.querySelector('canvas.graph-complex-overlay-canvas');
    const [xMin, xMax, yMin, yMax] = (canvas?.dataset.viewport ?? '').split(',').map(Number);
    const context = canvas?.getContext('2d');
    if (!context || ![xMin, xMax, yMin, yMax].every(Number.isFinite)) return null;
    const strength = (re, im) => {
      const px = Math.round((re - xMin) / (xMax - xMin) * canvas.width); const py = Math.round((yMax - im) / (yMax - yMin) * canvas.height);
      const data = context.getImageData(px - 4, py - 4, 9, 9).data;
      let best = 0;
      for (let index = 0; index < data.length; index += 4) best = Math.max(best, data[index + 2] - data[index]);
      return best;
    };
    return [strength(3, 0), strength(-1, 0), strength(1, 2), strength(1, -2)];`);
  locus.circlePixels = painted;
  const image = await screenshot(session);
  return { ...locus, screenshot: image };
}

async function runPiecewiseSmoke(session) {
  // A jump: the left branch ends at an open circle (1, 1), the right starts at a filled one (1, 3).
  await click(session, 'xpath', "//button[normalize-space(.)='Real']");
  await waitFor('piecewise expression', () => execute(session, `
    const field = document.querySelectorAll('math-field')[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue('\\\\begin{cases}x&x<1\\\\\\\\x+2&x\\\\ge1\\\\end{cases}');
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  const piecewise = await waitFor('piecewise end circles', () => execute(session, `
    const circles = [...document.querySelectorAll('[data-testid="graph-scene-points"] [data-marker]')];
    const markers = circles.map((circle) => circle.dataset.marker).sort();
    return markers.length === 2 ? { markers, paths: document.querySelectorAll('[data-testid="graph-scene-paths"] path[data-item-id]').length } : null;`), 30_000);
  await delay(800);
  const image = await screenshot(session);
  return { ...piecewise, screenshot: image };
}

async function runPtx2Smoke(session) {
  // A removable gap draws an open circle; a rational curve set to "Always" draws its exact asymptotes.
  const setRow = (latex) => waitFor(`expression ${latex}`, () => execute(session, `
    const field = document.querySelectorAll('math-field')[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue(${JSON.stringify(latex)});
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  await setRow(String.raw`\frac{x^2-1}{x-1}`);
  const hole = await waitFor('hole circle', () => execute(session, `
    const markers = [...document.querySelectorAll('[data-testid="graph-scene-points"] [data-marker]')].map((circle) => circle.dataset.marker);
    return markers.length === 1 ? markers : null;`), 30_000);
  await setRow(String.raw`\frac{x}{x-1}`);
  await waitFor('Always asymptotes', () => execute(session, `
    const toggle = document.querySelector('[aria-label="Show item options"]');
    if (toggle) toggle.click();
    const always = [...document.querySelectorAll('.graph-item-details button')].find((button) => button.textContent.trim() === 'Always');
    if (!always) return false;
    always.click();
    return true;`));
  const asymptotes = await waitFor('asymptote labels', () => execute(session, `
    const labels = [...document.querySelectorAll('[data-testid="graph-ptx-asymptotes"] text')].map((label) => label.textContent);
    return labels.length === 2 ? labels : null;`), 30_000);
  // tan x has no written denominator; its poles still give lines, named as multiples of π (ASYMPTOTE-FIX1).
  await setRow(String.raw`\tan x`);
  const tan = await waitFor('tan asymptotes', () => execute(session, `
    const labels = [...document.querySelectorAll('[data-testid="graph-ptx-asymptotes"] text')].map((label) => label.textContent);
    return labels.includes('x = π/2') ? labels : null;`), 30_000);
  await delay(800);
  const image = await screenshot(session);
  return { hole, asymptotes, tan, screenshot: image };
}

async function runPtx3Smoke(session) {
  // Points of interest on other curve kinds: a traced parametric circle gets dots, a region its open corner.
  const setRow = (latex) => waitFor(`expression ${latex}`, () => execute(session, `
    const field = document.querySelectorAll('math-field')[0];
    if (!field || typeof field.setValue !== 'function') return false;
    field.setValue(${JSON.stringify(latex)});
    field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
    return true;`));
  const traceFirst = async () => {
    const viewport = await findElement(session, 'css selector', '[data-testid="graph-viewport"]');
    await webdriver('POST', `/session/${session}/element/${viewport}/value`, { text: '\uE00C' });
    await webdriver('POST', `/session/${session}/element/${viewport}/value`, { text: '\uE007' });
  };
  await setRow(String.raw`(\cos t,\sin t)`);
  await delay(1200);
  await traceFirst();
  const curveDots = await waitFor('parametric dots', () => execute(session, `
    const count = document.querySelectorAll('[data-testid="graph-ptx-dot"]:not([hidden])').length;
    return count >= 4 ? count : null;`), 30_000);
  await setRow(String.raw`x<y\le2`);
  await delay(1200);
  await traceFirst();
  const openCorners = await waitFor('region corner', () => execute(session, `
    const count = document.querySelectorAll('[data-testid="graph-ptx-dot"].is-open:not([hidden])').length;
    return count === 1 ? count : null;`), 30_000);
  // PTX-ENGINE1: a curve that only touches zero is drawn, and a trace on sin x is proved by interval arithmetic.
  await setRow('(x-y)^2=0');
  // GRAPHING-PERF1: the touching curve is its own CPU path, painted even while the GPU field draws the item.
  const touching = await waitFor('touching curve', () => execute(session, `
    const path = document.querySelector('[data-testid="graph-scene-paths"] path[data-path-id$=":touching:0"]');
    return path && getComputedStyle(path).display !== 'none' ? 1 : null;`), 30_000);
  await setRow(String.raw`\sin x`);
  await delay(1200);
  await traceFirst();
  const badge = await waitFor('proved badge', () => execute(session, `
    return document.querySelector('.graph-trace-callout')?.dataset.ptxBadge ?? null;`), 30_000);
  await delay(600);
  const image = await screenshot(session);
  return { curveDots, openCorners, touching, badge, screenshot: image };
}

async function runLayoutSmoke(session) {
  // GRAPHING-UI1: the Graph page fits the window (status bar visible, no page scroll) and Add item closes on Escape.
  const layout = await execute(session, `
    const footer = document.querySelector('.graph-page-footer')?.getBoundingClientRect();
    return { innerHeight, innerWidth, footerBottom: footer ? footer.bottom : null,
      scrollHeight: document.documentElement.scrollHeight, scrollWidth: document.documentElement.scrollWidth };`);
  await click(session, 'css selector', '.graph-add-point-button');
  const opened = await waitFor('Add item menu', () => execute(session, `return document.querySelector('.graph-add-item-menu') ? true : null;`));
  const button = await findElement(session, 'css selector', '.graph-add-point-button');
  await webdriver('POST', `/session/${session}/element/${button}/value`, { text: '\uE00C' });
  const closed = await waitFor('Add item closed', () => execute(session, `
    return document.querySelector('.graph-add-item-menu') ? null
      : { focusBack: document.activeElement?.classList.contains('graph-add-point-button') === true };`));
  await delay(300);
  const image = await screenshot(session);
  return { ...layout, menuOpened: opened, menuClosedOnEscape: true, focusBack: closed.focusBack, screenshot: image };
}

async function runUiScaleSmoke(session) {
  // GRAPHING-UI1: UI scale is the webview's native zoom. Ctrl+= three times is 100 → 110 → 125 → 150 %: the window
  // then has 1.5× fewer CSS pixels and the Graph page still fits; Ctrl+0 returns to 100 %.
  const key = (value) => execute(session, `window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(value)}, ctrlKey: true, bubbles: true }));`);
  const size = () => execute(session, `
    const footer = document.querySelector('.graph-page-footer');
    const panel = document.querySelector('.graph-viewport-panel')?.getBoundingClientRect();
    return { width: innerWidth, height: innerHeight, scrollWidth: document.documentElement.scrollWidth,
      panelBottom: panel ? panel.bottom : null,
      footerBottom: footer && getComputedStyle(footer).display !== 'none' ? footer.getBoundingClientRect().bottom : null };`);
  const before = await size();
  for (let step = 0; step < 3; step += 1) { await key('='); await delay(400); }
  const scaled = await waitFor('native zoom 150 %', async () => {
    const now = await size();
    return Math.abs(before.width / now.width - 1.5) < 0.05 ? now : null;
  }, 15_000).catch(() => null);
  await delay(800);
  const image = await screenshot(session);
  await key('0');
  const restored = await waitFor('native zoom 100 %', async () => {
    const now = await size();
    return Math.abs(now.width - before.width) <= 2 ? now : null;
  }, 15_000).catch(() => null);
  return { before, scaled, restored: Boolean(restored), screenshot: image };
}

function smokeFailures(probe, graphThree, complexGpu, realGpu, surfaceHeat, complexLocus, piecewise, ptx2, ptx3, layout, uiScale) {
  const failures = [];
  if (uiScale && !(uiScale.scaled && uiScale.scaled.scrollWidth <= uiScale.scaled.width
    && uiScale.scaled.panelBottom !== null && uiScale.scaled.panelBottom <= uiScale.scaled.height
    && (uiScale.scaled.footerBottom === null || uiScale.scaled.footerBottom <= uiScale.scaled.height) && uiScale.restored)) {
    failures.push(`native UI scale did not zoom the app to 150 % and back, or the Graph page did not fit (${JSON.stringify(uiScale)})`);
  }
  if (layout && !(layout.footerBottom !== null && layout.footerBottom <= layout.innerHeight
    && layout.scrollHeight <= layout.innerHeight && layout.scrollWidth <= layout.innerWidth)) {
    failures.push(`Graph page does not fit the window (${JSON.stringify(layout)})`);
  }
  if (layout && !(layout.menuClosedOnEscape && layout.focusBack)) failures.push(`Add item did not close on Escape with focus back (${JSON.stringify(layout)})`);
  if (!probe.webgl2) failures.push('WebGL2 context unavailable');
  if (probe.software === true) failures.push(`software renderer: ${probe.unmaskedRenderer ?? probe.renderer}`);
  if (!probe.extensions?.EXT_color_buffer_float) failures.push('EXT_color_buffer_float unavailable');
  const error = probe.fieldShader?.maxAbsError;
  if (typeof error !== 'number' || error > 1e-4) failures.push(`field shader error ${error}`);
  if (graphThree && (!graphThree.ready || graphThree.surfaceMeshCount < 1)) failures.push('Three 3D viewport did not mount a surface');
  if (graphThree && (graphThree.chip?.text !== 'GPU' || graphThree.chip.gpuSurfaces < 1)) {
    failures.push(`surface is not GPU-rendered: ${graphThree.chip?.text} (${graphThree.chip?.title})`);
  }
  if (complexGpu && complexGpu.chip.text !== 'GPU') failures.push(`complex pane is not GPU-rendered: ${complexGpu.chip.text} (${complexGpu.chip.title})`);
  if (realGpu && realGpu.chip.text !== 'GPU') failures.push(`real fields are not GPU-rendered: ${realGpu.chip.text} (${realGpu.chip.title})`);
  if (surfaceHeat && (surfaceHeat.chip.text !== 'GPU' || surfaceHeat.visibleSvgBands > 0)) {
    failures.push(`2D surface is not a GPU height map: ${surfaceHeat.chip.text}, ${surfaceHeat.visibleSvgBands} SVG bands visible`);
  }
  if (complexLocus && complexLocus.mode !== 'Complex') failures.push(`a locus did not open the Complex view (${complexLocus.mode})`);
  if (piecewise && (piecewise.markers.join(',') !== 'filled,open' || piecewise.paths !== 2)) {
    failures.push(`piecewise jump is not drawn with one open and one filled end circle (${JSON.stringify(piecewise)})`);
  }
  if (ptx2 && ptx2.hole.join(',') !== 'open') failures.push(`the removable gap is not an open circle (${JSON.stringify(ptx2.hole)})`);
  if (ptx3 && !(ptx3.curveDots >= 4 && ptx3.openCorners === 1)) failures.push(`PTX3 dots missing (${JSON.stringify(ptx3)})`);
  if (ptx3 && !(ptx3.touching >= 1 && ptx3.badge === 'proved')) failures.push(`PTX-ENGINE1 touching curve or proved badge missing (${JSON.stringify(ptx3)})`);
  if (ptx2 && !(ptx2.tan?.includes('x = −π/2') && ptx2.tan?.includes('x = π/2'))) failures.push(`tan x is missing its asymptotes (${JSON.stringify(ptx2.tan)})`);
  if (ptx2 && ptx2.asymptotes.join(',') !== 'x = 1,y = 1') failures.push(`asymptotes are not x = 1 and y = 1 (${JSON.stringify(ptx2.asymptotes)})`);
  if (complexLocus && !(complexLocus.circlePixels?.every((strength) => strength > 80))) {
    failures.push(`the locus circle is not painted in the Complex pane (${JSON.stringify(complexLocus.circlePixels)})`);
  }
  return failures;
}

await fs.access(binary);
const driverArgs = ['--port', String(port), ...(nativeDriver ? ['--native-driver', path.resolve(nativeDriver)] : [])];
const driver = spawn('tauri-driver', driverArgs, { env: cleanEnv, stdio: ['ignore', 'pipe', 'pipe'] });
let driverLog = '';
driver.stdout.on('data', (chunk) => { driverLog += chunk; });
driver.stderr.on('data', (chunk) => { driverLog += chunk; });
let sessionId = null;
let restoreUiScale = null;
try {
  await waitForDriver();
  log('driver ready; creating session');
  const session = await webdriver('POST', '/session', {
    capabilities: { alwaysMatch: { 'tauri:options': { application: binary } } },
  });
  sessionId = session.sessionId;
  log(`session ${sessionId}; running probe`);
  await delay(1500);
  const probe = await webdriver('POST', `/session/${sessionId}/execute/sync`, {
    script: `return (${runWebglProbe.toString()})();`,
    args: [],
  });
  // WebKit's WebDriver places synthetic clicks without the page zoom, so the smoke runs at 100 % and puts the
  // person's own UI scale back at the end (Ctrl+0, then Ctrl+= up to the step they had).
  let savedUiScaleSteps = 0;
  if (smoke) {
    const zoomKey = (value) => webdriver('POST', `/session/${sessionId}/execute/sync`, {
      script: `window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(value)}, ctrlKey: true, bubbles: true }));`, args: [] });
    const widthNow = () => webdriver('POST', `/session/${sessionId}/execute/sync`, { script: 'return innerWidth;', args: [] });
    const zoomed = await widthNow();
    await zoomKey('0');
    await delay(800);
    const ratio = (await widthNow()) / zoomed;
    const steps = [80, 90, 100, 110, 125, 150, 175, 200];
    const saved = steps.reduce((best, step) => (Math.abs(step / 100 - ratio) < Math.abs(best / 100 - ratio) ? step : best), 100);
    savedUiScaleSteps = steps.indexOf(saved) - steps.indexOf(100);
    log(`UI scale was ${saved} %; smoke runs at 100 %`);
    restoreUiScale = async () => {
      await zoomKey('0');
      for (let step = 0; step < Math.abs(savedUiScaleSteps); step += 1) { await zoomKey(savedUiScaleSteps > 0 ? '=' : '-'); await delay(300); }
    };
  }
  let graphThree = null;
  if (smoke) {
    log('probe captured; running Graph 3D smoke');
    const three = await runGraphThreeSmoke(sessionId);
    graphThree = { ready: three.ready, surfaceMeshCount: three.surfaceMeshCount, fallbackVisible: three.fallbackVisible, chip: three.chip };
    if (outFile && three.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-surface.png', Buffer.from(three.screenshot, 'base64'));
  }
  let complexGpu = null;
  if (smoke) {
    await click(sessionId, 'xpath', "//button[normalize-space(.)='2D']");
    log('running complex GPU smoke');
    const complex = await runComplexGpuSmoke(sessionId);
    complexGpu = { chip: complex.chip };
    if (outFile && complex.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-complex.png', Buffer.from(complex.screenshot, 'base64'));
  }
  let realGpu = null;
  if (smoke) {
    await click(sessionId, 'xpath', "//button[normalize-space(.)='Real']");
    log('running real-field GPU smoke');
    const real = await runRealFieldGpuSmoke(sessionId);
    realGpu = { chip: real.chip };
    if (outFile && real.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-real.png', Buffer.from(real.screenshot, 'base64'));
  }
  let surfaceHeat = null;
  if (smoke) {
    log('running 2D surface height-map smoke');
    const heat = await runSurfaceHeatSmoke(sessionId);
    surfaceHeat = { chip: heat.chip, visibleSvgBands: heat.visibleSvgBands };
    if (outFile && heat.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-heat.png', Buffer.from(heat.screenshot, 'base64'));
  }
  let complexLocus = null;
  if (smoke) {
    log('running complex locus smoke');
    const locus = await runComplexLocusSmoke(sessionId);
    complexLocus = { mode: locus.mode, status: locus.status, circlePixels: locus.circlePixels };
    if (outFile && locus.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-locus.png', Buffer.from(locus.screenshot, 'base64'));
  }
  let piecewise = null;
  if (smoke) {
    log('running piecewise smoke');
    const run = await runPiecewiseSmoke(sessionId);
    piecewise = { markers: run.markers, paths: run.paths };
    if (outFile && run.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-piecewise.png', Buffer.from(run.screenshot, 'base64'));
  }
  let ptx2 = null;
  if (smoke) {
    log('running holes and asymptotes smoke');
    const run = await runPtx2Smoke(sessionId);
    ptx2 = { hole: run.hole, asymptotes: run.asymptotes, tan: run.tan };
    if (outFile && run.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-asymptotes.png', Buffer.from(run.screenshot, 'base64'));
  }
  let ptx3 = null;
  if (smoke) {
    log('running curve points and region corner smoke');
    const run = await runPtx3Smoke(sessionId);
    ptx3 = { curveDots: run.curveDots, openCorners: run.openCorners, touching: run.touching, badge: run.badge };
    if (outFile && run.screenshot) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-region.png', Buffer.from(run.screenshot, 'base64'));
  }
  let layout = null;
  if (smoke) {
    log('running layout and menu smoke');
    const { screenshot: image, ...run } = await runLayoutSmoke(sessionId);
    layout = run;
    if (outFile && image) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-layout.png', Buffer.from(image, 'base64'));
  }
  let uiScale = null;
  if (smoke) {
    log('running native UI scale smoke');
    const { screenshot: image, ...run } = await runUiScaleSmoke(sessionId);
    uiScale = run;
    if (outFile && image) await fs.writeFile(outFile.replace(/\.json$/u, '') + '-ui-scale-150.png', Buffer.from(image, 'base64'));
  }
  const failures = smoke ? smokeFailures(probe, graphThree, complexGpu, realGpu, surfaceHeat, complexLocus, piecewise, ptx2, ptx3, layout, uiScale) : [];
  if (restoreUiScale) await restoreUiScale();
  const report = {
    environment: 'packaged-tauri-webkitgtk',
    binary: path.relative(repoRoot, binary),
    extraEnv,
    capturedAt: new Date().toISOString(),
    probe,
    ...(smoke ? { graphThree, complexGpu, realGpu, surfaceHeat, complexLocus, piecewise, ptx2, ptx3, layout, uiScale, screenshotsMissing, failures } : {}),
  };
  const text = `${JSON.stringify(report, null, 2)}\n`;
  if (outFile) await fs.writeFile(outFile, text);
  process.stdout.write(text);
  if (failures.length > 0) {
    process.stderr.write(`desktop smoke failed:\n- ${failures.join('\n- ')}\n`);
    process.exitCode = 1;
  }
} catch (error) {
  process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n--- driver log ---\n${driverLog}\n`);
  process.exitCode = 1;
} finally {
  if (sessionId) await webdriver('DELETE', `/session/${sessionId}`).catch(() => {});
  driver.kill('SIGTERM');
}
