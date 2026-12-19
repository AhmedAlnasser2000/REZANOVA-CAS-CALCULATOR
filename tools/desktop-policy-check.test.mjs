// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

import { SCENES, desktopPolicy, faults, serveDist } from './desktop-policy-check.mjs';
import { desktopDirectives, policyText } from './security-policy.mjs';

test('the check uses the policy the desktop app is configured with', () => {
  assert.equal(desktopPolicy(), policyText(desktopDirectives()));
});

test('a clean result has no fault; a report, a page error, a failed scene and an unfrozen object each have one', () => {
  const clean = { id: 'equation', reports: [], errors: [], prototypeFrozen: true };
  assert.deepEqual(faults(clean), []);
  assert.match(faults({ ...clean, reports: [{ directive: 'style-src-elem', blocked: 'inline', sample: '', source: 'a.js:1' }] })[0], /policy report: style-src-elem/u);
  assert.match(faults({ ...clean, errors: ['TypeError: x'] })[0], /page error: TypeError: x/u);
  assert.match(faults({ ...clean, prototypeFrozen: false })[0], /did not freeze Object\.prototype/u);
  assert.deepEqual(faults({ id: 'equation', error: 'timed out' }), ['timed out']);
});

test('there is a scene for each workspace, the keyboard and the hostile probes', () => {
  assert.deepEqual(SCENES.map((scene) => scene.id), ['equation', 'integration', 'graphing', 'notebook', 'pages', 'keyboard', 'probes']);
});

test('the server sends the policy with every file, the page for an unknown path, and nothing from outside dist', async (context) => {
  let page = '';
  try {
    page = readFileSync(new URL('../dist/index.html', import.meta.url), 'utf8');
  } catch {
    context.skip('no built app (dist) here');
    return;
  }
  const server = await serveDist('default-src \'self\'');
  try {
    for (const path of ['', 'no/such/page', '..%2Fpackage.json', '%2e%2e/%2e%2e/etc/passwd']) {
      const response = await fetch(server.url + path);
      assert.equal(response.headers.get('content-security-policy'), "default-src 'self'", path);
      assert.equal(await response.text(), page, path);
    }
    const manifest = await fetch(`${server.url}manifest.webmanifest`);
    assert.equal(manifest.headers.get('content-type'), 'application/manifest+json');
    assert.equal(manifest.headers.get('content-security-policy'), "default-src 'self'");
  } finally {
    await server.close();
  }
});
