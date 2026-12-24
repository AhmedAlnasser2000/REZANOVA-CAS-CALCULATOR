// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Every check of the Rust core, in the order a local run takes them, each named with the CI worker that runs it
// (RUST-CI-PERFORMANCE1 G3, owner 2026-12-19: split by build and balanced; one list, so a check cannot be lost
// between workers). Importing this module runs nothing; tools/run-rust-core.mjs runs the steps.
import { buildEnv, crates, harnessEnv, harnessFile, root, wasmFile } from './wasm-builds.mjs';

const node = process.execPath;
const simd = buildEnv('simd');
const harness = harnessEnv('plain'), harnessSimd = harnessEnv('simd');
const WASM_BUILD = ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-bench', '-p', 'rezanova-bigint-check', '-p', 'rezanova-numerics-check', '-p', 'rezanova-primes-check', '-p', 'rezanova-input-wasm', '-p', 'rezanova-integration-wasm', '-p', 'rezanova-equation-wasm', '-p', 'rezanova-graph-wasm', '--lib'];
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
// EQUATION-CHECK1: so do the changed answers (tests/planted.rs), none of which may come back proven.
const EQUATION_VECTORS = ['test', '--profile', 'vectors', '-p', 'rezanova-equation', '--lib', '--test', 'vectors', '--test', 'benchmark', '--test', 'planted', '--test', 'tidy', '--test', 'unfold'];
const VECTORS_ONLY = ['--', '--ignored', '--skip', 'slow_'];
// Integration's native tests run optimized, with overflow checks and debug assertions (the `vectors` profile), and
// leave the unoptimised steps (RUST-CI-PERFORMANCE1 G2, owner 2026-12-19): the same 541 tests and 24 ignored at each
// digit size, in 12.4 minutes for both on four cores instead of 104 minutes on CI. Ignored tests stay ignored.
const INTEGRATION_CRATES = ['rezanova-integration', 'rezanova-integration-wasm'];
const INTEGRATION_TESTS = ['test', '--profile', 'vectors', ...INTEGRATION_CRATES.flatMap((c) => ['-p', c])];

/**
 * CI's four workers (owner, 2026-12-19): the native builds at each digit size and the two WebAssembly builds, balanced
 * on CI's measured times (spec §4, G3 and G6): Graphing's optimized native tests run on `wasm-plain` (64-bit digits)
 * and, since PR #140's first run (wasm-simd 26.8 min, native-64 15.4), on `native-64` (32-bit digits).
 */
export const PARTS = ['native-64', 'native-32', 'wasm-plain', 'wasm-simd'];
const [N64, N32, WP, WS] = PARTS;

const PART = new Map();
/** Names `part` as the worker of each step given, and returns the steps in their order. */
function on(part, ...list) {
  for (const step of list) {
    if (PART.has(step[0])) throw new Error(`a step is named twice: ${step[0]}`);
    PART.set(step[0], part);
  }
  return list;
}

/** The scope tool's own tests, which a run puts first (tools/rust-core-scope.mjs). */
export const SCOPE_TEST_STEP = on(N64, ['scope tests', node, ['--test', 'tools/rust-core-scope.test.mjs'], root])[0];

export const steps = [
  ...on(
    N64,
    ['policy tests', node, ['--test', 'tools/rust-core-policy.test.mjs'], root],
    ['gate tests', node, ['--test', 'tools/rust-core-gate.test.mjs'], root],
    ['policy', node, ['tools/rust-core-policy.mjs'], root],
    ['core benchmark rules tests', node, ['--test', 'tools/core-bench.test.mjs'], root],
    ['Graphing kernel rules tests', node, ['--test', 'tools/graph-kernel-rules.test.mjs'], root],
    ['Graphing kernel modules', node, ['tools/graph-kernel-modules.mjs'], root],
    ['toolchain', 'rustc', ['--version'], crates],
    ['format', 'cargo', ['fmt', '--all', '--check'], crates],
    ['clippy (64-bit digits)', 'cargo', ['clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'], crates],
  ),
  ...on(N32, ['clippy (32-bit digits)', 'cargo', ['clippy', '--workspace', '--all-targets', '--features', 'rezanova-bigint/limb32', '--', '-D', 'warnings'], crates]),
  ...on(WP, ['clippy (wasm32)', 'cargo', ['clippy', '--workspace', '--target', 'wasm32-unknown-unknown', '--', '-D', 'warnings'], crates]),
  ...on(WS, ['clippy (wasm32 SIMD)', 'cargo', ['clippy', '--workspace', '--target', 'wasm32-unknown-unknown', '--', '-D', 'warnings'], crates, simd]),
  ...on(N64, ['tests (64-bit digits)', 'cargo', ['test', '--workspace', ...INTEGRATION_CRATES.flatMap((c) => ['--exclude', c])], crates]),
  ...on(N32, ['tests (32-bit digits)', 'cargo', ['test', '-p', 'rezanova-bench', '-p', 'rezanova-bigint', '-p', 'rezanova-contract', '-p', 'rezanova-display', '-p', 'rezanova-equation', '-p', 'rezanova-equation-wasm', '-p', 'rezanova-graph', '-p', 'rezanova-graph-wasm', '-p', 'rezanova-input', '-p', 'rezanova-input-wasm', '-p', 'rezanova-numerics', '-p', 'rezanova-numerics-check', '-p', 'rezanova-primes', '-p', 'rezanova-primes-check', '--features', 'rezanova-bigint/limb32'], crates]),
  ...on(N64, ['Integration tests, optimized (64-bit digits)', 'cargo', INTEGRATION_TESTS, crates]),
  ...on(N32, ['Integration tests, optimized (32-bit digits)', 'cargo', [...INTEGRATION_TESTS, '--features', 'rezanova-bigint/limb32'], crates]),
  ...on(N64, ['Equation vectors, optimized (64-bit digits)', 'cargo', [...EQUATION_VECTORS, ...VECTORS_ONLY], crates]),
  ...on(N32, ['Equation vectors, optimized (32-bit digits)', 'cargo', [...EQUATION_VECTORS, '--features', 'rezanova-bigint/limb32', ...VECTORS_ONLY], crates]),
  ...on(N64, ['fast tiers, optimized (64-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-bigint', ...FAST_TESTS, '--', '--include-ignored'], crates]),
  ...on(N32, ['fast tiers, optimized (32-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-bigint', ...FAST_TESTS, '--features', 'limb32', '--', '--include-ignored'], crates]),
  ...on(N64, ['primes, frozen data, optimized (64-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-primes', '--', '--include-ignored'], crates]),
  ...on(N32, ['primes, frozen data, optimized (32-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-primes', '--features', 'limb32', '--', '--include-ignored'], crates]),
  ...on(WP, ["Graphing's kernel, large generated sets, optimized (64-bit digits)", 'cargo', ['test', '--release', '-p', 'rezanova-graph', '--', '--include-ignored'], crates]),
  ...on(N64, ["Graphing's kernel, large generated sets, optimized (32-bit digits)", 'cargo', ['test', '--release', '-p', 'rezanova-graph', '--features', 'rezanova-bigint/limb32', '--', '--include-ignored'], crates]),
  ...on(
    WP,
    ['WebAssembly build', 'cargo', WASM_BUILD, crates],
    ['WebAssembly vs BigInt', node, ['tools/bigint-wasm-check.mjs', wasmFile('rezanova_bigint_check', 'plain')], root],
    ['WebAssembly numerics vs golden files', node, ['tools/numerics-wasm-check.mjs', wasmFile('rezanova_numerics_check', 'plain')], root],
    ['WebAssembly primes vs golden files', node, ['tools/primes-wasm-check.mjs', wasmFile('rezanova_primes_check', 'plain')], root],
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
  ),
  ...on(
    WS,
    ['WebAssembly build (SIMD)', 'cargo', WASM_BUILD, crates, simd],
    ['WebAssembly vs BigInt (SIMD)', node, ['tools/bigint-wasm-check.mjs', wasmFile('rezanova_bigint_check', 'simd')], root],
    ['WebAssembly numerics vs golden files (SIMD)', node, ['tools/numerics-wasm-check.mjs', wasmFile('rezanova_numerics_check', 'simd')], root],
    ['WebAssembly primes vs golden files (SIMD)', node, ['tools/primes-wasm-check.mjs', wasmFile('rezanova_primes_check', 'simd')], root],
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
  ),
];

/** The CI worker that runs the step named `name`, or undefined for a name not in the list. */
export const partOf = (name) => PART.get(name);
