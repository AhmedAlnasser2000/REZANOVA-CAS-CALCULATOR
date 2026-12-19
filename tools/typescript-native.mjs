// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * TypeScript 7's API for the repository's tools (TS7, inside OFFLINE1; user decision 2026-12-19).
 *
 * TypeScript 7 is installed as `@typescript/native` (the name typescript-eslint looks for). Its parser runs in the
 * compiler's own native process: this module starts it on the first parse and shares it for the rest of the run.
 * Node still exits when a tool never calls `closeTypeScript`. Classic TypeScript 6 (`typescript`) stays installed
 * only for typescript-eslint and the website's Astro check, which do not accept TypeScript 7 yet.
 */

import path from 'node:path';

import * as ast from '@typescript/native/ast';
import { API } from '@typescript/native/sync';

export { ast };

let api = null;

/** The run's API object. */
export function typeScriptApi() {
  api ??= new API({ cwd: process.cwd() });
  return api;
}

/**
 * Parses `text` as the file `fileName` (with an explicit `scriptKind`, or the one its extension names) and returns
 * what `read` returns for the tree. The tree is released when `read` returns, so `read` must not keep it.
 */
export function withSourceFile(fileName, text, scriptKind, read) {
  const options = scriptKind === undefined ? {} : { scriptKind };
  const retained = typeScriptApi().createSourceFile(path.resolve(fileName), text, options);
  try {
    return read(retained.sourceFile);
  } finally {
    retained.dispose();
  }
}

/** Stops the native process, if one was started. */
export function closeTypeScript() {
  api?.close();
  api = null;
}
