// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// NODE26 (docs/architecture/app-shell/offline1-spec.md §16): gets the repository's Node for a session whose
// machine ships another one. `package.json` refuses any Node but the pinned line, and the cloud containers
// agents work in carry older ones.
//
// It downloads the exact version named in tools/node-toolchain.json from nodejs.org, checks the archive
// against the SHA-256 pinned there before unpacking anything, and unpacks it outside the repository. A hash
// pinned in the repository is what keeps a tampered download out; a hash fetched from the same server would not.
//
// Usage (it runs on whatever Node the machine has):
//   export PATH="$(node tools/install-node.mjs):$PATH"
// Raising the version: change `version` and both hashes (from that release's SHASUMS256.txt) together.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const PINNED = { linux: ['x64', 'arm64'] };

/** The archive name's machine part, for a machine a hash is pinned for. */
export function platformKey(platform, arch) {
  if (!PINNED[platform]?.includes(arch)) {
    throw new Error(`There is no pinned Node archive for ${platform}-${arch}; install Node yourself for this machine.`);
  }
  return `${platform}-${arch}`;
}

export function archiveUrl(version, key) {
  return `https://nodejs.org/dist/v${version}/node-v${version}-${key}.tar.xz`;
}

/** The pinned file's content, checked: an exact version and whole lowercase hashes. */
export function readToolchain(json) {
  const toolchain = JSON.parse(json);
  if (typeof toolchain.version !== 'string' || !/^\d+\.\d+\.\d+$/u.test(toolchain.version)) {
    throw new Error('tools/node-toolchain.json must name an exact version, like 26.15.0');
  }
  const hashes = Object.entries(toolchain.sha256 ?? {});
  if (hashes.length === 0) throw new Error('tools/node-toolchain.json must pin at least one SHA-256');
  for (const [key, hash] of hashes) {
    if (typeof hash !== 'string' || !/^[0-9a-f]{64}$/u.test(hash)) {
      throw new Error(`tools/node-toolchain.json: the SHA-256 for ${key} must be 64 lowercase hex digits`);
    }
  }
  return toolchain;
}

export function verifyArchive(bytes, expected, label) {
  const actual = createHash('sha256').update(bytes).digest('hex');
  if (actual !== expected) {
    throw new Error(`${label} does not match its pinned SHA-256 (expected ${expected}, got ${actual}); nothing was unpacked.`);
  }
}

async function download(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url} answered ${response.status}`);
  return Buffer.from(await response.arrayBuffer());
}

function untar(archivePath, intoDir) {
  execFileSync('tar', ['-xJf', archivePath, '-C', intoDir], { stdio: ['ignore', 'ignore', 'inherit'] });
}

/** Installs the pinned Node under `cacheDir` unless it is there already, and returns its `bin` folder. */
export async function installNode({ toolchain, platform, arch, cacheDir, fetchArchive = download, unpack = untar }) {
  const key = platformKey(platform, arch);
  const expected = toolchain.sha256[key];
  if (!expected) throw new Error(`tools/node-toolchain.json pins no SHA-256 for ${key}`);
  const folder = `node-v${toolchain.version}-${key}`;
  const bin = join(cacheDir, folder, 'bin');
  if (existsSync(join(bin, 'node'))) return bin;

  const url = archiveUrl(toolchain.version, key);
  const bytes = await fetchArchive(url);
  verifyArchive(bytes, expected, url);

  mkdirSync(cacheDir, { recursive: true });
  // Unpacked beside its final place and moved in whole, so a run that stops halfway leaves nothing that looks installed.
  const staging = mkdtempSync(join(cacheDir, '.staging-'));
  try {
    const archivePath = join(staging, `${folder}.tar.xz`);
    writeFileSync(archivePath, bytes);
    unpack(archivePath, staging, folder);
    if (!existsSync(join(staging, folder, 'bin', 'node'))) {
      throw new Error(`${url} unpacked without bin/node`);
    }
    renameSync(join(staging, folder), join(cacheDir, folder));
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
  return bin;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const toolchain = readToolchain(readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'node-toolchain.json'), 'utf8'));
  const cacheDir = join(process.env.XDG_CACHE_HOME || join(homedir(), '.cache'), 'rezanova-node');
  try {
    process.stdout.write(`${await installNode({ toolchain, platform: process.platform, arch: process.arch, cacheDir })}\n`);
  } catch (error) {
    process.stderr.write(`install-node: ${error.message}\n`);
    process.exitCode = 1;
  }
}
