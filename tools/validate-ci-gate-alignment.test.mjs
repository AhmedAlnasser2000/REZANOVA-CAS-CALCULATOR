import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import {
  CANARY_COMMAND,
  CHECKOUT_ACTION_REF,
  CODEX_AGENT_WORKFLOW_COMMAND,
  GUARDED_INTEGRATION_HEAVY_COMMAND,
  GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND,
  GUARDED_INTEGRATION_SLOW_COMMAND,
  GUARDED_UNIT_CI_COMMAND,
  INTEGRATION_HEAVY_COMMAND,
  INTEGRATION_HEAVY_SHARDS,
  INTEGRATION_SLOW_COMMAND,
  NODE_VERSION_POLICY,
  PACKAGE_COMMAND,
  RELEASE_NAME_POLICY,
  RELEASE_TAG_POLICY,
  SEAM_IMPACT_COMMAND,
  SETUP_NODE_ACTION_REF,
  STATIC_GATE_COMMANDS,
  UNIT_CI_COMMAND,
  V2_ENFORCEMENT_COMMAND,
  validateCiGateAlignment,
  validateIntegrationHeavyLane,
  validateRepoCiGateAlignment,
} from './ci-gate-alignment-core.mjs';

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
      'jobs:',
      '  codex-agent-workflow:',
      `      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}`,
      '  canonical-result-v2-enforcement:',
      `      - run: ${V2_ENFORCEMENT_COMMAND}`,
      '  ci-linux:',
      staticSteps,
      `      - uses: ${CHECKOUT_ACTION_REF}`,
        '        with:',
      '          fetch-depth: 0',
      `      - uses: ${SETUP_NODE_ACTION_REF}`,
      '        with:',
      '          node-version-file: package.json',
      `      - run: ${SEAM_IMPACT_COMMAND}`,
      `      - run: ${GUARDED_UNIT_CI_COMMAND}`,
      '  e2e-linux:',
      `      - run: ${CANARY_COMMAND}`,
      '  integration-heavy:',
      `        ${INTEGRATION_HEAVY_SHARDS}`,
      `      - run: ${GUARDED_INTEGRATION_HEAVY_COMMAND}`,
      '  website:',
    ].join('\n'),
    releaseWorkflow: [
      'on:',
      '  workflow_dispatch:',
      '    inputs:',
      '      release_tag:',
      `        default: ${RELEASE_TAG_POLICY}`,
      '      release_name:',
      `        default: ${RELEASE_NAME_POLICY}`,
      'jobs:',
      '  linux-preview:',
      `      - uses: ${CHECKOUT_ACTION_REF}`,
      `      - uses: ${SETUP_NODE_ACTION_REF}`,
      '        with:',
      '          node-version-file: package.json',
      '      - name: Validate release tag matches app version',
      '        run: |',
      '          PACKAGE_VERSION=$(node -p "require(\'./package.json\').version")',
      '          EXPECTED_TAG="v${PACKAGE_VERSION}"',
      staticSteps,
      `      - run: ${CANARY_COMMAND}`,
      `      - run: ${GUARDED_UNIT_CI_COMMAND}`,
      `      - run: ${GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND}`,
      `      - run: ${PACKAGE_COMMAND}`,
      '      - name: Create draft GitHub prerelease',
      '        with:',
      '          draft: true',
      '          prerelease: true',
    ].join('\n'),
    weeklyWorkflow: [
      'jobs:',
      '  workspace-freshness:',
      `      - uses: ${CHECKOUT_ACTION_REF}`,
      `      - uses: ${SETUP_NODE_ACTION_REF}`,
      '        with:',
      '          node-version-file: package.json',
    ].join('\n'),
    dependabotConfig: [
      'version: 2',
      'updates:',
      '  - package-ecosystem: github-actions',
      '    directory: /',
      '    schedule:',
      '      interval: weekly',
    ].join('\n'),
    packageJson: JSON.stringify(packageManifest),
    packageLock: JSON.stringify({
      name: packageManifest.name,
      version: packageManifest.version,
      packages: { '': packageManifest },
    }),
    playwrightConfig: 'export default { retries: 0, workers: 1 };\n',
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

  it('rejects a missing or late dedicated V2 enforcement job', () => {
    const missing = fixture();
    missing.ciWorkflow = missing.ciWorkflow.replace(
      `  canonical-result-v2-enforcement:\n      - run: ${V2_ENFORCEMENT_COMMAND}\n`,
      '',
    );
    assert.throws(
      () => validateCiGateAlignment(missing),
      /independent canonical-result-v2-enforcement job/u,
    );

    const late = fixture();
    late.ciWorkflow = late.ciWorkflow
      .replace(`  canonical-result-v2-enforcement:\n      - run: ${V2_ENFORCEMENT_COMMAND}\n`, '')
      .concat(`\n  canonical-result-v2-enforcement:\n      - run: ${V2_ENFORCEMENT_COMMAND}`);
    assert.throws(
      () => validateCiGateAlignment(late),
      /before ci-linux/u,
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
      `      - run: ${CODEX_AGENT_WORKFLOW_COMMAND}\n  canonical-result-v2-enforcement:`,
      '  canonical-result-v2-enforcement:',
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
      `      - run: ${CANARY_COMMAND}\n      - run: ${GUARDED_UNIT_CI_COMMAND}\n      - run: ${GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND}\n      - run: ${PACKAGE_COMMAND}`,
      `      - run: ${PACKAGE_COMMAND}\n      - run: ${CANARY_COMMAND}\n      - run: ${GUARDED_UNIT_CI_COMMAND}\n      - run: ${GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND}`,
    );

    assert.throws(
      () => validateCiGateAlignment(input),
      /Linux release workflow must run .* before npm run tauri:build/u,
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

  it('requires the guarded slow-Integration lane in both workflows', () => {
    for (const [field, command] of [['ciWorkflow', GUARDED_INTEGRATION_HEAVY_COMMAND], ['releaseWorkflow', GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND]]) {
      const input = fixture();
      input[field] = input[field].replace(command, INTEGRATION_HEAVY_COMMAND);
      assert.throws(() => validateCiGateAlignment(input), /integration-heavy/u);
    }
  });

  it('requires the four-shard matrix on the integration-heavy job', () => {
    for (const matrix of ['', '        shard: [1, 2]\n']) {
      const input = fixture();
      input.ciWorkflow = input.ciWorkflow.replace(`        ${INTEGRATION_HEAVY_SHARDS}\n`, matrix);
      assert.throws(() => validateCiGateAlignment(input), /integration-heavy job matrix/u);
    }
  });

  it('keeps the slow cases out of the CI and release workflows', () => {
    for (const field of ['ciWorkflow', 'releaseWorkflow']) {
      const input = fixture();
      input[field] += `\n      - run: ${GUARDED_INTEGRATION_SLOW_COMMAND}`;
      assert.throws(() => validateCiGateAlignment(input), /must not run the slow cases/u);
    }
  });

  it('rejects a missing or dependent integration-heavy job', () => {
    const missing = fixture();
    missing.ciWorkflow = missing.ciWorkflow.replace('  integration-heavy:\n', '');
    assert.throws(() => validateCiGateAlignment(missing), /integration-heavy job/u);
    const dependent = fixture();
    dependent.ciWorkflow = dependent.ciWorkflow.replace('  integration-heavy:\n', '  integration-heavy:\n    needs: ci-linux\n');
    assert.throws(() => validateCiGateAlignment(dependent), /must run independently from ci-linux/u);
  });

  it('checks the slow-Integration test list against the files and both Vitest configs', () => {
    const slowFile = 'src/a/slow.test.ts';
    const lane = {
      heavyTests: ['src/a/**/*.test.ts', 'src/b.test.ts'],
      vitestConfig: 'exclude: [...configDefaults.exclude, ...RETIRED_VITEST_EXCLUDES, ...INTEGRATION_HEAVY_TESTS],',
      heavyConfig: [
        'include: [...INTEGRATION_HEAVY_TESTS],',
        'exclude: [...configDefaults.exclude, ...INTEGRATION_SLOW_TESTS],',
        'sequence: { sequencer: TimedSequencer },',
      ].join('\n'),
      slowTests: [slowFile],
      slowConfig: 'include: [...INTEGRATION_SLOW_TESTS],',
      slowWorkflow: `    paths:\n      - ${slowFile}\n      - run: ${GUARDED_INTEGRATION_SLOW_COMMAND}`,
      countMatches: () => 1,
    };
    assert.equal(validateIntegrationHeavyLane(lane), 2);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, countMatches: (pattern) => (pattern === 'src/b.test.ts' ? 0 : 3) }), /src\/b\.test\.ts, which matches no test file/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, heavyTests: ['src/b.test.ts', 'src/b.test.ts'] }), /twice/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, heavyTests: [] }), /at least one/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, vitestConfig: 'exclude: [...configDefaults.exclude],' }), /vitest\.config\.ts exclude list/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, heavyConfig: 'include: [],' }), /vitest\.integration-heavy\.config\.ts/u);
  });

  it('checks the slow cases: their files, both configs and their own workflow', () => {
    const slowFile = 'src/a/slow.test.ts';
    const lane = {
      heavyTests: ['src/a/**/*.test.ts'],
      vitestConfig: 'exclude: [...configDefaults.exclude, ...INTEGRATION_HEAVY_TESTS],',
      heavyConfig: [
        'include: [...INTEGRATION_HEAVY_TESTS],',
        'exclude: [...configDefaults.exclude, ...INTEGRATION_SLOW_TESTS],',
        'sequence: { sequencer: TimedSequencer },',
      ].join('\n'),
      slowTests: [slowFile],
      slowConfig: 'include: [...INTEGRATION_SLOW_TESTS],',
      slowWorkflow: `    paths:\n      - ${slowFile}\n      - run: ${GUARDED_INTEGRATION_SLOW_COMMAND}`,
      countMatches: () => 1,
    };
    assert.equal(validateIntegrationHeavyLane(lane), 1);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowTests: [] }), /must list the slow cases/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowTests: [slowFile, slowFile] }), /must list the slow cases/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, countMatches: (p) => (p === slowFile ? 0 : 1) }), /must name one existing test file/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowTests: ['src/a/*.test.ts'] }), /must name one existing test file/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowTests: ['src/other/slow.test.ts'], slowWorkflow: `      - src/other/slow.test.ts\n      - run: ${GUARDED_INTEGRATION_SLOW_COMMAND}` }), /outside the slow Integration lane/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, heavyConfig: lane.heavyConfig.replace(', ...INTEGRATION_SLOW_TESTS', '') }), /vitest\.integration-heavy\.config\.ts/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, heavyConfig: lane.heavyConfig.replace('sequence: { sequencer: TimedSequencer },', '') }), /vitest\.integration-heavy\.config\.ts/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowConfig: 'include: [],' }), /vitest\.integration-slow\.config\.ts/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowWorkflow: `      - run: ${GUARDED_INTEGRATION_SLOW_COMMAND}` }), /workflow paths/u);
    assert.throws(() => validateIntegrationHeavyLane({ ...lane, slowWorkflow: `      - ${slowFile}\n      - run: ${INTEGRATION_SLOW_COMMAND}` }), /slow-cases workflow/u);
  });

  it('rejects Node policy drift in package or workflow metadata', () => {
    const packageDowngrade = fixture();
    packageDowngrade.packageJson = packageDowngrade.packageJson.replaceAll('24.x', '22.x');
    assert.throws(
      () => validateCiGateAlignment(packageDowngrade),
      /package.json engines.node must equal 24.x/u,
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
