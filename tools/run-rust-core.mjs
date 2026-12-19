#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Runs every check of the Rust core (W0A-1 BIGINT1, W0A-2 SPIKE1, W0A-3 BIGINT2, W0A-4 INPUT1, PORT1, GRAPH-KERNEL1 K1) in order, inside crates/ so its pinned toolchain
// applies: policy (with the float rule of Graphing's kernel), the module rule of Graphing's kernel, formatting, clippy (64-bit digits, forced 32-bit digits, the WebAssembly target), native tests for
// both digit sizes (Integration's, with its frozen vectors and records, optimized: RUST-CI-PERFORMANCE1 G2), the
// WebAssembly release builds, the comparison with JavaScript's BigInt, the input
// language module's check, Integration's module (PORT1 G5: the product module's exports, then a test-only harness
// build's parity with TypeScript and native), Equation's module (W0C-1 PORT1: the same, plus the memory stop and a
// crash typed) and Graphing's module (GRAPH-KERNEL1 K1 G3 to G7a: the product module's exports, its scripted
// session and the corpus of the repository's formulas answered as natively, then a test-only harness
// build whose replays of the rounding, the intervals and the tapes return the digests pinned natively), for both WebAssembly builds (plain and SIMD,
// W0A-3 part 2c). Timing never runs here.
import { spawnSync } from 'node:child_process';
import { buildEnv, crates, harnessEnv, harnessFile, root, wasmFile } from './wasm-builds.mjs';
import { describePlan, planRun } from './rust-core-scope.mjs';

const node = process.execPath;
const simd = buildEnv('simd');
const harness = harnessEnv('plain'), harnessSimd = harnessEnv('simd');
const WASM_BUILD = ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-bigint-check', '-p', 'rezanova-spike', '-p', 'rezanova-input-wasm', '-p', 'rezanova-integration-wasm', '-p', 'rezanova-equation-wasm', '-p', 'rezanova-graph-wasm', '--lib'];
// Integration's test-only harness module (PORT1 G5), built into its own target directory.
const HARNESS_BUILD = ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-integration-wasm', '--lib', '--features', 'harness'];
const PARITY = 'tools/integration-port/wasm-parity.mjs';
// Equation's test-only harness module (W0C-1 PORT1), built into the same harness directory.
const EQUATION_HARNESS_BUILD = ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-equation-wasm', '--lib', '--features', 'harness'];
const EQUATION_PARITY = 'tools/equation-port/wasm-parity.mjs';
// Graphing's test-only harness module (GRAPH-KERNEL1 K1 G3 to G5): the rounding, interval and tape replays, built into the same harness directory.
const GRAPH_HARNESS_BUILD = ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-graph-wasm', '--lib', '--features', 'harness'];
const GRAPH_PARITY = 'tools/graph-kernel-parity.mjs';

// The fast tiers' integration tests (W0A-3 BIGINT2): their large sizes are ignored unoptimized and run here.
const FAST_TESTS = ['--test', 'fast_mul', '--test', 'fast_div', '--test', 'fast_gcd', '--test', 'fast_radix'];
// Graphing's kernel (GRAPH-KERNEL1 K1): its ordinary tests take a small fixed set of generated cases; the large sets are
// marked ignored and run optimized in their own two steps below.
// Equation's slow responses (W0C-1 PORT3, tests/vectors/responses-slow.tsv) run in no lane until their gate (spec §13).
// Equation's parity vectors run optimised, with overflow checks and debug assertions (the `vectors` profile, W0C-1 PORT4,
// spec §14); the unoptimised lanes run the unit tests. The unit tests too heavy unoptimised (ignored there, such as the
// 13-factor zero product) run here with the vectors (user, 2026-12-09).
// W1b: the Equation benchmark (tests/benchmark.rs) runs with them; its cases over 10 s run weekly instead.
const EQUATION_VECTORS = ['test', '--profile', 'vectors', '-p', 'rezanova-equation', '--lib', '--test', 'vectors', '--test', 'benchmark'];
const VECTORS_ONLY = ['--', '--ignored', '--skip', 'slow_'];
// Integration's native tests run optimized, with overflow checks and debug assertions (the `vectors` profile), and
// leave the unoptimised steps (RUST-CI-PERFORMANCE1 G2, owner 2026-12-19): the same 541 tests and 24 ignored at each
// digit size, in 12.4 minutes for both on four cores instead of 104 minutes on CI. Ignored tests stay ignored.
const INTEGRATION_CRATES = ['rezanova-integration', 'rezanova-integration-wasm'];
const INTEGRATION_TESTS = ['test', '--profile', 'vectors', ...INTEGRATION_CRATES.flatMap((c) => ['-p', c])];
const steps = [
  ['policy tests', node, ['--test', 'tools/rust-core-policy.test.mjs'], root],
  ['policy', node, ['tools/rust-core-policy.mjs'], root],
  ['Graphing kernel rules tests', node, ['--test', 'tools/graph-kernel-rules.test.mjs'], root],
  ['Graphing kernel modules', node, ['tools/graph-kernel-modules.mjs'], root],
  ['toolchain', 'rustc', ['--version'], crates],
  ['format', 'cargo', ['fmt', '--all', '--check'], crates],
  ['clippy (64-bit digits)', 'cargo', ['clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'], crates],
  ['clippy (32-bit digits)', 'cargo', ['clippy', '--workspace', '--all-targets', '--features', 'rezanova-bigint/limb32', '--', '-D', 'warnings'], crates],
  ['clippy (wasm32)', 'cargo', ['clippy', '--workspace', '--target', 'wasm32-unknown-unknown', '--', '-D', 'warnings'], crates],
  ['clippy (wasm32 SIMD)', 'cargo', ['clippy', '--workspace', '--target', 'wasm32-unknown-unknown', '--', '-D', 'warnings'], crates, simd],
  ['tests (64-bit digits)', 'cargo', ['test', '--workspace', ...INTEGRATION_CRATES.flatMap((c) => ['--exclude', c])], crates],
  ['tests (32-bit digits)', 'cargo', ['test', '-p', 'rezanova-bigint', '-p', 'rezanova-contract', '-p', 'rezanova-display', '-p', 'rezanova-equation', '-p', 'rezanova-equation-wasm', '-p', 'rezanova-graph', '-p', 'rezanova-graph-wasm', '-p', 'rezanova-input', '-p', 'rezanova-input-wasm', '-p', 'rezanova-spike', '--features', 'rezanova-bigint/limb32'], crates],
  ['Integration tests, optimized (64-bit digits)', 'cargo', INTEGRATION_TESTS, crates],
  ['Integration tests, optimized (32-bit digits)', 'cargo', [...INTEGRATION_TESTS, '--features', 'rezanova-bigint/limb32'], crates],
  ['Equation vectors, optimized (64-bit digits)', 'cargo', [...EQUATION_VECTORS, ...VECTORS_ONLY], crates],
  ['Equation vectors, optimized (32-bit digits)', 'cargo', [...EQUATION_VECTORS, '--features', 'rezanova-bigint/limb32', ...VECTORS_ONLY], crates],
  ['fast tiers, optimized (64-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-bigint', ...FAST_TESTS, '--', '--include-ignored'], crates],
  ['fast tiers, optimized (32-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-bigint', ...FAST_TESTS, '--features', 'limb32', '--', '--include-ignored'], crates],
  ["Graphing's kernel, large generated sets, optimized (64-bit digits)", 'cargo', ['test', '--release', '-p', 'rezanova-graph', '--', '--include-ignored'], crates],
  ["Graphing's kernel, large generated sets, optimized (32-bit digits)", 'cargo', ['test', '--release', '-p', 'rezanova-graph', '--features', 'rezanova-bigint/limb32', '--', '--include-ignored'], crates],
  ['WebAssembly build', 'cargo', WASM_BUILD, crates],
  ['WebAssembly vs BigInt', node, ['tools/bigint-wasm-check.mjs', wasmFile('rezanova_bigint_check', 'plain')], root],
  ['input language module', node, ['tools/input-wasm-check.mjs', wasmFile('rezanova_input_wasm', 'plain')], root],
  ['Integration module, product exports', node, [PARITY, '--product', wasmFile('rezanova_integration_wasm', 'plain')], root],
  ['Integration harness build', 'cargo', HARNESS_BUILD, crates, harness],
  ['Integration module parity', node, [PARITY, harnessFile('rezanova_integration_wasm', 'plain')], root],
  ['Equation module, product exports', node, [EQUATION_PARITY, '--product', wasmFile('rezanova_equation_wasm', 'plain')], root],
  ['Equation harness build', 'cargo', EQUATION_HARNESS_BUILD, crates, harness],
  ['Equation module parity', node, [EQUATION_PARITY, harnessFile('rezanova_equation_wasm', 'plain')], root],
  ['Graphing module, product exports and session', node, [GRAPH_PARITY, '--product', wasmFile('rezanova_graph_wasm', 'plain')], root],
  ['Graphing harness build', 'cargo', GRAPH_HARNESS_BUILD, crates, harness],
  ['Graphing replays (rounding, intervals, tapes)', node, [GRAPH_PARITY, harnessFile('rezanova_graph_wasm', 'plain')], root],
  ['WebAssembly build (SIMD)', 'cargo', WASM_BUILD, crates, simd],
  ['WebAssembly vs BigInt (SIMD)', node, ['tools/bigint-wasm-check.mjs', wasmFile('rezanova_bigint_check', 'simd')], root],
  ['input language module (SIMD)', node, ['tools/input-wasm-check.mjs', wasmFile('rezanova_input_wasm', 'simd')], root],
  ['Integration module, product exports (SIMD)', node, [PARITY, '--product', wasmFile('rezanova_integration_wasm', 'simd')], root],
  ['Integration harness build (SIMD)', 'cargo', HARNESS_BUILD, crates, harnessSimd],
  ['Integration module parity (SIMD)', node, [PARITY, harnessFile('rezanova_integration_wasm', 'simd')], root],
  ['Equation module, product exports (SIMD)', node, [EQUATION_PARITY, '--product', wasmFile('rezanova_equation_wasm', 'simd')], root],
  ['Equation harness build (SIMD)', 'cargo', EQUATION_HARNESS_BUILD, crates, harnessSimd],
  ['Equation module parity (SIMD)', node, [EQUATION_PARITY, harnessFile('rezanova_equation_wasm', 'simd')], root],
  ['Graphing module, product exports and session (SIMD)', node, [GRAPH_PARITY, '--product', wasmFile('rezanova_graph_wasm', 'simd')], root],
  ['Graphing harness build (SIMD)', 'cargo', GRAPH_HARNESS_BUILD, crates, harnessSimd],
  ['Graphing replays (rounding, intervals, tapes) (SIMD)', node, [GRAPH_PARITY, harnessFile('rezanova_graph_wasm', 'simd')], root],
];

// Only the crates the change touches and the crates that depend on them are checked (owner, 2026-12-10, PORT4 G6):
// `--all` runs every step (the pull request's CI), `--print-scope` shows the selection; see tools/rust-core-scope.mjs.
let plan;
try {
  plan = planRun({ rootDir: root, steps, argv: process.argv.slice(2), scopeTestStep: ['scope tests', node, ['--test', 'tools/rust-core-scope.test.mjs'], root] });
} catch (error) {
  console.error(`Rust core: ${error.message}`);
  process.exit(2);
}
console.log(describePlan(plan));
if (plan.options.print) {
  for (const [name, , args] of plan.run) console.log(`  run  ${name}: ${args.join(' ')}`);
  for (const name of plan.skipped) console.log(`  skip ${name}`);
  process.exit(0);
}
for (const [name, command, args, cwd, env = process.env] of plan.run) {
  const flags = env === process.env ? '' : [env.RUSTFLAGS ? `RUSTFLAGS="${env.RUSTFLAGS}" ` : '', env.CARGO_TARGET_DIR && env !== simd ? `CARGO_TARGET_DIR=${env.CARGO_TARGET_DIR} ` : ''].join('');
  console.log(`\n== ${name}: ${flags}${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { cwd, env, stdio: 'inherit' });
  if (result.status !== 0) {
    console.error(`\nRust core check failed at: ${name}`);
    process.exit(result.status ?? 1);
  }
}
console.log('\nRust core checks passed.');
