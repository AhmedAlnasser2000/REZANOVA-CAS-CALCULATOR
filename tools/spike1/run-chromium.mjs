#!/usr/bin/env node
// W0A-2 SPIKE1: times every case on TypeScript and WebAssembly in headless Chromium, each case in a fresh page and a
// fresh module worker (as production runs the engine), engines interleaved. Writes benchmarks/spike1/results-chromium.json.
// Needs `node tools/spike1/build.mjs` first and Playwright with Chromium. Set SPIKE_CHROMIUM to a Chromium executable
// when Playwright's own download does not match (the full browser, not the headless shell, is what users run).
// The WebAssembly build is SIMD where the browser supports it unless --wasm forces one (W0A-3 part 2c).
// Usage: node tools/spike1/run-chromium.mjs [--suffix NAME] [--wasm plain|simd] [case-id…]
import { execSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { serve } from './serve.mjs';

import { takeWasmOption } from '../wasm-builds.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const require = createRequire(import.meta.url);
function loadPlaywright() {
  try { return require('playwright'); } catch { return require(path.join(execSync('npm root -g').toString().trim(), 'playwright')); }
}
const playwright = loadPlaywright();

const args = process.argv.slice(2);
const suffixAt = args.indexOf('--suffix');
// --suffix NAME writes results-*-NAME.json (a re-measure kept beside the W0A-2 baseline).
const suffix = suffixAt >= 0 ? `-${args.splice(suffixAt, 2)[1]}` : '';
const force = takeWasmOption(args);
const only = args;
const { cases } = JSON.parse(readFileSync(path.join(root, 'benchmarks/spike1/cases.json'), 'utf8'));
const selected = cases.filter((c) => only.length === 0 || only.includes(c.id));
const server = await serve(0);
const base = `http://127.0.0.1:${server.address().port}/`;
const browser = await playwright.chromium.launch(process.env.SPIKE_CHROMIUM ? { executablePath: process.env.SPIKE_CHROMIUM } : {});
const results = [];
let environment;
try {
  for (const c of selected) {
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto(force ? `${base}?wasm=${force}` : base);
    environment ??= { date: new Date().toISOString(), browser: `Chromium ${browser.version()}`, cpu: os.cpus()[0]?.model ?? 'unknown', cores: os.cpus().length, ...(await page.evaluate(() => window.spikeEnvironment())) };
    const records = await page.evaluate((id) => window.spikeRun(id), c.id);
    await context.close();
    results.push(...records);
    environment.wasmBuild ??= records.find((r) => r.wasmBuild)?.wasmBuild;
    for (const r of records) console.log(`chromium ${c.id.padEnd(18)} ${r.engine.padEnd(14)} median ${r.medianMs.toFixed(2).padStart(9)} ms  p95 ${r.p95Ms.toFixed(2).padStart(9)} ms  n=${r.n}`);
  }
} finally {
  await browser.close();
  server.close();
}
writeFileSync(path.join(root, `benchmarks/spike1/results-chromium${suffix}.json`), `${JSON.stringify({ version: 1, runtime: 'chromium', environment, results }, null, 1)}\n`);
console.log(`Wrote benchmarks/spike1/results-chromium${suffix}.json`);
