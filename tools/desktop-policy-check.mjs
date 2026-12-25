#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.2): the built app under the DESKTOP
// policy, in the engines the desktop app runs on. It serves `dist` with the policy of src-tauri/tauri.conf.json
// as a response header (Tauri sends it the same way) and runs one scene per workspace. A scene fails on any
// policy report or page error, on a missing result, and when the app has not frozen `Object.prototype`.
//
//   node tools/desktop-policy-check.mjs [--engine webkitgtk|chromium|both] [--out dir]
//
// WebKitGTK 4.1 is the Linux desktop app's engine (driven by tools/theme-screenshots/webkitgtk.py under a
// virtual display); Chromium stands in for the Windows app's WebView2. What only the real desktop window has
// (the command channel, the media server) is not reached from here: see the gate's desktop-check.md.
import { createServer } from 'node:http';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dist = path.join(root, 'dist');

const TYPES = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm', '.json': 'application/json', '.webmanifest': 'application/manifest+json',
  '.svg': 'image/svg+xml', '.png': 'image/png', '.ico': 'image/x-icon', '.woff2': 'font/woff2', '.woff': 'font/woff',
  '.ttf': 'font/ttf',
};

/** The policy the desktop app is configured with, read from the file Tauri reads. */
export function desktopPolicy() {
  const csp = JSON.parse(readFileSync(path.join(root, 'src-tauri/tauri.conf.json'), 'utf8')).app.security.csp;
  if (typeof csp !== 'string' || csp === '') throw new Error('src-tauri/tauri.conf.json has no policy (app.security.csp)');
  return csp;
}

/** Serves `dist` on a free local port, every response carrying the policy. Unknown paths get the page, as Tauri does. */
export async function serveDist(policy) {
  const server = createServer(async (request, response) => {
    const pathname = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
    const file = path.join(dist, pathname === '/' ? 'index.html' : pathname);
    let body = null;
    let type = TYPES[path.extname(file)] ?? 'application/octet-stream';
    if (file.startsWith(dist + path.sep)) body = await readFile(file).catch(() => null);
    if (body === null) {
      body = await readFile(path.join(dist, 'index.html'));
      type = TYPES['.html'];
    }
    response.writeHead(200, { 'content-type': type, 'content-security-policy': policy });
    response.end(body);
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  return { url: `http://127.0.0.1:${server.address().port}/`, close: () => new Promise((resolve) => server.close(resolve)) };
}

/** Runs before the app's own code: a record of every policy report and error. */
export const INIT = String.raw`
window.__reports = [];
window.__errors = [];
document.addEventListener('securitypolicyviolation', (event) => {
  window.__reports.push({ directive: event.effectiveDirective, blocked: event.blockedURI, sample: String(event.sample || '').slice(0, 120), source: event.sourceFile + ':' + event.lineNumber });
});
window.addEventListener('error', (event) => window.__errors.push(String(event.message || event.error)));
window.addEventListener('unhandledrejection', (event) => window.__errors.push('unhandled rejection: ' + String(event.reason && event.reason.message || event.reason)));
`;

const PRELUDE = String.raw`
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const byTestId = (id) => document.querySelector('[data-testid="' + id + '"]');
async function waitFor(find, what, ms = 30000) {
  const end = Date.now() + ms;
  for (;;) {
    const found = typeof find === 'string' ? document.querySelector(find) : find();
    if (found) return found;
    if (Date.now() > end) throw new Error('timed out waiting for ' + (what || find) + '; reports ' + JSON.stringify(window.__reports) + '; errors ' + JSON.stringify(window.__errors));
    await sleep(50);
  }
}
async function menuItem(name) {
  const inAppMenu = ['Guide', 'History', 'Settings'].includes(name);
  (await waitFor(() => byTestId(inAppMenu ? 'workspace-tab-add-menu' : 'workspace-tab-add'), 'the tab strip')).click();
  const menu = await waitFor(() => byTestId(inAppMenu ? 'workspace-tab-app-menu' : 'workspace-tab-create-menu'), 'the menu');
  const item = await waitFor(() => [...menu.querySelectorAll('[role="menuitem"]')].find((el) => el.textContent.trim().startsWith(name)), name);
  item.click();
  await sleep(300);
}
function setField(field, latex) {
  field.focus();
  field.setValue(latex);
  field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
}
function button(scope, name) {
  return [...scope.querySelectorAll('button')].find((el) => el.textContent.trim() === name && !el.disabled);
}
await waitFor(() => byTestId('new-equation-page'), 'the app');
`;

const FINISH = String.raw`
await sleep(500);
// A scene that tries hostile things on purpose expects the script refusals it causes (they arrive late).
if (window.__refusalsExpected) window.__reports = window.__reports.filter((report) => !report.directive.startsWith('script-src'));
return JSON.stringify({
  reports: window.__reports,
  errors: window.__errors,
  trustedTypes: 'trustedTypes' in window,
  defaultPolicy: 'trustedTypes' in window && window.trustedTypes.defaultPolicy !== null,
  prototypeFrozen: Object.isFrozen(Object.prototype),
  userAgent: navigator.userAgent,
});
`;

const VIEWPORT = { width: 1440, height: 900 };
const scene = (id, title, steps) => ({ id, title, viewport: VIEWPORT, init: INIT, script: `${PRELUDE}\n${steps}\n${FINISH}` });

export const SCENES = [
  scene('equation', 'Equation: solve x^2=4 to a verified answer', String.raw`
setField(await waitFor(() => byTestId('new-equation-row-1'), 'row 1'), 'x^2=4');
(await waitFor(() => button(byTestId('new-equation-page'), 'Solve'), 'Solve')).click();
await waitFor(() => byTestId('new-equation-answer')?.getAttribute('data-outdated') === 'false' && /Answer/.test(byTestId('new-equation-answer').textContent), 'a current answer', 60000);
`),
  scene('integration', 'Integration: a verified antiderivative of 1/(x^2+1)', String.raw`
await menuItem('Integration');
const page = await waitFor(() => byTestId('new-integration-page'), 'Integration');
setField(await waitFor(() => byTestId('new-integration-editor'), 'the integrand'), '\\int \\frac{1}{x^2+1}\\,dx');
(await waitFor(() => button(page, 'Integrate'), 'Integrate')).click();
await waitFor(() => [...page.querySelectorAll('h1,h2,h3,h4')].find((el) => el.textContent.trim() === 'Verified antiderivative'), 'a verified antiderivative', 60000);
`),
  scene('graphing', 'Graphing: x^2-4 drawn in 2D', String.raw`
await menuItem('Graphing');
await waitFor(() => byTestId('graph-page'), 'Graphing');
const fields = () => [...document.querySelectorAll('.graph-expression-rail math-field')];
await waitFor(() => fields().length > 0, 'an expression row');
setField(fields().at(-1), 'x^2-4');
await waitFor(() => /1 visible item/.test(document.body.textContent), 'one visible item', 60000);
await waitFor(() => byTestId('graph-viewport')?.getAttribute('data-scene-pending') === 'false', 'a drawn scene', 60000);
`),
  scene('notebook', 'Notebook: a typed line', String.raw`
await menuItem('Notebook');
await waitFor(() => byTestId('notebook-page'), 'Notebook');
const editor = await waitFor('.ProseMirror', 'the Notebook editor');
editor.focus();
document.execCommand('insertText', false, 'desktop policy check');
await waitFor(() => /desktop policy check/.test(editor.textContent), 'the typed line');
`),
  scene('pages', 'Guide, History and Settings open', String.raw`
for (const [item, id] of [['Guide', 'guide-page'], ['History', 'history-page'], ['Settings', 'settings-page']]) {
  await menuItem(item);
  await waitFor(() => byTestId(id), id);
}
`),
  scene('keyboard', "MathLive's keyboard opens and a key types", String.raw`
const field = await waitFor(() => byTestId('new-equation-row-1'), 'row 1');
field.focus();
window.mathVirtualKeyboard.show();
await waitFor(() => document.querySelector('.ML__keyboard .MLK__layer.is-visible'), 'the keyboard');
window.mathVirtualKeyboard.hide();
`),
  scene('probes', 'Hostile strings are refused', String.raw`
await new Promise((resolve) => setTimeout(() => {
  const attempt = (run) => { try { run(); return 'ran'; } catch (error) { return error.name; } };
  let inserted = 'ran';
  try {
    document.body.insertAdjacentHTML('beforeend', '<img id="probe-image" src="/favicon.svg" onerror="window.__pwned = 1" onload="window.__pwned = 2">');
  } catch (error) {
    inserted = error.name;
  }
  const image = document.getElementById('probe-image');
  window.__probes = {
    evalText: attempt(() => (0, eval)('1')),
    newFunction: attempt(() => new Function('1')),
    inserted,
    imageHandlers: image ? [image.getAttribute('onerror'), image.getAttribute('onload')] : null,
    pwned: window.__pwned,
    // Strict code, as the app's modules are: there a refused assignment throws instead of being ignored.
    pollution: attempt(() => { 'use strict'; Object.prototype.isAdmin = true; }),
    polluted: ({}).isAdmin,
    override: attempt(() => { 'use strict'; const own = {}; own.toString = () => 'mine'; if (String(own) !== 'mine') throw new Error('not kept'); }),
  };
  resolve();
}, 0));
// The probes are meant to be refused; the reports they cause are the policy working, not a fault of the app.
window.__refusalsExpected = true;
const probes = window.__probes;
if (probes.evalText !== 'EvalError' || probes.newFunction !== 'EvalError') window.__errors.push('eval was not refused: ' + JSON.stringify(probes));
if (probes.pollution !== 'TypeError' || probes.polluted !== undefined) window.__errors.push('Object.prototype took a new property: ' + JSON.stringify(probes));
if (probes.override !== 'ran') window.__errors.push('an object could not override toString: ' + JSON.stringify(probes));
if (probes.pwned !== undefined) window.__errors.push('an inserted handler ran: ' + JSON.stringify(probes));
if ('trustedTypes' in window && probes.imageHandlers && probes.imageHandlers.some((value) => value !== null)) window.__errors.push('an inserted handler was kept: ' + JSON.stringify(probes));
`),
];

async function runWebKitGtk(url, dir) {
  const job = path.join(dir, 'job.json');
  writeFileSync(job, JSON.stringify({ url, scenes: SCENES }));
  // Not spawnSync: this process is also the server the engine loads the app from.
  const stdout = await new Promise((resolve, reject) => {
    const child = spawn('xvfb-run', ['-a', '-s', '-screen 0 1920x1200x24', '/usr/bin/python3.12', '-I',
      path.join(root, 'tools/theme-screenshots/webkitgtk.py'), job, dir], { stdio: ['ignore', 'pipe', 'ignore'] });
    let text = '';
    child.stdout.setEncoding('utf8').on('data', (chunk) => {
      text += chunk;
      process.stdout.write(chunk);
    });
    child.on('error', reject);
    child.on('close', () => resolve(text));
  });
  const version = /^WebKitGTK (\S+)/mu.exec(stdout)?.[1] ?? 'unknown';
  const failed = new Map([...stdout.matchAll(/^FAIL (\S+): (.*)$/gmu)].map((match) => [match[1], match[2]]));
  return { engine: `WebKitGTK ${version}`, results: SCENES.map((s) => failed.has(s.id) ? { id: s.id, error: failed.get(s.id) } : { id: s.id, ...JSON.parse(readFileSync(path.join(dir, `${s.id}.json`), 'utf8')) }) };
}

async function runChromium(url, dir) {
  const { chromium } = await import('playwright');
  const browser = await chromium.launch();
  const results = [];
  try {
    for (const s of SCENES) {
      const context = await browser.newContext({ viewport: s.viewport });
      await context.addInitScript(s.init);
      const page = await context.newPage();
      try {
        await page.goto(url);
        results.push({ id: s.id, ...JSON.parse(await page.evaluate(`(async () => { ${s.script} })()`)) });
        await page.screenshot({ path: path.join(dir, `${s.id}.png`) });
        console.log(`ok   ${s.id}`);
      } catch (error) {
        results.push({ id: s.id, error: String(error.message ?? error).split('\n')[0] });
        console.log(`FAIL ${s.id}: ${results.at(-1).error}`);
      } finally {
        await context.close();
      }
    }
    return { engine: `Chromium ${browser.version()}`, results };
  } finally {
    await browser.close();
  }
}

/** What is wrong with one scene's result, as text; empty when nothing is. */
export function faults(result) {
  const found = [];
  if (result.error) found.push(result.error);
  for (const report of result.reports ?? []) found.push(`policy report: ${report.directive} blocked ${report.blocked || 'inline'} ${report.sample} (${report.source})`);
  for (const error of result.errors ?? []) found.push(`page error: ${error}`);
  if (!result.error && result.prototypeFrozen !== true) found.push('the app did not freeze Object.prototype');
  return found;
}

async function main() {
  const args = process.argv.slice(2);
  const option = (flag, fallback) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : fallback);
  const engine = option('--engine', 'both');
  const out = path.resolve(option('--out', path.join(root, '.task_tmp', 'desktop-policy-check')));
  if (!['webkitgtk', 'chromium', 'both'].includes(engine)) throw new Error(`--engine must be webkitgtk, chromium or both, not ${engine}`);

  const policy = desktopPolicy();
  const server = await serveDist(policy);
  let failed = false;
  try {
    for (const name of engine === 'both' ? ['webkitgtk', 'chromium'] : [engine]) {
      const dir = path.join(out, name);
      mkdirSync(dir, { recursive: true });
      const run = name === 'webkitgtk' ? await runWebKitGtk(server.url, dir) : await runChromium(server.url, dir);
      const first = run.results.find((result) => !result.error);
      console.log(`${run.engine}: Trusted Types ${first?.trustedTypes ? 'enforced' : 'not in this engine'}${first?.trustedTypes ? `, catch-all ${first.defaultPolicy ? 'created' : 'MISSING'}` : ''}`);
      for (const result of run.results) {
        const found = faults(result);
        if (found.length > 0) failed = true;
        console.log(`  ${found.length === 0 ? 'pass' : 'FAIL'} ${result.id}${found.map((line) => `\n       ${line}`).join('')}`);
      }
      writeFileSync(path.join(dir, 'results.json'), `${JSON.stringify(run, null, 2)}\n`);
    }
  } finally {
    await server.close();
  }
  if (failed) process.exitCode = 1;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
