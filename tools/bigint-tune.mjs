#!/usr/bin/env node
// W0A-3 BIGINT2: measures where each multiplication tier of rezanova-bigint overtakes the one below it, in digits of
// each build: natively (64-bit digits, `bigint-tune`), and in WebAssembly (32-bit digits) in Node and in Chromium.
// Each sweep times the lower and the higher tier at the top of the same product over a geometric grid of sizes,
// interleaved in seven rounds (the host drifts by about 20% for seconds at a time), and takes the median of the
// per-round ratios; the crossover is the smallest size from which the higher tier stays faster, allowing one later
// size within 5% of even (noise). Writes benchmarks/bigint2/tuning-*.json.
// The thresholds in crates/rezanova-bigint/src/nat/thresholds.rs are then set from these files (WebAssembly from
// Chromium, checked against Node). Usage: node tools/bigint-tune.mjs [native|node|chromium]…
// Needs: cargo build --release -p rezanova-bigint-check --bin bigint-tune, and the WebAssembly check module
// (cargo build --release --target wasm32-unknown-unknown -p rezanova-bigint-check). Chromium: SPIKE_CHROMIUM.
import { execFileSync, execSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_bigint_check.wasm');
const nativeBin = path.join(root, 'crates/target/release/bigint-tune');
const TIER = { basecase: 0, karatsuba: 1, toom3: 2, toom32: 3, toom42: 4, block: 5, ntt: 6 };

const grid = (lo, hi, step = 1.25) => {
  const out = [];
  for (let s = lo; s <= hi; s = Math.max(s + 1, Math.round(s * step))) out.push(s);
  return out;
};
// kind 0 multiplies (a = ratio·b digits), 1 squares.
export const SWEEPS = [
  { name: 'MUL_KARATSUBA', kind: 0, ratio: 1, lower: 'basecase', higher: 'karatsuba', sizes: grid(8, 256) },
  { name: 'SQR_KARATSUBA', kind: 1, ratio: 1, lower: 'basecase', higher: 'karatsuba', sizes: grid(8, 256) },
  { name: 'MUL_TOOM3', kind: 0, ratio: 1, lower: 'karatsuba', higher: 'toom3', sizes: grid(32, 2048) },
  { name: 'SQR_TOOM3', kind: 1, ratio: 1, lower: 'karatsuba', higher: 'toom3', sizes: grid(32, 2048) },
  { name: 'MUL_BLOCK', kind: 0, ratio: 8, lower: 'basecase', higher: 'block', sizes: grid(8, 256) },
  { name: 'MUL_TOOM32', kind: 0, ratio: 1.5, lower: 'block', higher: 'toom32', sizes: grid(24, 2048) },
  { name: 'MUL_TOOM42', kind: 0, ratio: 2, lower: 'block', higher: 'toom42', sizes: grid(24, 2048) },
  { name: 'MUL_NTT', kind: 0, ratio: 1, lower: 'toom3', higher: 'ntt', sizes: grid(256, 32768, 1.4) },
  { name: 'SQR_NTT', kind: 1, ratio: 1, lower: 'toom3', higher: 'ntt', sizes: grid(256, 32768, 1.4) },
];

const pairs = (sweep) => sweep.sizes.map((b) => [sweep.kind, TIER[sweep.lower], TIER[sweep.higher], sweep.kind === 1 ? b : Math.round(sweep.ratio * b), b]);

/** The smallest size from which the higher tier stays faster (one later dip to 0.95 forgiven), or null. */
function crossover(sweep, ratios) {
  let found = null;
  let forgiven = false;
  for (let i = sweep.sizes.length - 1; i >= 0; i--) {
    const r = ratios[i];
    if (r === null) break;
    if (r <= 1) {
      if (forgiven || r < 0.95 || found === null) break;
      forgiven = true;
      continue;
    }
    found = sweep.sizes[i];
  }
  return found;
}

/**
 * Times WebAssembly pairs `[kind, lower, higher, a, b]` against the check module at `globalThis.ex`, interleaved
 * in seven rounds; returns `[lowerNs, higherNs, ratio]` medians per pair. Self-contained, so the same function runs
 * in Node and, passed to Playwright, in the page.
 */
function timeBatch(list) {
  const ex = globalThis.ex;
  const med = (v) => [...v].sort((x, y) => x - y)[v.length >> 1];
  const batch = (kind, tier, a, b, reps) => {
    if (ex.rb_tier_prepare(kind, tier, a, b) !== 0) return null;
    const t = performance.now();
    ex.rb_tier_run(reps);
    return ((performance.now() - t) * 1e6) / reps;
  };
  return list.map(([kind, lo, hi, a, b]) => {
    let reps = 1;
    for (;;) {
      const x = batch(kind, lo, a, b, reps);
      if (x === null || batch(kind, hi, a, b, 1) === null) return [null, null, null];
      if (x * reps >= 1e7) break;
      reps *= 2;
    }
    const l = [], h = [], r = [];
    for (let round = 0; round < 7; round++) {
      let x, y;
      if (round % 2 === 0) { x = batch(kind, lo, a, b, reps); y = batch(kind, hi, a, b, reps); }
      else { y = batch(kind, hi, a, b, reps); x = batch(kind, lo, a, b, reps); }
      l.push(x); h.push(y); r.push(x / y);
    }
    return [med(l), med(h), med(r)];
  });
}

async function runNative(sweeps) {
  return sweeps.map((s) => {
    const out = execFileSync(nativeBin, pairs(s).map((p) => p.join(',')), { maxBuffer: 1 << 24 }).toString().trim().split('\n');
    return out.map((l) => l.split(',').slice(5).map((v) => (v === 'null' ? null : Number(v))));
  });
}

async function runNode(sweeps) {
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  globalThis.ex = instance.exports;
  return sweeps.map((s) => timeBatch(pairs(s)));
}

async function runChromium(sweeps) {
  const require = createRequire(import.meta.url);
  let playwright;
  try { playwright = require('playwright'); } catch { playwright = require(path.join(execSync('npm root -g').toString().trim(), 'playwright')); }
  const browser = await playwright.chromium.launch(process.env.SPIKE_CHROMIUM ? { executablePath: process.env.SPIKE_CHROMIUM } : {});
  try {
    const page = await browser.newPage();
    await page.setContent('<!doctype html><title>tune</title>');
    await page.evaluate(async (b64) => {
      const bytes = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
      globalThis.ex = (await WebAssembly.instantiate(bytes, {})).instance.exports;
    }, readFileSync(wasmPath).toString('base64'));
    const version = browser.version();
    const results = [];
    for (const s of sweeps) results.push(await page.evaluate(timeBatch, pairs(s)));
    return Object.assign(results, { version });
  } finally {
    await browser.close();
  }
}

const RUNNERS = { native: runNative, node: runNode, chromium: runChromium };
const targets = process.argv.slice(2).length ? process.argv.slice(2) : ['native', 'node', 'chromium'];
mkdirSync(path.join(root, 'benchmarks/bigint2'), { recursive: true });
for (const target of targets) {
  const ns = await RUNNERS[target](SWEEPS);
  const environment = {
    date: new Date().toISOString(),
    target,
    digitBits: target === 'native' ? 64 : 32,
    cpu: os.cpus()[0]?.model ?? 'unknown',
    ...(target === 'node' ? { node: process.version, v8: process.versions.v8 } : {}),
    ...(target === 'chromium' ? { browser: `Chromium ${ns.version}` } : {}),
  };
  const sweeps = SWEEPS.map((s, i) => ({
    name: s.name, kind: s.kind, ratio: s.ratio, lower: s.lower, higher: s.higher,
    sizes: s.sizes, lowerNs: ns[i].map((v) => v[0]), higherNs: ns[i].map((v) => v[1]), ratio: ns[i].map((v) => v[2]),
    crossover: crossover(s, ns[i].map((v) => v[2])),
  }));
  writeFileSync(path.join(root, `benchmarks/bigint2/tuning-${target}.json`), `${JSON.stringify({ version: 1, environment, sweeps }, null, 1)}\n`);
  console.log(`${target}: ${sweeps.map((s) => `${s.name}=${s.crossover ?? 'none'}`).join('  ')}`);
}
