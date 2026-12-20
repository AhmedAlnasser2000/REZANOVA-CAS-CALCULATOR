// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// OFFLINE1: the service worker's file rules (tools/service-worker-plan.mjs) and its template's placeholders.
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { fillTemplate, hashesOf, planFiles, simdProbeFrom, stem, versionOf } from './service-worker-plan.mjs';

const BUILT = [
  'index.html',
  '_headers',
  '_redirects',
  'robots.txt',
  'sitemap.xml',
  'llms.txt',
  'manifest.webmanifest',
  'icons/icon-192.png',
  'sw.js',
  'bundle-report.json',
  '.vite/manifest.json',
  'assets/index-Ab3_Xy9z.js',
  'assets/index-Ab3_Xy9z.js.map',
  'assets/rezanova-equation-gFX2x9Vd.wasm',
  'assets/rezanova-equation-simd-DLrune5v.wasm',
  'assets/rezanova-integration-JHM8PTYL.wasm',
  'assets/rezanova-integration-simd-Cg58j9zt.wasm',
  'assets/rezanova-input-DJkxgQu7.wasm',
  'assets/KaTeX_Main-Regular-B22Nviop.woff2',
  'assets/KaTeX_Main-Regular-Dq3eZ8Ec.woff',
  'assets/OnlyWoff-Regular-abcdefgh.woff',
];

test('stems drop the content hash and the extension, hashes with - and _ included', () => {
  assert.equal(stem('assets/KaTeX_Main-Regular-B22Nviop.woff2'), 'KaTeX_Main-Regular');
  assert.equal(stem('assets/KaTeX_Caligraphic-Regular-Di6jR-x-.woff2'), 'KaTeX_Caligraphic-Regular');
  assert.equal(stem('assets/rezanova-equation-simd-DLrune5v.wasm'), 'rezanova-equation-simd');
  assert.equal(stem('manifest.webmanifest'), 'manifest');
});

test('each browser caches the common files and one WebAssembly build, never build artefacts', () => {
  const plan = planFiles(BUILT);
  assert.deepEqual(plan.simd, ['/assets/rezanova-equation-simd-DLrune5v.wasm', '/assets/rezanova-integration-simd-Cg58j9zt.wasm']);
  assert.deepEqual(plan.plain, ['/assets/rezanova-equation-gFX2x9Vd.wasm', '/assets/rezanova-integration-JHM8PTYL.wasm']);
  assert.ok(plan.common.includes('/assets/rezanova-input-DJkxgQu7.wasm'), 'a module with one build is common');
  assert.ok(plan.common.includes('/'), 'the page is cached as /');
  assert.ok(!plan.common.includes('/index.html'));
  for (const never of ['/sw.js', '/bundle-report.json', '/.vite/manifest.json', '/assets/index-Ab3_Xy9z.js.map', '/_headers', '/_redirects', '/robots.txt', '/sitemap.xml', '/llms.txt']) {
    assert.ok(!plan.common.includes(never), `${never} is not cached`);
  }
});

test('a .woff is dropped only where a .woff2 of the same font exists', () => {
  const plan = planFiles(BUILT);
  assert.ok(plan.common.includes('/assets/KaTeX_Main-Regular-B22Nviop.woff2'));
  assert.ok(!plan.common.includes('/assets/KaTeX_Main-Regular-Dq3eZ8Ec.woff'));
  assert.ok(plan.common.includes('/assets/OnlyWoff-Regular-abcdefgh.woff'));
});

test('the version changes with any file, and not with the order files are listed in', () => {
  const a = [['/', Buffer.from('page')], ['/a.js', Buffer.from('one')]];
  const v = versionOf(a, 'template');
  assert.equal(versionOf([...a].reverse(), 'template'), v);
  assert.notEqual(versionOf([['/', Buffer.from('page')], ['/a.js', Buffer.from('two')]], 'template'), v);
  assert.notEqual(versionOf(a, 'template 2'), v);
  assert.match(v, /^[0-9a-f]{16}$/u);
});

test('the SIMD probe is read from the loader, and the template takes every placeholder', () => {
  const probe = simdProbeFrom(readFileSync('src/lib/wasm-engine/module.ts', 'utf8'));
  assert.deepEqual(probe.slice(0, 4), [0, 97, 115, 109], 'a WebAssembly module');
  const template = readFileSync('tools/service-worker.template.js', 'utf8');
  const plan = planFiles(BUILT);
  const hashes = hashesOf([...plan.common, ...plan.plain, ...plan.simd].map(url => [url, Buffer.from(url)]));
  const sw = fillTemplate(template, { version: '0123456789abcdef', plan, probe, hashes });
  assert.doesNotMatch(sw, /__[A-Z_]+__/u);
  assert.match(sw, /const VERSION = "0123456789abcdef";/u);
  assert.throws(() => fillTemplate('no placeholders', { version: 'x', plan, probe, hashes }), /no __VERSION__/u);
});

test('every cached file has its SHA-256 in the worker, and the worker checks it before caching (spec §12)', () => {
  const entries = [['/b.js', Buffer.from('two')], ['/', Buffer.from('page')]];
  const hashes = hashesOf(entries);
  assert.deepEqual(Object.keys(hashes), ['/', '/b.js'], 'sorted, so the worker file is the same for the same build');
  assert.equal(hashes['/'], createHash('sha256').update('page').digest('base64'));
  assert.notEqual(hashesOf([['/', Buffer.from('page ')]])['/'], hashes['/']);

  // A file with no hash stops the build, so the worker can never hold an unchecked file.
  const template = readFileSync('tools/service-worker.template.js', 'utf8');
  const probe = simdProbeFrom(readFileSync('src/lib/wasm-engine/module.ts', 'utf8'));
  const plan = planFiles(BUILT);
  assert.throws(() => fillTemplate(template, { version: 'x', plan, probe, hashes: {} }), /no hash for/u);
  assert.throws(() => fillTemplate(template, { version: 'x', plan, probe }), /no hash for/u);

  // The check runs on every download, before anything is stored.
  assert.match(template, /await verify\(url, response\);\s+return \[url, await storable\(response\)\];/u);
  assert.match(template, /crypto\.subtle\.digest\('SHA-256'/u);
});

test('the worker never activates itself: skipWaiting only answers the page\'s message', () => {
  const template = readFileSync('tools/service-worker.template.js', 'utf8');
  const calls = template.match(/skipWaiting\(\)/gu) ?? [];
  assert.equal(calls.length, 1);
  assert.match(template, /data\.type === 'rezanova:activate'\) self\.skipWaiting\(\)/u);
});
