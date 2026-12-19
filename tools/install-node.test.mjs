// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

import {
  archiveUrl,
  installNode,
  platformKey,
  readToolchain,
  verifyArchive,
} from './install-node.mjs';

const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');
const archive = Buffer.from('a pretend Node archive');
const toolchain = (overrides = {}) => ({
  version: '26.15.0',
  sha256: { 'linux-x64': sha256(archive), 'linux-arm64': 'b'.repeat(64) },
  ...overrides,
});

/** Stands in for tar: writes the `bin/node` a real archive would unpack. */
function fakeUnpack(_archivePath, intoDir, folder) {
  mkdirSync(join(intoDir, folder, 'bin'), { recursive: true });
  writeFileSync(join(intoDir, folder, 'bin', 'node'), '#!/bin/sh\n');
}

test('names the archive for this machine, and refuses a machine it has no hash for', () => {
  assert.equal(platformKey('linux', 'x64'), 'linux-x64');
  assert.equal(platformKey('linux', 'arm64'), 'linux-arm64');
  assert.throws(() => platformKey('win32', 'x64'), /no pinned Node archive for win32-x64/u);
  assert.throws(() => platformKey('darwin', 'arm64'), /no pinned Node archive for darwin-arm64/u);
});

test('builds the nodejs.org address from the exact version', () => {
  assert.equal(
    archiveUrl('26.15.0', 'linux-x64'),
    'https://nodejs.org/dist/v26.15.0/node-v26.15.0-linux-x64.tar.xz',
  );
});

test('accepts only an exact version and full lowercase SHA-256 values', () => {
  assert.deepEqual(readToolchain(JSON.stringify(toolchain())), toolchain());
  assert.throws(() => readToolchain(JSON.stringify(toolchain({ version: '26.x' }))), /exact version/u);
  assert.throws(() => readToolchain(JSON.stringify(toolchain({ version: 'v26.15.0' }))), /exact version/u);
  assert.throws(
    () => readToolchain(JSON.stringify(toolchain({ sha256: { 'linux-x64': 'abc' } }))),
    /SHA-256 for linux-x64/u,
  );
  assert.throws(
    () => readToolchain(JSON.stringify(toolchain({ sha256: { 'linux-x64': 'A'.repeat(64) } }))),
    /SHA-256 for linux-x64/u,
  );
  assert.throws(() => readToolchain(JSON.stringify(toolchain({ sha256: {} }))), /at least one/u);
});

test('an archive passes only with the pinned hash', () => {
  assert.doesNotThrow(() => verifyArchive(archive, sha256(archive), 'the archive'));
  assert.throws(
    () => verifyArchive(Buffer.from('a pretend Node archive, tampered'), sha256(archive), 'the archive'),
    /the archive does not match its pinned SHA-256/u,
  );
});

test('downloads, verifies, unpacks, and returns the bin folder', async () => {
  const cacheDir = mkdtempSync(join(tmpdir(), 'install-node-'));
  const asked = [];
  const bin = await installNode({
    toolchain: toolchain(),
    platform: 'linux',
    arch: 'x64',
    cacheDir,
    fetchArchive: async (url) => {
      asked.push(url);
      return archive;
    },
    unpack: fakeUnpack,
  });
  assert.deepEqual(asked, ['https://nodejs.org/dist/v26.15.0/node-v26.15.0-linux-x64.tar.xz']);
  assert.equal(bin, join(cacheDir, 'node-v26.15.0-linux-x64', 'bin'));
  assert.equal(readFileSync(join(bin, 'node'), 'utf8'), '#!/bin/sh\n');
  // The downloaded archive is not kept.
  assert.equal(existsSync(join(cacheDir, 'node-v26.15.0-linux-x64.tar.xz')), false);
});

test('a second run reuses what is installed and downloads nothing', async () => {
  const cacheDir = mkdtempSync(join(tmpdir(), 'install-node-'));
  const options = { toolchain: toolchain(), platform: 'linux', arch: 'x64', cacheDir, unpack: fakeUnpack };
  const first = await installNode({ ...options, fetchArchive: async () => archive });
  const second = await installNode({
    ...options,
    fetchArchive: async () => {
      throw new Error('must not download again');
    },
  });
  assert.equal(second, first);
});

test('a tampered download is refused before anything is unpacked', async () => {
  const cacheDir = mkdtempSync(join(tmpdir(), 'install-node-'));
  let unpacked = false;
  await assert.rejects(
    installNode({
      toolchain: toolchain(),
      platform: 'linux',
      arch: 'x64',
      cacheDir,
      fetchArchive: async () => Buffer.from('not what was pinned'),
      unpack: () => {
        unpacked = true;
      },
    }),
    /does not match its pinned SHA-256/u,
  );
  assert.equal(unpacked, false);
  assert.equal(existsSync(join(cacheDir, 'node-v26.15.0-linux-x64')), false);
});

test('an archive that unpacks without bin/node is not taken as installed', async () => {
  const cacheDir = mkdtempSync(join(tmpdir(), 'install-node-'));
  await assert.rejects(
    installNode({
      toolchain: toolchain(),
      platform: 'linux',
      arch: 'x64',
      cacheDir,
      fetchArchive: async () => archive,
      unpack: (_archivePath, intoDir, folder) => mkdirSync(join(intoDir, folder), { recursive: true }),
    }),
    /unpacked without bin\/node/u,
  );
  assert.equal(existsSync(join(cacheDir, 'node-v26.15.0-linux-x64')), false);
});

test('the pinned file in the repository is well formed and names this machine', () => {
  const pinned = readToolchain(readFileSync(new URL('./node-toolchain.json', import.meta.url), 'utf8'));
  assert.match(pinned.version, /^26\.\d+\.\d+$/u);
  assert.ok(pinned.sha256['linux-x64']);
  assert.ok(pinned.sha256['linux-arm64']);
});
