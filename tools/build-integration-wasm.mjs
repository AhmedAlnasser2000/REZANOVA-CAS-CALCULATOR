// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Builds Integration's WebAssembly module (`rezanova-integration-wasm`, the product module, in the plain and SIMD
// builds) for the app and copies both into `src/lib/calculus/new-integration/generated/` (Integration PORT4 G1, the
// switch-over; docs/architecture/calculus/integration-port4-spec.md). Cargo does nothing when a build is up to date, and
// a copy is skipped when its bytes are unchanged, so running this before every build, dev server and test run costs
// little. The loader picks the build the browser can run (src/lib/wasm-engine/module.ts).
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pinnedChannel } from './build-input-wasm.mjs';
import { BUILDS, buildEnv, crates, root, wasmFile } from './wasm-builds.mjs';

const GENERATED = path.join(root, 'src', 'lib', 'calculus', 'new-integration', 'generated');
/** Where each build's copy goes. */
export const INTEGRATION_WASM = {
  plain: path.join(GENERATED, 'rezanova-integration.wasm'),
  simd: path.join(GENERATED, 'rezanova-integration-simd.wasm'),
};
const TARGET = 'wasm32-unknown-unknown';

function run(command, args, options = {}) {
  return spawnSync(command, args, { cwd: crates, encoding: 'utf8', ...options });
}

export function buildIntegrationWasm({ quiet = false } = {}) {
  if (run('cargo', ['--version']).error) {
    throw new Error('Building the app needs Rust: install rustup (https://rustup.rs), then run `rustup toolchain install` in crates/.');
  }
  const installed = run('rustup', ['target', 'list', '--installed', '--toolchain', pinnedChannel()]);
  if (!installed.error && installed.status === 0 && !installed.stdout.split(/\s+/).includes(TARGET)) {
    const added = run('rustup', ['target', 'add', TARGET, '--toolchain', pinnedChannel()], { stdio: 'inherit' });
    if (added.status !== 0) throw new Error(`could not add the ${TARGET} target`);
  }
  const results = [];
  for (const build of BUILDS) {
    const args = ['build', '--release', '--target', TARGET, '-p', 'rezanova-integration-wasm', '--lib'];
    if (quiet) args.splice(1, 0, '--quiet');
    const built = run('cargo', args, { stdio: 'inherit', env: buildEnv(build) });
    if (built.status !== 0) throw new Error(`cargo could not build rezanova-integration-wasm (${build})`);
    const bytes = readFileSync(wasmFile('rezanova_integration_wasm', build)), out = INTEGRATION_WASM[build];
    const copied = !(existsSync(out) && readFileSync(out).equals(bytes));
    if (copied) {
      mkdirSync(GENERATED, { recursive: true });
      writeFileSync(out, bytes);
    }
    results.push({ build, path: out, bytes: bytes.length, copied });
  }
  return results;
}

if (process.argv[1] && path.resolve(process.argv[1]) === path.resolve(import.meta.filename)) {
  try {
    for (const out of buildIntegrationWasm({ quiet: true })) {
      console.log(`integration module (${out.build}): ${path.relative(root, out.path)} (${out.bytes} bytes${out.copied ? '' : ', unchanged'})`);
    }
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
  }
}
