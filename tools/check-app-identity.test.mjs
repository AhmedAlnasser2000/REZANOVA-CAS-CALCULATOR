// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const APP_TITLE = 'REZANOVA CAS';
const TAURI_IDENTIFIER = 'com.ahmed.calcwizdesktop';

test('the browser describes REZANOVA while Tauri keeps the short product title', () => {
  const html = readFileSync('index.html', 'utf8');
  const tauriConfig = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));

  const webTitle = APP_TITLE + ' – Symbolic Calculator, Algebra &amp; Graphing';
  assert.ok(html.includes(`<title>${webTitle}</title>`));
  assert.ok(html.includes(`<meta property="og:title" content="${webTitle}"`));
  const initialHtml = html.replace(/<noscript>[\s\S]*?<\/noscript>/gu, '');
  assert.deepEqual(initialHtml.match(/<h1>.*?<\/h1>/gu), [`<h1>${APP_TITLE}</h1>`]);
  assert.equal(tauriConfig.productName, APP_TITLE);
  assert.equal(tauriConfig.app?.windows?.[0]?.title, APP_TITLE);
});

test('Tauri identifier remains stable for existing desktop storage', () => {
  const tauriConfig = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));

  assert.equal(tauriConfig.identifier, TAURI_IDENTIFIER);
});

test('every desktop package carries the licence and the notices', () => {
  const { linux } = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8')).bundle;
  for (const kind of ['deb', 'rpm', 'appimage']) {
    const sources = Object.values(linux[kind].files).sort();
    assert.deepEqual(sources, ['../LICENSE', '../NOTICE'], kind);
    for (const source of sources) assert.ok(existsSync(`src-tauri/${source}`), source);
  }
});

test('the web app manifest names REZANOVA, is linked from the page, and its icons exist (OFFLINE1)', () => {
  const html = readFileSync('index.html', 'utf8');
  const manifest = JSON.parse(readFileSync('public/manifest.webmanifest', 'utf8'));

  assert.equal(manifest.name, APP_TITLE);
  assert.match(html, /<link rel="manifest" href="\/manifest\.webmanifest" \/>/);
  assert.equal(manifest.display, 'standalone');
  const icons = [...manifest.icons.map(icon => icon.src), ...[...html.matchAll(/<link rel="(?:icon|apple-touch-icon)"[^>]*href="([^"]+)"/g)].map(match => match[1])];
  assert.ok(icons.length >= 6);
  for (const src of icons) assert.ok(existsSync(`public${src}`), `${src} is missing`);
  assert.ok(manifest.icons.some(icon => icon.purpose === 'maskable' && icon.sizes === '512x512'));
});

test('the web app is served with its security headers, and Cloudflare reads them (OFFLINE1 security review)', () => {
  const headers = readFileSync(new URL('../public/_headers', import.meta.url), 'utf8');
  const csp = /^\s*Content-Security-Policy:\s*(.+)$/mu.exec(headers)?.[1] ?? '';
  const directives = new Map(csp.split(';').map(part => part.trim().split(/\s+/u)).map(([name, ...values]) => [name, values]));
  assert.deepEqual(directives.get('default-src'), ["'self'"]);
  assert.deepEqual(directives.get('script-src'), ["'self'", "'wasm-unsafe-eval'"], 'no inline or eval script');
  assert.deepEqual(directives.get('object-src'), ["'none'"]);
  assert.deepEqual(directives.get('frame-ancestors'), ["'none'"], 'the app cannot be framed');
  assert.deepEqual(directives.get('base-uri'), ["'none'"]);
  for (const name of ['connect-src', 'worker-src']) assert.deepEqual(directives.get(name), ["'self'"], `${name} stays on this origin`);
  // TRUSTED-TYPES1 (spec §4.1): a string becomes HTML or a script address only through a named policy.
  assert.deepEqual(directives.get('style-src-elem'), ["'self'"]);
  assert.deepEqual(directives.get('style-src-attr'), ["'unsafe-inline'"]);
  assert.deepEqual(directives.get('require-trusted-types-for'), ["'script'"]);
  assert.deepEqual(directives.get('trusted-types'), ['default', 'rezanova-html', 'rezanova-script-url', 'rezanova-inert']);
  for (const line of ['X-Content-Type-Options: nosniff', 'X-Frame-Options: DENY', 'Referrer-Policy: strict-origin-when-cross-origin']) {
    assert.ok(headers.includes(line), line);
  }
  assert.match(headers, /^\/sw\.js\n\s+Cache-Control: no-cache$/mu, 'the worker script is always revalidated');
});

