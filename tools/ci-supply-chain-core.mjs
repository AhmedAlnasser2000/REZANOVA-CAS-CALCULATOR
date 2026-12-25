// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.5, §4.6, §4.7): what the workflows must
// do so that a release can be checked by the person who downloads it, so that a tampered package or an unsafe
// workflow is noticed, and so that the reader and the engine keep being fuzzed. Part of
// `npm run test:ci-gate-alignment` (tools/ci-gate-alignment-core.mjs calls this).
import { toolchainChannel } from './fuzz-replay.mjs';

/** Run after the bundles are built, in this order: the two bills of materials, then the checksums of everything. */
export const RELEASE_EVIDENCE_COMMANDS = [
  'npm sbom --sbom-format cyclonedx --omit dev > release-evidence/sbom-npm.cdx.json',
  'node tools/rust-sbom.mjs src-tauri/Cargo.toml crates/Cargo.toml > release-evidence/sbom-rust.cdx.json',
  'node tools/release-checksums.mjs release-evidence/SHA256SUMS --bundles src-tauri/target/release/bundle release-evidence/sbom-npm.cdx.json release-evidence/sbom-rust.cdx.json',
];
export const RELEASE_EVIDENCE_GLOB = 'release-evidence/*';
/**
 * Signs a statement that this workflow run, at this commit, built the files SHA256SUMS lists. Pinned by commit like
 * every action; the commit is the v4.2.2 tag's, read from the action's repository (2026-12-19).
 */
export const ATTEST_ACTION_REF = 'actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8 # v4.2.2';
const ATTEST_SUBJECT = 'subject-checksums: release-evidence/SHA256SUMS';
/** What the release job may hold, and nothing else. Each line carries its reason in the workflow. */
const RELEASE_JOB_PERMISSIONS = ['contents', 'id-token', 'attestations'];
/** Registry signatures and provenance of every installed package. */
export const SIGNATURE_AUDIT_COMMAND = 'npm audit signatures';
/** zizmor on our workflows, from the hash-pinned file; `--online` adds the checks that ask GitHub. */
export const WORKFLOW_LINT_COMMAND = 'bash tools/run-zizmor.sh';
export const WORKFLOW_LINT_ONLINE_COMMAND = 'bash tools/run-zizmor.sh --online';

/** Fuzzing (spec §4.6): the saved inputs replayed on pull requests, a random half hour per target weekly. */
export const CARGO_FUZZ_INSTALL_COMMAND = 'cargo install cargo-fuzz --version 0.13.2 --locked';
export const FUZZ_REPLAY_COMMAND = 'node tools/fuzz-replay.mjs --sample 8';
export const FUZZ_WEEKLY_COMMAND = 'node tools/fuzz-replay.mjs --fuzz 1800 --sample 8';

/** The proofs about our numerics (docs/architecture/numerics/n0-spec.md §4), and the check's own planted mistakes in halves. */
export const PROOFS_COMMAND = 'node tools/proofs-check.mjs';
export const PROOFS_FAULTS_COMMAND = 'node tools/proofs-check.mjs --faults "$PART"';
export const PROOFS_FAULTS_PARTS = "part: ['1/2', '2/2']";

/** A newer commit of a pull request stops the checks of the older one. Each run on `main` has a group of its own, so none is
 * stopped there, and none that still waits is dropped. */
export const CI_CONCURRENCY = [
  'concurrency:',
  '  group: ci-${{ github.event.pull_request.number || github.run_id }}',
  '  cancel-in-progress: true',
].join('\n');

const ZIZMOR_PIN = /^zizmor==\d+\.\d+\.\d+( --hash=sha256:[0-9a-f]{64})+$/u;

/** Where a workflow runs the command as a whole line (`run: x`, or a line of a `run: |` block), or -1. */
function commandIndex(workflow, command) {
  const escaped = command.replaceAll(/[.*+?^${}()|[\]\\]/gu, '\\$&');
  return workflow.search(new RegExp(`^\\s*(?:-\\s+)?(?:run:\\s+)?${escaped}[ \\t]*$`, 'mu'));
}

function job(workflow, name) {
  const start = workflow.search(new RegExp(`^  ${name}:[ \\t]*$`, 'mu'));
  if (start < 0) return null;
  const rest = workflow.slice(start + 1);
  const next = rest.search(/^  [A-Za-z0-9_-]+:[ \t]*$/mu);
  return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
}

/** The fuzzing rules: the two jobs, and the fuzz crate's place outside the core. */
function assertFuzzing({ ciWorkflow, weeklyWorkflow, fuzzManifest, fuzzToolchain, coreManifest, dependabotConfig }) {
  const pinnedInstall = /^cargo install cargo-fuzz --version \d+\.\d+\.\d+ --locked$/u;
  if (!pinnedInstall.test(CARGO_FUZZ_INSTALL_COMMAND)) throw new Error('CARGO_FUZZ_INSTALL_COMMAND must pin one exact version');
  for (const [label, workflow, name, command] of [
    ['CI', ciWorkflow, 'fuzz-replay', FUZZ_REPLAY_COMMAND],
    ['Weekly anti-regression', weeklyWorkflow, 'fuzz-weekly', FUZZ_WEEKLY_COMMAND],
  ]) {
    const found = job(workflow, name);
    if (found === null) throw new Error(`${label} workflow must have a ${name} job`);
    if (commandIndex(found, CARGO_FUZZ_INSTALL_COMMAND) < 0) {
      throw new Error(`${label} ${name} job must install cargo-fuzz with cargo install cargo-fuzz --version ${CARGO_FUZZ_INSTALL_COMMAND.split(' ')[4]} --locked`);
    }
    if (commandIndex(found, command) < 0) throw new Error(`${label} ${name} job must run ${command}`);
  }
  const weekly = job(weeklyWorkflow, 'fuzz-weekly');
  for (const kept of ['fuzz/corpus', 'fuzz/artifacts']) {
    if (!weekly.split('\n').some((line) => line.trim() === kept)) throw new Error('Weekly fuzz-weekly job must upload fuzz/corpus and fuzz/artifacts');
  }

  if (/fuzz/u.test(/^members = \[[^\]]*\]/mu.exec(coreManifest)?.[0] ?? '')) {
    throw new Error("the core's workspace must not include the fuzz crate (crates/Cargo.toml)");
  }
  if (!/^\[workspace\][ \t]*$/mu.test(fuzzManifest)) throw new Error('fuzz/Cargo.toml must be its own workspace (an empty [workspace] table)');
  const dependencies = (/^\[dependencies\]\n([\s\S]*?)(?=^\[)/mu.exec(fuzzManifest)?.[1] ?? '').split('\n').filter((line) => /^[A-Za-z0-9_-]+\s*=/u.test(line));
  for (const line of dependencies) {
    const name = line.split('=')[0].trim();
    if (name === 'libfuzzer-sys') {
      if (!/^libfuzzer-sys = "=\d+\.\d+\.\d+"$/u.test(line.trim())) throw new Error('fuzz/Cargo.toml must pin libfuzzer-sys to one exact version ("=x.y.z")');
    } else if (!/\{\s*path = "\.\.\/crates\/[a-z0-9-]+"\s*\}$/u.test(line.trim())) {
      throw new Error(`the only outside library of fuzz/Cargo.toml may be libfuzzer-sys; ${name} is not one of our own crates by path`);
    }
  }
  if (!dependencies.some((line) => line.startsWith('libfuzzer-sys'))) throw new Error('fuzz/Cargo.toml must pin libfuzzer-sys to one exact version ("=x.y.z")');
  toolchainChannel(fuzzToolchain);
  const cargoBlock = /package-ecosystem: cargo\n([\s\S]*?)(?=\n  - package-ecosystem|$)/u.exec(dependabotConfig)?.[1] ?? '';
  if (!cargoBlock.split('\n').some((line) => line.trim() === '- /fuzz')) throw new Error('Dependabot must watch /fuzz for cargo updates');
}

export function assertSupplyChain({
  ciWorkflow, releaseWorkflow, weeklyWorkflow, zizmorRequirements, packageCommand, fuzzManifest, fuzzToolchain, coreManifest, dependabotConfig,
}) {
  assertFuzzing({ ciWorkflow, weeklyWorkflow, fuzzManifest, fuzzToolchain, coreManifest, dependabotConfig });

  // --- the release
  const built = commandIndex(releaseWorkflow, packageCommand);
  let last = built;
  for (const command of RELEASE_EVIDENCE_COMMANDS) {
    const at = commandIndex(releaseWorkflow, command);
    if (built < 0 || at < last) throw new Error(`Linux release workflow must run ${command} after ${packageCommand}`);
    last = at;
  }
  const attached = releaseWorkflow.slice(last).split('\n').filter((line) => line.trim() === RELEASE_EVIDENCE_GLOB).length;
  if (attached < 2) {
    throw new Error(`Linux release workflow must attach ${RELEASE_EVIDENCE_GLOB} to the workflow artifact and to the release`);
  }
  if (!/^permissions:\n  contents: read\n(?! )/mu.test(releaseWorkflow)) {
    throw new Error('Linux release workflow: the workflow-level permissions must be contents: read, and nothing else');
  }
  const releaseJob = job(releaseWorkflow, 'linux-preview') ?? '';
  const held = (/^    permissions:\n((?: {6}[a-z-]+: [^\n]+\n)*)/mu.exec(releaseJob)?.[1] ?? '').split('\n').map((line) => line.trim()).filter(Boolean);
  for (const name of RELEASE_JOB_PERMISSIONS) {
    if (!held.some((line) => line.startsWith(`${name}: write # `) && line.length > `${name}: write # `.length)) {
      throw new Error(`Linux release workflow: the linux-preview job must hold ${name}: write itself, with a comment saying why`);
    }
  }
  if (held.length !== RELEASE_JOB_PERMISSIONS.length) {
    throw new Error(`Linux release workflow: the linux-preview job must hold exactly ${RELEASE_JOB_PERMISSIONS.join(', ')}`);
  }

  // --- the build attestation
  const attest = releaseWorkflow.indexOf(`uses: ${ATTEST_ACTION_REF}`);
  if (attest < 0) {
    throw new Error(`Linux release workflow must attest the release files with ${ATTEST_ACTION_REF}`);
  }
  const nextStep = releaseWorkflow.indexOf('\n      - ', attest);
  const attestStep = releaseWorkflow.slice(attest, nextStep < 0 ? undefined : nextStep);
  if (!attestStep.split('\n').some((line) => line.trim() === ATTEST_SUBJECT)) {
    throw new Error(`Linux release workflow: the attestation must cover what SHA256SUMS lists (${ATTEST_SUBJECT})`);
  }
  if (attest < last) {
    throw new Error('Linux release workflow must attest the release files after SHA256SUMS is written');
  }
  const released = releaseWorkflow.search(/uses:\s*softprops\/action-gh-release@/u);
  if (released >= 0 && attest > released) {
    throw new Error('Linux release workflow must attest the release files before the release is created');
  }
  if (/^\s*cache(?:-dependency-path)?:/mu.test(releaseWorkflow) || /\buses:\s*actions\/cache@/u.test(releaseWorkflow)) {
    throw new Error('Linux release workflow must not restore a cache: a poisoned cache would end up in the shipped files');
  }
  if (!/^\s*package-manager-cache: false[ \t]*$/mu.test(releaseWorkflow)) {
    throw new Error('Linux release workflow: setup-node must set package-manager-cache: false');
  }

  // --- the weekly audit
  const signatureAudits = weeklyWorkflow.split('\n').map((line, index, lines) => ({ line, before: lines[index - 1] ?? '' }))
    .filter(({ line }) => /^\s*(?:-\s+)?run:\s+npm audit signatures[ \t]*$/u.test(line));
  const forWebsite = signatureAudits.filter(({ before }) => before.trim() === 'working-directory: website').length;
  if (signatureAudits.length !== 2 || forWebsite !== 1) {
    throw new Error(`Weekly anti-regression workflow must run ${SIGNATURE_AUDIT_COMMAND} for the app and for the website`);
  }
  if (commandIndex(weeklyWorkflow, WORKFLOW_LINT_ONLINE_COMMAND) < 0) {
    throw new Error(`Weekly anti-regression workflow must run ${WORKFLOW_LINT_ONLINE_COMMAND}`);
  }

  // --- every pull request
  if (ciWorkflow.split(/^\s*concurrency:/mu).length !== 2 || !`\n${ciWorkflow}`.includes(`\n${CI_CONCURRENCY}\n`)) {
    throw new Error('CI workflow must stop the checks of a replaced commit in a pull request, and never a run on main (CI_CONCURRENCY)');
  }
  for (const [name, command] of [['proofs', PROOFS_COMMAND], ['proofs-faults', PROOFS_FAULTS_COMMAND]]) {
    const proofsJob = job(ciWorkflow, name);
    if (proofsJob === null) throw new Error(`CI workflow must have a ${name} job`);
    if (commandIndex(proofsJob, command) < 0) throw new Error(`CI ${name} job must run ${command}`);
  }
  if (!job(ciWorkflow, 'proofs-faults').split('\n').some((line) => line.trim() === PROOFS_FAULTS_PARTS)) {
    throw new Error(`CI proofs-faults job must run every part (${PROOFS_FAULTS_PARTS})`);
  }
  const lintJob = job(ciWorkflow, 'workflow-lint');
  if (lintJob === null) throw new Error('CI workflow must have a workflow-lint job');
  if (commandIndex(lintJob, WORKFLOW_LINT_COMMAND) < 0) throw new Error(`CI workflow-lint job must run ${WORKFLOW_LINT_COMMAND}`);

  // --- the checker itself
  const pins = zizmorRequirements.split('\n').map((line) => line.trim()).filter((line) => line !== '' && !line.startsWith('#'));
  if (pins.length !== 1 || !ZIZMOR_PIN.test(pins[0])) {
    throw new Error('tools/zizmor-requirements.txt must pin zizmor to one exact version with SHA-256 hashes, and nothing else');
  }
}

/** The smallest workflows that pass, for tests here and in the alignment check's own fixture. */
export function supplyChainFixture(packageCommand) {
  return {
    packageCommand,
    ciWorkflow: [
      CI_CONCURRENCY, 'jobs:', '  workflow-lint:', `      - run: ${WORKFLOW_LINT_COMMAND}`, '  ci-linux:', '      - run: true',
      '  fuzz-replay:', `      - run: ${CARGO_FUZZ_INSTALL_COMMAND}`, `      - run: ${FUZZ_REPLAY_COMMAND}`,
      '  proofs:', `      - run: ${PROOFS_COMMAND}`,
      '  proofs-faults:', `        ${PROOFS_FAULTS_PARTS}`, `      - run: ${PROOFS_FAULTS_COMMAND}`, '',
    ].join('\n'),
    releaseWorkflow: [
      'permissions:',
      '  contents: read',
      'jobs:',
      '  linux-preview:',
      '    permissions:',
      '      contents: write # creates the draft release and uploads its files',
      '      id-token: write # signs the build attestation as this workflow run',
      '      attestations: write # stores the build attestation',
      '    steps:',
      '      - uses: actions/setup-node@x',
      '        with:',
      '          package-manager-cache: false',
      `      - run: ${packageCommand}`,
      '      - run: |',
      '          mkdir -p release-evidence',
      ...RELEASE_EVIDENCE_COMMANDS.map((command) => `          ${command}`),
      `      - uses: ${ATTEST_ACTION_REF}`,
      '        with:',
      `          ${ATTEST_SUBJECT}`,
      '      - uses: actions/upload-artifact@x',
      '        with:',
      '          path: |',
      `            ${RELEASE_EVIDENCE_GLOB}`,
      '      - uses: softprops/action-gh-release@x',
      '        with:',
      '          files: |',
      `            ${RELEASE_EVIDENCE_GLOB}`,
      '',
    ].join('\n'),
    weeklyWorkflow: [
      'jobs:',
      '  dependency-audit:',
      `      - run: ${SIGNATURE_AUDIT_COMMAND}`,
      '      - name: website',
      '        working-directory: website',
      `        run: ${SIGNATURE_AUDIT_COMMAND}`,
      `      - run: ${WORKFLOW_LINT_ONLINE_COMMAND}`,
      '  fuzz-weekly:',
      `      - run: ${CARGO_FUZZ_INSTALL_COMMAND}`,
      `      - run: ${FUZZ_WEEKLY_COMMAND}`,
      '      - uses: actions/upload-artifact@x',
      '        with:',
      '          path: |',
      '            fuzz/corpus',
      '            fuzz/artifacts',
      '',
    ].join('\n'),
    zizmorRequirements: `# pinned\nzizmor==1.33.1 --hash=sha256:${'a'.repeat(64)}\n`,
    fuzzManifest: '[package]\nname = "rezanova-fuzz"\n\n[dependencies]\nlibfuzzer-sys = "=0.4.13"\nrezanova-input = { path = "../crates/rezanova-input" }\n\n[workspace]\n',
    fuzzToolchain: '[toolchain]\nchannel = "nightly-2026-12-10"\n',
    coreManifest: '[workspace]\nresolver = "3"\nmembers = ["rezanova-input"]\n',
    dependabotConfig: 'updates:\n  - package-ecosystem: cargo\n    directories:\n      - /crates\n      - /src-tauri\n      - /fuzz\n    schedule:\n      interval: weekly\n',
  };
}
