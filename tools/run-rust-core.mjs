#!/usr/bin/env node
// Runs every check of the Rust core (W0A-1 BIGINT1, W0A-2 SPIKE1, W0A-3 BIGINT2) in order, inside crates/ so its pinned toolchain
// applies: policy, formatting, clippy (64-bit digits, forced 32-bit digits, the WebAssembly target), native tests for
// both digit sizes (including rezanova-equation's parity with TypeScript on the small and medium spike cases), the
// WebAssembly release builds, the comparison with JavaScript's BigInt, and the spike's WebAssembly parity. Timing
// never runs here.
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const crates = path.join(root, 'crates');
const node = process.execPath;

// The fast tiers' integration tests (W0A-3 BIGINT2): their large sizes are ignored unoptimized and run here.
const FAST_TESTS = ['--test', 'fast_mul', '--test', 'fast_div', '--test', 'fast_gcd', '--test', 'fast_radix'];
const steps = [
  ['policy tests', node, ['--test', 'tools/rust-core-policy.test.mjs'], root],
  ['policy', node, ['tools/rust-core-policy.mjs'], root],
  ['toolchain', 'rustc', ['--version'], crates],
  ['format', 'cargo', ['fmt', '--all', '--check'], crates],
  ['clippy (64-bit digits)', 'cargo', ['clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'], crates],
  ['clippy (32-bit digits)', 'cargo', ['clippy', '--workspace', '--all-targets', '--features', 'rezanova-bigint/limb32', '--', '-D', 'warnings'], crates],
  ['clippy (wasm32)', 'cargo', ['clippy', '--workspace', '--target', 'wasm32-unknown-unknown', '--', '-D', 'warnings'], crates],
  ['tests (64-bit digits)', 'cargo', ['test', '--workspace'], crates],
  ['tests (32-bit digits)', 'cargo', ['test', '-p', 'rezanova-bigint', '-p', 'rezanova-equation', '-p', 'rezanova-spike', '--features', 'rezanova-bigint/limb32'], crates],
  ['fast tiers, optimized (64-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-bigint', ...FAST_TESTS, '--', '--include-ignored'], crates],
  ['fast tiers, optimized (32-bit digits)', 'cargo', ['test', '--release', '-p', 'rezanova-bigint', ...FAST_TESTS, '--features', 'limb32', '--', '--include-ignored'], crates],
  ['WebAssembly build', 'cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'rezanova-bigint-check', '-p', 'rezanova-spike', '--lib'], crates],
  ['WebAssembly vs BigInt', node, ['tools/bigint-wasm-check.mjs'], root],
  ['spike WebAssembly parity', node, ['tools/spike1/wasm-parity.mjs'], root],
];

for (const [name, command, args, cwd] of steps) {
  console.log(`\n== ${name}: ${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { cwd, stdio: 'inherit' });
  if (result.status !== 0) {
    console.error(`\nRust core check failed at: ${name}`);
    process.exit(result.status ?? 1);
  }
}
console.log('\nRust core checks passed.');
