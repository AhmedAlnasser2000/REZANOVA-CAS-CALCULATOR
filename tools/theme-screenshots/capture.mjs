#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Captures G2 THEME1's scenes (tools/theme-screenshots/scenes.mjs) from a running build of the app, in Chromium
// (Playwright) or in the system WebKitGTK (webkitgtk.py under a virtual display), as PNGs plus element boxes.
//
//   npm run theme:capture -- --engine chromium|webkitgtk --label before [--url http://127.0.0.1:4173] [--only id,id]
//
// Output: .task_tmp/theme-screenshots/<label>/<engine>/<scene>.png and <scene>.json (git-ignored). Serve the build
// first (`npm run build && npm run preview:test`). CHROMIUM_PATH picks a Chromium other than Playwright's own.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { PRELUDE, SCENES } from './scenes.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

export function parseArgs(argv) {
  const args = { engine: 'chromium', label: 'current', url: 'http://127.0.0.1:4173/', only: null };
  for (let i = 0; i < argv.length; i++) {
    const [flag, value] = [argv[i], argv[i + 1]];
    if (flag === '--engine') args.engine = value;
    else if (flag === '--label') args.label = value;
    else if (flag === '--url') args.url = value;
    else if (flag === '--only') args.only = value.split(',');
    else throw new Error(`unknown argument ${flag}`);
    i++;
  }
  if (!['chromium', 'webkitgtk'].includes(args.engine)) throw new Error(`--engine must be chromium or webkitgtk, not ${args.engine}`);
  if (!/^[\w.-]+$/.test(args.label)) throw new Error('--label may use letters, digits, dot, dash and underscore');
  return args;
}

export const outDir = (label, engine) => path.join(root, '.task_tmp', 'theme-screenshots', label, engine);

const script = (scene) => `${PRELUDE}\n${scene.steps}`;

async function captureChromium(scenes, url, dir) {
  const { chromium } = await import('playwright');
  // Software rasterising in one thread, sRGB output: repeat captures of the same build match pixel for pixel.
  const args = ['--disable-gpu', '--disable-gpu-rasterization', '--force-color-profile=srgb', '--num-raster-threads=1', '--disable-partial-raster'];
  const browser = await chromium.launch({ args, ...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {}) });
  const failures = [];
  try {
    for (const scene of scenes) {
      const context = await browser.newContext({ viewport: scene.viewport, deviceScaleFactor: 1 });
      if (scene.init) await context.addInitScript(scene.init);
      const page = await context.newPage();
      try {
        await page.goto(url);
        const boxes = await page.evaluate(`(async () => { ${script(scene)} })()`);
        writeFileSync(path.join(dir, `${scene.id}.json`), boxes);
        await page.waitForTimeout(300);
        await page.screenshot({ path: path.join(dir, `${scene.id}.png`) });
        console.log(`ok   ${scene.id}`);
      } catch (error) {
        failures.push({ id: scene.id, error: String(error.message ?? error).split('\n')[0] });
        console.log(`FAIL ${scene.id}: ${failures.at(-1).error}`);
      } finally {
        await context.close();
      }
    }
  } finally {
    await browser.close();
  }
  return failures;
}

function captureWebKitGtk(scenes, url, dir) {
  const job = path.join(dir, 'job.json');
  writeFileSync(job, JSON.stringify({ url, scenes: scenes.map((s) => ({ id: s.id, viewport: s.viewport, init: s.init, script: script(s) })) }));
  const result = spawnSync('xvfb-run', ['-a', '-s', '-screen 0 1920x1200x24', '/usr/bin/python3.12', '-I',
    path.join(root, 'tools/theme-screenshots/webkitgtk.py'), job, dir], {
    // Classic scrollbars: GTK's overlay scrollbars fade on their own clock, so repeat captures would differ.
    env: { ...process.env, GTK_OVERLAY_SCROLLING: '0' }, stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });
  process.stdout.write(result.stdout);
  if (result.status !== 0 && !result.stdout.includes('FAIL')) process.stderr.write(result.stderr.split('\n').filter((l) => !/Gtk-WARNING|libEGL|DRI3/.test(l)).join('\n'));
  return result.status === 0 ? [] : [{ id: '*', error: `webkitgtk.py exited with ${result.status}` }];
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const scenes = args.only ? SCENES.filter((s) => args.only.includes(s.id)) : SCENES;
  const dir = outDir(args.label, args.engine);
  mkdirSync(dir, { recursive: true });
  const failures = args.engine === 'chromium' ? await captureChromium(scenes, args.url, dir) : captureWebKitGtk(scenes, args.url, dir);
  console.log(`${args.engine}: ${scenes.length - failures.length} of ${scenes.length} scenes captured into ${path.relative(root, dir)}`);
  if (failures.length) process.exitCode = 1;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
