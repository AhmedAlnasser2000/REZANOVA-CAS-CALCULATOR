// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { CRATES_DIR, crateDirs, dependencyLines } from './rust-core-policy-core.mjs';

/**
 * Workspace-scoped verification of the Rust core (owner, 2026-12-10, PORT4 G6; AGENTS.md "Resource-Safe Verification
 * Policy"): `npm run test:rust-core` checks only the crates a change touches and the crates that depend on them. A
 * shared crate (big integers, contract, display, input, and any later shared one) therefore runs its dependents, an
 * isolated one runs alone. `--all` runs every step (the pull request's CI); `--print-scope` shows the selection and
 * stops; `--base <ref>` compares with that ref instead of the merge base with origin/main.
 *
 * The runner's step list is not edited: each step is classified here.
 * - rustc, `cargo fmt` and the policy checks always run (seconds).
 * - A cargo step over `--workspace` gets one `-p` per crate in scope.
 * - A cargo step with `-p` lists keeps the crates in scope and is skipped when none is left.
 * - A node step belongs to the crate whose WebAssembly file it reads, or to the crate its script checks
 *   (`EXTERNAL_INPUTS`).
 * - An unknown step always runs and is named, so an unclassified check is never lost.
 */

/** Files outside `crates/` that a crate's checks read: a change to one puts its crates in scope. */
export const EXTERNAL_INPUTS = {
  'benchmarks/core/': ['rezanova-bench'],
  'tools/core-bench.test.mjs': ['rezanova-bench'],
  'tools/core-bench-core.mjs': ['rezanova-bench'],
  'benchmarks/equation/': ['rezanova-equation'],
  'tools/equation-parity/corpus.json': ['rezanova-input'],
  'tools/input-wasm-check.mjs': ['rezanova-input-wasm'],
  'tools/bigint-wasm-check.mjs': ['rezanova-bigint-check'],
  'tools/numerics-wasm-check.mjs': ['rezanova-numerics-check'],
  'tools/primes-wasm-check.mjs': ['rezanova-primes-check'],
  'tools/integration-port/wasm-parity.mjs': ['rezanova-integration-wasm'],
  'tools/equation-port/wasm-parity.mjs': ['rezanova-equation-wasm'],
  'tools/graph-kernel-parity.mjs': ['rezanova-graph-wasm'],
  'tools/graph-kernel-modules.mjs': ['rezanova-graph'],
  'tools/graph-kernel-rules.test.mjs': ['rezanova-graph'],
  'tools/graph-kernel-rules-core.mjs': ['rezanova-graph'],
};

/** Files whose change can affect every crate's checks: the workspace's own files, the runner and the build helpers. */
export const INFRASTRUCTURE = ['crates/Cargo.toml', 'crates/Cargo.lock', 'crates/rust-toolchain.toml', 'crates/rustfmt.toml', 'crates/clippy.toml', 'crates/.cargo/', 'tools/run-rust-core.mjs', 'tools/rust-core-steps.mjs', 'tools/rust-core-scope.mjs', 'tools/rust-core-scope.test.mjs', 'tools/wasm-builds.mjs'];

const isInfrastructure = (file) => INFRASTRUCTURE.some((f) => file === f || (f.endsWith('/') && file.startsWith(f)));

/** Steps that always run: the policy and its tests (seconds, the whole workspace). */
export const ALWAYS_SCRIPTS = ['tools/rust-core-policy.mjs', 'tools/rust-core-policy.test.mjs', 'tools/rust-core-scope.test.mjs', 'tools/rust-core-gate.test.mjs'];

/** Each crate's package name and the `rezanova-*` crates it depends on (normal, dev and build dependencies). */
export function crateGraph(rootDir) {
  const graph = new Map();
  for (const dir of crateDirs(rootDir)) {
    const toml = readFileSync(path.join(rootDir, CRATES_DIR, dir, 'Cargo.toml'), 'utf8');
    const name = /^\[package\][^[]*?^name\s*=\s*"([^"]+)"/msu.exec(toml)?.[1] ?? dir;
    const deps = new Set();
    for (const line of dependencyLines(toml)) {
      const dep = /^(rezanova-[a-z0-9-]+)\s*=/u.exec(line)?.[1];
      if (dep) deps.add(dep);
    }
    graph.set(name, { dir, deps });
  }
  return graph;
}

/** The crates given and every crate that depends on one of them, directly or not. */
export function withDependents(graph, crates) {
  const scope = new Set([...crates].filter((c) => graph.has(c)));
  for (let grew = true; grew; ) {
    grew = false;
    for (const [name, { deps }] of graph) {
      if (!scope.has(name) && [...deps].some((d) => scope.has(d))) {
        scope.add(name);
        grew = true;
      }
    }
  }
  return scope;
}

/** The TypeScript module that loads each built engine in Node, by the engine's crate: the unit and UI tests reach it there. */
export const NODE_LOADERS = {
  'rezanova-input-wasm': 'src/lib/input-language/binder-node.ts',
  'rezanova-integration-wasm': 'src/lib/calculus/new-integration/engine-node.ts',
  'rezanova-equation-wasm': 'src/lib/new-equation/engine-node.ts',
};

/**
 * The loaders of the engines that changed files rebuild. A test that uses a built engine imports its loader and not the
 * Rust source, so `test:affected` adds the tests related to these files (EQUATION-TIDY2 part 5: the golden texts held
 * Equation answers that a change in Rust had altered, and no import leads from Rust to them).
 */
export function changedLoaders(graph, files) {
  const { all, crates } = crateTouches(graph, files.filter((f) => f.startsWith(`${CRATES_DIR}/`) || f === 'tools/wasm-builds.mjs'));
  const scope = withDependents(graph, all ? graph.keys() : crates);
  return Object.entries(NODE_LOADERS).filter(([crate]) => scope.has(crate)).map(([, loader]) => loader);
}

/** What changed files touch: `{ all, crates, reasons }`, `all` when a workspace-wide file changed. */
export function crateTouches(graph, files) {
  const byDir = new Map([...graph].map(([name, { dir }]) => [dir, name]));
  const crates = new Set();
  const reasons = [];
  let all = false;
  for (const file of files) {
    if (isInfrastructure(file)) {
      all = true;
      reasons.push(`${file} is workspace-wide`);
      continue;
    }
    const crate = file.startsWith(`${CRATES_DIR}/`) ? byDir.get(file.split('/')[1]) : undefined;
    if (crate) {
      crates.add(crate);
      continue;
    }
    for (const [prefix, owners] of Object.entries(EXTERNAL_INPUTS)) {
      if (file === prefix || (prefix.endsWith('/') && file.startsWith(prefix))) {
        for (const owner of owners) if (graph.has(owner)) crates.add(owner);
        reasons.push(`${file} is read by ${owners.join(', ')}`);
      }
    }
  }
  return { all, crates, reasons };
}

const crateOfWasm = (arg) => /([a-z0-9_]+)\.wasm$/u.exec(arg)?.[1].replaceAll('_', '-');

/** Cargo's own arguments: those before `--`, after which come the test binaries' arguments. */
const cargoArgs = (args) => (args.includes('--') ? args.slice(0, args.indexOf('--')) : args);

/**
 * A step's place in the scope: `{ kind: 'always' | 'workspace' | 'packages' | 'crate' | 'unknown', crates }`; a
 * workspace step also names the crates it leaves out with `--exclude` (`excluded`).
 */
export function classifyStep([, command, args]) {
  if (command === 'rustc') return { kind: 'always', crates: [] };
  if (command === 'cargo') {
    if (args[0] === 'fmt') return { kind: 'always', crates: [] };
    const own = cargoArgs(args);
    if (own.includes('--workspace')) return { kind: 'workspace', crates: [], excluded: own.flatMap((a, i) => (own[i - 1] === '--exclude' ? [a] : [])) };
    const packages = args.flatMap((a, i) => (args[i - 1] === '-p' ? [a] : []));
    return packages.length > 0 ? { kind: 'packages', crates: packages } : { kind: 'unknown', crates: [] };
  }
  const scripts = args.filter((a) => typeof a === 'string' && a.endsWith('.mjs')).map((a) => a.replace(/^\.\//u, ''));
  if (scripts.some((s) => ALWAYS_SCRIPTS.includes(s))) return { kind: 'always', crates: [] };
  const wasm = args.map(crateOfWasm).filter(Boolean);
  if (wasm.length > 0) return { kind: 'crate', crates: wasm };
  const owners = scripts.flatMap((s) => EXTERNAL_INPUTS[s] ?? []);
  return owners.length > 0 ? { kind: 'crate', crates: owners } : { kind: 'unknown', crates: [] };
}

/** The step with its packages narrowed to `scope`, or `null` when nothing of it is in scope. */
export function scopeStep(step, scope) {
  const [name, command, args, ...rest] = step;
  const { kind, crates, excluded } = classifyStep(step);
  if (kind === 'always' || kind === 'unknown') return step;
  if (kind === 'crate') return crates.some((c) => scope.has(c)) ? step : null;
  if (kind === 'workspace') {
    // `--workspace` becomes one `-p` per crate in scope; `--exclude` (valid only with `--workspace`) drops its crate.
    const packages = [...scope].filter((c) => !excluded.includes(c)).sort();
    if (packages.length === 0) return null;
    const own = cargoArgs(args);
    const narrowed = [];
    for (let i = 0; i < own.length; i += 1) {
      if (own[i] === '--exclude') i += 1;
      else if (own[i] === '--workspace') narrowed.push(...packages.flatMap((c) => ['-p', c]));
      else narrowed.push(own[i]);
    }
    return [name, command, [...narrowed, ...args.slice(own.length)], ...rest];
  }
  const kept = [];
  for (let i = 0; i < args.length; i += 1) {
    if (args[i] === '-p') {
      if (scope.has(args[i + 1])) kept.push('-p', args[i + 1]);
      i += 1;
    } else kept.push(args[i]);
  }
  return kept.includes('-p') ? [name, command, kept, ...rest] : null;
}

function git(rootDir, args) {
  return execFileSync('git', args, { cwd: rootDir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

/** Files changed against `base` (committed and not), plus untracked files git does not ignore. */
export function changedFiles(rootDir, base) {
  const tracked = git(rootDir, ['diff', '--name-only', base]).split('\n');
  const untracked = git(rootDir, ['ls-files', '--others', '--exclude-standard']).split('\n');
  return [...new Set([...tracked, ...untracked].filter(Boolean))].sort();
}

/** Reads `--all`, `--print-scope`, `--base <ref>` and `--part <worker>`. */
export function parseArgs(argv) {
  const options = { all: false, print: false, base: null, part: null };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--all') options.all = true;
    else if (argv[i] === '--print-scope') options.print = true;
    else if (argv[i] === '--base' && argv[i + 1]) options.base = argv[(i += 1)];
    else if (argv[i] === '--part' && argv[i + 1]) options.part = argv[(i += 1)];
    else throw new Error(`unknown option ${argv[i]} (use --all, --print-scope, --base <ref> or --part <worker>)`);
  }
  return options;
}

/**
 * The plan for one run: the steps to run (scope tests first), the skipped ones, and the scope with its reasons. With
 * `--part`, only that CI worker's steps are considered (`parts` lists the workers, `partOf` names a step's worker).
 */
export function planRun({ rootDir, steps: allSteps, argv, scopeTestStep, parts = [], partOf = () => undefined }) {
  const options = parseArgs(argv);
  if (options.part !== null && !parts.includes(options.part)) throw new Error(`--part takes ${parts.join(', ') || 'no worker'}, not ${options.part}`);
  const mine = (step) => options.part === null || partOf(step[0]) === options.part;
  const steps = allSteps.filter(mine);
  const first = mine(scopeTestStep) ? [scopeTestStep] : [];
  const graph = crateGraph(rootDir);
  if (options.all) return { options, all: true, scope: new Set(graph.keys()), reasons: ['--all'], run: [...first, ...steps], skipped: [], unknown: [] };
  let base = options.base;
  if (!base) {
    try {
      base = git(rootDir, ['merge-base', 'HEAD', 'origin/main']).trim();
    } catch {
      throw new Error('no origin/main to compare with: pass --base <ref>, or --all for every check');
    }
  }
  const touches = crateTouches(graph, changedFiles(rootDir, base));
  const scope = touches.all ? new Set(graph.keys()) : withDependents(graph, touches.crates);
  const run = [...first];
  const skipped = [];
  const unknown = [];
  for (const step of steps) {
    const scoped = touches.all ? step : scopeStep(step, scope);
    if (scoped === null) skipped.push(step[0]);
    else {
      run.push(scoped);
      if (classifyStep(step).kind === 'unknown') unknown.push(step[0]);
    }
  }
  return { options, base, all: touches.all, scope, reasons: touches.reasons, direct: touches.crates, run, skipped, unknown };
}

/** The plan in a few lines, printed before the run. */
export function describePlan(plan) {
  const lines = [];
  const worker = plan.options.part ? ` CI worker ${plan.options.part} only (${plan.run.length} steps).` : '';
  if (plan.options.all) lines.push(`Rust core: every check (--all).${worker}`);
  else {
    lines.push(`Rust core: checks scoped to the change against ${plan.base.slice(0, 12)} (owner, 2026-12-10; --all for every check).${worker}`);
    if (plan.all) lines.push(`  every crate: ${plan.reasons.filter((r) => r.endsWith('workspace-wide')).join('; ')}`);
    else {
      lines.push(`  changed crates: ${[...plan.direct].sort().join(', ') || 'none'}`);
      lines.push(`  in scope (with their dependents): ${[...plan.scope].sort().join(', ') || 'none'}`);
    }
    lines.push(`  steps: ${plan.run.length} to run, ${plan.skipped.length} skipped`);
    if (plan.unknown.length > 0) lines.push(`  unclassified, run anyway: ${plan.unknown.join('; ')}`);
  }
  return lines.join('\n');
}
