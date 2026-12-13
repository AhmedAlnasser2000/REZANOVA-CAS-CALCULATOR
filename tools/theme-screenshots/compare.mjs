#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Compares two captures of G2 THEME1's scenes pixel by pixel with CIEDE2000, per engine (tools/theme-screenshots).
//
//   npm run theme:compare -- --before before --after after [--engine chromium|webkitgtk|both]
//
// For each scene: the largest ΔE00, the 99th percentile, the share of pixels above ΔE 1, 2 and 5, a heatmap
// (the after image greyed, changed pixels in red by ΔE), and the regions above ΔE 2 named after the smallest element
// box (from the capture's <scene>.json) around them. Writes .task_tmp/theme-screenshots/compare/<before>-vs-<after>/
// <engine>/summary.json and <scene>.heat.png; prints a table. Exit code 1 when a scene is missing or a size differs.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import pngjs from 'pngjs';
import { ciede2000, srgbToLab } from './ciede2000.mjs';
import { outDir } from './capture.mjs';

const { PNG } = pngjs;
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const CELL = 16;

const labCache = new Map();
function lab(r, g, b) {
  const key = (r << 16) | (g << 8) | b;
  let v = labCache.get(key);
  if (!v) {
    v = srgbToLab(r, g, b);
    labCache.set(key, v);
  }
  return v;
}

/** ΔE00 per pixel of two equal-sized RGBA images (alpha ignored; screenshots are opaque). */
export function deltaImage(a, b) {
  const n = a.width * a.height;
  const de = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    const o = i * 4;
    if (a.data[o] === b.data[o] && a.data[o + 1] === b.data[o + 1] && a.data[o + 2] === b.data[o + 2]) continue;
    de[i] = ciede2000(lab(a.data[o], a.data[o + 1], a.data[o + 2]), lab(b.data[o], b.data[o + 1], b.data[o + 2]));
  }
  return de;
}

/** Summary figures for one ΔE image. */
export function stats(de) {
  let max = 0;
  const over = [0, 0, 0];
  let changed = 0;
  const nonzero = [];
  for (const v of de) {
    if (v === 0) continue;
    changed++;
    nonzero.push(v);
    if (v > max) max = v;
    if (v > 1) over[0]++;
    if (v > 2) over[1]++;
    if (v > 5) over[2]++;
  }
  nonzero.sort((x, y) => x - y);
  const n = de.length;
  const rank = Math.ceil(0.99 * n) - (n - nonzero.length);
  const p99 = rank <= 0 ? 0 : nonzero[rank - 1];
  const share = (k) => Math.round((k / n) * 1e6) / 1e4;
  return { maxDE: round2(max), p99DE: round2(p99), changedPixels: changed, pctOver1: share(over[0]), pctOver2: share(over[1]), pctOver5: share(over[2]) };
}

const round2 = (v) => Math.round(v * 100) / 100;

/** Regions above ΔE 2: 16-pixel cells joined when they touch, with bounding boxes and the largest ΔE inside. */
export function regions(de, width, height, threshold = 2) {
  const cw = Math.ceil(width / CELL);
  const ch = Math.ceil(height / CELL);
  const hot = new Float32Array(cw * ch);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const v = de[y * width + x];
      const c = Math.floor(y / CELL) * cw + Math.floor(x / CELL);
      if (v > threshold && v > hot[c]) hot[c] = v;
    }
  }
  const seen = new Uint8Array(cw * ch);
  const out = [];
  for (let start = 0; start < hot.length; start++) {
    if (!hot[start] || seen[start]) continue;
    const stack = [start];
    seen[start] = 1;
    let [x0, y0, x1, y1, peak] = [Infinity, Infinity, -1, -1, 0];
    while (stack.length) {
      const c = stack.pop();
      const cx = c % cw;
      const cy = Math.floor(c / cw);
      [x0, y0, x1, y1] = [Math.min(x0, cx), Math.min(y0, cy), Math.max(x1, cx), Math.max(y1, cy)];
      peak = Math.max(peak, hot[c]);
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const nx = cx + dx;
        const ny = cy + dy;
        const n = ny * cw + nx;
        if (nx >= 0 && ny >= 0 && nx < cw && ny < ch && hot[n] && !seen[n]) {
          seen[n] = 1;
          stack.push(n);
        }
      }
    }
    out.push({ x: x0 * CELL, y: y0 * CELL, w: (x1 - x0 + 1) * CELL, h: (y1 - y0 + 1) * CELL, maxDE: round2(peak) });
  }
  return out.sort((a, b) => b.maxDE - a.maxDE);
}

/** The smallest recorded element box that holds the region's centre. */
export function nameRegion(region, boxes) {
  const cx = region.x + region.w / 2;
  const cy = region.y + region.h / 2;
  let best = null;
  for (const b of boxes) {
    if (cx >= b.x && cx <= b.x + b.w && cy >= b.y && cy <= b.y + b.h && (!best || b.w * b.h < best.w * best.h)) best = b;
  }
  return best ? best.name : 'page';
}

function heatmap(after, de) {
  const out = new PNG({ width: after.width, height: after.height });
  for (let i = 0; i < de.length; i++) {
    const o = i * 4;
    const grey = Math.round((0.3 * after.data[o] + 0.59 * after.data[o + 1] + 0.11 * after.data[o + 2]) * 0.5);
    const t = Math.min(1, de[i] / 5);
    out.data[o] = de[i] > 0 ? Math.round(120 + 135 * t) : grey;
    out.data[o + 1] = de[i] > 0 ? Math.round(grey * (1 - t)) : grey;
    out.data[o + 2] = de[i] > 0 ? Math.round(grey * (1 - t)) : grey;
    out.data[o + 3] = 255;
  }
  return PNG.sync.write(out);
}

export function compareEngine(before, after, engine) {
  const a = outDir(before, engine);
  const b = outDir(after, engine);
  const dir = path.join(root, '.task_tmp', 'theme-screenshots', 'compare', `${before}-vs-${after}`, engine);
  mkdirSync(dir, { recursive: true });
  const scenes = readdirSync(a).filter((f) => f.endsWith('.png')).map((f) => f.slice(0, -4)).sort();
  const results = [];
  for (const id of scenes) {
    const afterPng = path.join(b, `${id}.png`);
    if (!existsSync(afterPng)) {
      results.push({ id, error: 'missing after' });
      continue;
    }
    const pa = PNG.sync.read(readFileSync(path.join(a, `${id}.png`)));
    const pb = PNG.sync.read(readFileSync(afterPng));
    if (pa.width !== pb.width || pa.height !== pb.height) {
      results.push({ id, error: `size ${pa.width}x${pa.height} vs ${pb.width}x${pb.height}` });
      continue;
    }
    const de = deltaImage(pa, pb);
    const boxesFile = path.join(b, `${id}.json`);
    const boxes = existsSync(boxesFile) ? JSON.parse(readFileSync(boxesFile, 'utf8')) : [];
    const found = regions(de, pa.width, pa.height).map((r) => ({ ...r, element: nameRegion(r, boxes) }));
    writeFileSync(path.join(dir, `${id}.heat.png`), heatmap(pb, de));
    results.push({ id, ...stats(de), regions: found });
  }
  writeFileSync(path.join(dir, 'summary.json'), JSON.stringify({ before, after, engine, results }, null, 2));
  return { dir, results };
}

function parseArgs(argv) {
  const args = { before: null, after: null, engine: 'both' };
  for (let i = 0; i < argv.length; i += 2) {
    const key = argv[i].replace(/^--/, '');
    if (!(key in args)) throw new Error(`unknown argument ${argv[i]}`);
    args[key] = argv[i + 1];
  }
  if (!args.before || !args.after) throw new Error('--before and --after are required');
  return args;
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const engines = args.engine === 'both' ? ['chromium', 'webkitgtk'] : [args.engine];
  let bad = false;
  for (const engine of engines) {
    const { dir, results } = compareEngine(args.before, args.after, engine);
    console.log(`\n${engine}: ${args.before} → ${args.after} (${path.relative(root, dir)})`);
    console.log('scene'.padEnd(24), 'max ΔE', '  p99', '  >1 %', '  >2 %', '  >5 %', ' regions >2');
    for (const r of results) {
      if (r.error) {
        bad = true;
        console.log(r.id.padEnd(24), `ERROR ${r.error}`);
        continue;
      }
      console.log(r.id.padEnd(24), String(r.maxDE).padStart(6), String(r.p99DE).padStart(5), String(r.pctOver1).padStart(6),
        String(r.pctOver2).padStart(6), String(r.pctOver5).padStart(6), ` ${r.regions.length}${r.regions.length ? ` (${[...new Set(r.regions.map((g) => g.element))].slice(0, 3).join(', ')})` : ''}`);
    }
  }
  if (bad) process.exitCode = 1;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
