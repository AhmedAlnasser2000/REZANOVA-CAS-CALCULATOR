// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The two WebAssembly builds of the Rust core (W0A-3 BIGINT2 part 2c): plain, and SIMD (`-C target-feature=+simd128`,
// built into its own target directory so the two builds do not rebuild each other), plus the Node version guard for
// timing tools. Results are identical in both builds; the SIMD build only runs some kernels four lanes at a time.
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const crates = path.join(root, 'crates');
export const BUILDS = ['plain', 'simd'];

/** The environment for `cargo` building `build` for WebAssembly. */
export function buildEnv(build, env = process.env) {
  if (build === 'plain') return env;
  if (build !== 'simd') throw new Error(`unknown WebAssembly build ${build}`);
  return { ...env, RUSTFLAGS: '-C target-feature=+simd128', CARGO_TARGET_DIR: path.join(crates, 'target', 'simd') };
}

/** The release `.wasm` of `crate` (its library name, e.g. `rezanova_spike`) in `build`. */
export function wasmFile(crate, build) {
  const target = build === 'simd' ? path.join(crates, 'target', 'simd') : path.join(crates, 'target');
  return path.join(target, 'wasm32-unknown-unknown', 'release', `${crate}.wasm`);
}

/**
 * The environment for `cargo` building a test-only harness module (`--features harness`, PORT1 G5) in `build`: its own
 * target directory, so a harness build never overwrites the product module the app loads.
 */
export function harnessEnv(build, env = process.env) {
  const dir = path.join(crates, 'target', build === 'simd' ? 'harness-simd' : 'harness');
  return { ...buildEnv(build, env), CARGO_TARGET_DIR: dir };
}

/** The release `.wasm` of a harness build of `crate` (its library name) in `build`. */
export function harnessFile(crate, build) {
  const dir = path.join(crates, 'target', build === 'simd' ? 'harness-simd' : 'harness');
  return path.join(dir, 'wasm32-unknown-unknown', 'release', `${crate}.wasm`);
}

/** `--wasm plain|simd` from `args` (removed from it), or undefined. */
export function takeWasmOption(args) {
  const at = args.indexOf('--wasm');
  if (at < 0) return undefined;
  const value = args.splice(at, 2)[1];
  if (!BUILDS.includes(value)) throw new Error(`--wasm takes ${BUILDS.join(' or ')}, not ${value}`);
  return value;
}

/**
 * Timing runs only on the Node major version in package.json's `engines` (24), as every recorded Node run so far:
 * another version's BigInt and WebAssembly compilers would make the comparisons meaningless.
 */
export function requireTimingNode() {
  const wanted = JSON.parse(readFileSync(path.join(root, 'package.json'), 'utf8')).engines?.node ?? '';
  const major = wanted.match(/^(\d+)/)?.[1];
  const have = process.versions.node.split('.')[0];
  if (major && have !== major) {
    throw new Error(`timing needs Node ${wanted} (package.json engines); this is Node ${process.version}. Put Node ${major} first on PATH.`);
  }
}
