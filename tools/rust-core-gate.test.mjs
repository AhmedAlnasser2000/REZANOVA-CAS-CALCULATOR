// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { verdict } from './rust-core-gate.mjs';
import { PARTS, SCOPE_TEST_STEP, partOf, steps } from './rust-core-steps.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const gate = path.join(root, 'tools/rust-core-gate.mjs');

test('the final status passes only when every worker succeeded', () => {
  assert.equal(verdict('success').ok, true);
  for (const result of ['failure', 'cancelled', 'skipped', '', '   ', undefined, null, 'neutral', 'Success']) {
    assert.equal(verdict(result).ok, false, String(result));
  }
});

test('the script exits 1 for anything but success, 0 for success', () => {
  const run = (value) => {
    const env = { ...process.env };
    if (value === undefined) delete env.RUST_WORKERS_RESULT;
    else env.RUST_WORKERS_RESULT = value;
    return spawnSync(process.execPath, [gate], { env, encoding: 'utf8' }).status;
  };
  assert.equal(run('success'), 0);
  for (const value of ['failure', 'cancelled', 'skipped', '', undefined]) assert.equal(run(value), 1, String(value));
});

test('every step belongs to exactly one worker, and the four shares together are every step', () => {
  const names = [SCOPE_TEST_STEP, ...steps].map((s) => s[0]);
  assert.equal(new Set(names).size, names.length, 'step names are unique');
  for (const name of names) assert.ok(PARTS.includes(partOf(name)), `${name} has a worker`);
  const shares = PARTS.map((part) => names.filter((n) => partOf(n) === part));
  for (const [i, share] of shares.entries()) assert.ok(share.length > 0, `${PARTS[i]} has steps`);
  assert.deepEqual(shares.flat().sort(), [...names].sort());
});

test('each WebAssembly check runs on the worker that builds its module, and digit sizes stay apart', () => {
  for (const [name, , args, , env] of steps) {
    const text = [name, ...args, env?.CARGO_TARGET_DIR ?? '', env?.RUSTFLAGS ?? ''].join(' ');
    const simd = /simd128|[/\\]target[/\\](simd|harness-simd)[/\\]/u.test(text);
    const wasm = /wasm32-unknown-unknown|\.wasm\b/u.test(text);
    if (wasm) assert.equal(partOf(name), simd ? 'wasm-simd' : 'wasm-plain', name);
    else if (args.includes('rezanova-bigint/limb32') || args.includes('limb32')) assert.ok(['native-32', 'wasm-simd'].includes(partOf(name)), name);
  }
});

test('the workflow runs exactly these workers, never stops one for another, and gates rust-core on all of them', () => {
  const ci = readFileSync(path.join(root, '.github/workflows/ci.yml'), 'utf8');
  const job = (id) => {
    const start = ci.indexOf(`\n  ${id}:\n`);
    assert.ok(start >= 0, `job ${id}`);
    const next = ci.slice(start + 1).search(/\n {2}[a-z0-9-]+:\n/u);
    return next < 0 ? ci.slice(start) : ci.slice(start, start + 1 + next);
  };
  const workers = job('rust-core-part');
  const listed = /part:\s*\[([^\]]*)\]/u.exec(workers)?.[1].split(',').map((s) => s.trim());
  assert.deepEqual(listed, PARTS);
  assert.match(workers, /fail-fast:\s*false/u);
  assert.match(workers, /npm run test:rust-core -- --all --part "\$RUST_PART"/u);
  assert.match(workers, /RUST_PART:\s*\$\{\{\s*matrix\.part\s*\}\}/u);
  const status = job('rust-core');
  assert.match(status, /\n {4}name:\s*rust-core\n/u);
  assert.match(status, /needs:\s*rust-core-part/u);
  assert.match(status, /if:\s*\$\{\{\s*always\(\)\s*\}\}/u);
  assert.match(status, /RUST_WORKERS_RESULT:\s*\$\{\{\s*needs\.rust-core-part\.result\s*\}\}/u);
  assert.match(status, /node tools\/rust-core-gate\.mjs/u);
  for (const text of [workers, status]) assert.doesNotMatch(text, /continue-on-error/u);
});

test('the contract: every pull request and main push, and rezanova-bigint still tested on Rust 1.88', () => {
  const ci = readFileSync(path.join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(ci, /\non:\n {2}pull_request:\n {2}push:\n {4}branches:\n {6}- main\n/u);
  const at = ci.indexOf('\n  rust-core-part:\n');
  const workers = ci.slice(at, ci.indexOf('\n  rust-core:\n'));
  assert.match(workers, /if: matrix\.part == 'native-64'\n {8}run: rustup toolchain install 1\.88\.0 --profile minimal/u);
  assert.match(workers, /if: matrix\.part == 'native-64'\n {8}working-directory: crates\n {8}run: cargo \+1\.88\.0 test -p rezanova-bigint/u);
  assert.ok(PARTS.includes('native-64'));
});
