#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// GRAPH-KERNEL1 K1: checks Graphing's WebAssembly module (rezanova-graph-wasm) in Node with built-ins only (the
// rust-core CI job installs no npm packages); docs/architecture/graphing/k1-core-spec.md G3 to G6.
// - Harness module (built with the test-only `harness` feature): the rounding replay (G3), the interval replay (G4) and
//   the tape replay (G5) return the digests pinned in crates/rezanova-graph-wasm/tests/ (round-digest.txt,
//   interval-digest.txt, tape-digest.txt), the same
//   ones the native test checks for both digit sizes. So the kernel's rounded bounds, its intervals and their
//   decorations are the same bits natively and in this WebAssembly build. The exact tier's X1a replay
//   (x1-exact-spec.md: prime fields, transforms, chains and tiles; x1a-digest.txt) does the same for its four-lane
//   kernels in the SIMD build, and its X1b replay (polynomials over Z: trees, chains, certified gcd and square-free
//   split, fast per-prime algorithms; x1b-digest.txt) and X1c replay (two variables over Z: resultants, chains,
//   truncation chains, certified gcd and square-free split; x1c-digest.txt) for the big integers' 32-bit digits.
// - With --product: the module the app will load imports nothing, exports exactly the product functions (so it holds
//   nothing of the replays), and answers the scripted session of crates/rezanova-graph-wasm/tests/session.txt through
//   its real exports with the statuses and output digests pinned natively (G6): identical bytes on every target.
//   It also answers the whole corpus of the repository's formulas (G7a: crates/rezanova-graph/tests/vectors/corpus/
//   k1-corpus.json, both readings of every tape, every box) with the digest pinned natively in corpus-digest.txt.
//
// Usage: node tools/graph-kernel-parity.mjs [--product] <rezanova_graph_wasm.wasm>
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const product = args.includes('--product');
const file = args.find(a => !a.startsWith('--'));
if (!file) throw new Error('usage: graph-kernel-parity.mjs [--product] <module.wasm>');
const fail = message => { console.error(`FAIL ${message}`); process.exit(1); };
const PRODUCT = ['rg_alloc', 'rg_evaluate', 'rg_free', 'rg_load', 'rg_max_depth', 'rg_max_exact_bits', 'rg_max_instructions', 'rg_max_list_length', 'rg_max_symbols', 'rg_max_tapes', 'rg_out_len', 'rg_out_ptr', 'rg_release', 'rg_version'];

const module = new WebAssembly.Module(readFileSync(file));
const imports = WebAssembly.Module.imports(module).map(i => `${i.module}.${i.name}:${i.kind}`);
if (imports.length !== 0) fail(`the module imports ${imports.join()}; the kernel takes nothing from its host`);
const exported = WebAssembly.Module.exports(module).filter(e => e.kind === 'function').map(e => e.name).sort();

if (product) {
  if (exported.join() !== PRODUCT.join()) fail(`the product module exports ${exported.join()}, not ${PRODUCT.join()}`);
  // The scripted session, through the real exports: every call's status and the digest of its output equal the
  // lines pinned natively (crates/rezanova-graph-wasm/tests/session.txt and session-expected.txt).
  const tests = path.join(root, 'crates/rezanova-graph-wasm/tests');
  const script = readFileSync(path.join(tests, 'session.txt'), 'utf8').split('\n').filter(line => line !== '' && !line.startsWith('#'));
  const expected = readFileSync(path.join(tests, 'session-expected.txt'), 'utf8').trim().split('\n');
  if (script.length !== expected.length) fail(`the session has ${script.length} calls and ${expected.length} pinned answers`);
  const x = new WebAssembly.Instance(module, {}).exports;
  const output = () => new Uint8Array(x.memory.buffer, x.rg_out_ptr(), x.rg_out_len()).slice();
  const withBytes = (bytes, f) => {
    const ptr = x.rg_alloc(bytes.length);
    new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
    const status = f(ptr, bytes.length);
    x.rg_free(ptr, bytes.length);
    return status;
  };
  const number = text => (text === 'inf' ? Infinity : text === '-inf' ? -Infinity : text === 'nan' ? NaN : Number(text));
  const numbers = text => text.split(',').filter(part => part !== '').map(number);
  const batch = (flags, parameters, boxesText) => {
    const boxes = boxesText.split(';').map(numbers);
    const count = boxes.length === 1 && boxes[0].length === 0 ? 0 : boxes.every(bounds => bounds.length === 0) ? 1 : boxes.length;
    const values = [...(parameters === '-' ? [] : numbers(parameters)), ...boxes.flat()];
    const view = new DataView(new ArrayBuffer(8 + 8 * values.length));
    view.setUint32(0, Number(flags), true);
    view.setUint32(4, count, true);
    values.forEach((value, k) => view.setFloat64(8 + 8 * k, value, true));
    return new Uint8Array(view.buffer);
  };
  // FNV-1a, 64 bits.
  const digest = bytes => { let hash = 0xcbf29ce484222325n; for (const byte of bytes) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n); return hash.toString(16).padStart(16, '0'); };
  script.forEach((line, k) => {
    const space = line.indexOf(' ');
    const [call, rest] = space < 0 ? [line, ''] : [line.slice(0, space), line.slice(space + 1)];
    const words = rest.split(' ');
    let status;
    if (call === 'load') status = withBytes(new TextEncoder().encode(rest), (ptr, len) => x.rg_load(ptr, len));
    else if (call === 'release') status = x.rg_release(Number(rest));
    else if (call === 'evaluate') status = withBytes(batch(words[1], words[2], words[3]), (ptr, len) => x.rg_evaluate(Number(words[0]), ptr, len));
    else if (call === 'raw') status = withBytes(Uint8Array.from(words[1].match(/../g).map(pair => parseInt(pair, 16))), (ptr, len) => x.rg_evaluate(Number(words[0]), ptr, len));
    else fail(`${call} is not a call of the session`);
    const got = `${status} ${digest(output())}`;
    if (got !== expected[k]) fail(`call ${k + 1} of the session (${line.slice(0, 40)}…) gives ${got} in this module and ${expected[k]} natively`);
  });
  // The corpus (G7a), call for call as crates/rezanova-graph-wasm/tests/corpus.rs makes them natively: load, one
  // batch of all boxes per parameter value, release; each call's status (four bytes) and output go into one digest.
  const corpus = JSON.parse(readFileSync(path.join(root, 'crates/rezanova-graph/tests/vectors/corpus/k1-corpus.json'), 'utf8'));
  const [pinnedCalls, pinnedDigest] = readFileSync(path.join(tests, 'corpus-digest.txt'), 'utf8').trim().split(' ');
  let hash = 0xcbf29ce484222325n, calls = 0;
  const feed = bytes => { for (const byte of bytes) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n); };
  const count = status => { feed(new Uint8Array(new Uint32Array([status]).buffer)); feed(output()); calls += 1; return status === 0; };
  const replay = (tape, symbols, boxes) => {
    if (!count(withBytes(new TextEncoder().encode(tape), (ptr, len) => x.rg_load(ptr, len)))) return;
    const handle = new DataView(output().buffer).getUint32(0, true);
    const names = symbols.filter(symbol => symbol.kind === 'box').map(symbol => symbol.name);
    const parameterCount = symbols.length - names.length;
    const cells = names.length === 0 ? boxes.slice(0, 1) : boxes;
    for (const value of parameterCount > 0 ? corpus.parameters : corpus.parameters.slice(0, 1)) {
      const view = new DataView(new ArrayBuffer(8 + 8 * (parameterCount + 2 * names.length * cells.length)));
      view.setUint32(4, cells.length, true);
      let at = 8;
      const put = hex => { view.setBigUint64(at, BigInt(`0x${hex}`), true); at += 8; };
      for (let k = 0; k < parameterCount; k += 1) put(value);
      for (const cell of cells) {
        const bounds = cell.split(' ');
        // x and t take a box's first range, every other variable its second.
        for (const name of names) { const first = name === 'x' || name === 't' ? 0 : 2; put(bounds[first]); put(bounds[first + 1]); }
      }
      count(withBytes(new Uint8Array(view.buffer), (ptr, len) => x.rg_evaluate(handle, ptr, len)));
    }
    count(x.rg_release(handle));
  };
  for (const list of corpus.lists) replay(list.tape, list.symbols, corpus.boxes);
  for (const entry of corpus.cases) for (const reading of ['typescript', 'true']) replay(entry[reading], entry.symbols, [...corpus.boxes, ...entry.boxes]);
  const corpusDigest = `${calls} ${hash.toString(16).padStart(16, '0')}`;
  if (corpusDigest !== `${pinnedCalls} ${pinnedDigest}`) fail(`the corpus gives ${corpusDigest} in this module and ${pinnedCalls} ${pinnedDigest} natively`);
  console.log(`Graphing's product module: the corpus (${corpus.cases.length} formulas in two readings, ${calls} calls) answers as natively.`);
  const limits = ['rg_max_tapes', 'rg_max_instructions', 'rg_max_symbols', 'rg_max_list_length', 'rg_max_depth', 'rg_max_exact_bits'].map(name => `${name.slice(7)} ${x[name]()}`).join(', ');
  console.log(`Graphing's product module: no imports; exports ${exported.length} functions; the session of ${script.length} calls answers as natively; version ${x.rg_version()}; limits: ${limits}.`);
} else {
  const exports = new WebAssembly.Instance(module, {}).exports;
  // Each replay with its pinned line: "<rounds> <16 hexadecimal digits>".
  const replays = [['rounding', 'rg_round_digest', 'round-digest.txt'], ['interval', 'rg_interval_digest', 'interval-digest.txt'], ['tape', 'rg_tape_digest', 'tape-digest.txt'], ['X1a exact', 'rg_x1a_digest', 'x1a-digest.txt'], ['X1b exact', 'rg_x1b_digest', 'x1b-digest.txt'], ['X1c exact', 'rg_x1c_digest', 'x1c-digest.txt']];
  for (const [name, entry, pinnedFile] of replays) {
    const [count, pinned, ...rest] = readFileSync(path.join(root, 'crates/rezanova-graph-wasm/tests', pinnedFile), 'utf8').trim().split(/\s+/);
    if (rest.length !== 0 || !/^[1-9]\d*$/.test(count) || !/^[0-9a-f]{16}$/.test(pinned)) fail(`${pinnedFile} is not "<rounds> <16 hexadecimal digits>"`);
    if (typeof exports[entry] !== 'function') fail(`the module has no ${entry}: build it with --features harness`);
    const digest = BigInt.asUintN(64, exports[entry](Number(count))).toString(16).padStart(16, '0');
    if (digest !== pinned) fail(`the ${name} replay of ${count} rounds gives ${digest} in this module and ${pinned} natively`);
    console.log(`Graphing's ${name} replay: ${count} rounds give ${digest}, the digest pinned natively.`);
  }
}
