// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

import {
  TRUSTED_TYPE_POLICIES,
  WEB_DIRECTIVES,
  checkHeadersFile,
  checkTauriConfig,
  desktopDirectives,
  policyText,
  writeHeadersFile,
  writeTauriConfig,
} from './security-policy.mjs';

const HEADERS = new URL('../public/_headers', import.meta.url);
const TAURI_CONFIG = new URL('../src-tauri/tauri.conf.json', import.meta.url);
// The header as OFFLINE1 shipped it (spec §9): every one of these stays, unchanged.
const BEFORE = [
  "default-src 'self'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data: blob:",
  "font-src 'self' data:",
  "connect-src 'self'",
  "worker-src 'self'",
  "media-src 'self' data:",
  "object-src 'none'",
  "base-uri 'none'",
  "form-action 'self'",
  "frame-ancestors 'none'",
  "manifest-src 'self'",
];

test('the web policy keeps every directive it had and adds the style lock and the two Trusted Types ones', () => {
  const text = policyText(WEB_DIRECTIVES);
  const directives = text.split('; ');
  for (const directive of BEFORE) assert.ok(directives.includes(directive), directive);
  for (const added of [
    // The style lock: only our own stylesheet files make style elements; style attributes stay allowed.
    "style-src-elem 'self'",
    "style-src-attr 'unsafe-inline'",
    "require-trusted-types-for 'script'",
    'trusted-types default rezanova-html rezanova-script-url rezanova-inert',
  ]) {
    assert.ok(directives.includes(added), added);
  }
  assert.equal(directives.length, BEFORE.length + 4);
  // The two finer rules follow the general one, which stays for browsers that do not know them.
  const names = WEB_DIRECTIVES.map(([name]) => name);
  assert.deepEqual(names.slice(names.indexOf('style-src'), names.indexOf('style-src') + 3), ['style-src', 'style-src-elem', 'style-src-attr']);
});

test('the policy never allows text to become code, and carries no isolation header', () => {
  const text = policyText(WEB_DIRECTIVES);
  assert.doesNotMatch(text, /'unsafe-eval'/u);
  assert.doesNotMatch(text, /Cross-Origin-Embedder-Policy/u);
  const scripts = WEB_DIRECTIVES.find(([name]) => name === 'script-src')[1];
  assert.deepEqual(scripts, ["'self'", "'wasm-unsafe-eval'"]);
});

test('the policy names are the four the app creates, the catch-all first', () => {
  assert.deepEqual(TRUSTED_TYPE_POLICIES, ['default', 'rezanova-html', 'rezanova-script-url', 'rezanova-inert']);
});

test('no directive is named twice', () => {
  const names = WEB_DIRECTIVES.map(([name]) => name);
  assert.equal(new Set(names).size, names.length);
});

test('the committed header file is what the tool writes', () => {
  assert.deepEqual(checkHeadersFile(readFileSync(HEADERS, 'utf8')), { ok: true });
});

test('a header file with one directive edited is caught, and writing repairs only that line', () => {
  const committed = readFileSync(HEADERS, 'utf8');
  const edited = committed.replace("object-src 'none'", "object-src 'self'");
  assert.notEqual(edited, committed);
  const verdict = checkHeadersFile(edited);
  assert.equal(verdict.ok, false);
  assert.match(verdict.reason, /Content-Security-Policy/u);

  const file = join(mkdtempSync(join(tmpdir(), 'security-policy-')), '_headers');
  writeFileSync(file, edited);
  writeHeadersFile(file);
  assert.equal(readFileSync(file, 'utf8'), committed);
});

test('a header file with no policy line is refused, not silently accepted', () => {
  assert.equal(checkHeadersFile('/*\n  X-Content-Type-Options: nosniff\n').ok, false);
});

test('the desktop policy is the web policy plus only the command channel and the local media server', () => {
  const web = new Map(WEB_DIRECTIVES);
  const desktop = new Map(desktopDirectives());
  assert.deepEqual([...desktop.keys()], [...web.keys()]);
  for (const [name, values] of desktop) {
    if (name === 'connect-src') {
      // Tauri's command channel: `ipc:` on Linux and macOS, http://ipc.localhost on Windows.
      assert.deepEqual(values, ["'self'", 'ipc:', 'http://ipc.localhost']);
    } else if (name === 'media-src') {
      // Notebook's media server (src-tauri/src/notebook_storage/server.rs): 127.0.0.1 on a port chosen at start.
      assert.deepEqual(values, ["'self'", 'data:', 'http://127.0.0.1:*']);
    } else {
      assert.deepEqual(values, web.get(name), name);
    }
  }
  // The asset protocol is switched off in tauri.conf.json, so nothing is allowed for it.
  assert.doesNotMatch(policyText(desktopDirectives()), /asset/u);
});

test('changing the desktop list does not change the web one', () => {
  desktopDirectives().find(([name]) => name === 'connect-src')[1].push('https://evil.test');
  assert.deepEqual(new Map(WEB_DIRECTIVES).get('connect-src'), ["'self'"]);
  assert.deepEqual(new Map(desktopDirectives()).get('connect-src'), ["'self'", 'ipc:', 'http://ipc.localhost']);
});

test("the committed desktop configuration carries the desktop policy, and leaves Tauri's own freeze off", () => {
  const text = readFileSync(TAURI_CONFIG, 'utf8');
  assert.deepEqual(checkTauriConfig(text), { ok: true });
  const security = JSON.parse(text).app.security;
  assert.equal(security.csp, policyText(desktopDirectives()));
  // Tauri's `freezePrototype` is a plain freeze, which stops the app from starting (Compute Engine's number
  // library overrides `toString` on its own objects). The app freezes the object itself, in a way that allows
  // that: src/lib/security/freeze-prototype.ts.
  assert.equal(security.freezePrototype, undefined);
  // Tauri may only add to the policy (its own script hashes); nothing switches that off.
  assert.equal(security.dangerousDisableAssetCspModification, undefined);
  assert.equal(security.assetProtocol, undefined);
});

test('a desktop configuration that drifts is caught, and writing repairs only the two settings', () => {
  const committed = readFileSync(TAURI_CONFIG, 'utf8');
  const config = JSON.parse(committed);

  const noPolicy = structuredClone(config);
  noPolicy.app.security.csp = null;
  assert.match(checkTauriConfig(JSON.stringify(noPolicy)).reason, /csp/u);

  const edited = structuredClone(config);
  edited.app.security.csp = edited.app.security.csp.replace("object-src 'none'", "object-src 'self'");
  assert.match(checkTauriConfig(JSON.stringify(edited)).reason, /csp/u);

  const plainFreeze = structuredClone(config);
  plainFreeze.app.security.freezePrototype = true;
  assert.match(checkTauriConfig(JSON.stringify(plainFreeze)).reason, /freezePrototype/u);

  const file = join(mkdtempSync(join(tmpdir(), 'security-policy-')), 'tauri.conf.json');
  writeFileSync(file, `${JSON.stringify({ ...config, app: { ...config.app, security: { csp: null, freezePrototype: true } } }, null, 2)}\n`);
  writeTauriConfig(file);
  assert.equal(readFileSync(file, 'utf8'), committed);
});
