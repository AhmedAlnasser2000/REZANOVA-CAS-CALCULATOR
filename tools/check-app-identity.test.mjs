// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const APP_TITLE = 'REZANOVA CAS';
const TAURI_IDENTIFIER = 'com.ahmed.calcwizdesktop';

test('browser and Tauri chrome use the REZANOVA title', () => {
  const html = readFileSync('index.html', 'utf8');
  const tauriConfig = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));

  assert.match(html, new RegExp(`<title>\\s*${APP_TITLE}\\s*</title>`));
  assert.equal(tauriConfig.productName, APP_TITLE);
  assert.equal(tauriConfig.app?.windows?.[0]?.title, APP_TITLE);
});

test('Tauri identifier remains stable for existing desktop storage', () => {
  const tauriConfig = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));

  assert.equal(tauriConfig.identifier, TAURI_IDENTIFIER);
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
