// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

import {
  RELEASE_EVIDENCE_COMMANDS,
  RELEASE_EVIDENCE_GLOB,
  SIGNATURE_AUDIT_COMMAND,
  WORKFLOW_LINT_COMMAND,
  WORKFLOW_LINT_ONLINE_COMMAND,
  assertSupplyChain,
  supplyChainFixture,
} from './ci-supply-chain-core.mjs';

const PACKAGE_COMMAND = 'npm run tauri:build';
const check = (change = (input) => input) => assertSupplyChain(change(supplyChainFixture(PACKAGE_COMMAND)));
const without = (key, text) => (input) => {
  assert.ok(input[key].includes(text), `the fixture has ${text}`);
  return { ...input, [key]: input[key].replace(text, '') };
};

test('the fixture, and the repository itself, pass', () => {
  check();
  const read = (file) => readFileSync(new URL(`../${file}`, import.meta.url), 'utf8');
  assertSupplyChain({
    ciWorkflow: read('.github/workflows/ci.yml'),
    releaseWorkflow: read('.github/workflows/release-linux.yml'),
    weeklyWorkflow: read('.github/workflows/weekly-anti-regression.yml'),
    zizmorRequirements: read('tools/zizmor-requirements.txt'),
    packageCommand: PACKAGE_COMMAND,
  });
});

test('a release writes both bills of materials and SHA256SUMS, after the bundles are built', () => {
  for (const command of RELEASE_EVIDENCE_COMMANDS) {
    assert.throws(() => check(without('releaseWorkflow', `          ${command}\n`)), /Linux release workflow must run .* after npm run tauri:build/u, command);
  }
  const early = (input) => ({
    ...input,
    releaseWorkflow: input.releaseWorkflow
      .replace(`          ${RELEASE_EVIDENCE_COMMANDS[2]}\n`, '')
      .replace(`      - run: ${PACKAGE_COMMAND}\n`, `      - run: ${RELEASE_EVIDENCE_COMMANDS[2]}\n      - run: ${PACKAGE_COMMAND}\n`),
  });
  assert.throws(() => check(early), /after npm run tauri:build/u);
});

test('the evidence files are uploaded with the workflow run and attached to the release', () => {
  assert.throws(() => check((input) => ({ ...input, releaseWorkflow: input.releaseWorkflow.replace(`            ${RELEASE_EVIDENCE_GLOB}\n`, '') })), /must attach release-evidence\/\* to the workflow artifact and to the release/u);
});

test('only the release job may write to the repository, and it says why', () => {
  assert.throws(() => check((input) => ({ ...input, releaseWorkflow: input.releaseWorkflow.replace('permissions:\n  contents: read\n', 'permissions:\n  contents: write\n') })), /workflow-level permissions must be contents: read/u);
  assert.throws(() => check(without('releaseWorkflow', '    permissions:\n      contents: write # creates the draft release and uploads its files\n')), /linux-preview job must hold contents: write itself/u);
});

test('a release build uses no cache: a poisoned cache would end up in the shipped files', () => {
  assert.throws(() => check((input) => ({ ...input, releaseWorkflow: input.releaseWorkflow.replace('          package-manager-cache: false\n', '          cache: npm\n') })), /Linux release workflow must not restore a cache/u);
  assert.throws(() => check(without('releaseWorkflow', '          package-manager-cache: false\n')), /must set package-manager-cache: false/u);
});

test('the weekly audit checks registry signatures for the app and the website, and the workflows online', () => {
  assert.throws(() => check((input) => ({ ...input, weeklyWorkflow: input.weeklyWorkflow.replace(`      - run: ${SIGNATURE_AUDIT_COMMAND}\n`, '') })), /must run npm audit signatures for the app and for the website/u);
  assert.throws(() => check(without('weeklyWorkflow', `        working-directory: website\n        run: ${SIGNATURE_AUDIT_COMMAND}\n`)), /must run npm audit signatures for the app and for the website/u);
  assert.throws(() => check(without('weeklyWorkflow', `      - run: ${WORKFLOW_LINT_ONLINE_COMMAND}\n`)), /Weekly anti-regression workflow must run bash tools\/run-zizmor\.sh --online/u);
});

test('every pull request has the workflows checked, in a job of its own', () => {
  assert.throws(() => check(without('ciWorkflow', `      - run: ${WORKFLOW_LINT_COMMAND}\n`)), /CI workflow-lint job must run bash tools\/run-zizmor\.sh/u);
  assert.throws(() => check(without('ciWorkflow', '  workflow-lint:\n')), /CI workflow must have a workflow-lint job/u);
});

test('the workflow checker is pinned to one version and to the hashes of its files', () => {
  const pinned = supplyChainFixture(PACKAGE_COMMAND).zizmorRequirements;
  for (const bad of [
    'zizmor\n',
    'zizmor>=1.33\n',
    'zizmor==1.33.1\n',
    `zizmor==1.33.1 --hash=sha256:${'g'.repeat(64)}\n`,
    `${pinned}requests==2.0.0 --hash=sha256:${'a'.repeat(64)}\n`,
  ]) {
    assert.throws(() => check((input) => ({ ...input, zizmorRequirements: bad })), /tools\/zizmor-requirements\.txt must pin zizmor to one exact version with SHA-256 hashes, and nothing else/u, bad);
  }
});
