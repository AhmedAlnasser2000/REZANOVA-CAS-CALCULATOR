#!/usr/bin/env node
// W0A-3 BIGINT2: measures where each multiplication, division, GCD and conversion tier of rezanova-bigint overtakes
// the one below it, in digits of each build: natively (64-bit digits, `bigint-tune`), and in WebAssembly (32-bit
// digits) in Node and in Chromium.
// Each sweep times the lower and the higher tier at the top of the same product over a geometric grid of sizes,
// interleaved in seven rounds (the host drifts by about 20% for seconds at a time), and takes the median of the
// per-round ratios; the crossover is the smallest size from which the higher tier stays faster, allowing one later
// size within 5% of even (noise). Set 2a (part 2a: multiplication) writes benchmarks/bigint2/tuning-*.json; set 2b
// (part 2b: division, GCD, conversion, and the Toom pairs again after the allocation-free rewrite) writes
// tuning-2b-*.json. The thresholds in crates/rezanova-bigint/src/nat/thresholds.rs are then set from these files
// (WebAssembly from Chromium, checked against Node).
// `--only NAME,…` re-measures those sweeps alone and merges them into the set's file, keeping a record of the re-measure.
// Part 2c: `--wasm simd` times the SIMD WebAssembly build; set 2c-keep times each SIMD kernel against the scalar one
// (the keep-or-drop evidence) and set 2c the SIMD build's full set (tuning-2c-*.json). Node timing runs only on
// package.json's Node version.
// Usage: node tools/bigint-tune.mjs [--set 2a|2b|2c-keep|2c] [--wasm plain|simd] [--only NAME,…] [native|node|chromium]…
// Needs: cargo build --release -p rezanova-bigint-check --bin bigint-tune, and the WebAssembly check module
// (cargo build --release --target wasm32-unknown-unknown -p rezanova-bigint-check; for the SIMD build the same with
// the environment of tools/wasm-builds.mjs's buildEnv('simd')). Chromium: SPIKE_CHROMIUM.
import { execFileSync, execSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { requireTimingNode, takeWasmOption, wasmFile } from './wasm-builds.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const nativeBin = path.join(root, 'crates/target/release/bigint-tune');
// Tier codes per kind (rezanova_bigint_check::TierCase): 0 multiply, 1 square, 2 divide, 3 GCD, 4 extended GCD,
// 5 decimal output, 6 decimal input (sized in chunks of one digit's worth of decimal digits).
const TIER = { basecase: 0, karatsuba: 1, toom3: 2, toom32: 3, toom42: 4, block: 5, ntt: 6, simd: 7, 'ntt-simd': 8 };
const DIV = { knuth: 0, bz: 1, newton: 2 };
const GCD = { euclid: 0, lehmer: 1, hgcd: 2 };
const CONV = { chunked: 0, dc: 1 };
const CODES = [TIER, TIER, DIV, GCD, GCD, CONV, CONV];

const grid = (lo, hi, step = 1.25) => {
  const out = [];
  for (let s = lo; s <= hi; s = Math.max(s + 1, Math.round(s * step))) out.push(s);
  return out;
};
// kind 0 multiplies (a = ratio·b digits), 1 squares; kind 2 divides a = ratio·b digits by b.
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

const again = (name) => SWEEPS.find((s) => s.name === name);
export const SWEEPS_2B = [
  again('MUL_TOOM3'), again('SQR_TOOM3'), again('MUL_TOOM32'), again('MUL_TOOM42'), again('MUL_NTT'), again('SQR_NTT'),
  { name: 'DIV_BZ', kind: 2, ratio: 2, lower: 'knuth', higher: 'bz', sizes: grid(16, 1024) },
  { name: 'DIV_NEWTON', kind: 2, ratio: 2, lower: 'bz', higher: 'newton', sizes: grid(256, 32768, 1.4) },
  { name: 'GCD_HGCD', kind: 3, ratio: 1, lower: 'lehmer', higher: 'hgcd', sizes: grid(16, 4096) },
  { name: 'GCDEXT_HGCD', kind: 4, ratio: 1, lower: 'lehmer', higher: 'hgcd', sizes: grid(16, 4096) },
  { name: 'CONV_DC_OUT', kind: 5, ratio: 1, lower: 'chunked', higher: 'dc', sizes: grid(4, 1024) },
  { name: 'CONV_DC_IN', kind: 6, ratio: 1, lower: 'chunked', higher: 'dc', sizes: grid(4, 2048) },
];
// Part 2c (the SIMD WebAssembly build only): each SIMD kernel against the scalar one where it would be chosen, then
// the SIMD build's full set (every 2a and 2b sweep, and the SIMD crossovers of the kernels kept).
export const SWEEPS_2C_KEEP = [
  { name: 'MUL_SIMD', kind: 0, ratio: 1, lower: 'basecase', higher: 'simd', sizes: grid(4, 256) },
  { name: 'MUL_SIMD_LONG', kind: 0, ratio: 8, lower: 'basecase', higher: 'simd', sizes: grid(4, 128) },
  { name: 'SQR_SIMD', kind: 1, ratio: 1, lower: 'basecase', higher: 'simd', sizes: grid(4, 256) },
  { name: 'NTT_SIMD', kind: 0, ratio: 1, lower: 'ntt', higher: 'ntt-simd', sizes: grid(256, 32768, 1.4) },
  { name: 'NTT_SIMD_SQR', kind: 1, ratio: 1, lower: 'ntt', higher: 'ntt-simd', sizes: grid(256, 32768, 1.4) },
];
const KEPT_2C = ['NTT_SIMD', 'NTT_SIMD_SQR'];
export const SWEEPS_2C = [
  ...SWEEPS,
  ...SWEEPS_2B.filter((s) => !SWEEPS.includes(s)),
  ...SWEEPS_2C_KEEP.filter((s) => KEPT_2C.includes(s.name)),
];
const SETS = { '2a': SWEEPS, '2b': SWEEPS_2B, '2c-keep': SWEEPS_2C_KEEP, '2c': SWEEPS_2C };

const pairs = (sweep) => sweep.sizes.map((b) => [sweep.kind, CODES[sweep.kind][sweep.lower], CODES[sweep.kind][sweep.higher],
  sweep.kind === 1 || sweep.kind >= 3 ? b : Math.round(sweep.ratio * b), b]);

/**
 * The smallest size from which the higher tier stays faster (one later dip to 0.95 forgiven, the largest size
 * included), or null. Part 2b fixed the largest size: a dip there was never forgiven, contrary to the rule.
 */
function crossover(sweep, ratios) {
  let found = null;
  let forgiven = false;
  for (let i = sweep.sizes.length - 1; i >= 0; i--) {
    const r = ratios[i];
    if (r === null) break;
    if (r <= 1) {
      if (forgiven || r < 0.95) break;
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
const args = process.argv.slice(2);
const setAt = args.indexOf('--set');
const set = setAt >= 0 ? args.splice(setAt, 2)[1] : '2a';
if (!SETS[set]) throw new Error(`unknown set ${set}`);
const onlyAt = args.indexOf('--only');
const only = onlyAt >= 0 ? args.splice(onlyAt, 2)[1].split(',') : null;
if (only && only.some((n) => !SETS[set].some((s) => s.name === n))) throw new Error(`unknown sweep in ${only}`);
const wasmBuild = takeWasmOption(args) ?? 'plain';
const wasmPath = wasmFile('rezanova_bigint_check', wasmBuild);
const targets = args.length ? args : ['native', 'node', 'chromium'];
if (set.startsWith('2c') && (wasmBuild !== 'simd' || targets.includes('native'))) {
  throw new Error('sets 2c-keep and 2c time the SIMD WebAssembly build: pass --wasm simd and node or chromium');
}
if (targets.includes('node')) requireTimingNode();
mkdirSync(path.join(root, 'benchmarks/bigint2'), { recursive: true });
for (const target of targets) {
  const list = only ? SETS[set].filter((s) => only.includes(s.name)) : SETS[set];
  const ns = await RUNNERS[target](list);
  const environment = {
    date: new Date().toISOString(),
    target,
    digitBits: target === 'native' ? 64 : 32,
    ...(target === 'native' ? {} : { wasmBuild }),
    cpu: os.cpus()[0]?.model ?? 'unknown',
    ...(target === 'node' ? { node: process.version, v8: process.versions.v8 } : {}),
    ...(target === 'chromium' ? { browser: `Chromium ${ns.version}` } : {}),
  };
  const sweeps = list.map((s, i) => ({
    name: s.name, kind: s.kind, shape: s.ratio, lower: s.lower, higher: s.higher,
    sizes: s.sizes, lowerNs: ns[i].map((v) => v[0]), higherNs: ns[i].map((v) => v[1]), ratio: ns[i].map((v) => v[2]),
    crossover: crossover(s, ns[i].map((v) => v[2])),
  }));
  const file = `benchmarks/bigint2/tuning-${set === '2a' ? '' : `${set}-`}${target}.json`;
  let record = { version: 1, set, environment, sweeps };
  if (only) {
    const prev = JSON.parse(readFileSync(path.join(root, file), 'utf8'));
    record = {
      ...prev,
      remeasured: [...(prev.remeasured ?? []), { sweeps: only, environment }],
      sweeps: prev.sweeps.map((s) => sweeps.find((n) => n.name === s.name) ?? s),
    };
  }
  writeFileSync(path.join(root, file), `${JSON.stringify(record, null, 1)}\n`);
  console.log(`${target}: ${sweeps.map((s) => `${s.name}=${s.crossover ?? 'none'}`).join('  ')}`);
}
