// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The binder in Node, for tests and tools: the module `npm run build:input-wasm` copied into ./generated/.
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { instantiateBinder, type Binder } from './binder';

// From the file's own path as a string: jsdom tests replace the global URL with one Node's fileURLToPath refuses.
export const INPUT_WASM_PATH = path.join(path.dirname(fileURLToPath(import.meta.url)), 'generated', 'rezanova-input.wasm');
let cached: Promise<Binder> | undefined;

/** The shared Node binder (instantiated once per process). */
export function nodeBinder(): Promise<Binder> {
  if (!existsSync(INPUT_WASM_PATH)) {
    throw new Error(`The input module is missing (${INPUT_WASM_PATH}). Run \`npm run build:input-wasm\` first.`);
  }
  cached ??= instantiateBinder(readFileSync(INPUT_WASM_PATH));
  return cached;
}
