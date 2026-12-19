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
  policyText,
  writeHeadersFile,
} from './security-policy.mjs';

const HEADERS = new URL('../public/_headers', import.meta.url);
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

test('the web policy keeps every directive it had and adds the two Trusted Types ones', () => {
  const text = policyText(WEB_DIRECTIVES);
  const directives = text.split('; ');
  for (const directive of BEFORE) assert.ok(directives.includes(directive), directive);
  for (const added of [
    "require-trusted-types-for 'script'",
    'trusted-types default rezanova-html rezanova-script-url rezanova-inert',
  ]) {
    assert.ok(directives.includes(added), added);
  }
  assert.equal(directives.length, BEFORE.length + 2);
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
