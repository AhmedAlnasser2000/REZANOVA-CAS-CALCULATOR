// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { checkRustCorePolicy, dependencyLines } from './rust-core-policy-core.mjs';

function fixture(files) {
  const rootDir = mkdtempSync(path.join(tmpdir(), 'rust-core-policy-'));
  for (const [file, text] of Object.entries(files)) {
    const full = path.join(rootDir, file);
    mkdirSync(path.dirname(full), { recursive: true });
    writeFileSync(full, text);
  }
  return rootDir;
}

const GOOD = {
  'crates/rust-toolchain.toml': '[toolchain]\nchannel = "1.100.1"\n',
  'crates/Cargo.lock': '# generated\nversion = 4\n\n[[package]]\nname = "rezanova-bigint"\nversion = "0.1.0"\n\n[[package]]\nname = "rezanova-bigint-check"\nversion = "0.1.0"\ndependencies = [\n "rezanova-bigint",\n]\n',
  'crates/rezanova-bigint/Cargo.toml': '[package]\nname = "rezanova-bigint"\n\n[features]\nlimb32 = []\n\n[dependencies]\n',
  'crates/rezanova-bigint/src/lib.rs': '#![no_std]\n#![forbid(unsafe_code)]\n',
  'crates/rezanova-bigint-check/Cargo.toml': '[package]\nname = "rezanova-bigint-check"\n\n[dependencies]\nrezanova-bigint = { path = "../rezanova-bigint" }\n',
  'crates/rezanova-bigint-check/src/lib.rs': '//! raw exports\n',
};

test('accepts our own crates with a pinned toolchain', () => {
  const result = checkRustCorePolicy({ rootDir: fixture(GOOD) });
  assert.deepEqual(result.errors, []);
  assert.deepEqual(result.crates, ['rezanova-bigint', 'rezanova-bigint-check']);
});

test('rejects an outside dependency, in the manifest and in the lockfile', () => {
  const rootDir = fixture({
    ...GOOD,
    'crates/rezanova-bigint/Cargo.toml': '[package]\nname = "rezanova-bigint"\n\n[dev-dependencies]\nproptest = "1"\n',
    'crates/Cargo.lock': `${GOOD['crates/Cargo.lock']}\n[[package]]\nname = "proptest"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n`,
  });
  const { ok, errors } = checkRustCorePolicy({ rootDir });
  assert.equal(ok, false);
  assert.ok(errors.some((e) => e.includes('only path dependencies') && e.includes('proptest')));
  assert.ok(errors.some((e) => e.includes('outside package: proptest')));
  assert.ok(errors.some((e) => e.includes('registry or git source')));
});

test('accepts an optional path dependency on our own crate, and nothing looser', () => {
  const rootDir = fixture({
    ...GOOD,
    'crates/rezanova-bigint-check/Cargo.toml': '[package]\nname = "rezanova-bigint-check"\n\n[dependencies]\nrezanova-bigint = { path = "../rezanova-bigint", optional = true }\n',
  });
  assert.equal(checkRustCorePolicy({ rootDir }).ok, true);
  const loose = fixture({
    ...GOOD,
    'crates/rezanova-bigint-check/Cargo.toml': '[package]\nname = "rezanova-bigint-check"\n\n[dependencies]\nrezanova-bigint = { path = "../rezanova-bigint", version = "1" }\n',
  });
  assert.ok(checkRustCorePolicy({ rootDir: loose }).errors.some((e) => e.includes('only path dependencies')));
});

test('rejects an unpinned toolchain and a library without forbid(unsafe_code)', () => {
  const rootDir = fixture({
    ...GOOD,
    'crates/rust-toolchain.toml': '[toolchain]\nchannel = "stable"\n',
    'crates/rezanova-bigint/src/lib.rs': '#![no_std]\n',
  });
  const { errors } = checkRustCorePolicy({ rootDir });
  assert.ok(errors.some((e) => e.includes('exact version')));
  assert.ok(errors.some((e) => e.includes('forbid(unsafe_code)')));
});

test('reports the float rule of Graphing\'s kernel, and lets its boundary crate use unsafe', () => {
  const graph = {
    ...GOOD,
    'crates/rezanova-graph-wasm/Cargo.toml': '[package]\nname = "rezanova-graph-wasm"\n\n[dependencies]\n',
    'crates/rezanova-graph-wasm/src/lib.rs': '//! raw exports\n',
  };
  const { errors } = checkRustCorePolicy({ rootDir: fixture(graph) });
  assert.ok(errors.some((e) => e.includes('crates/rezanova-graph-wasm/clippy.toml is missing')));
  assert.ok(!errors.some((e) => e.includes('forbid(unsafe_code)')));
});

test('reads dependency tables, including target-specific ones', () => {
  const lines = dependencyLines('[package]\nname = "x"\n[dependencies]\na = { path = "../a" }\n# note\n\n[target.wasm32-unknown-unknown.dependencies]\nb = "1"\n[features]\nf = []\n');
  assert.deepEqual(lines, ['a = { path = "../a" }', 'b = "1"']);
});

test('the repository satisfies the policy', () => {
  const result = checkRustCorePolicy();
  assert.deepEqual(result.errors, []);
});

test('keeps the proof folder out of our source code: nothing in src/, crates/ or src-tauri/ refers to it', () => {
  // The owner's rule for proof tools (2026-12-24): internal testing and records only, never in our source code.
  const mentions = {
    'crates/rezanova-bigint/src/nat.rs': 'include!("../../../proofs/numerics/Generated.rs");\n',
    'crates/rezanova-bigint/build.rs': '// reads proofs/numerics\n',
    'src/lib/table.ts': "import data from '../../proofs/numerics/table.json';\n",
    'src-tauri/Cargo.toml': '[dependencies]\nhelper = { path = "../proofs/numerics/helper" }\n',
  };
  for (const [file, text] of Object.entries(mentions)) {
    const { errors } = checkRustCorePolicy({ rootDir: fixture({ ...GOOD, [file]: text }) });
    assert.deepEqual(errors, [`${file} refers to proofs/, which stays out of our source code (docs/architecture/numerics/n0-spec.md §2)`]);
  }
  const allowed = {
    ...GOOD,
    'src/lib/words.ts': "export const text = 'two proofs / one theorem, waterproofs/x';\n",
    'src/assets/logo.svg': '<svg><!-- proofs/numerics --></svg>\n',
    'crates/target/debug/build.rs': '// proofs/numerics\n',
    'src-tauri/target/x.rs': '// proofs/numerics\n',
    'proofs/numerics/README.md': 'proofs/numerics\n',
    'tools/check.mjs': "const folder = 'proofs/numerics';\n",
  };
  assert.deepEqual(checkRustCorePolicy({ rootDir: fixture(allowed) }).errors, []);
});
