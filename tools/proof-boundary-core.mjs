// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

/**
 * The proof folder stays out of our source code (owner, 2026-12-24; docs/architecture/numerics/n0-spec.md §2): outside
 * libraries are allowed for checking proofs only. `proofs/` may name them; nothing the app or a crate is built from may
 * refer to `proofs/`. The policy check reports a mention, in code or in a comment.
 */
const SOURCE_DIRS = ['src', 'crates', 'src-tauri'];
const SOURCE_FILES = /\.(?:rs|toml|lock|ts|tsx|mts|cts|js|mjs|cjs|jsx|json|css)$/u;
const SKIPPED_DIRS = new Set(['target', 'node_modules', 'dist', 'gen']);
const MENTION = /(?<![\w-])proofs\//u;

function* sourceFiles(rootDir, dir) {
  for (const entry of readdirSync(path.join(rootDir, dir), { withFileTypes: true })) {
    const file = `${dir}/${entry.name}`;
    if (entry.isDirectory()) {
      if (!SKIPPED_DIRS.has(entry.name)) yield* sourceFiles(rootDir, file);
    } else if (entry.isFile() && SOURCE_FILES.test(entry.name)) yield file;
  }
}

/** One error per source file that refers to the proof folder. */
export function checkProofBoundary(rootDir) {
  const errors = [];
  for (const dir of SOURCE_DIRS) {
    if (!existsSync(path.join(rootDir, dir))) continue;
    for (const file of sourceFiles(rootDir, dir)) {
      if (MENTION.test(readFileSync(path.join(rootDir, file), 'utf8'))) {
        errors.push(`${file} refers to proofs/, which stays out of our source code (docs/architecture/numerics/n0-spec.md §2)`);
      }
    }
  }
  return errors;
}
