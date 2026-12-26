// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { readToolchain } from './install-node.mjs';
import { assertSupplyChain } from './ci-supply-chain-core.mjs';

export const STATIC_GATE_COMMANDS = [
  'npm run test:memory-protocol',
  'npm run test:codex-agent-workflow',
  'npm run test:ci-gate-alignment',
  'npm run test:seam-impact-selector',
  'npm run test:printer-migration',
  // DEAD-CODE-REMOVAL1 G5: no src/ file nothing reaches, no export nothing imports or uses (tools/dead-code-allowlist.json).
  'npm run test:dead-code',
  'npm run test:mathjson-coverage',
  'npm run test:clipboard-contract',
  'npm run test:app-identity',
  // TRUSTED-TYPES1: the web header is what tools/security-policy.mjs writes.
  'npm run test:security-policy-source',
  // OFFLINE1: the service worker's file rules and template.
  'npm run test:offline-app',
  'npm run test:desktop-version-file',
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

// OFFLINE1 spec §12: the only names allowed past the 7-day package-age rule (TypeScript 7 and its binaries).
export const PACKAGE_AGE_EXCLUSIONS = ['typescript', '@typescript/*'];
export const WEEKLY_AUDIT_COMMANDS = [
  'npm audit --audit-level=high',
  'cargo audit --file crates/Cargo.lock',
  'cargo audit --file src-tauri/Cargo.lock',
];

export const CANARY_COMMAND = 'npm run test:canaries:browser';
// TRUSTED-TYPES1 spec §4.4: the built app with its real policy enforced in Chromium, and the saved page offline.
export const SECURITY_POLICY_COMMAND = 'npm run test:security-policy';
// The Rust equation engine's loader against the real module, in Node and Chromium (W0C-1 PORT1): it needs the
// e2e job's browser and wasm32 toolchain.
export const EQUATION_ENGINE_COMMAND = 'npm run test:equation-engine';
// GUIDE7 design §5.9: every Guide browser spec runs in the e2e job's focused smoke, so a Guide example, link or
// control that breaks fails the pull request.
export const GUIDE_BROWSER_SPECS = [
  'e2e/guide-page.spec.ts',
  'e2e/guide6.spec.ts',
  'e2e/guide-reference3.spec.ts',
  'e2e/guide7-examples.spec.ts',
  'e2e/guide7-routes.spec.ts',
  'e2e/guide7-census.spec.ts',
  'e2e/guide8.spec.ts',
  'e2e/guide-symbols.spec.ts',
];
/** Every browser spec of the Equation page, in the same step (EQUATION-TIDY2, owner 2026-12-24). */
export const EQUATION_BROWSER_SPECS = [
  'e2e/new-equation.spec.ts',
  'e2e/new-equation-status.spec.ts',
  'e2e/new-equation-tidy.spec.ts',
  'e2e/new-equation-large.spec.ts',
];
export const FOCUSED_BROWSER_SMOKE_COMMAND =
  `npx playwright test e2e/history-persistence-parity.spec.ts ${[...GUIDE_BROWSER_SPECS, ...EQUATION_BROWSER_SPECS].join(' ')} --project=chromium`;
export const PACKAGE_COMMAND = 'npm run tauri:build';
export const SEAM_IMPACT_COMMAND = 'npm run seam:impact -- --github-event --run';
export const CODEX_AGENT_WORKFLOW_COMMAND = 'npm run test:codex-agent-workflow';
export const UNIT_CI_COMMAND = 'npm run test:unit:ci';
export const GUARDED_UNIT_CI_COMMAND =
  'timeout --signal=TERM --kill-after=30s 30m npm run test:unit:ci';
export const NODE_VERSION_POLICY = '26.x';
export const RELEASE_TAG_POLICY = 'v0.3.0';
export const RELEASE_NAME_POLICY = 'REZANOVA CAS v0.3.0';
export const CHECKOUT_ACTION_REF =
  'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1';
export const SETUP_NODE_ACTION_REF =
  'actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0';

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
  if (securityPolicyIndex(ciWorkflow) < canaryIndex) {
    throw new Error(`CI e2e-linux job must run ${SECURITY_POLICY_COMMAND} after ${CANARY_COMMAND}`);
  }
  const rest = ciWorkflow.slice(jobIndex + 1);
  const nextJob = rest.search(/^ {2}[\w-]+:\s*$/mu);
  assertGuideBrowserSpecs(nextJob < 0 ? rest : rest.slice(0, nextJob));
}

/** The e2e job's Playwright commands, read word by word, must name every Guide browser spec. */
function assertGuideBrowserSpecs(e2eJob) {
  const named = new Set(matchingLines(e2eJob, /^\s*(?:-\s*)?run:\s*npx playwright test\s/u)
    .flatMap((line) => line.trim().split(/\s+/u)));
  for (const spec of [...GUIDE_BROWSER_SPECS, ...EQUATION_BROWSER_SPECS]) {
    if (!named.has(spec)) throw new Error(`CI e2e-linux job must run ${spec} in its focused browser smoke`);
  }
}

/** Where the step is, or -1. The whole line is matched: `test:security-policy-source` is another command. */
function securityPolicyIndex(workflow) {
  return workflow.search(new RegExp(`run: ${SECURITY_POLICY_COMMAND}[ \\t]*$`, 'mu'));
}

function assertSecurityPolicyBefore(workflow, beforeCommand, label) {
  const policyIndex = securityPolicyIndex(workflow);
  const boundaryIndex = workflow.indexOf(`run: ${beforeCommand}`);
  if (policyIndex < 0 || boundaryIndex < 0 || policyIndex >= boundaryIndex) {
    throw new Error(`${label} must run ${SECURITY_POLICY_COMMAND} before ${beforeCommand}`);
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
  // OFFLINE1 spec §12: no checkout leaves the workflow's token in `.git/config` for later steps to read.
  const lines = workflow.split('\n');
  lines.forEach((line, index) => {
    if (!/\buses:\s*actions\/checkout@/u.test(line)) return;
    const step = [];
    for (let next = index + 1; next < lines.length && !/^\s*-\s/u.test(lines[next]); next += 1) {
      step.push(lines[next]);
    }
    if (!step.some((entry) => /^\s*persist-credentials:\s*false\s*$/u.test(entry))) {
      throw new Error(`${label} checkout must set persist-credentials: false`);
    }
  });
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
  // The Node rule is read from package.json, the copy npm enforces. npm drops the
  // lock file's own copy whenever it rewrites the lock, so the lock is not asked for it.
  assertRuntimePolicy(manifest, 'package.json');
}

// Spec §16: the Node that tools/install-node.mjs gives a session is inside the Node rule, and is
// pinned by hash for both machines the cloud containers come as.
const SESSION_NODE_MACHINES = ['linux-x64', 'linux-arm64'];

function assertNodeToolchain(nodeToolchain, nodeVersionFile) {
  const toolchain = readToolchain(nodeToolchain);
  const major = toolchain.version.split('.')[0];
  if (`${major}.x` !== NODE_VERSION_POLICY) {
    throw new Error(
      `tools/node-toolchain.json pins Node ${toolchain.version}, outside the ${NODE_VERSION_POLICY} rule`,
    );
  }
  for (const machine of SESSION_NODE_MACHINES) {
    if (!toolchain.sha256[machine]) {
      throw new Error(`tools/node-toolchain.json must pin a SHA-256 for ${machine}`);
    }
  }
  // The hosting build (Cloudflare) picks its own Node unless .node-version names one.
  const hosted = nodeVersionFile.trim();
  if (hosted !== toolchain.version) {
    throw new Error(
      `.node-version says ${hosted || 'nothing'}; tools/node-toolchain.json pins ${toolchain.version}`,
    );
  }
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
  // OFFLINE1 spec §12: npm and cargo are watched too, each with the 7-day wait.
  for (const ecosystem of ['github-actions', 'npm', 'cargo']) {
    const block = dependabotBlock(dependabotConfig, ecosystem);
    if (!/^\s*cooldown:\s*\n\s*default-days:\s*7\s*$/mu.test(block)) {
      throw new Error(`Dependabot configuration: ${ecosystem} must wait 7 days (cooldown default-days: 7)`);
    }
  }
  for (const directory of ['- /', '- /website', '- /crates', '- /src-tauri']) {
    assertIncludes(dependabotConfig, directory, 'Dependabot configuration');
  }
}

function dependabotBlock(dependabotConfig, ecosystem) {
  const blocks = dependabotConfig.split(/^\s*-\s*package-ecosystem:\s*/mu).slice(1);
  const block = blocks.find((entry) => entry.split('\n', 1)[0].trim() === ecosystem);
  if (block === undefined) {
    throw new Error(`Dependabot configuration is missing package-ecosystem: ${ecosystem}`);
  }
  return block;
}

// OFFLINE1 spec §12: npm resolves no version younger than 7 days, in the app and in the website.
function assertPackageAgeRule(npmrc, label) {
  if (!/^min-release-age=7$/mu.test(npmrc)) {
    throw new Error(`${label} must set min-release-age=7`);
  }
  const exclusions = matchingLines(npmrc, /^min-release-age-exclude\[\]=/u).map((line) =>
    line.slice(line.indexOf('=') + 1).trim(),
  );
  for (const exclusion of exclusions) {
    if (!PACKAGE_AGE_EXCLUSIONS.includes(exclusion)) {
      throw new Error(`${label} excludes ${exclusion} from the package-age rule; only ${PACKAGE_AGE_EXCLUSIONS.join(', ')} are listed`);
    }
  }
}

function assertWeeklyAudit(weeklyWorkflow) {
  for (const command of WEEKLY_AUDIT_COMMANDS) {
    assertIncludes(weeklyWorkflow, `run: ${command}`, 'Weekly anti-regression workflow');
  }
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
  npmrc,
  websiteNpmrc,
  nodeToolchain,
  nodeVersionFile,
  zizmorRequirements,
  fuzzManifest,
  fuzzToolchain,
  coreManifest,
}) {
  const ciLinuxJob = workflowJob(ciWorkflow, 'ci-linux', 'e2e-linux', 'CI workflow');
  assertCiTriggers(ciWorkflow);
  assertCommands(ciLinuxJob, STATIC_GATE_COMMANDS, 'CI ci-linux job');
  assertGuardedUnitCommand(ciWorkflow, 'CI workflow');
  assertGuardedUnitCommand(releaseWorkflow, 'Release workflow');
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
  assertSecurityPolicyBefore(releaseWorkflow, PACKAGE_COMMAND, 'Linux release workflow');
  assertNoPlaywrightRetries(playwrightConfig, [
    ['CI workflow', ciWorkflow],
    ['Linux release workflow', releaseWorkflow],
  ]);
  assertPackageToolchain(packageJson, packageLock);
  assertNodeToolchain(nodeToolchain, nodeVersionFile);
  assertPinnedNodeWorkflow(ciWorkflow, 'CI workflow');
  assertPinnedNodeWorkflow(releaseWorkflow, 'Linux release workflow');
  assertPinnedNodeWorkflow(weeklyWorkflow, 'Weekly anti-regression workflow');
  assertDependabotActionsMaintenance(dependabotConfig);
  assertPackageAgeRule(npmrc, '.npmrc');
  assertPackageAgeRule(websiteNpmrc, 'website/.npmrc');
  assertWeeklyAudit(weeklyWorkflow);
  assertReleaseWorkflowPolicy(releaseWorkflow);
  // TRUSTED-TYPES1 spec §4.5, §4.7: release evidence, registry signatures, the workflow checker.
  assertSupplyChain({
    ciWorkflow, releaseWorkflow, weeklyWorkflow, zizmorRequirements, packageCommand: PACKAGE_COMMAND,
    fuzzManifest, fuzzToolchain, coreManifest, dependabotConfig,
  });

  return {
    staticGateCount: STATIC_GATE_COMMANDS.length,
    canaryCommand: CANARY_COMMAND,
  };
}

export function validateRepoCiGateAlignment({ rootDir = process.cwd() } = {}) {
  return validateCiGateAlignment({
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
    npmrc: readFileSync(path.join(rootDir, '.npmrc'), 'utf8'),
    websiteNpmrc: readFileSync(path.join(rootDir, 'website/.npmrc'), 'utf8'),
    nodeToolchain: readFileSync(path.join(rootDir, 'tools/node-toolchain.json'), 'utf8'),
    nodeVersionFile: readFileSync(path.join(rootDir, '.node-version'), 'utf8'),
    zizmorRequirements: readFileSync(path.join(rootDir, 'tools/zizmor-requirements.txt'), 'utf8'),
    fuzzManifest: readFileSync(path.join(rootDir, 'fuzz/Cargo.toml'), 'utf8'),
    fuzzToolchain: readFileSync(path.join(rootDir, 'fuzz/rust-toolchain.toml'), 'utf8'),
    coreManifest: readFileSync(path.join(rootDir, 'crates/Cargo.toml'), 'utf8'),
  });
}
