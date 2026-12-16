// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { HOOKS_PATH, installHooks, planHooks } from './install-git-hooks.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

// A stand-in for git: answers rev-parse and config --get, records config writes.
function fakeGit({ insideWorkTree = true, current = '', failSet = false } = {}) {
  const writes = [];
  const git = (args) => {
    if (args[0] === 'rev-parse') {
      if (insideWorkTree === null) throw new Error('not a git repository');
      return insideWorkTree ? 'true' : 'false';
    }
    if (args[0] === 'config' && args[1] === '--get') {
      if (!current) throw new Error('exit 1');
      return current;
    }
    if (args[0] === 'config') {
      if (failSet) throw new Error('could not lock config file');
      writes.push(args.slice(1));
      return '';
    }
    throw new Error(`unexpected git ${args.join(' ')}`);
  };
  return { git, writes };
}

test('the plan: skip in CI or outside a work tree, keep, set, or warn on another path', () => {
  assert.equal(planHooks({ ci: true, insideWorkTree: true, current: '' }).action, 'skip');
  assert.equal(planHooks({ ci: false, insideWorkTree: false, current: '' }).action, 'skip');
  assert.equal(planHooks({ ci: false, insideWorkTree: true, current: HOOKS_PATH }).action, 'keep');
  assert.equal(planHooks({ ci: false, insideWorkTree: true, current: '' }).action, 'set');
  const warn = planHooks({ ci: false, insideWorkTree: true, current: '.husky' });
  assert.equal(warn.action, 'warn');
  assert.match(warn.message, /\.husky.*memory hooks.*off/);
});

test('installing sets core.hooksPath once, and never throws', () => {
  const quiet = () => {};
  const fresh = fakeGit();
  assert.equal(installHooks({ env: {}, git: fresh.git, log: quiet }).action, 'set');
  assert.deepEqual(fresh.writes, [['core.hooksPath', HOOKS_PATH]]);

  const already = fakeGit({ current: HOOKS_PATH });
  assert.equal(installHooks({ env: {}, git: already.git, log: quiet }).action, 'keep');
  assert.deepEqual(already.writes, []);

  const other = fakeGit({ current: '.husky' });
  assert.equal(installHooks({ env: {}, git: other.git, log: quiet }).action, 'warn');
  assert.deepEqual(other.writes, []);

  const ci = fakeGit();
  assert.equal(installHooks({ env: { CI: 'true' }, git: ci.git, log: quiet }).action, 'skip');
  assert.deepEqual(ci.writes, []);

  assert.equal(installHooks({ env: {}, git: fakeGit({ insideWorkTree: null }).git, log: quiet }).action, 'skip');

  const lines = [];
  assert.equal(installHooks({ env: {}, git: fakeGit({ failSet: true }).git, log: (l) => lines.push(l) }).action, 'failed');
  assert.match(lines[0], /could not set core\.hooksPath/);
});

test('both hooks exist, are executable and run the memory check', () => {
  for (const name of ['pre-commit', 'pre-push']) {
    const file = path.join(root, HOOKS_PATH, name);
    const text = fs.readFileSync(file, 'utf8');
    assert.ok(text.startsWith('#!/bin/sh\n'), name);
    assert.ok(fs.statSync(file).mode & 0o111, `${name} is executable`);
    assert.match(text, /node tools\/validate-memory-protocol\.mjs && node tools\/validate-journal-coverage\.mjs/);
  }
  assert.match(fs.readFileSync(path.join(root, HOOKS_PATH, 'pre-commit'), 'utf8'), /--pending-commit/);
});
