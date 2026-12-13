#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// G2 THEME1's engine probe (theme token contract §5): runs every check in tools/css-engine-probe/features.mjs in
// Chromium (Playwright) and in the system WebKitGTK 4.1 (the Linux desktop app's engine, through
// tools/theme-screenshots/webkitgtk.py under xvfb-run), and states for each feature whether the web build's
// browserslist target supports it according to the bundled caniuse-lite data.
//
//   npm run probe:css-engines            prints the table and rewrites docs/architecture/app-shell/css-engine-probe.md
//   npm run probe:css-engines -- --print-only
//
// On your own machine it answers which WebKitGTK you have and what it supports; it needs python3-gi,
// gir1.2-webkit2-4.1 and xvfb (apt). CHROMIUM_PATH picks a Chromium other than Playwright's own.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import browserslist from 'browserslist';
import * as lite from 'caniuse-lite';
import { FEATURES, keyResults, probeScript } from './features.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const work = path.join(root, '.task_tmp', 'css-engine-probe');

async function chromiumResults() {
  const { chromium } = await import('playwright');
  const browser = await chromium.launch(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {});
  try {
    const page = await browser.newPage();
    await page.setContent('<!doctype html><html><head></head><body></body></html>');
    return { version: browser.version(), results: keyResults(JSON.parse(await page.evaluate(`(async () => { ${probeScript()} })()`))) };
  } finally {
    await browser.close();
  }
}

function webkitGtkResults() {
  const dir = path.join(work, 'webkitgtk');
  mkdirSync(dir, { recursive: true });
  const job = path.join(dir, 'job.json');
  writeFileSync(job, JSON.stringify({ url: 'about:blank', scenes: [{ id: 'probe', viewport: { width: 800, height: 600 }, script: probeScript() }] }));
  const run = spawnSync('xvfb-run', ['-a', '/usr/bin/python3.12', '-I', path.join(root, 'tools/theme-screenshots/webkitgtk.py'), job, dir],
    { encoding: 'utf8' });
  const version = (run.stdout.match(/WebKitGTK (\S+)/) ?? [])[1];
  if (run.status !== 0 || !version) throw new Error(`WebKitGTK probe failed:\n${run.stdout}\n${run.stderr.split('\n').slice(-8).join('\n')}`);
  return { version, results: keyResults(JSON.parse(readFileSync(path.join(dir, 'probe.json'), 'utf8'))) };
}

/** Whether every browser of the browserslist target supports a caniuse-lite feature ('yes', 'partial' or 'no'). */
export function targetSupport(featureId, targets = browserslist()) {
  if (!featureId) return null;
  const data = lite.feature(lite.features[featureId]);
  let worst = 'yes';
  for (const t of targets) {
    const [agent, version] = t.split(' ');
    const stats = data.stats[agent];
    if (!stats) continue;
    const flag = stats[version] ?? stats[Object.keys(stats).find((v) => v.split('-').includes(version)) ?? ''] ?? 'n';
    if (flag.startsWith('n') || flag.startsWith('u')) return 'no';
    if (flag.startsWith('a') || flag.includes('x')) worst = 'partial';
  }
  return worst;
}

const cell = (v) => (v === false ? 'no' : v === true ? 'yes' : `yes (${v})`);

function render(chromium, webkit) {
  const targets = browserslist();
  const rows = FEATURES.map((f) => {
    const target = targetSupport(f.caniuse, targets);
    return `| ${f.label} | ${cell(chromium.results[f.id])} | ${cell(webkit.results[f.id])} | ${target ?? 'not in the data'} | ${f.g2 ? '**yes**' : ''} |`;
  });
  return { targets, rows };
}

async function main() {
  const printOnly = process.argv.includes('--print-only');
  const chromium = await chromiumResults();
  const webkit = webkitGtkResults();
  const { rows } = render(chromium, webkit);
  const table = ['| Feature | Chromium | WebKitGTK | Web target | Used by G2 |', '| --- | --- | --- | --- | --- |', ...rows].join('\n');
  const queries = JSON.parse(readFileSync(path.join(root, 'package.json'), 'utf8')).browserslist.join(', ');
  console.log(`Chromium ${chromium.version}; WebKitGTK ${webkit.version}; web target: ${queries}\n\n${table}`);
  if (printOnly) return;
  const docPath = path.join(root, 'docs/architecture/app-shell/css-engine-probe.md');
  const doc = readFileSync(docPath, 'utf8');
  const start = doc.indexOf('<!-- probe:start -->');
  const end = doc.indexOf('<!-- probe:end -->');
  if (start < 0 || end < 0) throw new Error('the doc lacks its probe markers');
  const body = `<!-- probe:start -->\nMeasured ${new Date().toISOString().slice(0, 10)}: Chromium ${chromium.version}; WebKitGTK ${webkit.version}; web target \`${queries}\` (caniuse-lite ${JSON.parse(readFileSync(path.join(root, 'node_modules/caniuse-lite/package.json'), 'utf8')).version}).\n\n${table}\n`;
  writeFileSync(docPath, doc.slice(0, start) + body + doc.slice(end));
  console.log(`\nwrote ${path.relative(root, docPath)}`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
