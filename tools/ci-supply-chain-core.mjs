// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// TRUSTED-TYPES1 (docs/architecture/app-shell/trusted-types1-spec.md §4.5, §4.7): what the workflows must do
// so that a release can be checked by the person who downloads it, and so that a tampered package or an unsafe
// workflow is noticed. Part of `npm run test:ci-gate-alignment` (tools/ci-gate-alignment-core.mjs calls this).

/** Run after the bundles are built, in this order: the two bills of materials, then the checksums of everything. */
export const RELEASE_EVIDENCE_COMMANDS = [
  'npm sbom --sbom-format cyclonedx --omit dev > release-evidence/sbom-npm.cdx.json',
  'node tools/rust-sbom.mjs src-tauri/Cargo.toml crates/Cargo.toml > release-evidence/sbom-rust.cdx.json',
  'node tools/release-checksums.mjs release-evidence/SHA256SUMS --bundles src-tauri/target/release/bundle release-evidence/sbom-npm.cdx.json release-evidence/sbom-rust.cdx.json',
];
export const RELEASE_EVIDENCE_GLOB = 'release-evidence/*';
/** Registry signatures and provenance of every installed package. */
export const SIGNATURE_AUDIT_COMMAND = 'npm audit signatures';
/** zizmor on our workflows, from the hash-pinned file; `--online` adds the checks that ask GitHub. */
export const WORKFLOW_LINT_COMMAND = 'bash tools/run-zizmor.sh';
export const WORKFLOW_LINT_ONLINE_COMMAND = 'bash tools/run-zizmor.sh --online';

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

export function assertSupplyChain({ ciWorkflow, releaseWorkflow, weeklyWorkflow, zizmorRequirements, packageCommand }) {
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
  if (!/^    permissions:\n      contents: write #[^\n]+\n/mu.test(releaseJob)) {
    throw new Error('Linux release workflow: the linux-preview job must hold contents: write itself, with a comment saying why');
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
    ciWorkflow: ['jobs:', '  workflow-lint:', `      - run: ${WORKFLOW_LINT_COMMAND}`, '  ci-linux:', '      - run: true', ''].join('\n'),
    releaseWorkflow: [
      'permissions:',
      '  contents: read',
      'jobs:',
      '  linux-preview:',
      '    permissions:',
      '      contents: write # creates the draft release and uploads its files',
      '    steps:',
      '      - uses: actions/setup-node@x',
      '        with:',
      '          package-manager-cache: false',
      `      - run: ${packageCommand}`,
      '      - run: |',
      '          mkdir -p release-evidence',
      ...RELEASE_EVIDENCE_COMMANDS.map((command) => `          ${command}`),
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
      '',
    ].join('\n'),
    zizmorRequirements: `# pinned\nzizmor==1.33.1 --hash=sha256:${'a'.repeat(64)}\n`,
  };
}
