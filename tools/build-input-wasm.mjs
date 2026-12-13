// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Builds the input binder's WebAssembly module (`rezanova-input-wasm`, the plain build) for the app and copies it to
// `src/lib/input-language/generated/` (W0B-1 WIRING1 part 1a, docs/architecture/equation/w0b1-wiring1-spec.md §3).
// Cargo does nothing when the module is up to date, and the copy is skipped when its bytes are unchanged, so running
// this before every build, dev server and unit-test run costs little.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { crates, root, wasmFile } from './wasm-builds.mjs';

export const INPUT_WASM = path.join(root, 'src', 'lib', 'input-language', 'generated', 'rezanova-input.wasm');
const TARGET = 'wasm32-unknown-unknown';

function run(command, args, options = {}) {
  return spawnSync(command, args, { cwd: crates, encoding: 'utf8', ...options });
}

/** The pinned channel from `crates/rust-toolchain.toml`. */
export function pinnedChannel() {
  const toml = readFileSync(path.join(crates, 'rust-toolchain.toml'), 'utf8');
  const channel = toml.match(/^channel\s*=\s*"([^"]+)"/m)?.[1];
  if (!channel) throw new Error('crates/rust-toolchain.toml names no channel');
  return channel;
}

/** Adds the wasm32 target to the pinned toolchain when rustup is present and the target is missing. */
function ensureTarget() {
  const channel = pinnedChannel();
  const installed = run('rustup', ['target', 'list', '--installed', '--toolchain', channel]);
  if (installed.error) return; // no rustup: cargo below reports what is missing
  if (installed.status === 0 && installed.stdout.split(/\s+/).includes(TARGET)) return;
  const added = run('rustup', ['target', 'add', TARGET, '--toolchain', channel], { stdio: 'inherit' });
  if (added.status !== 0) throw new Error(`could not add the ${TARGET} target to Rust ${channel}`);
}

export function buildInputWasm({ quiet = false } = {}) {
  const cargo = run('cargo', ['--version']);
  if (cargo.error) {
    throw new Error(
      'Building the app needs Rust: install rustup (https://rustup.rs), then run `rustup toolchain install` in crates/. ' +
        'The pinned toolchain and its wasm32 target come from crates/rust-toolchain.toml.',
    );
  }
  ensureTarget();
  const args = ['build', '--release', '--target', TARGET, '-p', 'rezanova-input-wasm'];
  if (quiet) args.splice(1, 0, '--quiet');
  const built = run('cargo', args, { stdio: 'inherit' });
  if (built.status !== 0) throw new Error('cargo could not build rezanova-input-wasm');
  const bytes = readFileSync(wasmFile('rezanova_input_wasm', 'plain'));
  if (existsSync(INPUT_WASM) && readFileSync(INPUT_WASM).equals(bytes)) return { path: INPUT_WASM, bytes: bytes.length, copied: false };
  mkdirSync(path.dirname(INPUT_WASM), { recursive: true });
  writeFileSync(INPUT_WASM, bytes);
  return { path: INPUT_WASM, bytes: bytes.length, copied: true };
}

if (process.argv[1] && path.resolve(process.argv[1]) === path.resolve(import.meta.filename)) {
  try {
    const out = buildInputWasm({ quiet: true });
    console.log(`input module: ${path.relative(root, out.path)} (${out.bytes} bytes${out.copied ? '' : ', unchanged'})`);
  } catch (error) {
    console.error(error instanceof Error ? error.message : error);
    process.exit(1);
  }
}
