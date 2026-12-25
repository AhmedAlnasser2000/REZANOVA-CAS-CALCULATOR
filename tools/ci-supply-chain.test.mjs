// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

import {
  ATTEST_ACTION_REF,
  CARGO_FUZZ_INSTALL_COMMAND,
  CI_CONCURRENCY,
  FUZZ_REPLAY_COMMAND,
  FUZZ_WEEKLY_COMMAND,
  PROOFS_COMMAND,
  PROOFS_FAULTS_COMMAND,
  PROOFS_FAULTS_PARTS,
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
    fuzzManifest: read('fuzz/Cargo.toml'),
    fuzzToolchain: read('fuzz/rust-toolchain.toml'),
    coreManifest: read('crates/Cargo.toml'),
    dependabotConfig: read('.github/dependabot.yml'),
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

test('a release is attested: the pinned action signs what SHA256SUMS lists, after it is written and before the release is made', () => {
  assert.match(ATTEST_ACTION_REF, /^actions\/attest-build-provenance@[0-9a-f]{40} # v\d+\.\d+\.\d+$/u);
  assert.throws(() => check(without('releaseWorkflow', `      - uses: ${ATTEST_ACTION_REF}\n`)), /must attest the release files with actions\/attest-build-provenance/u);
  assert.throws(() => check((input) => ({ ...input, releaseWorkflow: input.releaseWorkflow.replace(ATTEST_ACTION_REF, 'actions/attest-build-provenance@v4') })), /must attest the release files/u, 'a tag is not a pin');
  assert.throws(() => check((input) => ({ ...input, releaseWorkflow: input.releaseWorkflow.replace('          subject-checksums: release-evidence/SHA256SUMS\n', '          subject-path: src-tauri/target/release/bundle/**\n') })), /subject-checksums: release-evidence\/SHA256SUMS/u);
  const late = (input) => {
    const step = `      - uses: ${ATTEST_ACTION_REF}\n        with:\n          subject-checksums: release-evidence/SHA256SUMS\n`;
    return { ...input, releaseWorkflow: `${input.releaseWorkflow.replace(step, '')}${step}` };
  };
  assert.throws(() => check(late), /before the release is created/u);
  const early = (input) => {
    const step = `      - uses: ${ATTEST_ACTION_REF}\n        with:\n          subject-checksums: release-evidence/SHA256SUMS\n`;
    return { ...input, releaseWorkflow: input.releaseWorkflow.replace(step, '').replace(`      - run: ${PACKAGE_COMMAND}\n`, `${step}      - run: ${PACKAGE_COMMAND}\n`) };
  };
  assert.throws(() => check(early), /after SHA256SUMS is written/u);
});

test('the release job holds the two permissions an attestation needs, each with its reason, and no others', () => {
  assert.throws(() => check(without('releaseWorkflow', '      id-token: write # signs the build attestation as this workflow run\n')), /id-token: write/u);
  assert.throws(() => check(without('releaseWorkflow', '      attestations: write # stores the build attestation\n')), /attestations: write/u);
  assert.throws(() => check((input) => ({ ...input, releaseWorkflow: input.releaseWorkflow.replace('      attestations: write # stores the build attestation\n', '      attestations: write # stores the build attestation\n      packages: write # none\n') })), /exactly/u);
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

test('a pull request replays the saved fuzz inputs, in a job of its own, with a pinned cargo-fuzz', () => {
  assert.throws(() => check(without('ciWorkflow', '  fuzz-replay:\n')), /CI workflow must have a fuzz-replay job/u);
  assert.throws(() => check(without('ciWorkflow', `      - run: ${FUZZ_REPLAY_COMMAND}\n`)), /CI fuzz-replay job must run node tools\/fuzz-replay\.mjs --sample 8/u);
  assert.throws(() => check((input) => ({ ...input, ciWorkflow: input.ciWorkflow.replace(`      - run: ${CARGO_FUZZ_INSTALL_COMMAND}\n      - run: ${FUZZ_REPLAY_COMMAND}`, `      - run: cargo install cargo-fuzz\n      - run: ${FUZZ_REPLAY_COMMAND}`) })), /CI fuzz-replay job must install cargo-fuzz with cargo install cargo-fuzz --version \d+\.\d+\.\d+ --locked/u);
});

test('a pull request checks the proofs, in a job of its own, and the check proves that it can fail', () => {
  assert.throws(() => check(without('ciWorkflow', '  proofs:\n')), /CI workflow must have a proofs job/u);
  assert.throws(() => check(without('ciWorkflow', `      - run: ${PROOFS_COMMAND}\n`)), /CI proofs job must run node tools\/proofs-check\.mjs$/u);
  assert.throws(() => check(without('ciWorkflow', '  proofs-faults:\n')), /CI workflow must have a proofs-faults job/u);
  assert.throws(() => check(without('ciWorkflow', `      - run: ${PROOFS_FAULTS_COMMAND}\n`)), /CI proofs-faults job must run node tools\/proofs-check\.mjs --faults/u);
  assert.throws(() => check(without('ciWorkflow', `        ${PROOFS_FAULTS_PARTS}\n`)), /CI proofs-faults job must run every part/u);
});

test('a newer commit stops the checks of the older one, in a pull request and on main', () => {
  const change = (from, to) => (input) => ({ ...input, ciWorkflow: input.ciWorkflow.replace(from, to) });
  const rule = /CI workflow must stop the checks of an older commit, in each pull request and on main/u;
  assert.throws(() => check(without('ciWorkflow', `${CI_CONCURRENCY}\n`)), rule);
  // A group for each run: nothing would ever stop on main.
  assert.throws(() => check(change('github.event.pull_request.number || github.ref', 'github.event.pull_request.number || github.run_id')), rule);
  // One group for everything: a pull request would stop main's run, and other pull requests.
  assert.throws(() => check(change('ci-${{ github.event.pull_request.number || github.ref }}', 'ci')), rule);
  assert.throws(() => check(change('cancel-in-progress: true', 'cancel-in-progress: false')), rule);
  assert.throws(() => check(change('  proofs:\n', '  proofs:\n    concurrency: one-at-a-time\n')), rule);
});

test('the weekly job fuzzes each target for half an hour and keeps what it finds', () => {
  assert.throws(() => check(without('weeklyWorkflow', '  fuzz-weekly:\n')), /Weekly anti-regression workflow must have a fuzz-weekly job/u);
  assert.throws(() => check(without('weeklyWorkflow', `      - run: ${FUZZ_WEEKLY_COMMAND}\n`)), /fuzz-weekly job must run node tools\/fuzz-replay\.mjs --fuzz 1800 --sample 8/u);
  assert.throws(() => check(without('weeklyWorkflow', '            fuzz/artifacts\n')), /fuzz-weekly job must upload fuzz\/corpus and fuzz\/artifacts/u);
});

test('the fuzz crate stays outside the core, with one outside library pinned exactly and one dated nightly', () => {
  assert.throws(() => check((input) => ({ ...input, coreManifest: input.coreManifest.replace('members = ["rezanova-input"]', 'members = ["rezanova-input", "../fuzz"]') })), /the core's workspace must not include the fuzz crate/u);
  assert.throws(() => check(without('fuzzManifest', '[workspace]\n')), /fuzz\/Cargo\.toml must be its own workspace/u);
  assert.throws(() => check((input) => ({ ...input, fuzzManifest: input.fuzzManifest.replace('libfuzzer-sys = "=0.4.13"', 'libfuzzer-sys = "0.4"') })), /must pin libfuzzer-sys to one exact version/u);
  assert.throws(() => check((input) => ({ ...input, fuzzManifest: input.fuzzManifest.replace('[workspace]', 'serde = "1"\n[workspace]') })), /the only outside library of fuzz\/Cargo\.toml may be libfuzzer-sys/u);
  assert.throws(() => check((input) => ({ ...input, fuzzToolchain: '[toolchain]\nchannel = "nightly"\n' })), /one dated nightly/u);
});

test('Dependabot watches the fuzz crate too', () => {
  assert.throws(() => check(without('dependabotConfig', '      - /fuzz\n')), /Dependabot must watch \/fuzz for cargo updates/u);
});
