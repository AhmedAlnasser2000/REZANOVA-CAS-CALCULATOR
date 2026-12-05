// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The binder in Node, for tests and tools: the module `npm run build:input-wasm` copied into ./generated/.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { instantiateBinder, type Binder } from './binder';

export const INPUT_WASM_PATH = fileURLToPath(new URL('./generated/rezanova-input.wasm', import.meta.url));
let cached: Promise<Binder> | undefined;

/** The shared Node binder (instantiated once per process). */
export function nodeBinder(): Promise<Binder> {
  if (!existsSync(INPUT_WASM_PATH)) {
    throw new Error(`The input module is missing (${INPUT_WASM_PATH}). Run \`npm run build:input-wasm\` first.`);
  }
  cached ??= instantiateBinder(readFileSync(INPUT_WASM_PATH));
  return cached;
}
