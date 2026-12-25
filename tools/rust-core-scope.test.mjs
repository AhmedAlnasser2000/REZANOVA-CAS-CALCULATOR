// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { ALWAYS_SCRIPTS, EXTERNAL_INPUTS, NODE_LOADERS, changedLoaders, classifyStep, crateGraph, crateTouches, parseArgs, planRun, scopeStep, withDependents } from './rust-core-scope.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const graph = crateGraph(root);
const has = (name) => graph.has(name);

test('an isolated crate runs alone with its own wrapper, a shared crate runs its dependents', () => {
  if (has('rezanova-integration')) {
    const scope = withDependents(graph, ['rezanova-integration']);
    assert.ok(scope.has('rezanova-integration'));
    assert.ok(!scope.has('rezanova-equation') && !scope.has('rezanova-input') && !scope.has('rezanova-bigint'));
    for (const name of scope) assert.ok(name.startsWith('rezanova-integration'), name);
  }
  if (has('rezanova-input')) {
    const scope = withDependents(graph, ['rezanova-input']);
    for (const name of ['rezanova-input', 'rezanova-input-wasm', 'rezanova-integration']) if (has(name)) assert.ok(scope.has(name), name);
    assert.ok(!scope.has('rezanova-equation'));
  }
  assert.deepEqual([...withDependents(graph, ['rezanova-bigint'])].sort(), [...graph.keys()].filter((n) => !['rezanova-contract', 'rezanova-alloc'].includes(n)).sort());
  if (has('rezanova-alloc')) {
    assert.deepEqual([...withDependents(graph, ['rezanova-alloc'])].sort(), ['rezanova-alloc', 'rezanova-bench', 'rezanova-equation-wasm', 'rezanova-integration-wasm']);
  }
});

test('changed files map to crates, workspace files to every crate, other files to none', () => {
  const t = (files) => crateTouches(graph, files);
  assert.deepEqual([...t(['crates/rezanova-integration/src/pell.rs']).crates], ['rezanova-integration']);
  assert.equal(t(['crates/rezanova-integration/src/pell.rs']).all, false);
  for (const file of ['crates/Cargo.lock', 'crates/Cargo.toml', 'crates/rust-toolchain.toml', 'tools/run-rust-core.mjs', 'tools/rust-core-steps.mjs', 'tools/rust-core-scope.mjs']) {
    assert.equal(t([file]).all, true, file);
  }
  for (const file of ['crates/README.md', 'docs/architecture/calculus/integration-port4-spec.md', 'src/App.tsx', '.memory/decisions.md']) {
    const touch = t([file]);
    assert.equal(touch.all, false, file);
    assert.equal(touch.crates.size, 0, file);
  }
  if (has('rezanova-bench')) assert.deepEqual([...t(['benchmarks/core/cases.json']).crates], ['rezanova-bench']);
  if (has('rezanova-input')) assert.deepEqual([...t(['tools/equation-parity/corpus.json']).crates], ['rezanova-input']);
});

test('steps are narrowed to the scope, skipped outside it, and unknown ones always run', () => {
  const scope = new Set(['rezanova-integration', 'rezanova-integration-wasm']);
  const step = (args, command = 'cargo') => ['name', command, args, '/crates'];
  assert.deepEqual(scopeStep(step(['clippy', '--workspace', '--', '-D', 'warnings']), scope)[2], ['clippy', '-p', 'rezanova-integration', '-p', 'rezanova-integration-wasm', '--', '-D', 'warnings']);
  assert.deepEqual(scopeStep(step(['test', '-p', 'rezanova-bigint', '-p', 'rezanova-integration', '--features', 'rezanova-bigint/limb32']), scope)[2], ['test', '-p', 'rezanova-integration', '--features', 'rezanova-bigint/limb32']);
  assert.equal(scopeStep(step(['test', '--release', '-p', 'rezanova-bigint', '--', '--include-ignored']), scope), null);
  assert.equal(scopeStep(step(['tools/bigint-wasm-check.mjs', '/x/release/rezanova_bigint_check.wasm'], 'node'), scope), null);
  assert.ok(scopeStep(step(['tools/integration-port/wasm-parity.mjs', '--product', '/x/release/rezanova_integration_wasm.wasm'], 'node'), scope));
  assert.ok(scopeStep(step(['fmt', '--all', '--check']), scope));
  assert.ok(scopeStep(step(['--version'], 'rustc'), scope));
  assert.equal(classifyStep(step(['tools/something-new.mjs'], 'node')).kind, 'unknown');
  assert.ok(scopeStep(step(['tools/something-new.mjs'], 'node'), scope));
  assert.equal(scopeStep(step(['test', '--workspace']), new Set()), null);
});

test('a workspace step leaves out its --exclude crates, and test-binary arguments after -- are kept', () => {
  const step = (args) => ['name', 'cargo', args, '/crates'];
  const both = ['--exclude', 'rezanova-integration', '--exclude', 'rezanova-integration-wasm'];
  assert.deepEqual(classifyStep(step(['test', '--workspace', ...both])).excluded, ['rezanova-integration', 'rezanova-integration-wasm']);
  // Only the excluded crates in scope: nothing is left, so the step is skipped.
  assert.equal(scopeStep(step(['test', '--workspace', ...both]), new Set(['rezanova-integration', 'rezanova-integration-wasm'])), null);
  // Other crates stay, each with its own -p, and no --exclude survives (cargo accepts it only with --workspace).
  assert.deepEqual(scopeStep(step(['test', '--workspace', ...both]), new Set(['rezanova-integration', 'rezanova-bigint', 'rezanova-graph']))[2], ['test', '-p', 'rezanova-bigint', '-p', 'rezanova-graph']);
  assert.deepEqual(scopeStep(step(['clippy', '--workspace', '--exclude', 'rezanova-bench', '--', '-D', 'warnings', '--exclude']), new Set(['rezanova-bench', 'rezanova-input']))[2], ['clippy', '-p', 'rezanova-input', '--', '-D', 'warnings', '--exclude']);
  assert.deepEqual(classifyStep(step(['clippy', '--workspace', '--', '-D', 'warnings'])).excluded, []);
});

test('options', () => {
  assert.deepEqual(parseArgs([]), { all: false, print: false, base: null, part: null });
  assert.deepEqual(parseArgs(['--all', '--print-scope', '--base', 'abc', '--part', 'wasm-simd']), { all: true, print: true, base: 'abc', part: 'wasm-simd' });
  assert.throws(() => parseArgs(['--everything']));
  assert.throws(() => parseArgs(['--part']));
});

/** Every `.rs` file of a crate, with the crate's package name. */
function rustFiles() {
  const out = [];
  for (const [name, { dir }] of graph) {
    const walk = (d) => {
      for (const entry of readdirSync(d)) {
        const full = path.join(d, entry);
        if (statSync(full).isDirectory()) walk(full);
        else if (entry.endsWith('.rs')) out.push([name, full]);
      }
    };
    walk(path.join(root, 'crates', dir));
  }
  return out;
}

test('guard: every file outside crates/ that a crate reads is listed in EXTERNAL_INPUTS', () => {
  const crateDirsSet = new Set([...graph.values()].map(({ dir }) => dir));
  const missing = [];
  for (const [name, file] of rustFiles()) {
    for (const [, tail] of readFileSync(file, 'utf8').matchAll(/(?:\.\.\/)+([A-Za-z0-9_][^"{}\s)]*)/gu)) {
      const top = tail.split('/')[0];
      if (crateDirsSet.has(top) || top === 'src' || top === 'tests' || top === 'crates' || !tail.includes('/')) continue;
      const covered = Object.entries(EXTERNAL_INPUTS).some(([prefix, owners]) => owners.includes(name) && (tail === prefix || (prefix.endsWith('/') && tail.startsWith(prefix))));
      if (!covered) missing.push(`${path.relative(root, file)} reads ${tail}`);
    }
  }
  assert.deepEqual(missing, []);
});

test('--part keeps one worker\'s steps, its scope tests only on their worker, and refuses an unknown worker', () => {
  const step = (name) => [name, 'rustc', ['--version'], '/crates'];
  const parts = ['a', 'b'];
  const partOf = (name) => ({ 'scope tests': 'a', one: 'a', two: 'b', three: 'b' })[name];
  const plan = (argv) => planRun({ rootDir: root, steps: [step('one'), step('two'), step('three')], argv, scopeTestStep: step('scope tests'), parts, partOf });
  assert.deepEqual(plan(['--all']).run.map((s) => s[0]), ['scope tests', 'one', 'two', 'three']);
  assert.deepEqual(plan(['--all', '--part', 'a']).run.map((s) => s[0]), ['scope tests', 'one']);
  assert.deepEqual(plan(['--all', '--part', 'b']).run.map((s) => s[0]), ['two', 'three']);
  assert.throws(() => plan(['--all', '--part', 'c']), /--part takes a, b/u);
});

test('guard: every script the runner calls is classified', () => {
  const runner = readFileSync(path.join(root, 'tools/rust-core-steps.mjs'), 'utf8');
  const scripts = [...new Set([...runner.matchAll(/'(tools\/[A-Za-z0-9_./-]+\.mjs)'/gu)].map((m) => m[1]))];
  const unclassified = scripts.filter((s) => !ALWAYS_SCRIPTS.includes(s) && !EXTERNAL_INPUTS[s]);
  assert.deepEqual(unclassified, []);
});

test('a change in Rust names the loader of every engine it rebuilds, for the tests that use the built engine', () => {
  const { 'rezanova-input-wasm': input, 'rezanova-integration-wasm': integration, 'rezanova-equation-wasm': equation } = NODE_LOADERS;
  for (const [crate, loader] of Object.entries(NODE_LOADERS)) {
    if (!has(crate)) continue;
    // The loader reads this engine's module, so a renamed file or crate cannot leave the table behind.
    const source = readFileSync(path.join(root, loader), 'utf8');
    assert.match(source, new RegExp(`${crate.replace(/-wasm$/u, '')}[a-z-]*\\.wasm`, 'u'), `${loader} loads ${crate}`);
  }
  assert.deepEqual(changedLoaders(graph, ['crates/rezanova-equation/src/result.rs']), [equation]);
  assert.deepEqual(changedLoaders(graph, ['crates/rezanova-integration/src/lib.rs']), [integration]);
  assert.deepEqual(changedLoaders(graph, ['crates/rezanova-bigint/src/lib.rs']), [input, integration, equation]);
  assert.deepEqual(changedLoaders(graph, ['crates/Cargo.lock']), [input, integration, equation]);
  // TypeScript and recorded files rebuild no engine: Vitest's own selection covers them.
  assert.deepEqual(changedLoaders(graph, ['src/lib/new-equation/types.ts', 'benchmarks/equation/cases.jsonl', 'docs/a.md']), []);
});
