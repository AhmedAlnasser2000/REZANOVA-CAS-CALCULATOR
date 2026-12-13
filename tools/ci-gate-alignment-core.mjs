// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { INTEGRATION_HEAVY_TESTS, INTEGRATION_SLOW_TESTS } from './integration-heavy-tests.mjs';

export const STATIC_GATE_COMMANDS = [
  'npm run test:memory-protocol',
  'npm run test:codex-agent-workflow',
  'npm run test:ci-gate-alignment',
  'npm run test:seam-impact-selector',
  'npm run test:printer-migration',
  'npm run test:mathjson-coverage',
  'npm run test:clipboard-contract',
  'npm run test:app-identity',
  'npm run test:surface-protocol',
  'npm run test:ooe-boundaries',
  'npm run test:compartments-boundaries',
  'npm run test:file-sizes',
  // LICENSE-APACHE1: every code file starts with the Apache-2.0 header (AGENTS.md, License Header Policy).
  'npm run test:license-headers',
  'npm run test:colour-literals',
  // GRAPH-KERNEL1 K1 G7a: the corpus file is what tools/graph-kernel/corpus.ts writes from today's formulas and evaluator.
  'npm run test:graph-kernel-corpus',
  'npm run test:mathfield-placeholders',
  'npm run test:canary-registry',
  'npm run test:runtime-probes',
  // The desktop crate's library tests (DEPS-SECURITY1 gate 6): CI used to run only `cargo check` there.
  'npm run test:desktop-rust',
];

export const CANARY_COMMAND = 'npm run test:canaries:browser';
// The Rust equation engine's loader against the real module, in Node and Chromium (W0C-1 PORT1): it needs the
// e2e job's browser and wasm32 toolchain.
export const EQUATION_ENGINE_COMMAND = 'npm run test:equation-engine';
export const PACKAGE_COMMAND = 'npm run tauri:build';
export const SEAM_IMPACT_COMMAND = 'npm run seam:impact -- --github-event --run';
export const CODEX_AGENT_WORKFLOW_COMMAND = 'npm run test:codex-agent-workflow';
export const UNIT_CI_COMMAND = 'npm run test:unit:ci';
export const GUARDED_UNIT_CI_COMMAND =
  'timeout --signal=TERM --kill-after=30s 30m npm run test:unit:ci';
// The slow Integration lane (CI-LANES1, user decisions 2026-12-03): its own CI job and a release step.
export const INTEGRATION_HEAVY_COMMAND = 'npm run test:unit:integration-heavy';
// Four time-balanced parallel shards in CI (CI-LANES4); one unsharded run in the release workflow, without the slow cases.
export const INTEGRATION_HEAVY_SHARDS = 'shard: [1, 2, 3, 4]';
export const GUARDED_INTEGRATION_HEAVY_COMMAND =
  'timeout --signal=TERM --kill-after=30s 60m npm run test:unit:integration-heavy -- --shard=${{ matrix.shard }}/4';
export const GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND =
  'timeout --signal=TERM --kill-after=30s 90m npm run test:unit:integration-heavy';
// The slow cases (CI-LANES4): their own workflow, never part of the CI workflow or a release.
export const INTEGRATION_SLOW_COMMAND = 'npm run test:unit:integration-slow';
export const GUARDED_INTEGRATION_SLOW_COMMAND =
  'timeout --signal=TERM --kill-after=30s 90m npm run test:unit:integration-slow';
export const NODE_VERSION_POLICY = '24.x';
export const RELEASE_TAG_POLICY = 'v0.3.0';
export const RELEASE_NAME_POLICY = 'REZANOVA CAS v0.3.0';
export const CHECKOUT_ACTION_REF =
  'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1';
export const SETUP_NODE_ACTION_REF =
  'actions/setup-node@820762786026740c76f36085b0efc47a31fe5020 # v7.0.0';

function assertIncludes(text, value, label) {
  if (!text.includes(value)) {
    throw new Error(`${label} must include ${value}`);
  }
}

function assertCommands(text, commands, label) {
  for (const command of commands) {
    assertIncludes(text, `run: ${command}`, label);
  }
}

function workflowJob(workflow, jobName, nextJobName, label) {
  const start = workflow.indexOf(`  ${jobName}:`);
  const end = nextJobName ? workflow.indexOf(`  ${nextJobName}:`, start + 1) : workflow.length;
  if (start < 0 || end < 0) throw new Error(`${label} must include the ${jobName} job`);
  return workflow.slice(start, end);
}

function assertCiTriggers(ciWorkflow) {
  assertIncludes(ciWorkflow, '  pull_request:', 'CI workflow');
  assertIncludes(ciWorkflow, '      - main', 'CI workflow');
}

function assertCiCanaryJob(ciWorkflow) {
  const jobIndex = ciWorkflow.indexOf('  e2e-linux:');
  const canaryIndex = ciWorkflow.indexOf(`run: ${CANARY_COMMAND}`);
  if (jobIndex < 0 || canaryIndex < jobIndex) {
    throw new Error(`CI e2e-linux job must include ${CANARY_COMMAND}`);
  }
  const engineIndex = ciWorkflow.indexOf(`run: ${EQUATION_ENGINE_COMMAND}`);
  if (engineIndex < jobIndex || jobIndex < 0) {
    throw new Error(`CI e2e-linux job must include ${EQUATION_ENGINE_COMMAND}`);
  }
  if (/\be2e-linux:\s*[\s\S]*?\bneeds:\s*ci-linux\b/u.test(ciWorkflow)) {
    throw new Error('CI e2e-linux job must run independently from ci-linux');
  }
}

function assertCodexAgentWorkflowJob(ciWorkflow) {
  const jobIndex = ciWorkflow.indexOf('  codex-agent-workflow:');
  const commandIndex = ciWorkflow.indexOf(`run: ${CODEX_AGENT_WORKFLOW_COMMAND}`);
  const ciIndex = ciWorkflow.indexOf('  ci-linux:');
  if (
    jobIndex < 0 ||
    commandIndex < jobIndex ||
    ciIndex < 0 ||
    jobIndex >= ciIndex ||
    commandIndex >= ciIndex
  ) {
    throw new Error(
      `CI workflow must run the independent codex-agent-workflow job before ci-linux with ${CODEX_AGENT_WORKFLOW_COMMAND}`,
    );
  }
}

function assertCiSeamImpactRunner(ciWorkflow) {
  assertIncludes(ciWorkflow, `run: ${SEAM_IMPACT_COMMAND}`, 'CI workflow');
  assertIncludes(ciWorkflow, 'fetch-depth: 0', 'CI workflow checkout');
  const seamIndex = ciWorkflow.indexOf(`run: ${SEAM_IMPACT_COMMAND}`);
  const unitIndex = ciWorkflow.indexOf(`run: ${GUARDED_UNIT_CI_COMMAND}`);
  if (seamIndex < 0 || unitIndex < 0 || seamIndex >= unitIndex) {
    throw new Error('CI workflow must run seam impact evidence before broad unit tests');
  }
}

function assertGuardedUnitCommand(workflow, label) {
  assertIncludes(workflow, `run: ${GUARDED_UNIT_CI_COMMAND}`, label);
  if (/^\s*run:\s*npm run test:unit:ci\s*$/mu.test(workflow)) {
    throw new Error(`${label} must not run ${UNIT_CI_COMMAND} without the CI watchdog`);
  }
}

function assertGuardedIntegrationHeavyCommand(workflow, label, command = GUARDED_INTEGRATION_HEAVY_COMMAND) {
  assertIncludes(workflow, `run: ${command}`, label);
  if (/^\s*run:\s*npm run test:unit:integration-heavy\s*$/mu.test(workflow)) {
    throw new Error(`${label} must not run ${INTEGRATION_HEAVY_COMMAND} without the CI watchdog`);
  }
}

function assertIntegrationHeavyJob(ciWorkflow) {
  const start = ciWorkflow.indexOf('  integration-heavy:');
  if (start < 0) {
    throw new Error('CI workflow must include the integration-heavy job');
  }
  const rest = ciWorkflow.slice(start + 1);
  const next = rest.search(/^ {2}[A-Za-z0-9_-]+:\s*$/mu);
  const job = next < 0 ? ciWorkflow.slice(start) : ciWorkflow.slice(start, start + 1 + next);
  assertIncludes(job, `run: ${GUARDED_INTEGRATION_HEAVY_COMMAND}`, 'CI integration-heavy job');
  assertIncludes(job, INTEGRATION_HEAVY_SHARDS, 'CI integration-heavy job matrix');
  if (/^\s*needs:/mu.test(job)) {
    throw new Error('CI integration-heavy job must run independently from ci-linux');
  }
}

function globRegex(pattern) {
  const escaped = pattern.replace(/[.+^${}()|[\]\\]/gu, '\\$&');
  return new RegExp(`^${escaped.replace(/\*\*\//gu, '\u0000').replace(/\*/gu, '[^/]*').replace(/\u0000/gu, '(?:.*/)?')}$`, 'u');
}

function listFiles(rootDir, dir) {
  const full = path.join(rootDir, dir);
  if (!existsSync(full)) return [];
  return readdirSync(full, { withFileTypes: true }).flatMap((entry) => {
    const repoPath = `${dir}/${entry.name}`;
    return entry.isDirectory() ? listFiles(rootDir, repoPath) : [repoPath];
  });
}

/** How many repository files a lane pattern matches (`**` spans folders, `*` stays within one). */
export function countGlobMatches(rootDir, pattern) {
  const base = pattern.split('*')[0].replace(/\/[^/]*$/u, '');
  const regex = globRegex(pattern);
  return listFiles(rootDir, base).filter((file) => regex.test(file)).length;
}

/**
 * The slow Integration lane: every listed pattern matches test files, none twice, and both Vitest configs use the list.
 * The slow cases: each is one existing file inside the lane; the lane's config excludes them and shards by time; their
 * own config includes them; their workflow runs them under the watchdog and starts when one of them changes.
 */
export function validateIntegrationHeavyLane({
  heavyTests,
  vitestConfig,
  heavyConfig,
  slowTests,
  slowConfig,
  slowWorkflow,
  countMatches,
}) {
  if (!Array.isArray(heavyTests) || heavyTests.length === 0) {
    throw new Error('tools/integration-heavy-tests.mjs must list at least one test file');
  }
  if (new Set(heavyTests).size !== heavyTests.length) {
    throw new Error('tools/integration-heavy-tests.mjs must not list a file twice');
  }
  let matched = 0;
  for (const pattern of heavyTests) {
    const count = countMatches(pattern);
    if (count === 0) {
      throw new Error(`tools/integration-heavy-tests.mjs lists ${pattern}, which matches no test file`);
    }
    matched += count;
  }
  assertIncludes(vitestConfig, '...INTEGRATION_HEAVY_TESTS]', 'vitest.config.ts exclude list');
  assertIncludes(heavyConfig, 'include: [...INTEGRATION_HEAVY_TESTS]', 'vitest.integration-heavy.config.ts');
  if (!Array.isArray(slowTests) || slowTests.length === 0 || new Set(slowTests).size !== slowTests.length) {
    throw new Error('tools/integration-heavy-tests.mjs must list the slow cases, each once');
  }
  for (const file of slowTests) {
    if (file.includes('*') || countMatches(file) !== 1) {
      throw new Error(`the slow case ${file} must name one existing test file`);
    }
    if (!heavyTests.some((pattern) => globRegex(pattern).test(file))) {
      throw new Error(`the slow case ${file} lies outside the slow Integration lane`);
    }
    assertIncludes(slowWorkflow, `      - ${file}`, 'Integration slow-cases workflow paths');
  }
  assertIncludes(heavyConfig, 'exclude: [...configDefaults.exclude, ...INTEGRATION_SLOW_TESTS]', 'vitest.integration-heavy.config.ts');
  assertIncludes(heavyConfig, 'sequence: { sequencer: TimedSequencer }', 'vitest.integration-heavy.config.ts');
  assertIncludes(slowConfig, 'include: [...INTEGRATION_SLOW_TESTS]', 'vitest.integration-slow.config.ts');
  assertIncludes(slowWorkflow, `run: ${GUARDED_INTEGRATION_SLOW_COMMAND}`, 'Integration slow-cases workflow');
  if (/^\s*run:\s*npm run test:unit:integration-slow\s*$/mu.test(slowWorkflow)) {
    throw new Error(`the Integration slow-cases workflow must not run ${INTEGRATION_SLOW_COMMAND} without the CI watchdog`);
  }
  return matched;
}

function assertCanaryOrdering(workflow, beforeCommand, label) {
  const canaryIndex = workflow.indexOf(`run: ${CANARY_COMMAND}`);
  const boundaryIndex = workflow.indexOf(`run: ${beforeCommand}`);
  if (canaryIndex < 0 || boundaryIndex < 0 || canaryIndex >= boundaryIndex) {
    throw new Error(`${label} must run ${CANARY_COMMAND} before ${beforeCommand}`);
  }
}

function assertCommandsBefore(workflow, commands, beforeCommand, label) {
  const boundaryIndex = workflow.indexOf(`run: ${beforeCommand}`);
  for (const command of commands) {
    const commandIndex = workflow.indexOf(`run: ${command}`);
    if (commandIndex < 0 || boundaryIndex < 0 || commandIndex >= boundaryIndex) {
      throw new Error(`${label} must run ${command} before ${beforeCommand}`);
    }
  }
}

function assertNoPlaywrightRetries(playwrightConfig, workflows) {
  if (!/\bretries:\s*0\s*[,\n]/u.test(playwrightConfig)) {
    throw new Error('Playwright configuration must pin retries to 0');
  }
  for (const [label, workflow] of workflows) {
    if (/--retries(?:=|\s)/u.test(workflow)) {
      throw new Error(`${label} must not override Playwright retries`);
    }
  }
}

function matchingLines(text, pattern) {
  return text.split('\n').filter((line) => pattern.test(line));
}

function assertPinnedNodeWorkflow(workflow, label) {
  const checkoutLines = matchingLines(workflow, /\buses:\s*actions\/checkout@/u);
  const setupNodeLines = matchingLines(workflow, /\buses:\s*actions\/setup-node@/u);
  if (checkoutLines.length === 0 || setupNodeLines.length === 0) {
    throw new Error(`${label} must use checkout and setup-node`);
  }
  for (const line of checkoutLines) {
    if (line.trim().replace(/^-\s*/u, '') !== `uses: ${CHECKOUT_ACTION_REF}`) {
      throw new Error(`${label} checkout must use reviewed SHA ${CHECKOUT_ACTION_REF}`);
    }
  }
  for (const line of setupNodeLines) {
    if (line.trim().replace(/^-\s*/u, '') !== `uses: ${SETUP_NODE_ACTION_REF}`) {
      throw new Error(`${label} setup-node must use reviewed SHA ${SETUP_NODE_ACTION_REF}`);
    }
  }
  if (/^\s*node-version:\s*/mu.test(workflow)) {
    throw new Error(`${label} must not define a workflow-local node-version`);
  }
  const nodeVersionFileLines = matchingLines(
    workflow,
    /^\s*node-version-file:\s*package\.json\s*$/u,
  );
  if (nodeVersionFileLines.length !== setupNodeLines.length) {
    throw new Error(`${label} must use node-version-file: package.json for every setup-node step`);
  }
}

function parseJson(text, label) {
  try {
    return JSON.parse(text);
  } catch {
    throw new Error(`${label} must be valid JSON`);
  }
}

function assertRuntimePolicy(manifest, label) {
  if (manifest?.engines?.node !== NODE_VERSION_POLICY) {
    throw new Error(`${label} engines.node must equal ${NODE_VERSION_POLICY}`);
  }
  const runtime = manifest?.devEngines?.runtime;
  if (
    runtime?.name !== 'node' ||
    runtime?.version !== NODE_VERSION_POLICY ||
    runtime?.onFail !== 'error'
  ) {
    throw new Error(
      `${label} devEngines.runtime must fail closed on Node ${NODE_VERSION_POLICY}`,
    );
  }
}

function assertPackageToolchain(packageJson, packageLock) {
  const manifest = parseJson(packageJson, 'package.json');
  const lock = parseJson(packageLock, 'package-lock.json');
  const lockRoot = lock?.packages?.[''];
  if (manifest.version !== '0.3.0' || lock.version !== manifest.version) {
    throw new Error('package.json and package-lock.json versions must both equal 0.3.0');
  }
  if (lockRoot?.version !== manifest.version) {
    throw new Error('package-lock.json root version must match package.json');
  }
  assertRuntimePolicy(manifest, 'package.json');
  assertRuntimePolicy(lockRoot, 'package-lock.json root');
}

function assertDependabotActionsMaintenance(dependabotConfig) {
  assertIncludes(dependabotConfig, 'version: 2', 'Dependabot configuration');
  assertIncludes(
    dependabotConfig,
    'package-ecosystem: github-actions',
    'Dependabot configuration',
  );
  assertIncludes(dependabotConfig, 'directory: /', 'Dependabot configuration');
  assertIncludes(dependabotConfig, 'interval: weekly', 'Dependabot configuration');
}

function assertReleaseWorkflowPolicy(releaseWorkflow) {
  assertIncludes(
    releaseWorkflow,
    `default: ${RELEASE_TAG_POLICY}`,
    'Linux release workflow tag input',
  );
  assertIncludes(
    releaseWorkflow,
    `default: ${RELEASE_NAME_POLICY}`,
    'Linux release workflow name input',
  );
  assertIncludes(
    releaseWorkflow,
    'name: Validate release tag matches app version',
    'Linux release workflow',
  );
  assertIncludes(
    releaseWorkflow,
    'PACKAGE_VERSION=$(node -p "require(\'./package.json\').version")',
    'Linux release workflow version guard',
  );
  assertIncludes(
    releaseWorkflow,
    'EXPECTED_TAG="v${PACKAGE_VERSION}"',
    'Linux release workflow version guard',
  );
  assertIncludes(releaseWorkflow, 'draft: true', 'Linux release workflow');
  assertIncludes(releaseWorkflow, 'prerelease: true', 'Linux release workflow');
}

export function validateCiGateAlignment({
  ciWorkflow,
  releaseWorkflow,
  weeklyWorkflow,
  dependabotConfig,
  packageJson,
  packageLock,
  playwrightConfig,
}) {
  const ciLinuxJob = workflowJob(ciWorkflow, 'ci-linux', 'e2e-linux', 'CI workflow');
  assertCiTriggers(ciWorkflow);
  assertCommands(ciLinuxJob, STATIC_GATE_COMMANDS, 'CI ci-linux job');
  assertGuardedUnitCommand(ciWorkflow, 'CI workflow');
  assertGuardedUnitCommand(releaseWorkflow, 'Release workflow');
  assertIntegrationHeavyJob(ciWorkflow);
  assertGuardedIntegrationHeavyCommand(ciWorkflow, 'CI workflow');
  assertGuardedIntegrationHeavyCommand(releaseWorkflow, 'Release workflow', GUARDED_INTEGRATION_HEAVY_RELEASE_COMMAND);
  for (const [label, workflow] of [['CI workflow', ciWorkflow], ['Release workflow', releaseWorkflow]]) {
    if (workflow.includes(INTEGRATION_SLOW_COMMAND)) {
      throw new Error(`${label} must not run the slow cases (${INTEGRATION_SLOW_COMMAND}); they have their own workflow`);
    }
  }
  assertCodexAgentWorkflowJob(ciWorkflow);
  assertCiCanaryJob(ciWorkflow);
  assertCiSeamImpactRunner(ciWorkflow);

  assertCommands(releaseWorkflow, STATIC_GATE_COMMANDS, 'Linux release workflow');
  assertCommandsBefore(
    releaseWorkflow,
    STATIC_GATE_COMMANDS,
    PACKAGE_COMMAND,
    'Linux release workflow',
  );
  assertCanaryOrdering(releaseWorkflow, PACKAGE_COMMAND, 'Linux release workflow');
  assertNoPlaywrightRetries(playwrightConfig, [
    ['CI workflow', ciWorkflow],
    ['Linux release workflow', releaseWorkflow],
  ]);
  assertPackageToolchain(packageJson, packageLock);
  assertPinnedNodeWorkflow(ciWorkflow, 'CI workflow');
  assertPinnedNodeWorkflow(releaseWorkflow, 'Linux release workflow');
  assertPinnedNodeWorkflow(weeklyWorkflow, 'Weekly anti-regression workflow');
  assertDependabotActionsMaintenance(dependabotConfig);
  assertReleaseWorkflowPolicy(releaseWorkflow);

  return {
    staticGateCount: STATIC_GATE_COMMANDS.length,
    canaryCommand: CANARY_COMMAND,
  };
}

export function validateRepoCiGateAlignment({ rootDir = process.cwd() } = {}) {
  const heavyTestCount = validateIntegrationHeavyLane({
    heavyTests: INTEGRATION_HEAVY_TESTS,
    vitestConfig: readFileSync(path.join(rootDir, 'vitest.config.ts'), 'utf8'),
    heavyConfig: readFileSync(path.join(rootDir, 'vitest.integration-heavy.config.ts'), 'utf8'),
    slowTests: INTEGRATION_SLOW_TESTS,
    slowConfig: readFileSync(path.join(rootDir, 'vitest.integration-slow.config.ts'), 'utf8'),
    slowWorkflow: readFileSync(path.join(rootDir, '.github/workflows/integration-slow.yml'), 'utf8'),
    countMatches: (pattern) => countGlobMatches(rootDir, pattern),
  });
  const result = validateCiGateAlignment({
    ciWorkflow: readFileSync(path.join(rootDir, '.github/workflows/ci.yml'), 'utf8'),
    releaseWorkflow: readFileSync(
      path.join(rootDir, '.github/workflows/release-linux.yml'),
      'utf8',
    ),
    weeklyWorkflow: readFileSync(
      path.join(rootDir, '.github/workflows/weekly-anti-regression.yml'),
      'utf8',
    ),
    dependabotConfig: readFileSync(
      path.join(rootDir, '.github/dependabot.yml'),
      'utf8',
    ),
    packageJson: readFileSync(path.join(rootDir, 'package.json'), 'utf8'),
    packageLock: readFileSync(path.join(rootDir, 'package-lock.json'), 'utf8'),
    playwrightConfig: readFileSync(path.join(rootDir, 'playwright.config.ts'), 'utf8'),
  });
  return { ...result, heavyTestCount, slowTestCount: INTEGRATION_SLOW_TESTS.length };
}
