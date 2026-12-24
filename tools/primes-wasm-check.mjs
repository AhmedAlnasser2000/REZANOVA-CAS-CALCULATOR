#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Checks rezanova-primes' real WebAssembly build against the golden files the native tests use (PRIMES1): every case of
// crates/rezanova-primes-check/golden/cases.txt must give exactly its line of expected.txt, results and work counts
// alike. Stops at the first difference. Usage: node tools/primes-wasm-check.mjs [path/to/rezanova_primes_check.wasm]
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = process.argv[2]
  ?? path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_primes_check.wasm');
const golden = path.join(root, 'crates/rezanova-primes-check/golden');

// ---------- the thin interface ----------
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const ex = instance.exports;

function run(line) {
  const input = new TextEncoder().encode(line);
  const ptr = ex.rp_alloc(input.length);
  new Uint8Array(ex.memory.buffer, ptr, input.length).set(input);
  const status = ex.rp_run(ptr, input.length);
  ex.rp_free(ptr, input.length);
  if (status !== 0) return `status ${status}`;
  return new TextDecoder().decode(new Uint8Array(ex.memory.buffer, ex.rp_out_ptr(), ex.rp_out_len()));
}

// ---------- the golden files ----------
function lines(name) {
  const all = readFileSync(path.join(golden, name), 'utf8').split('\n');
  if (all.at(-1) === '') all.pop();
  return all;
}
const cases = lines('cases.txt');
const expected = lines('expected.txt');

if (cases.length === 0 || cases.length !== expected.length) {
  console.error(`primes check FAILED: ${cases.length} cases and ${expected.length} expected lines`);
  process.exit(1);
}
for (const [i, line] of cases.entries()) {
  const got = run(line);
  if (got !== expected[i]) {
    console.error(`primes check FAILED at case ${i + 1}: ${line}`);
    console.error(`  expected ${JSON.stringify(expected[i])}`);
    console.error(`  got      ${JSON.stringify(got)}`);
    process.exit(1);
  }
}
console.log(`primes check passed: all ${cases.length} golden cases match.`);
