#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.5): the bill of materials for the Rust
// packages inside a release, in CycloneDX 1.5 JSON, written from cargo's own data (`cargo metadata --locked`)
// and the lock files' checksums. No package is added for this.
//
// It lists what ships: every package a manifest's own crates reach through normal and build dependencies, on the
// Linux target. Packages used only by tests are left out.
//
// Usage: node tools/rust-sbom.mjs <Cargo.toml>... > sbom-rust.cdx.json
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const TARGET = 'x86_64-unknown-linux-gnu';

/** The packages of cargo's metadata that ship: reached from the root (or every workspace member) without a dev edge. */
export function shippedPackages(metadata) {
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const waiting = metadata.resolve.root ? [metadata.resolve.root] : [...metadata.workspace_members];
  const reached = new Set();
  while (waiting.length > 0) {
    const id = waiting.pop();
    if (reached.has(id)) continue;
    reached.add(id);
    for (const dep of nodes.get(id)?.deps ?? []) {
      if (dep.dep_kinds.some((kind) => kind.kind !== 'dev')) waiting.push(dep.pkg);
    }
  }
  return metadata.packages.filter((entry) => reached.has(entry.id));
}

/** `name@version` to the SHA-256 a `Cargo.lock` records for it (registry packages only). */
export function lockChecksums(lockText) {
  const sums = new Map();
  for (const block of lockText.split(/^\[\[package\]\]$/mu).slice(1)) {
    const field = (name) => new RegExp(`^${name} = "([^"]+)"$`, 'mu').exec(block)?.[1];
    if (field('checksum')) sums.set(`${field('name')}@${field('version')}`, field('checksum'));
  }
  return sums;
}

/** One bill of materials for several manifests: `[{ metadata, lockText }]`, and the application it describes. */
export function rustSbom(inputs, application) {
  const components = new Map();
  for (const { metadata, lockText } of inputs) {
    const sums = lockChecksums(lockText);
    for (const entry of shippedPackages(metadata)) {
      const key = `${entry.name}@${entry.version}`;
      const purl = `pkg:cargo/${key}`;
      const component = { type: 'library', name: entry.name, version: entry.version, 'bom-ref': purl, purl };
      if (entry.license) component.licenses = [{ expression: entry.license }];
      if (entry.source === null) {
        component.properties = [{ name: 'rezanova:source', value: 'this repository' }];
      } else {
        const sum = sums.get(key);
        if (!sum) throw new Error(`no checksum in the lock file for ${key}`);
        component.hashes = [{ alg: 'SHA-256', content: sum }];
      }
      components.set(purl, component);
    }
  }
  return {
    bomFormat: 'CycloneDX',
    specVersion: '1.5',
    version: 1,
    metadata: { component: { type: 'application', ...application } },
    components: [...components.keys()].sort().map((purl) => components.get(purl)),
  };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const manifests = process.argv.slice(2);
  if (manifests.length === 0) {
    process.stderr.write('usage: node tools/rust-sbom.mjs <Cargo.toml>...\n');
    process.exitCode = 2;
  } else {
    const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
    const inputs = manifests.map((given) => {
      const manifest = path.resolve(given);
      const result = spawnSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', TARGET, '--manifest-path', manifest], {
        // A workspace's own toolchain file applies when cargo runs inside it.
        cwd: path.dirname(manifest), encoding: 'utf8', maxBuffer: 256 * 1024 * 1024,
      });
      if (result.status !== 0) throw new Error(`cargo metadata failed for ${manifest}: ${result.stderr}`);
      const metadata = JSON.parse(result.stdout);
      return { metadata, lockText: readFileSync(path.join(metadata.workspace_root, 'Cargo.lock'), 'utf8') };
    });
    const { version } = JSON.parse(readFileSync(path.join(root, 'package.json'), 'utf8'));
    process.stdout.write(`${JSON.stringify(rustSbom(inputs, { name: 'REZANOVA CAS', version }), null, 2)}\n`);
  }
}
