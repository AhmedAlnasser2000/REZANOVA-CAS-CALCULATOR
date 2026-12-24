// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { checkGraphFloatRule } from './graph-kernel-rules-core.mjs';
import { checkProofBoundary } from './proof-boundary-core.mjs';

/**
 * Policy for the Rust core in `crates/` (W0A-1 BIGINT1, user decisions 2026-12-02):
 * - our own code only: every package in `crates/Cargo.lock` is a `rezanova-*` crate from this repository (no
 *   registry or git source), and every dependency line is a `path` dependency on another `rezanova-*` crate;
 * - the toolchain is pinned to one exact version in `crates/rust-toolchain.toml`;
 * - library crates forbid `unsafe`; only the listed boundary crates may use it: raw WebAssembly exports
 *   (`rezanova-bigint-check`, W0A-1; `rezanova-numerics-check`, NUMERICS N0; `rezanova-primes-check`, the primes
 *   golden checks, PRIMES1) and the core benchmark's own cases (`rezanova-bench`, CORE-BENCH1), none of which ships,
 *   and the input language's raw exports
 *   (`rezanova-input-wasm`, W0A-4 INPUT1 part 4c-1), Integration's raw exports (`rezanova-integration-wasm`,
 *   PORT1 G5), Equation's raw exports and allocator watch (`rezanova-equation-wasm`, W0C-1 PORT1) and Graphing's raw
 *   exports (`rezanova-graph-wasm`, GRAPH-KERNEL1 K1), which the app will load; and the small-block allocator those
 *   modules use (`rezanova-alloc`, CORE-ALLOC1), which cannot be written without it. A path dependency may be optional
 *   (behind a feature);
 * - Graphing's kernel links the standard library for five float operations only (GRAPH-KERNEL1 K1 G1): the rule and
 *   its lists are in `tools/graph-kernel-rules-core.mjs`, and its errors are reported here;
 * - nothing in `src/`, `crates/` or `src-tauri/` refers to the proof folder (`tools/proof-boundary-core.mjs`).
 */
export const CRATES_DIR = 'crates';
export const UNSAFE_ALLOWED = new Set(['rezanova-alloc', 'rezanova-bench', 'rezanova-bigint-check', 'rezanova-numerics-check', 'rezanova-primes-check', 'rezanova-input-wasm', 'rezanova-integration-wasm', 'rezanova-equation-wasm', 'rezanova-graph-wasm']);

function read(rootDir, repoPath) {
  const full = path.join(rootDir, repoPath);
  return existsSync(full) ? readFileSync(full, 'utf8') : null;
}

export function crateDirs(rootDir) {
  const dir = path.join(rootDir, CRATES_DIR);
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true })
    .filter((d) => d.isDirectory() && existsSync(path.join(dir, d.name, 'Cargo.toml')))
    .map((d) => d.name)
    .sort();
}

/** Dependency lines under any `[*dependencies]` table of a Cargo.toml. */
export function dependencyLines(toml) {
  const lines = [];
  let inDeps = false;
  for (const raw of toml.split('\n')) {
    const line = raw.trim();
    if (line.startsWith('[')) {
      inDeps = /^\[(?:.*\.)?(?:dev-|build-)?dependencies\]$/u.test(line) || /^\[(?:.*\.)?(?:dev-|build-)?dependencies\./u.test(line);
      continue;
    }
    if (inDeps && line && !line.startsWith('#')) lines.push(line);
  }
  return lines;
}

export function checkRustCorePolicy({ rootDir = process.cwd() } = {}) {
  const errors = [];
  const toolchain = read(rootDir, `${CRATES_DIR}/rust-toolchain.toml`);
  if (toolchain === null) {
    errors.push('crates/rust-toolchain.toml is missing');
  } else {
    const channel = /^channel\s*=\s*"([^"]+)"/mu.exec(toolchain)?.[1];
    if (!channel || !/^\d+\.\d+\.\d+$/u.test(channel)) {
      errors.push(`crates/rust-toolchain.toml must pin an exact version like "1.100.1" (found ${channel ?? 'none'})`);
    }
  }

  const lock = read(rootDir, `${CRATES_DIR}/Cargo.lock`);
  if (lock === null) {
    errors.push('crates/Cargo.lock is missing (commit it so the workspace is reproducible)');
  } else {
    for (const block of lock.split('[[package]]').slice(1)) {
      const name = /name\s*=\s*"([^"]+)"/u.exec(block)?.[1] ?? '?';
      if (!name.startsWith('rezanova-')) errors.push(`crates/Cargo.lock lists an outside package: ${name}`);
      if (/^source\s*=/mu.test(block)) errors.push(`crates/Cargo.lock: ${name} comes from a registry or git source`);
    }
  }

  const crates = crateDirs(rootDir);
  if (crates.length === 0) errors.push('crates/ holds no crate');
  for (const name of crates) {
    const toml = read(rootDir, `${CRATES_DIR}/${name}/Cargo.toml`) ?? '';
    for (const line of dependencyLines(toml)) {
      // A path dependency on one of our crates, optionally behind a feature (`optional = true`).
      const ok = /^rezanova-[a-z0-9-]+\s*=\s*\{\s*path\s*=\s*"[^"]+"\s*(?:,\s*optional\s*=\s*true\s*)?\}$/u.test(line);
      if (!ok) errors.push(`crates/${name}/Cargo.toml: only path dependencies on rezanova-* crates are allowed: ${line}`);
    }
    const lib = read(rootDir, `${CRATES_DIR}/${name}/src/lib.rs`);
    if (lib !== null && !UNSAFE_ALLOWED.has(name) && !/^#!\[forbid\(unsafe_code\)\]/mu.test(lib)) {
      errors.push(`crates/${name}/src/lib.rs must declare #![forbid(unsafe_code)]`);
    }
  }
  errors.push(...checkGraphFloatRule({ rootDir, cratesDir: CRATES_DIR }));
  errors.push(...checkProofBoundary(rootDir));
  return { ok: errors.length === 0, errors, crates };
}
