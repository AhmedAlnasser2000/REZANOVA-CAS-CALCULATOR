#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Checks rezanova-primes' real WebAssembly build against the golden files the native tests use (PRIMES1): every case of
// crates/rezanova-primes-check/golden/cases.txt must give exactly its line of expected.txt, results and work counts
// alike. Stops at the first difference, and at a WebAssembly trap, which it reports with the case that trapped.
// Usage: node tools/primes-wasm-check.mjs [path/to/rezanova_primes_check.wasm]
//
// With --bench (PRIMES1 Task 11) it instead times the spec's §6 operations on this build, as `primes-bench` does
// natively: medians and p90 over rows of the frozen data files, an input's figure being the median of its samples
// (5 unless --samples says otherwise). Timing never runs in CI; no CI step passes --bench.
// It runs only on the Node version of package.json's `engines` (AGENTS.md, timing tools).
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { requireTimingNode } from './wasm-builds.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const argv = process.argv.slice(2);
const bench = argv.includes('--bench');
const options = new Map(argv.filter((a) => a.includes('=')).map((a) => a.split('=', 2)));
const wasmPath = argv.find((a) => !a.startsWith('--'))
  ?? path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_primes_check.wasm');
const golden = path.join(root, 'crates/rezanova-primes-check/golden');
const data = path.join(root, 'crates/rezanova-primes/tests/data');

if (bench) {
  // Before anything is loaded: a timing on another Node version is not comparable with the recorded ones.
  try {
    requireTimingNode();
  } catch (error) {
    console.error(`primes-wasm-check --bench: ${error.message}`);
    process.exit(1);
  }
}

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

// ---------- timings (--bench), never run by CI ----------
// Each input is timed `samples` times, in rounds over all the inputs of a set, so that a slow moment of the machine
// spreads over them; an input's time is the median of its samples, and the table gives the median and the 90th
// percentile of those. The sets, their rows and their targets are `primes-bench`'s.
function sets(rows) {
  const column = (file, index) => readFileSync(path.join(data, file), 'utf8').trimEnd().split('\n')
    .map((line) => line.split('\t')[index]);
  const spread = (all, count) => {
    const step = Math.max(1, Math.floor(all.length / count));
    return all.filter((_, i) => i % step === 0).slice(0, count);
  };
  const random = column('u64-random.tsv', 0);
  const isPrime = column('u64-random.tsv', 1);
  const primes = random.filter((_, i) => isPrime[i] === '1');
  return [
    ['`is_prime_u64`, random odd 64-bit', 'isprime64', spread(random, rows.isprime64), '< 1 µs'],
    ['`factor_u64`, 64-bit semiprimes', 'factor64', spread(column('u64-semiprimes.tsv', 0), rows.semi64), '≈ 40 µs'],
    ['`factor_u64`, random odd 64-bit', 'factor64', spread(random, rows.rand64), '< 20 µs'],
    ['`prove_u64`, 64-bit primes', 'prove', spread(primes.concat(column('u128-semiprimes.tsv', 1)), rows.prove64), '< 30 µs'],
    ['`factor_u128`, 96-bit semiprimes', 'factor128', spread(column('u96-semiprimes.tsv', 0), rows.semi96), 'measured'],
    ['`factor_u128`, 128-bit semiprimes', 'factor128', spread(column('u128-semiprimes.tsv', 0), rows.semi128), 'measured'],
  ];
}

function show(ns) {
  if (ns < 1000) return `${ns.toFixed(0)} ns`;
  if (ns < 1e6) return `${(ns / 1e3).toFixed(1)} µs`;
  return `${(ns / 1e6).toFixed(2)} ms`;
}

function quantile(values, q) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(q * sorted.length) - 1))];
}

if (bench) {
  const samples = Number(options.get('--samples') ?? 5);
  const scale = Number(options.get('--rows') ?? 1);
  const rows = {
    isprime64: Math.round(1000 * scale),
    semi64: Math.round(300 * scale),
    rand64: Math.round(300 * scale),
    prove64: Math.round(300 * scale),
    semi96: Math.round(10 * scale),
    semi128: Math.round(6 * scale),
  };
  // One timer read, for the report's own overhead.
  const reads = [];
  for (let i = 0; i < 10001; i += 1) {
    const start = process.hrtime.bigint();
    reads.push(Number(process.hrtime.bigint() - start));
  }
  // The wire round trip (alloc, run, read, free) that every sample pays for, measured on the cheapest case.
  const trips = [];
  for (let i = 0; i < 2001; i += 1) {
    const start = process.hrtime.bigint();
    run('meter 0');
    trips.push(Number(process.hrtime.bigint() - start));
  }
  console.log(`primes-bench (wasm): ${samples} samples per input, interleaved; one timer read costs about `
    + `${show(quantile(reads, 0.5))} and one \`run_case\` round trip about ${show(quantile(trips, 0.5))} `
    + '(both included in each sample)\n');
  console.log('| Set | Rows | Median | p90 | Max | Target |');
  console.log('|---|---:|---:|---:|---:|---|');
  for (const [name, op, inputs, target] of sets(rows)) {
    const times = inputs.map(() => []);
    for (let s = 0; s < samples; s += 1) {
      for (const [i, n] of inputs.entries()) {
        const start = process.hrtime.bigint();
        run(`${op} ${n}`);
        times[i].push(Number(process.hrtime.bigint() - start));
      }
    }
    const each = times.map((t) => quantile(t, 0.5));
    console.log(`| ${name} | ${inputs.length} | ${show(quantile(each, 0.5))} | ${show(quantile(each, 0.9))} `
      + `| ${show(Math.max(...each))} | ${target} |`);
  }
  process.exit(0);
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
  let got;
  try {
    got = run(line);
  } catch (error) {
    // A trap (`unreachable`, an out-of-bounds access, a failed allocation) leaves the instance unusable: stop here.
    console.error(`primes check FAILED at case ${i + 1}: ${line}`);
    console.error(`  the WebAssembly module trapped: ${error?.message ?? error}`);
    process.exit(1);
  }
  if (got !== expected[i]) {
    console.error(`primes check FAILED at case ${i + 1}: ${line}`);
    console.error(`  expected ${JSON.stringify(expected[i])}`);
    console.error(`  got      ${JSON.stringify(got)}`);
    process.exit(1);
  }
}
console.log(`primes check passed: all ${cases.length} golden cases match.`);
