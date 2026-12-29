// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// OFFLINE1 (docs/architecture/app-shell/offline1-spec.md §3): which built files the service worker caches. Pure
// functions over file names and bytes, so the rules are tested without a build (tools/service-worker-plan.test.mjs).
import { createHash } from 'node:crypto';

/** Files the build writes that the app never fetches. */
// Build output, the worker itself, and Cloudflare's configuration files (read by the host, never served).
// Crawler files belong to the host. A hosting provider can also augment robots.txt.
// `desktop/` holds the desktop app's version file, which must always be the newest one.
const NEVER = [/^desktop\//u, /^(?:robots\.txt|llms\.txt|sitemap\.xml)$/u, /^\.vite\//u, /^sw\.js$/u, /^bundle-report\.json$/u, /\.map$/u, /^_headers$/u, /^_redirects$/u];

/** A built name without Vite's 8-character content hash: `KaTeX_Main-Regular-B22Nviop.woff2` → `KaTeX_Main-Regular`. */
export function stem(path) {
  const name = path.slice(path.lastIndexOf('/') + 1);
  return name.replace(/-[A-Za-z0-9_-]{8}(\.[a-z0-9]+)$/u, '').replace(/\.[a-z0-9]+$/u, '');
}

/**
 * Sorts the built files (paths relative to `dist/`, with `/` separators) into what every browser caches and what only
 * the plain or only the SIMD WebAssembly build needs. A `.wasm` whose stem ends in `-simd` is SIMD-only; one with a
 * `-simd` twin is plain-only; any other is common. A `.woff` is dropped where a `.woff2` of the same stem exists
 * (every browser that runs the app reads `.woff2`). The page itself is cached as `/`, the URL navigations use.
 */
export function planFiles(paths) {
  const files = paths.filter(path => !NEVER.some(pattern => pattern.test(path)));
  const stems = new Set(files.map(path => `${path.slice(0, path.lastIndexOf('/') + 1)}${stem(path)}|${path.split('.').pop()}`));
  const has = (path, newStem, extension) => stems.has(`${path.slice(0, path.lastIndexOf('/') + 1)}${newStem}|${extension}`);
  const common = [];
  const plain = [];
  const simd = [];
  for (const path of [...files].sort()) {
    const extension = path.split('.').pop();
    const name = stem(path);
    if (extension === 'woff' && has(path, name, 'woff2')) continue;
    const url = path === 'index.html' ? '/' : `/${path}`;
    if (extension === 'wasm' && name.endsWith('-simd')) simd.push(url);
    else if (extension === 'wasm' && has(path, `${name}-simd`, 'wasm')) plain.push(url);
    else common.push(url);
  }
  return { common, plain, simd };
}

/** The version: a hash of every cached file's URL and bytes and of the worker's own template. */
export function versionOf(entries, template) {
  const hash = createHash('sha256');
  hash.update(template);
  for (const [url, bytes] of [...entries].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
    hash.update(`\0${url}\0`);
    hash.update(bytes);
  }
  return hash.digest('hex').slice(0, 16);
}

/**
 * Each cached file's SHA-256, in base64, by URL. The worker checks every download against it before caching
 * (OFFLINE1 spec §12), so a corrupted, altered or other-version file is never stored.
 */
export function hashesOf(entries) {
  return Object.fromEntries([...entries]
    .sort((a, b) => (a[0] < b[0] ? -1 : 1))
    .map(([url, bytes]) => [url, createHash('sha256').update(bytes).digest('base64')]));
}

/** The SIMD probe's bytes, read from the loader's own source so the worker and the loader always agree. */
export function simdProbeFrom(moduleSource) {
  const match = /SIMD_PROBE[^=]*=\s*new Uint8Array\(\[([0-9,\s]+)\]\)/u.exec(moduleSource);
  if (!match) throw new Error('SIMD_PROBE was not found in src/lib/wasm-engine/module.ts');
  return match[1].split(',').map(value => Number(value.trim()));
}

/** Fills the worker template's placeholders. */
export function fillTemplate(template, { version, plan, probe, hashes }) {
  const listed = [...plan.common, ...plan.plain, ...plan.simd];
  const missing = listed.filter(url => typeof hashes?.[url] !== 'string');
  if (missing.length > 0) throw new Error(`no hash for ${missing.slice(0, 3).join(', ')}`);
  const values = {
    __VERSION__: JSON.stringify(version),
    __HASHES__: JSON.stringify(hashes),
    __COMMON__: JSON.stringify(plan.common),
    __PLAIN__: JSON.stringify(plan.plain),
    __SIMD__: JSON.stringify(plan.simd),
    __SIMD_PROBE__: JSON.stringify(probe),
  };
  let out = template;
  for (const [key, value] of Object.entries(values)) {
    if (!out.includes(key)) throw new Error(`the worker template has no ${key}`);
    out = out.replaceAll(key, value);
  }
  return out;
}
