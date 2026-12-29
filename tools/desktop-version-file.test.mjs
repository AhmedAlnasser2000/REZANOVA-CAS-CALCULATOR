// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { checkSignature, downloadUrl, TARGET, versionFileProblem, versionFileText } from './desktop-version-file.mjs';
import { planFiles } from './service-worker-plan.mjs';

// Signed with a throwaway key whose secret half was deleted; the desktop app's own tests use the same files.
const fixture = name => readFileSync(new URL(`../src-tauri/tests/fixtures/updates/${name}`, import.meta.url));
const pubkey = fixture('owner.pub').toString();
const signature = fixture('app-0.5.0.sig').toString();
const problem = (text, appVersion = '0.5.0', key = pubkey) => versionFileProblem(text, { pubkey: key, appVersion });
const changed = change => { const file = JSON.parse(versionFileText('0.5.0', signature)); change(file); return JSON.stringify(file); };

test('accepts the owner\'s signature for the version it names', () => {
  assert.equal(problem(versionFileText('0.5.0', signature)), null);
  checkSignature({ signature, pubkey, version: '0.5.0', file: fixture('app-0.5.0.AppImage') });
});

test('refuses a version, an address or a signature that does not fit', () => {
  const cases = [
    ['not JSON', /not JSON/u],
    [versionFileText('0.4.9', signature), /for version 0\.5\.0, not 0\.4\.9/u],
    [versionFileText('0.5.0', fixture('app-0.4.9.sig').toString()), /for version 0\.4\.9/u],
    [versionFileText('0.5.0', fixture('app-0.5.0-without-version.sig').toString()), /for version \(none\)/u],
    [versionFileText('0.5.0', fixture('app-0.5.0-other-key.sig').toString()), /another key/u],
    [versionFileText('0.5.0', ''), /not one of Tauri/u],
    [changed(file => { file.platforms[TARGET].url = 'https://example.com/app.AppImage'; }), /its address must be/u],
    [changed(file => { file.platforms['linux-x86_64-deb'] = file.platforms[TARGET]; }), /only/u],
    [changed(file => { file.platforms = {}; }), /offers no file/u],
    [changed(file => { file.notes = 'x'; }), /does not read: notes/u],
    [changed(file => { file.version = '<b>'; }), /names no version/u],
  ];
  for (const [text, reason] of cases) assert.match(problem(text) ?? 'accepted', reason);
  assert.match(problem(versionFileText('0.5.0', signature), '0.4.0'), /the source is at 0\.4\.0/u);
  assert.match(problem(versionFileText('0.5.0', signature), '0.5.0', ''), /no public key/u);
});

test('refuses a changed comment and a changed file', () => {
  const text = Buffer.from(signature, 'base64').toString('utf8');
  const renamed = Buffer.from(text.replace('version:0.5.0', 'version:0.9.0')).toString('base64');
  assert.throws(() => checkSignature({ signature: renamed, pubkey, version: '0.9.0' }), /was changed/u);
  assert.throws(() => checkSignature({ signature, pubkey, version: '0.5.0', file: fixture('app-0.4.9.AppImage') }), /not the one that was signed/u);
});

test('the address is the one GitHub gives the AppImage', () => {
  assert.equal(downloadUrl('0.4.0'),
    'https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/releases/download/v0.4.0/REZANOVA.CAS_0.4.0_amd64.AppImage');
});

test('browsers never keep the version file: no offline copy, and asked for anew each time', () => {
  const { common, plain, simd } = planFiles(['index.html', 'desktop/latest.json']);
  assert.deepEqual([...common, ...plain, ...simd], ['/']);
  const headers = readFileSync(new URL('../public/_headers', import.meta.url), 'utf8');
  assert.match(headers, /^\/desktop\/latest\.json\n {2}Cache-Control: no-cache$/mu);
});
