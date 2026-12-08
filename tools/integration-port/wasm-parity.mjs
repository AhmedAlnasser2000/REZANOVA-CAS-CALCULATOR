#!/usr/bin/env node
// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// PORT1 G5: checks Integration's WebAssembly module (rezanova-integration-wasm, built with the test-only `harness`
// feature) in Node with built-ins only (the rust-core CI job installs no npm packages):
// - every corpus problem in crates/rezanova-integration/tests/vectors/records.tsv and records-exp.tsv (PORT2) solves
//   through `rint_solve`, and its
//   compared part equals the TypeScript referee's record byte for byte; where TypeScript stopped (`resource-limit`),
//   an antiderivative counts as better than the referee;
// - the same answer everywhere: the FNV-1a digest of every full result (answer, readable form, proof and usage) and
//   the counts equal crates/rezanova-integration/tests/vectors/records-digest.txt, which the native test pins;
// - chains nested far past MAX_DEPTH (the pinned depths) solve;
// - the G1 and G2 differential vectors, and PORT2's G1 vectors, field laws and G2 vectors, replay inside the module
//   (`rint_vectors`), through the kernel's own harness, and so do PORT3 G1's factorization vectors, G2a's Q(x)
//   building blocks, G2b's logarithmic decision and G3a's tower arithmetic;
// - malformed input and bytes that are not UTF-8 give typed outcomes, and the module goes on.
// With --product, it checks the product module instead (built without `harness`, the module the app will load):
// it exports exactly the product functions, holds none of the harness's text (so no test code ships), and it solves a
// classic integral.
//
// Usage: node tools/integration-port/wasm-parity.mjs [--product] <rezanova_integration_wasm.wasm> [--timings <file.json>]
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const vectors = path.join(root, 'crates/rezanova-integration/tests/vectors');
const args = process.argv.slice(2);
const timingsAt = args.indexOf('--timings');
const timingsOut = timingsAt >= 0 ? args.splice(timingsAt, 2)[1] : undefined;
const productAt = args.indexOf('--product');
const product = productAt >= 0 && args.splice(productAt, 1).length === 1;
const wasmPath = args[0] ?? path.join(root, 'crates/target/harness/wasm32-unknown-unknown/release/rezanova_integration_wasm.wasm');
const readRecords = file => readFileSync(path.join(vectors, file), 'utf8').trimEnd().split('\n').map(line => line.split('\t'));
const records = readRecords('records.tsv'), expRecords = readRecords('records-exp.tsv');
const pinned = Object.fromEntries(readFileSync(path.join(vectors, 'records-digest.txt'), 'utf8').trim().split('\n').map(l => l.split(' ')));

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const ex = instance.exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

/** Calls `rint_solve` (or, with a kind, `rint_vectors`) on raw bytes: the status and the output text. */
function call(bytes, kind) {
  const ptr = ex.rint_alloc(bytes.length);
  new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
  const status = kind === undefined ? ex.rint_solve(ptr, bytes.length) : ex.rint_vectors(kind, ptr, bytes.length);
  ex.rint_free(ptr, bytes.length);
  const out = new Uint8Array(ex.memory.buffer, ex.rint_out_ptr(), ex.rint_out_len()).slice();
  return { status, out };
}
const solve = text => call(encoder.encode(text));

/** The compared part of a result (as the contract's `compared_part`): everything before `readable` or `usage`. */
function compared(text) {
  const cut = text.includes(',"readable":') ? text.indexOf(',"readable":') : text.indexOf(',"usage":');
  return `${text.slice(0, cut)}}`;
}

const failures = [];
const fail = message => failures.push(message);
const PRODUCT_EXPORTS = ['memory', 'rint_alloc', 'rint_free', 'rint_out_len', 'rint_out_ptr', 'rint_solve', 'rint_version'];
if (product) {
  const exports = Object.keys(ex).sort();
  const doc = JSON.parse(decoder.decode(solve('{"contract":"rezanova-integration/problem","version":1,"variable":"x","nodes":[{"q":{"n":["1"],"d":["1","0","1"]}}],"root":0,"supplied":[]}').out));
  // The harness's own messages must not be in the module: the linker left the test support out.
  const bytes = readFileSync(wasmPath).toString('latin1');
  const harnessText = ['unknown vector operation', 'the vector kind is not 1 to 20'].filter(t => bytes.includes(t));
  if (JSON.stringify(exports) !== JSON.stringify(PRODUCT_EXPORTS) || doc.outcome !== 'antiderivative' || harnessText.length > 0) {
    console.error(`Integration product module: exports ${exports.join(', ')}; outcome ${doc.outcome}; harness text ${harnessText.join(', ') || 'none'}`);
    process.exit(1);
  }
  console.log(`Integration product module: exports only ${PRODUCT_EXPORTS.slice(1).join(', ')}, holds no harness code, solves a classic integral.`);
  process.exit(0);
}
if (typeof ex.rint_vectors !== 'function') {
  console.error(`${wasmPath}: not a harness build (rint_vectors is missing); build it with --features harness`);
  process.exit(1);
}

// The corpora (rational, then exponential: PORT2 G5), and the digests the native test pins.
const STOP = '{"contract":"rezanova-integration/result","version":1,"outcome":"error","error":{"code":"resource-limit"}}';
const ANSWER = /"outcome":"(antiderivative|exponential-antiderivative|non-elementary)"/u;
const timings = [];
const replayRecords = (rows, prefix) => {
  let hash = 0xcbf29ce484222325n;
  const fnv = bytes => {
    for (const b of bytes) {
      hash ^= BigInt(b);
      hash = (hash * 0x100000001b3n) & 0xffffffffffffffffn;
    }
  };
  let identical = 0;
  const better = [];
  for (const [name, problem, expected] of rows) {
    const t = performance.now();
    const { status, out } = solve(problem);
    timings.push({ name, ms: performance.now() - t });
    fnv(out);
    fnv([0x0a]);
    if (status !== 0) {
      fail(`${name}: status ${status}`);
      continue;
    }
    const got = compared(decoder.decode(out));
    if (got === expected) identical += 1;
    else if (expected === STOP && ANSWER.test(got)) better.push(name);
    else fail(`${name}:\n  wasm       ${got}\n  typescript ${expected}`);
  }
  const digest = hash.toString(16).padStart(16, '0');
  if (digest !== pinned[`${prefix}fnv1a64`]) fail(`the ${prefix || 'rational '}results' digest ${digest} is not the native ${pinned[`${prefix}fnv1a64`]}`);
  for (const [key, value] of [['problems', rows.length], ['identical', identical], ['better', better.length]]) {
    if (String(value) !== pinned[`${prefix}${key}`]) fail(`${prefix}${key} ${value}, native ${pinned[`${prefix}${key}`]}`);
  }
  return { identical, better };
};
const started = performance.now();
const { identical, better } = replayRecords(records, '');
const exp = replayRecords(expRecords, 'exp-');
const elapsed = performance.now() - started;

// Chains nested far past MAX_DEPTH (the pinned multiples).
const x = '{"q":{"n":["0","1"],"d":["1"]}}';
const chain = (nodes, rootIndex) =>
  `{"contract":"rezanova-integration/problem","version":1,"variable":"x","nodes":[${nodes.join(',')}],"root":${rootIndex},"supplied":[]}`;
const leading = out => JSON.parse(decoder.decode(out)).answer?.rationalPart.n.at(-1);
const negations = Number(pinned.negations), additions = Number(pinned.additions);
const negated = [x, ...Array.from({ length: negations }, (_, i) => `{"neg":${i}}`)];
if (leading(solve(chain(negated, negations)).out) !== '1/2') fail(`${negations} nested negations do not solve`);
const added = [x];
for (let i = 0; i < additions; i++) added.push(x, `{"add":[${added.length - 1},${added.length}]}`);
if (leading(solve(chain(added, added.length - 1)).out) !== `${additions + 1}/2`) fail(`${additions} nested additions do not solve`);

// The G1 and G2 vectors, replayed inside the module.
const replayed = [];
for (const [kind, file] of [[1, 'g1.tsv'], [2, 'g2.tsv'], [3, 'exp-g1.tsv'], [4, 'exp-laws.tsv'], [5, 'exp-g2.tsv'], [6, 'factor-g1.tsv'], [7, 'g2a.tsv'], [8, 'g2b.tsv'], [9, 'g3a.tsv'], [10, 'g3b1.tsv'], [11, 'g3b2a.tsv'], [12, 'g3b2b.tsv'], [13, 'g3c.tsv'], [14, 'g4a.tsv'], [15, 'g4b.tsv'], [16, 'g5a.tsv'], [17, 'g5b.tsv'], [19, 'g5c.tsv'], [20, 'records-tower.tsv']]) {
  const text = readFileSync(path.join(vectors, file), 'utf8');
  const started = performance.now();
  const { status, out } = call(encoder.encode(text), kind);
  const ms = performance.now() - started, lines = text.trimEnd().split('\n').length;
  if (status !== 0 || decoder.decode(out) !== String(lines)) fail(`${file}: status ${status}: ${decoder.decode(out)}`);
  // PORT3 G6's records carry their time: deciding, verifying, proving and replaying every tower case.
  else replayed.push(kind === 20 ? `${file} ${lines} in ${ms.toFixed(0)} ms` : `${file} ${lines}`);
}

// PORT3 G5b's certificate verdicts: every logarithmic decision of g2b.tsv and decided hyperexponential one of g4a.tsv.
{
  const g2b = readFileSync(path.join(vectors, 'g2b.tsv'), 'utf8'), g4a = readFileSync(path.join(vectors, 'g4a.tsv'), 'utf8');
  const decided = (text, op) => text.split('\n').filter(l => l.startsWith(`${op}\t`)).filter(l => !/=>\t(error:|refused:|unsupported)/.test(l)).length;
  const want = decided(g2b, 'logdecide') + decided(g4a, 'hypd');
  const { status, out } = call(encoder.encode(g2b + g4a), 18);
  if (status !== 0 || decoder.decode(out) !== String(want)) fail(`G5b verdicts: status ${status}: ${decoder.decode(out)}, expected ${want}`);
  else replayed.push(`G5b verdicts ${want}`);
}

// Typed outcomes for bad input, and the module still solves afterwards.
const outcome = text => {
  const { status, out } = solve(text);
  const doc = status === 0 ? JSON.parse(decoder.decode(out)) : undefined;
  return `${status}:${doc?.outcome ?? ''}:${doc?.error?.code ?? ''}`;
};
for (const [what, text, want] of [
  ['malformed JSON', '{"contract":', '0:error:invalid-input'],
  ['a wrong version', '{"contract":"rezanova-integration/problem","version":2}', '0:error:invalid-input'],
  ['an exponential atom (PORT2)', chain(['{"exp":{"n":["0","1"],"d":["1"]}}'], 0), '0:exponential-antiderivative:'],
  ['independent exponential families', chain(['{"exp":{"n":["0","1"],"d":["1"]}}', '{"exp":{"n":["0","0","1"],"d":["1"]}}', '{"add":[0,1]}'], 2), '0:unsupported:'],
]) {
  const got = outcome(text);
  if (got !== want) fail(`${what}: ${got}, expected ${want}`);
}
if (call(new Uint8Array([0xff, 0xfe])).status !== 1) fail('bytes that are not UTF-8: not status 1');
if (outcome(chain([x], 0)) !== '0:antiderivative:') fail('after the refusals, the module does not solve');
if (ex.rint_version() !== 1) fail(`version ${ex.rint_version()}`);

if (timingsOut) writeFileSync(timingsOut, `${JSON.stringify({ module: path.basename(path.dirname(path.dirname(path.dirname(wasmPath)))), cases: timings }, null, 1)}\n`);
if (failures.length > 0) {
  for (const f of failures.slice(0, 20)) console.error(f);
  console.error(`Integration module: ${failures.length} failure(s)`);
  process.exitCode = 1;
} else {
  console.log(
    `Integration module: ${records.length} corpus problems as native (${identical} identical to TypeScript, ${better.length} better: ` +
      `${better.join(', ')}), ${expRecords.length} exponential problems as native (${exp.identical} identical, ${exp.better.length} better); ` +
      `${elapsed.toFixed(0)} ms in all; chains of ${negations} and ${additions} levels solve, ` +
      `vectors replayed (${replayed.join(', ')}), bad input typed.`,
  );
}
