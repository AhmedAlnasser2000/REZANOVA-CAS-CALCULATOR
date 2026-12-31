#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.5): the SHA256SUMS file of a release.
// Each release file is listed by its name alone, so `sha256sum -c SHA256SUMS` works in the folder a person
// downloaded the files into.
//
// Usage: node tools/release-checksums.mjs <SHA256SUMS to write> [--bundles <folder>] <file>...
//   --bundles <folder>  also lists the .AppImage, .deb and .rpm the bundler made in that folder
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

/** The file's text for `[{ name, bytes }]`: one `<sha256>  <name>` line each, sorted by name. */
export function checksumText(files) {
  if (files.length === 0) throw new Error('no release files to list');
  const lines = new Map();
  for (const { name, bytes } of files) {
    if (lines.has(name)) throw new Error(`two release files are named ${name}`);
    lines.set(name, `${createHash('sha256').update(bytes).digest('hex')}  ${name}`);
  }
  return `${[...lines.keys()].sort().map((name) => lines.get(name)).join('\n')}\n`;
}

/**
 * The installers in the bundler's output folder, sorted; a missing folder is an error. Each stands in the folder of its
 * kind and never deeper: `appimage/tools` holds AppImages too, the tools the bundler downloads for its own work.
 */
export function bundleFiles(folder) {
  return [['appimage', '.AppImage'], ['deb', '.deb'], ['rpm', '.rpm']]
    .flatMap(([kind, ending]) => readdirSync(path.join(folder, kind), { withFileTypes: true })
      .filter((entry) => entry.isFile() && entry.name.endsWith(ending))
      .map((entry) => path.join(folder, kind, entry.name)))
    .sort();
}

/**
 * The name a person's download has: GitHub writes the spaces of a file's name as dots, and the bundler names the
 * AppImage and the deb after the app, "REZANOVA CAS".
 */
export const downloadName = (file) => path.basename(file).replaceAll(' ', '.');

/** Reads the files and writes their checksums to `target`. */
export function writeChecksums(target, filePaths) {
  writeFileSync(target, checksumText(filePaths.map((file) => ({ name: downloadName(file), bytes: readFileSync(file) }))));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [target, ...rest] = process.argv.slice(2);
  if (!target || target.startsWith('--')) {
    process.stderr.write('usage: node tools/release-checksums.mjs <SHA256SUMS to write> [--bundles <folder>] <file>...\n');
    process.exitCode = 2;
  } else {
    const files = [];
    for (let index = 0; index < rest.length; index += 1) {
      if (rest[index] === '--bundles') files.push(...bundleFiles(rest[index += 1]));
      else files.push(rest[index]);
    }
    writeChecksums(target, files);
    process.stdout.write(readFileSync(target, 'utf8'));
  }
}
