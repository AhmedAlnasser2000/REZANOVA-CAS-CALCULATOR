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
// W0A-3 part 2c). Timing never runs here. The steps and their CI workers are listed in tools/rust-core-steps.mjs.
import { spawnSync } from 'node:child_process';
import { root } from './wasm-builds.mjs';
import { describePlan, planRun } from './rust-core-scope.mjs';
import { PARTS, SCOPE_TEST_STEP, partOf, steps } from './rust-core-steps.mjs';

// Only the crates the change touches and the crates that depend on them are checked (owner, 2026-12-10, PORT4 G6):
// `--all` runs every step (the pull request's CI), `--print-scope` shows the selection; see tools/rust-core-scope.mjs.
// `--part <worker>` keeps one CI worker's share (RUST-CI-PERFORMANCE1 G3); local runs take every worker's, in order.
let plan;
try {
  plan = planRun({ rootDir: root, steps, argv: process.argv.slice(2), scopeTestStep: SCOPE_TEST_STEP, parts: PARTS, partOf });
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
  const flags = env === process.env ? '' : [env.RUSTFLAGS ? `RUSTFLAGS="${env.RUSTFLAGS}" ` : '', env.CARGO_TARGET_DIR ? `CARGO_TARGET_DIR=${env.CARGO_TARGET_DIR} ` : ''].join('');
  console.log(`\n== ${name}: ${flags}${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { cwd, env, stdio: 'inherit' });
  if (result.status !== 0) {
    console.error(`\nRust core check failed at: ${name}`);
    process.exit(result.status ?? 1);
  }
}
console.log(plan.options.part ? `\nRust core checks passed (worker ${plan.options.part}).` : '\nRust core checks passed.');
