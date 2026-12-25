#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Checks rezanova-numerics' WebAssembly build against the golden files its native tests use (NUMERICS N0): every line of
// crates/rezanova-numerics-check/golden/cases.txt must give its line of expected.txt, results and work counts alike.
// Usage: node tools/numerics-wasm-check.mjs [path/to/rezanova_numerics_check.wasm]
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = process.argv[2] ?? path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_numerics_check.wasm');
const golden = path.join(root, 'crates/rezanova-numerics-check/golden');

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const { memory, rn_alloc, rn_free, rn_run, rn_out_ptr, rn_out_len } = instance.exports;

/** Sends bytes to the module; returns its status and its output text. */
function run(bytes) {
  const ptr = rn_alloc(bytes.length);
  new Uint8Array(memory.buffer, ptr, bytes.length).set(bytes);
  const status = rn_run(ptr, bytes.length);
  rn_free(ptr, bytes.length);
  return { status, text: new TextDecoder().decode(new Uint8Array(memory.buffer, rn_out_ptr(), rn_out_len())) };
}

const read = (name) => readFileSync(path.join(golden, name), 'utf8').replace(/\n$/u, '').split('\n');
const cases = read('cases.txt');
const expected = read('expected.txt');

const failures = [];
if (cases[0] === '' || cases.length !== expected.length) failures.push(`${cases.length} cases but ${expected.length} expected lines`);
const encoder = new TextEncoder();
for (const [i, line] of cases.entries()) {
  const { status, text } = run(encoder.encode(line));
  if (status !== 0 || text !== expected[i]) {
    failures.push(`case ${i + 1} (${line.slice(0, 80)}): expected ${JSON.stringify(expected[i])}, got ${JSON.stringify(text)} with status ${status}`);
  }
}
const invalid = run(Uint8Array.of(0xff));
if (invalid.status !== 2 || invalid.text !== '') failures.push('input that is not UTF-8 must give status 2 and no output');

if (failures.length > 0) {
  console.error(`numerics check FAILED (${failures.length}):\n  ${failures.slice(0, 5).join('\n  ')}`);
  process.exit(1);
}
console.log(`numerics check passed: ${cases.length} golden cases match.`);
