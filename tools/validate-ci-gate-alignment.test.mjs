// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import {
  CANARY_COMMAND,
  EQUATION_ENGINE_COMMAND,
  CHECKOUT_ACTION_REF,
  FOCUSED_BROWSER_SMOKE_COMMAND,
  EQUATION_BROWSER_SPECS,
  GUIDE_BROWSER_SPECS,
  CODEX_AGENT_WORKFLOW_COMMAND,
  GUARDED_UNIT_CI_COMMAND,
  NODE_VERSION_POLICY,
  PACKAGE_AGE_EXCLUSIONS,
  PACKAGE_COMMAND,
  RELEASE_NAME_POLICY,
  RELEASE_TAG_POLICY,
  SEAM_IMPACT_COMMAND,
  SECURITY_POLICY_COMMAND,
  SETUP_NODE_ACTION_REF,
  STATIC_GATE_COMMANDS,
  UNIT_CI_COMMAND,
  validateCiGateAlignment,
  validateRepoCiGateAlignment,
  WEEKLY_AUDIT_COMMANDS,
} from './ci-gate-alignment-core.mjs';
import {
  CI_CONCURRENCY,
  CARGO_FUZZ_INSTALL_COMMAND,
  FUZZ_REPLAY_COMMAND,
  PROOFS_COMMAND,
  PROOFS_FAULTS_COMMAND,
  PROOFS_FAULTS_PARTS,
  FUZZ_WEEKLY_COMMAND,
  ATTEST_ACTION_REF,
  RELEASE_EVIDENCE_COMMANDS,
  RELEASE_EVIDENCE_GLOB,
  SIGNATURE_AUDIT_COMMAND,
  WORKFLOW_LINT_COMMAND,
  WORKFLOW_LINT_ONLINE_COMMAND,
  supplyChainFixture,
} from './ci-supply-chain-core.mjs';

function fixture(overrides = {}) {
  const staticSteps = STATIC_GATE_COMMANDS.map((command) => `      - run: ${command}`).join('\n');
  const packageManifest = {
    name: 'calcwiz-desktop',
    version: '0.3.0',
    engines: { node: NODE_VERSION_POLICY },
    devEngines: {
      runtime: { name: 'node', version: NODE_VERSION_POLICY, onFail: 'error' },
    },
  };
  return {
    ciWorkflow: [
      'on:',
      '  pull_request:',
      '  push:',
      '    branches:',
      '      - main',
      CI_CONCURRENCY,
      'jobs:',
      '  codex-agent-workflow:',
      `      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}`,
      '  ci-linux:',
      staticSteps,
      `      - uses: ${CHECKOUT_ACTION_REF}`,
      '        with:',
      '          fetch-depth: 0',
      '          persist-credentials: false',
      `      - uses: ${SETUP_NODE_ACTION_REF}`,
      '        with:',
      '          node-version-file: package.json',
      `      - run: ${SEAM_IMPACT_COMMAND}`,
      `      - run: ${GUARDED_UNIT_CI_COMMAND}`,
      '  e2e-linux:',
      `      - run: ${CANARY_COMMAND}`,
      `      - run: ${SECURITY_POLICY_COMMAND}`,
      `      - run: ${FOCUSED_BROWSER_SMOKE_COMMAND}`,
      `      - run: ${EQUATION_ENGINE_COMMAND}`,
      '  website:',
      '  workflow-lint:',
      `      - run: ${WORKFLOW_LINT_COMMAND}`,
      '  fuzz-replay:',
      `      - run: ${CARGO_FUZZ_INSTALL_COMMAND}`,
      `      - run: ${FUZZ_REPLAY_COMMAND}`,
      '  proofs:',
      `      - run: ${PROOFS_COMMAND}`,
      '  proofs-faults:',
      `        ${PROOFS_FAULTS_PARTS}`,
      `      - run: ${PROOFS_FAULTS_COMMAND}`,
    ].join('\n'),
    releaseWorkflow: [
      'permissions:',
      '  contents: read',
      'on:',
      '  workflow_dispatch:',
      '    inputs:',
      '      release_tag:',
      `        default: ${RELEASE_TAG_POLICY}`,
      '      release_name:',
      `        default: ${RELEASE_NAME_POLICY}`,
      'jobs:',
      '  linux-preview:',
      '    permissions:',
      '      contents: write # creates the draft release and uploads its files',
      '      id-token: write # signs the build attestation as this workflow run',
      '      attestations: write # stores the build attestation',
      `      - uses: ${CHECKOUT_ACTION_REF}`,
      '        with:',
      '          persist-credentials: false',
      `      - uses: ${SETUP_NODE_ACTION_REF}`,
      '        with:',
      '          node-version-file: package.json',
      '          package-manager-cache: false',
      '      - name: Validate release tag matches app version',
      '        run: |',
      '          PACKAGE_VERSION=$(node -p "require(\'./package.json\').version")',
      '          EXPECTED_TAG="v${PACKAGE_VERSION}"',
      staticSteps,
      `      - run: ${CANARY_COMMAND}`,
      `      - run: ${SECURITY_POLICY_COMMAND}`,
      `      - run: ${GUARDED_UNIT_CI_COMMAND}`,
      `      - run: ${PACKAGE_COMMAND}`,
      '      - run: |',
      ...RELEASE_EVIDENCE_COMMANDS.map((command) => `          ${command}`),
      `      - uses: ${ATTEST_ACTION_REF}`,
      '        with:',
      '          subject-checksums: release-evidence/SHA256SUMS',
      '      - name: Upload',
      '        with:',
      '          path: |',
      `            ${RELEASE_EVIDENCE_GLOB}`,
      '      - name: Create draft GitHub prerelease',
      '        with:',
      '          draft: true',
      '          prerelease: true',
      '          files: |',
      `            ${RELEASE_EVIDENCE_GLOB}`,
    ].join('\n'),
    weeklyWorkflow: [
      'jobs:',
      '  workspace-freshness:',
      `      - uses: ${CHECKOUT_ACTION_REF}`,
      '        with:',
      '          persist-credentials: false',
      `      - uses: ${SETUP_NODE_ACTION_REF}`,
      '        with:',
      '          node-version-file: package.json',
      '  dependency-audit:',
      ...WEEKLY_AUDIT_COMMANDS.map((command) => `      - run: ${command}`),
      `      - run: ${SIGNATURE_AUDIT_COMMAND}`,
      '      - name: website',
      '        working-directory: website',
      `        run: ${SIGNATURE_AUDIT_COMMAND}`,
      `      - run: ${WORKFLOW_LINT_ONLINE_COMMAND}`,
      '  fuzz-weekly:',
      `      - run: ${CARGO_FUZZ_INSTALL_COMMAND}`,
      `      - run: ${FUZZ_WEEKLY_COMMAND}`,
      '      - name: Upload',
      '        with:',
      '          path: |',
      '            fuzz/corpus',
      '            fuzz/artifacts',
    ].join('\n'),
    zizmorRequirements: supplyChainFixture(PACKAGE_COMMAND).zizmorRequirements,
    fuzzManifest: supplyChainFixture(PACKAGE_COMMAND).fuzzManifest,
    fuzzToolchain: supplyChainFixture(PACKAGE_COMMAND).fuzzToolchain,
    coreManifest: supplyChainFixture(PACKAGE_COMMAND).coreManifest,
    dependabotConfig: [
      'version: 2',
      'updates:',
      '  - package-ecosystem: github-actions',
      '    directory: /',
      '    schedule:',
      '      interval: weekly',
      '    cooldown:',
      '      default-days: 7',
      '  - package-ecosystem: npm',
      '    directories:',
      '      - /',
      '      - /website',
      '    schedule:',
      '      interval: weekly',
      '    cooldown:',
      '      default-days: 7',
      '  - package-ecosystem: cargo',
      '    directories:',
      '      - /crates',
      '      - /src-tauri',
      '      - /fuzz',
      '    schedule:',
      '      interval: weekly',
      '    cooldown:',
      '      default-days: 7',
    ].join('\n'),
    npmrc: [
      'min-release-age=7',
      ...PACKAGE_AGE_EXCLUSIONS.map((name) => `min-release-age-exclude[]=${name}`),
    ].join('\n'),
    websiteNpmrc: 'min-release-age=7\n',
    packageJson: JSON.stringify(packageManifest),
    packageLock: JSON.stringify({
      name: packageManifest.name,
      version: packageManifest.version,
      packages: { '': packageManifest },
    }),
    playwrightConfig: 'export default { retries: 0, workers: 1 };\n',
    nodeToolchain: JSON.stringify({
      version: '26.15.0',
      sha256: { 'linux-x64': 'a'.repeat(64), 'linux-arm64': 'b'.repeat(64) },
    }),
    nodeVersionFile: '26.15.0\n',
    ...overrides,
  };
}

describe('CI gate alignment validation', () => {
  it('accepts the committed workflows', () => {
    assert.doesNotThrow(() => validateRepoCiGateAlignment());
  });

  it('rejects a missing required static gate', () => {
    const input = fixture();
    const command = 'npm run test:ci-gate-alignment';
    input.ciWorkflow = input.ciWorkflow.replace(
      `      - run: ${command}\n`,
      '',
    );

    assert.throws(
      () => validateCiGateAlignment(input),
      new RegExp(`CI ci-linux job must include run: ${command}`),
    );
  });

  it('rejects a missing or late dedicated Codex agent workflow job', () => {
    const missing = fixture();
    missing.ciWorkflow = missing.ciWorkflow.replace(
      `  codex-agent-workflow:\n      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}\n`,
      '',
    );
    assert.throws(
      () => validateCiGateAlignment(missing),
      /independent codex-agent-workflow job/u,
    );

    const late = fixture();
    late.ciWorkflow = late.ciWorkflow
      .replace(`  codex-agent-workflow:\n      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}\n`, '')
      .concat(`\n  codex-agent-workflow:\n      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}`);
    assert.throws(() => validateCiGateAlignment(late), /before ci-linux/u);

    const missingCommand = fixture();
    missingCommand.ciWorkflow = missingCommand.ciWorkflow.replace(
      `      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}\n  ci-linux:`,
      '  ci-linux:',
    );
    assert.throws(
      () => validateCiGateAlignment(missingCommand),
      /independent codex-agent-workflow job/u,
    );
  });

  it('rejects CI without pull-request and main triggers', () => {
    const input = fixture({ ciWorkflow: fixture().ciWorkflow.replace('  pull_request:\n', '') });

    assert.throws(
      () => validateCiGateAlignment(input),
      /CI workflow must include\s+pull_request:/u,
    );
  });

  it('rejects a canary job blocked behind the static CI job', () => {
    const input = fixture();
    input.ciWorkflow = input.ciWorkflow.replace(
      '  e2e-linux:\n',
      '  e2e-linux:\n    needs: ci-linux\n',
    );

    assert.throws(
      () => validateCiGateAlignment(input),
      /CI e2e-linux job must run independently from ci-linux/u,
    );
  });

  it('rejects CI without the equation engine check in the e2e job', () => {
    const input = fixture();
    input.ciWorkflow = input.ciWorkflow.replace(`      - run: ${EQUATION_ENGINE_COMMAND}\n`, '');

    assert.throws(
      () => validateCiGateAlignment(input),
      /CI e2e-linux job must include npm run test:equation-engine/u,
    );
  });

  it('rejects CI whose browser smoke leaves out a Guide spec (GUIDE7)', () => {
    const input = fixture();
    input.ciWorkflow = input.ciWorkflow.replace(' e2e/guide7-census.spec.ts', '');

    assert.throws(
      () => validateCiGateAlignment(input),
      /CI e2e-linux job must run e2e\/guide7-census\.spec\.ts in its focused browser smoke/u,
    );
  });

  it('lists every Guide browser spec on disk, so a new one joins CI (GUIDE7)', () => {
    const onDisk = readdirSync('e2e').filter((file) => /^guide.*\.spec\.ts$/u.test(file)).map((file) => `e2e/${file}`);
    assert.deepEqual([...GUIDE_BROWSER_SPECS].sort(), onDisk.sort());
  });

  it('rejects CI whose browser smoke leaves out an Equation spec, and lists every one on disk (EQUATION-TIDY2)', () => {
    const input = fixture();
    input.ciWorkflow = input.ciWorkflow.replace(' e2e/new-equation-large.spec.ts', '');
    assert.throws(
      () => validateCiGateAlignment(input),
      /CI e2e-linux job must run e2e\/new-equation-large\.spec\.ts in its focused browser smoke/u,
    );
    const onDisk = readdirSync('e2e').filter((file) => /^new-equation.*\.spec\.ts$/u.test(file)).map((file) => `e2e/${file}`);
    assert.deepEqual([...EQUATION_BROWSER_SPECS].sort(), onDisk.sort());
  });

  it('rejects CI without the executable seam-impact runner and full history', () => {
    const missingRunner = fixture();
    missingRunner.ciWorkflow = missingRunner.ciWorkflow.replace(
      `      - run: ${SEAM_IMPACT_COMMAND}\n`,
      '',
    );
    assert.throws(
      () => validateCiGateAlignment(missingRunner),
      /CI workflow must include run: npm run seam:impact/u,
    );

    const shallow = fixture();
    shallow.ciWorkflow = shallow.ciWorkflow.replace('          fetch-depth: 0\n', '');
    assert.throws(
      () => validateCiGateAlignment(shallow),
      /CI workflow checkout must include fetch-depth: 0/u,
    );

    const lateRunner = fixture();
    lateRunner.ciWorkflow = lateRunner.ciWorkflow
      .replace(`      - run: ${SEAM_IMPACT_COMMAND}\n`, '')
      .replace(
        `      - run: ${GUARDED_UNIT_CI_COMMAND}\n`,
        `      - run: ${GUARDED_UNIT_CI_COMMAND}\n      - run: ${SEAM_IMPACT_COMMAND}\n`,
      );
    assert.throws(
      () => validateCiGateAlignment(lateRunner),
      /CI workflow must run seam impact evidence before broad unit tests/u,
    );
  });

  it('rejects Linux packaging before the workspace canaries', () => {
    const input = fixture();
    input.releaseWorkflow = input.releaseWorkflow.replace(
      `      - run: ${CANARY_COMMAND}\n      - run: ${SECURITY_POLICY_COMMAND}\n      - run: ${GUARDED_UNIT_CI_COMMAND}\n      - run: ${PACKAGE_COMMAND}`,
      `      - run: ${SECURITY_POLICY_COMMAND}\n      - run: ${PACKAGE_COMMAND}\n      - run: ${CANARY_COMMAND}\n      - run: ${GUARDED_UNIT_CI_COMMAND}`,
    );

    assert.throws(
      () => validateCiGateAlignment(input),
      /Linux release workflow must run .* before npm run tauri:build/u,
    );
  });

  it('rejects CI whose browser job does not run the enforced security policy test after the canaries', () => {
    const missing = fixture();
    missing.ciWorkflow = missing.ciWorkflow.replace(`      - run: ${SECURITY_POLICY_COMMAND}\n`, '');
    assert.throws(
      () => validateCiGateAlignment(missing),
      /CI e2e-linux job must run npm run test:security-policy after npm run test:canaries:browser/u,
    );

    const inAnotherJob = fixture();
    inAnotherJob.ciWorkflow = inAnotherJob.ciWorkflow
      .replace(`      - run: ${SECURITY_POLICY_COMMAND}\n`, '')
      .replace('  e2e-linux:\n', `      - run: ${SECURITY_POLICY_COMMAND}\n  e2e-linux:\n`);
    assert.throws(
      () => validateCiGateAlignment(inAnotherJob),
      /CI e2e-linux job must run npm run test:security-policy after npm run test:canaries:browser/u,
    );
  });

  it('rejects Linux packaging without, or before, the enforced security policy test', () => {
    const missing = fixture();
    missing.releaseWorkflow = missing.releaseWorkflow.replace(`      - run: ${SECURITY_POLICY_COMMAND}\n`, '');
    assert.throws(
      () => validateCiGateAlignment(missing),
      /Linux release workflow must run npm run test:security-policy before npm run tauri:build/u,
    );

    const late = fixture();
    late.releaseWorkflow = late.releaseWorkflow
      .replace(`      - run: ${SECURITY_POLICY_COMMAND}\n`, '')
      .replace(`      - run: ${PACKAGE_COMMAND}\n`, `      - run: ${PACKAGE_COMMAND}\n      - run: ${SECURITY_POLICY_COMMAND}\n`);
    assert.throws(
      () => validateCiGateAlignment(late),
      /Linux release workflow must run npm run test:security-policy before npm run tauri:build/u,
    );
  });

  it('rejects Linux packaging before any required static gate', () => {
    const input = fixture();
    const command = STATIC_GATE_COMMANDS[0];
    input.releaseWorkflow = input.releaseWorkflow
      .replace(`      - run: ${command}\n`, '')
      .concat(`\n      - run: ${command}`);

    assert.throws(
      () => validateCiGateAlignment(input),
      new RegExp(`Linux release workflow must run ${command} before npm run tauri:build`),
    );
  });

  it('rejects Playwright retry overrides and nonzero defaults', () => {
    assert.throws(
      () => validateCiGateAlignment(fixture({ playwrightConfig: 'retries: 1,\n' })),
      /Playwright configuration must pin retries to 0/u,
    );
    assert.throws(
      () => validateCiGateAlignment(fixture({
        ciWorkflow: `${fixture().ciWorkflow}\n      - run: playwright test --retries=2`,
      })),
      /CI workflow must not override Playwright retries/u,
    );
  });

  it('requires the guarded unit command in both workflows', () => {
    for (const field of ['ciWorkflow', 'releaseWorkflow']) {
      const input = fixture();
      input[field] = input[field].replace(GUARDED_UNIT_CI_COMMAND, UNIT_CI_COMMAND);
      assert.throws(
        () => validateCiGateAlignment(input),
        /must include run: timeout --signal=TERM --kill-after=30s 30m npm run test:unit:ci/u,
      );
    }
  });

  it('rejects Node policy drift in package or workflow metadata', () => {
    const packageDowngrade = fixture();
    packageDowngrade.packageJson = packageDowngrade.packageJson.replaceAll('26.x', '24.x');
    assert.throws(
      () => validateCiGateAlignment(packageDowngrade),
      /package.json engines.node must equal 26.x/u,
    );

    const workflowOverride = fixture();
    workflowOverride.ciWorkflow = workflowOverride.ciWorkflow.replace(
      '          node-version-file: package.json',
      '          node-version: 22',
    );
    assert.throws(
      () => validateCiGateAlignment(workflowOverride),
      /must not define a workflow-local node-version/u,
    );
  });

  it('rejects action tags, stale SHAs, and mismatched action comments', () => {
    const tagOnly = fixture();
    tagOnly.weeklyWorkflow = tagOnly.weeklyWorkflow.replace(
      CHECKOUT_ACTION_REF,
      'actions/checkout@v7',
    );
    assert.throws(
      () => validateCiGateAlignment(tagOnly),
      /checkout must use reviewed SHA/u,
    );

    const staleSetup = fixture();
    staleSetup.releaseWorkflow = staleSetup.releaseWorkflow.replace(
      SETUP_NODE_ACTION_REF,
      'actions/setup-node@1e60f620b9541dca15154027ed9d53f09a9eaf6e # v4.0.3',
    );
    assert.throws(
      () => validateCiGateAlignment(staleSetup),
      /setup-node must use reviewed SHA/u,
    );

    const wrongComment = fixture();
    wrongComment.ciWorkflow = wrongComment.ciWorkflow.replace('# v7.0.1', '# v7.0.0');
    assert.throws(
      () => validateCiGateAlignment(wrongComment),
      /checkout must use reviewed SHA/u,
    );
  });

  it('rejects missing action maintenance and inconsistent lock metadata', () => {
    const missingMaintenance = fixture({ dependabotConfig: 'version: 2\nupdates: []\n' });
    assert.throws(
      () => validateCiGateAlignment(missingMaintenance),
      /package-ecosystem: github-actions/u,
    );

    const staleLock = fixture();
    staleLock.packageLock = staleLock.packageLock.replaceAll('0.3.0', '0.2.0');
    assert.throws(
      () => validateCiGateAlignment(staleLock),
      /versions must both equal 0.3.0/u,
    );
  });

  it('reads the Node rule from package.json, and takes the lock file as npm writes it', () => {
    // npm drops the root devEngines block whenever it rewrites package-lock.json
    // (ours and Dependabot's alike), and it enforces the rule from package.json.
    const lockAsNpmWritesIt = fixture();
    const lock = JSON.parse(lockAsNpmWritesIt.packageLock);
    delete lock.packages[''].devEngines;
    lockAsNpmWritesIt.packageLock = JSON.stringify(lock);
    assert.doesNotThrow(() => validateCiGateAlignment(lockAsNpmWritesIt));

    const ruleRemoved = fixture();
    const manifest = JSON.parse(ruleRemoved.packageJson);
    delete manifest.devEngines;
    ruleRemoved.packageJson = JSON.stringify(manifest);
    assert.throws(
      () => validateCiGateAlignment(ruleRemoved),
      /package.json devEngines.runtime must fail closed on Node 26.x/u,
    );

    const ruleSoftened = fixture();
    const softened = JSON.parse(ruleSoftened.packageJson);
    softened.devEngines.runtime.onFail = 'warn';
    ruleSoftened.packageJson = JSON.stringify(softened);
    assert.throws(
      () => validateCiGateAlignment(ruleSoftened),
      /package.json devEngines.runtime must fail closed on Node 26.x/u,
    );
  });

  it('holds the Node that sessions install to the Node rule (spec §16)', () => {
    const pin = (change) => {
      const candidate = fixture();
      const toolchain = JSON.parse(candidate.nodeToolchain);
      change(toolchain);
      candidate.nodeToolchain = JSON.stringify(toolchain);
      return candidate;
    };
    assert.throws(
      () => validateCiGateAlignment(pin((toolchain) => { toolchain.version = '24.22.3'; })),
      /tools\/node-toolchain.json pins Node 24.22.3, outside the 26.x rule/u,
    );
    assert.throws(
      () => validateCiGateAlignment(pin((toolchain) => { toolchain.version = '26.x'; })),
      /exact version/u,
    );
    assert.throws(
      () => validateCiGateAlignment(pin((toolchain) => { toolchain.sha256['linux-x64'] = 'abc'; })),
      /SHA-256 for linux-x64/u,
    );
    assert.throws(
      () => validateCiGateAlignment(pin((toolchain) => { delete toolchain.sha256['linux-arm64']; })),
      /must pin a SHA-256 for linux-arm64/u,
    );
  });

  it('holds .node-version, which the hosting build reads, to the same pinned Node', () => {
    // Cloudflare's build image picks its own Node unless this file names one (its log, 2026-12-19:
    // "Detected the following tools from environment: ... nodejs@24.22.1", and npm then refused).
    assert.throws(
      () => validateCiGateAlignment(fixture({ nodeVersionFile: '24.22.1\n' })),
      /\.node-version says 24.22.1; tools\/node-toolchain.json pins 26.15.0/u,
    );
    assert.throws(
      () => validateCiGateAlignment(fixture({ nodeVersionFile: '' })),
      /\.node-version says nothing/u,
    );
    assert.doesNotThrow(() => validateCiGateAlignment(fixture({ nodeVersionFile: '26.15.0' })));
  });

  it('rejects a removed supply-chain lock (OFFLINE1 spec §12)', () => {
    const keepsToken = fixture();
    keepsToken.weeklyWorkflow = keepsToken.weeklyWorkflow.replace(
      '          persist-credentials: false',
      '          persist-credentials: true',
    );
    assert.throws(
      () => validateCiGateAlignment(keepsToken),
      /Weekly anti-regression workflow checkout must set persist-credentials: false/u,
    );

    const bareCheckout = fixture();
    bareCheckout.releaseWorkflow = bareCheckout.releaseWorkflow.replace(
      "        with:\n          persist-credentials: false\n",
      '',
    );
    assert.throws(
      () => validateCiGateAlignment(bareCheckout),
      /Linux release workflow checkout must set persist-credentials: false/u,
    );

    const noCargo = fixture();
    noCargo.dependabotConfig = noCargo.dependabotConfig.replace(
      'package-ecosystem: cargo',
      'package-ecosystem: pip',
    );
    assert.throws(() => validateCiGateAlignment(noCargo), /missing package-ecosystem: cargo/u);

    const shortWait = fixture();
    shortWait.dependabotConfig = shortWait.dependabotConfig.replace(
      /(package-ecosystem: npm[\s\S]*?default-days: )7/u,
      '$11',
    );
    assert.throws(() => validateCiGateAlignment(shortWait), /npm must wait 7 days/u);

    const noAge = fixture({ websiteNpmrc: '# nothing\n' });
    assert.throws(
      () => validateCiGateAlignment(noAge),
      /website\/\.npmrc must set min-release-age=7/u,
    );

    const shorterAge = fixture({ npmrc: 'min-release-age=70\n' });
    assert.throws(() => validateCiGateAlignment(shorterAge), /\.npmrc must set min-release-age=7/u);

    const wideExclusion = fixture();
    wideExclusion.npmrc += '\nmin-release-age-exclude[]=*\n';
    assert.throws(
      () => validateCiGateAlignment(wideExclusion),
      /excludes \* from the package-age rule/u,
    );

    const noAudit = fixture();
    noAudit.weeklyWorkflow = noAudit.weeklyWorkflow.replace(
      'run: cargo audit --file src-tauri/Cargo.lock',
      'run: true',
    );
    assert.throws(
      () => validateCiGateAlignment(noAudit),
      /must include run: cargo audit --file src-tauri\/Cargo\.lock/u,
    );
  });

  it('rejects stale release defaults or a missing package-version tag guard', () => {
    const staleTag = fixture();
    staleTag.releaseWorkflow = staleTag.releaseWorkflow.replace(
      `default: ${RELEASE_TAG_POLICY}`,
      'default: v0.2.0',
    );
    assert.throws(
      () => validateCiGateAlignment(staleTag),
      /tag input must include default: v0\.3\.0/u,
    );

    const staleName = fixture();
    staleName.releaseWorkflow = staleName.releaseWorkflow.replace(
      `default: ${RELEASE_NAME_POLICY}`,
      'default: REZANOVA CAS v0.2.0',
    );
    assert.throws(
      () => validateCiGateAlignment(staleName),
      /name input must include default: REZANOVA CAS v0\.3\.0/u,
    );

    const missingGuard = fixture();
    missingGuard.releaseWorkflow = missingGuard.releaseWorkflow.replace(
      '      - name: Validate release tag matches app version\n',
      '',
    );
    assert.throws(
      () => validateCiGateAlignment(missingGuard),
      /must include name: Validate release tag matches app version/u,
    );
  });

  it('terminates a synchronous CPU-bound descendant with timeout status 124', () => {
    const tempDir = mkdtempSync(path.join(tmpdir(), 'calcwiz-ci-watchdog-'));
    const childPidPath = path.join(tempDir, 'child.pid');
    let childPid;

    try {
      const script = [
        "const { spawn } = require('node:child_process');",
        "const { writeFileSync } = require('node:fs');",
        "const child = spawn(process.execPath, ['-e', 'while (true) {}'], { stdio: 'ignore' });",
        `writeFileSync(${JSON.stringify(childPidPath)}, String(child.pid));`,
        'while (true) {}',
      ].join('\n');
      const result = spawnSync(
        'timeout',
        ['--signal=TERM', '--kill-after=1s', '1s', process.execPath, '-e', script],
        { encoding: 'utf8', timeout: 5_000 },
      );

      assert.equal(result.status, 124, result.stderr || result.error?.message);
      childPid = Number.parseInt(readFileSync(childPidPath, 'utf8'), 10);
      assert.ok(Number.isSafeInteger(childPid) && childPid > 0);
      const reapDeadline = Date.now() + 3_000;
      let descendantGone = false;
      while (Date.now() < reapDeadline) {
        try {
          process.kill(childPid, 0);
        } catch (error) {
          if (error?.code === 'ESRCH') {
            descendantGone = true;
            break;
          }
          throw error;
        }
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 50);
      }
      assert.ok(descendantGone, `watchdog descendant ${childPid} still alive after timeout`);
    } finally {
      if (childPid) {
        try {
          process.kill(childPid, 'SIGKILL');
        } catch (error) {
          if (error?.code !== 'ESRCH') throw error;
        }
      }
      rmSync(tempDir, { recursive: true, force: true });
    }
  });
});

describe('supply-chain rules are part of the alignment check', () => {
  it('rejects a release that no longer writes its checksums', () => {
    const input = fixture();
    input.releaseWorkflow = input.releaseWorkflow.replace(`          ${RELEASE_EVIDENCE_COMMANDS[2]}\n`, '');
    assert.throws(() => validateCiGateAlignment(input), /Linux release workflow must run node tools\/release-checksums\.mjs/u);
  });

  it('rejects an unpinned workflow checker', () => {
    const input = fixture();
    input.zizmorRequirements = 'zizmor\n';
    assert.throws(() => validateCiGateAlignment(input), /tools\/zizmor-requirements\.txt must pin zizmor/u);
  });
});
