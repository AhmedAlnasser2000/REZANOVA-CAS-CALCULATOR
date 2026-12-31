// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

import { downloadUrl } from './desktop-version-file.mjs';
import { bundleFiles, checksumText, writeChecksums } from './release-checksums.mjs';
import { lockChecksums, rustSbom, shippedPackages } from './rust-sbom.mjs';

const REGISTRY = 'registry+https://github.com/rust-lang/crates.io-index';
const id = (name, version, source = REGISTRY) => (source ? `${source}#${name}@${version}` : `path+file:///repo/${name}#${version}`);
const pkg = (name, version, extra = {}) => ({ name, version, id: id(name, version, 'source' in extra ? extra.source : REGISTRY), source: REGISTRY, license: 'MIT', ...extra });
const node = (name, version, deps, source = REGISTRY) => ({
  id: id(name, version, source),
  deps: deps.map(([depName, depVersion, kind]) => ({ name: depName, pkg: id(depName, depVersion), dep_kinds: [{ kind: kind ?? null, target: null }] })),
});

/** The app uses `used` (which builds with `builder`), tests with `tester`, and the workspace also holds `stray`. */
const METADATA = {
  packages: [
    pkg('app', '0.3.0', { source: null, license: 'Apache-2.0' }),
    pkg('used', '1.2.0', { license: 'MIT OR Apache-2.0' }),
    pkg('builder', '0.4.1'),
    pkg('tester', '9.0.0'),
    pkg('stray', '5.0.0', { license: null }),
  ],
  workspace_members: [id('app', '0.3.0', null)],
  resolve: {
    root: id('app', '0.3.0', null),
    nodes: [
      node('app', '0.3.0', [['used', '1.2.0'], ['tester', '9.0.0', 'dev']], null),
      node('used', '1.2.0', [['builder', '0.4.1', 'build']]),
      node('builder', '0.4.1', []),
      node('tester', '9.0.0', [['stray', '5.0.0']]),
      node('stray', '5.0.0', []),
    ],
  },
};
const LOCK = [
  'version = 4', '',
  '[[package]]', 'name = "app"', 'version = "0.3.0"', 'dependencies = [', ' "used",', ']', '',
  '[[package]]', 'name = "builder"', 'version = "0.4.1"', `source = "${REGISTRY}"`, `checksum = "${'b'.repeat(64)}"`, '',
  '[[package]]', 'name = "used"', 'version = "1.2.0"', `source = "${REGISTRY}"`, `checksum = "${'a'.repeat(64)}"`, '',
].join('\n');

test('what ships is what the app reaches through normal and build dependencies; test-only packages are left out', () => {
  assert.deepEqual(shippedPackages(METADATA).map((entry) => entry.name).sort(), ['app', 'builder', 'used']);
});

test('a workspace with no single root starts from every member', () => {
  const members = { ...METADATA, workspace_members: [id('app', '0.3.0', null)], resolve: { ...METADATA.resolve, root: null } };
  assert.deepEqual(shippedPackages(members).map((entry) => entry.name).sort(), ['app', 'builder', 'used']);
});

test('the lock file gives each registry package its SHA-256', () => {
  const sums = lockChecksums(LOCK);
  assert.equal(sums.get('used@1.2.0'), 'a'.repeat(64));
  assert.equal(sums.get('builder@0.4.1'), 'b'.repeat(64));
  assert.equal(sums.has('app@0.3.0'), false);
});

test('the bill of materials is CycloneDX 1.5, sorted, with package addresses, licences and hashes', () => {
  const bom = rustSbom([{ metadata: METADATA, lockText: LOCK }], { name: 'REZANOVA CAS', version: '0.3.0' });
  assert.equal(bom.bomFormat, 'CycloneDX');
  assert.equal(bom.specVersion, '1.5');
  assert.deepEqual(bom.metadata.component, { type: 'application', name: 'REZANOVA CAS', version: '0.3.0' });
  assert.deepEqual(bom.components, [
    {
      type: 'library', name: 'app', version: '0.3.0', 'bom-ref': 'pkg:cargo/app@0.3.0', purl: 'pkg:cargo/app@0.3.0',
      licenses: [{ expression: 'Apache-2.0' }], properties: [{ name: 'rezanova:source', value: 'this repository' }],
    },
    {
      type: 'library', name: 'builder', version: '0.4.1', 'bom-ref': 'pkg:cargo/builder@0.4.1', purl: 'pkg:cargo/builder@0.4.1',
      licenses: [{ expression: 'MIT' }], hashes: [{ alg: 'SHA-256', content: 'b'.repeat(64) }],
    },
    {
      type: 'library', name: 'used', version: '1.2.0', 'bom-ref': 'pkg:cargo/used@1.2.0', purl: 'pkg:cargo/used@1.2.0',
      licenses: [{ expression: 'MIT OR Apache-2.0' }], hashes: [{ alg: 'SHA-256', content: 'a'.repeat(64) }],
    },
  ]);
  // The same inputs give the same file: no time stamp, no random serial number.
  assert.equal(JSON.stringify(bom), JSON.stringify(rustSbom([{ metadata: METADATA, lockText: LOCK }], { name: 'REZANOVA CAS', version: '0.3.0' })));
});

test('two manifests that share a package list it once', () => {
  const bom = rustSbom([{ metadata: METADATA, lockText: LOCK }, { metadata: METADATA, lockText: LOCK }], { name: 'x', version: '1' });
  assert.equal(bom.components.length, 3);
});

test('a registry package with no checksum in the lock file is an error, not a silent gap', () => {
  assert.throws(() => rustSbom([{ metadata: METADATA, lockText: 'version = 4\n' }], { name: 'x', version: '1' }), /no checksum in the lock file for (builder@0\.4\.1|used@1\.2\.0)/u);
});

test('SHA256SUMS lists each file by its name alone, sorted, in the form sha256sum checks', () => {
  const text = checksumText([{ name: 'b.deb', bytes: Buffer.from('two') }, { name: 'a.AppImage', bytes: Buffer.from('one') }]);
  assert.equal(text, [
    '7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed  a.AppImage',
    '3fc4ccfe745870e2c0d99f71f30ff0656c8dedd41cc1d7d3d376b0dbe685e2f3  b.deb',
    '',
  ].join('\n'));
});

test('the written file passes `sha256sum -c` beside the files, and a changed file fails it', () => {
  const dir = mkdtempSync(join(tmpdir(), 'release-checksums-'));
  mkdirSync(join(dir, 'appimage'));
  mkdirSync(join(dir, 'deb'));
  writeFileSync(join(dir, 'appimage', 'app.AppImage'), 'one');
  writeFileSync(join(dir, 'deb', 'app.deb'), 'two');
  const flat = join(dir, 'flat');
  mkdirSync(flat);
  writeChecksums(join(flat, 'SHA256SUMS'), [join(dir, 'appimage', 'app.AppImage'), join(dir, 'deb', 'app.deb')]);
  assert.equal(readFileSync(join(flat, 'SHA256SUMS'), 'utf8').split('\n').length, 3);
  writeFileSync(join(flat, 'app.AppImage'), 'one');
  writeFileSync(join(flat, 'app.deb'), 'two');
  assert.equal(spawnSync('sha256sum', ['-c', 'SHA256SUMS'], { cwd: flat }).status, 0);
  writeFileSync(join(flat, 'app.deb'), 'tampered');
  assert.notEqual(spawnSync('sha256sum', ['-c', 'SHA256SUMS'], { cwd: flat }).status, 0);
});

test('a name with a space is listed as GitHub publishes it, so a download passes the check', () => {
  const dir = mkdtempSync(join(tmpdir(), 'release-checksums-'));
  writeFileSync(join(dir, 'REZANOVA CAS_0.4.0_amd64.AppImage'), 'one');
  const downloads = join(dir, 'downloads');
  mkdirSync(downloads);
  writeChecksums(join(downloads, 'SHA256SUMS'), [join(dir, 'REZANOVA CAS_0.4.0_amd64.AppImage')]);
  // The name in the address of the published file (tools/desktop-version-file.mjs).
  const published = downloadUrl('0.4.0').split('/').at(-1);
  writeFileSync(join(downloads, published), 'one');
  assert.equal(spawnSync('sha256sum', ['-c', 'SHA256SUMS'], { cwd: downloads, encoding: 'utf8' }).stdout, `${published}: OK\n`);
});

test('no files, or two files with the same name, is an error', () => {
  assert.throws(() => checksumText([]), /no release files/u);
  assert.throws(() => checksumText([{ name: 'a.deb', bytes: Buffer.from('1') }, { name: 'a.deb', bytes: Buffer.from('2') }]), /two release files are named a\.deb/u);
});

test('the release files are found wherever the bundler put them, and nothing else is', () => {
  const dir = mkdtempSync(join(tmpdir(), 'release-bundles-'));
  for (const [folder, name] of [['appimage', 'app.AppImage'], ['deb', 'app.deb'], ['rpm', 'app.rpm'], ['deb', 'control.tar.gz'], ['appimage/app.AppDir', 'app.desktop'],
    // Tauri's packager keeps the tools it downloads here, two of them AppImages.
    ['appimage/tools', 'linuxdeploy-x86_64.AppImage'], ['appimage/tools', 'linuxdeploy-plugin-appimage.AppImage']]) {
    mkdirSync(join(dir, folder), { recursive: true });
    writeFileSync(join(dir, folder, name), name);
  }
  assert.deepEqual(bundleFiles(dir).map((file) => file.slice(dir.length + 1)), ['appimage/app.AppImage', 'deb/app.deb', 'rpm/app.rpm']);
  assert.throws(() => bundleFiles(join(dir, 'rpm', 'nothing-here')), /ENOENT/u);
});

test('the release workflow takes the packages alone, not the tools the packager keeps beside them', () => {
  const workflow = readFileSync(new URL('../.github/workflows/release-linux.yml', import.meta.url), 'utf8');
  const taken = [...workflow.matchAll(/^ +(src-tauri\/target\/release\/bundle\/.*)$/gmu)].map(([, pattern]) => pattern);
  const packages = ['appimage/*.AppImage', 'deb/*.deb', 'rpm/*.rpm'].map((pattern) => `src-tauri/target/release/bundle/${pattern}`);
  assert.deepEqual(taken, [...packages, ...packages], 'the artifact and the draft release');
});
