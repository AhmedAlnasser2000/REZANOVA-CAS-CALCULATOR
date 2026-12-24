#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// PORT1 G5: checks Integration's WebAssembly module (rezanova-integration-wasm, built with the test-only `harness`
// feature) in Node with built-ins only (the rust-core CI job installs no npm packages):
// - every corpus problem in crates/rezanova-integration/tests/vectors/records.tsv and records-exp.tsv (PORT2) solves
//   through `rint_record` (the record-level entry, harness builds only since PORT4 G1), and its
//   compared part equals the TypeScript referee's record byte for byte; where TypeScript stopped (`resource-limit`),
//   an antiderivative counts as better than the referee;
// - the same answer everywhere: the FNV-1a digest of every full result (answer, readable form, proof and usage) and
//   the counts equal crates/rezanova-integration/tests/vectors/records-digest.txt, which the native test pins;
// - chains nested far past MAX_DEPTH (the pinned depths) solve;
// - the G1 and G2 differential vectors, and PORT2's G1 vectors, field laws and G2 vectors, replay inside the module
//   (`rint_vectors`), through the kernel's own harness, and so do PORT3 G1's factorization vectors, G2a's Q(x)
//   building blocks, G2b's logarithmic decision and G3a's tower arithmetic;
// - malformed input and bytes that are not UTF-8 give typed outcomes, and the module goes on;
// - PORT4 G1: the page vectors (page.tsv, TypeScript's page answers) replay inside the module (`kind` 21) with the
//   counts the native test pins, and so do PORT4 G2a's and G2b's number-field vectors (port4-g2a.jsonl, `kind` 22;
//   port4-g2b.jsonl, `kind` 23), and PORT4 G3's finite-field and reduced-curve vectors (port4-g3.jsonl, `kind` 24;
//   port4-g3r.jsonl, `kind` 25), PORT4 G4's number-field presentation and splitting vectors (port4-g4.jsonl,
//   `kind` 26; port4-g4r.jsonl, `kind` 27), PORT4 G5's Cantor and balanced divisor vectors (port4-g5.jsonl,
//   `kind` 28) and G5b's Pell vectors (port4-g5b.jsonl, `kind` 29), PORT4 G7's finite-field Cantor, balanced,
//   Pell and class-order vectors (port4-g7.jsonl, `kind` 30), and PORT4 G8's function-field vectors (port4-g8.jsonl,
//   `kind` 31; port4-g8r.jsonl, `kind` 32), PORT4 G9's curves over their exact constants (port4-g9.jsonl, `kind` 33;
//   port4-g9r.jsonl, `kind` 34), PORT4 G10's places, divisors, Riemann–Roch and hyperelliptic classes
//   (port4-g10.jsonl, `kind` 35; port4-g10r.jsonl, `kind` 36), and PORT4 G11's differentials, reductions, residues,
//   primitives and genus-zero route (port4-g11.jsonl, `kind` 37; port4-g11r.jsonl, `kind` 38), PORT4 G12's divisor
//   specialization and torsion (port4-g12.jsonl, `kind` 39; port4-g12r.jsonl, `kind` 40), and PORT4 G13's algebraic
//   decision (port4-g13.jsonl, `kind` 41; port4-g13r.jsonl, `kind` 42), and PORT4 G15a's proof round trips over the
//   same files (`kind` 43 and 44: elementary, holomorphic, infinity and non-torsion counts), PORT4 G15b's
//   residue-divisor round trips over them (`kind` 45 and 46: problems, components and divisors), and PORT4 G15c's
//   non-torsion proofs over them (`kind` 47 and 48: problems, two-prime proofs and bound proofs), and PORT4 G15d's
//   route C over them (`kind` 49 and 50: problems and route C proofs).
// The module imports its memory (the shared loader's convention, PORT4 G1); this gives it one with the loader's
// maximum for Integration, 1 GiB, and a preview listener.
// With --product, it checks the product module instead (built without `harness`, the module the app loads): it
// imports only its memory and the preview listener, exports exactly the product functions, holds none of the
// harness's text (so no test code ships), and answers a classic integral through the page's request.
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

/** The pages the module's imported memory needs at least (its declared minimum). */
function memoryMinimum(b) {
  let i = 8;
  const leb = () => { let v = 0, shift = 0, x; do { x = b[i++]; v += (x & 0x7f) * 2 ** shift; shift += 7; } while (x & 0x80); return v; };
  const skipName = () => { const n = leb(); i += n; };
  while (i < b.length) {
    const id = b[i++], size = leb(), end = i + size;
    if (id !== 2) { i = end; continue; }
    for (let count = leb(); count > 0; count--) {
      skipName(); skipName();
      const kind = b[i++];
      if (kind === 0) leb();
      else if (kind === 1) { i++; const f = leb(); leb(); if (f & 1) leb(); }
      else if (kind === 2) { const f = leb(), min = leb(); if (f & 1) leb(); return min; }
      else { i += 2; }
    }
  }
  throw new Error('the module imports no memory');
}
const wasmBytes = readFileSync(wasmPath);
const wasmModule = new WebAssembly.Module(wasmBytes);
const memory = new WebAssembly.Memory({ initial: memoryMinimum(wasmBytes), maximum: 16_384 });
let previews = [];
const rint_preview = (ptr, len) => { previews.push(new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len).slice())); };
const ex = new WebAssembly.Instance(wasmModule, { env: { memory, rint_preview } }).exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

/** Calls `rint_record` (or, with a kind, `rint_vectors`; with `page`, `rint_solve`) on raw bytes: the status and the
 * output text. */
function call(bytes, kind, page = false) {
  previews = [];
  const ptr = ex.rint_alloc(bytes.length);
  new Uint8Array(memory.buffer, ptr, bytes.length).set(bytes);
  const status = page ? ex.rint_solve(ptr, bytes.length) : kind === undefined ? ex.rint_record(ptr, bytes.length) : ex.rint_vectors(kind, ptr, bytes.length);
  ex.rint_free(ptr, bytes.length);
  const out = new Uint8Array(memory.buffer, ex.rint_out_ptr(), ex.rint_out_len()).slice();
  return { status, out };
}
const solve = text => call(encoder.encode(text));
/** The page's request for `\int \frac{1}{x^2+1}\,dx` (the Compute Engine's parse). */
const PAGE_REQUEST = JSON.stringify({ action: 'solve', source: '\\int \\frac{1}{x^2+1}\\,dx', limits: { work: 38_600_000_000, allocation: 11_600_000_000 },
  tree: '{"fn":["Integrate",{"fn":["Divide",{"num":"1"},{"fn":["Add",{"fn":["Power",{"sym":"x"},{"num":"2"}]},{"num":"1"}]}]},{"sym":"x"}]}' });

/** The compared part of a result (as the contract's `compared_part`): everything before `readable` or `usage`. */
function compared(text) {
  const cut = text.includes(',"readable":') ? text.indexOf(',"readable":') : text.indexOf(',"usage":');
  return `${text.slice(0, cut)}}`;
}

const failures = [];
const fail = message => failures.push(message);
const PRODUCT_EXPORTS = ['rint_alloc', 'rint_build', 'rint_free', 'rint_out_len', 'rint_out_of_memory', 'rint_out_ptr', 'rint_solve', 'rint_version'];
const PRODUCT_IMPORTS = ['env.memory:memory', 'env.rint_preview:function'];
if (product) {
  const exports = Object.keys(ex).sort();
  const imports = WebAssembly.Module.imports(wasmModule).map(i => `${i.module}.${i.name}:${i.kind}`).sort();
  const response = JSON.parse(decoder.decode(call(encoder.encode(PAGE_REQUEST), undefined, true).out));
  const answered = response.document?.outcomeKind === 'success' && previews.length === 1;
  // A solve that runs out of memory on its way traps with the out-of-memory flag set (the typed memory stop): a recorded
  // page problem that needs about 400 KiB, with room for 128. The input is taken in first, so the trap can only come from
  // the solve.
  const pages = memoryMinimum(wasmBytes), small = new WebAssembly.Memory({ initial: pages, maximum: pages + 2 });
  const tight = new WebAssembly.Instance(wasmModule, { env: { memory: small, rint_preview: () => {} } }).exports;
  const [, source, , tree] = readFileSync(path.join(root, 'crates/rezanova-integration/tests/vectors/page.tsv'), 'utf8').split('\n').map(l => l.split('\t'))
    .find(c => c[0].startsWith('core:x:g=[1]/[0 1]:{[-2 -3 1 2 1]/[1 2 1]|[2'));
  const request = encoder.encode(JSON.stringify({ ...JSON.parse(PAGE_REQUEST), source: JSON.parse(source), tree })), ptr = tight.rint_alloc(request.length);
  let memoryStop = false;
  new Uint8Array(small.buffer, ptr, request.length).set(request);
  try {
    tight.rint_solve(ptr, request.length);
  } catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e;
    memoryStop = tight.rint_out_of_memory() === 1;
  }
  // The harness's own messages must not be in the module: the linker left the test support out.
  const bytes = wasmBytes.toString('latin1');
  const harnessText = ['unknown vector operation', 'the vector kind is not 1 to 42', 'the early answer is not the document'].filter(t => bytes.includes(t));
  if (JSON.stringify(exports) !== JSON.stringify(PRODUCT_EXPORTS) || JSON.stringify(imports) !== JSON.stringify(PRODUCT_IMPORTS) || !answered || !memoryStop || harnessText.length > 0) {
    console.error(`Integration product module: exports ${exports.join(', ')}; imports ${imports.join(', ')}; answered ${answered}; typed memory stop ${memoryStop}; harness text ${harnessText.join(', ') || 'none'}`);
    process.exit(1);
  }
  console.log(`Integration product module: imports only its memory and the preview listener, exports only ${PRODUCT_EXPORTS.join(', ')}, holds no harness code, answers a classic integral with its early answer first.`);
  process.exit(0);
}
if (typeof ex.rint_vectors !== 'function' || typeof ex.rint_record !== 'function') {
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

// PORT4 G1's page vectors: TypeScript's page answers, replayed inside the module with the native test's counts.
{
  const { status, out } = call(encoder.encode(readFileSync(path.join(vectors, 'page.tsv'), 'utf8')), 21);
  const want = `${pinned['page-identical']} ${pinned['page-better']}`;
  if (status !== 0 || decoder.decode(out) !== want) fail(`page.tsv: status ${status}: ${decoder.decode(out).slice(0, 600)}, expected ${want}`);
  else replayed.push(`page.tsv ${want.replace(' ', ' identical, ')} better`);
}

// PORT4 G2a's number-field vectors (TypeScript's captured answers), replayed inside the module with the native test's
// counts: identical, better, both stop, deferred to G2b.
{
  const started = performance.now();
  const { status, out } = call(encoder.encode(readFileSync(path.join(vectors, 'port4-g2a.jsonl'), 'utf8')), 22);
  const ms = performance.now() - started;
  const want = ['identical', 'better', 'both-stop', 'deferred'].map(k => pinned[`port4-g2a-${k}`]).join(' ');
  if (status !== 0 || decoder.decode(out) !== want) fail(`port4-g2a.jsonl: status ${status}: ${decoder.decode(out).slice(0, 600)}, expected ${want}`);
  else replayed.push(`port4-g2a.jsonl ${want} (identical, better, both stop, deferred) in ${ms.toFixed(0)} ms`);
}

// PORT4 G2b's vectors (factorization over towers, norms, resultants, matrices, derivatives): identical, better, both
// stop, skipped by kind.
{
  const started = performance.now();
  const { status, out } = call(encoder.encode(readFileSync(path.join(vectors, 'port4-g2b.jsonl'), 'utf8')), 23);
  const ms = performance.now() - started;
  const want = pinned['port4-g2b'] === undefined ? undefined : readFileSync(path.join(vectors, 'records-digest.txt'), 'utf8').split('\n').find(l => l.startsWith('port4-g2b ')).slice('port4-g2b '.length);
  if (status !== 0 || decoder.decode(out) !== want) fail(`port4-g2b.jsonl: status ${status}: ${decoder.decode(out).slice(0, 600)}, expected ${want}`);
  else replayed.push(`port4-g2b.jsonl ${want} (identical, better, both stop, skipped) in ${ms.toFixed(0)} ms`);
}

// PORT4 G3's vectors: the capture's finite-field calls (`kind` 24) and the calls recorded while TypeScript solved the
// saved problems (`kind` 25); identical, better, both stop, deferred.
for (const [kind, file, key] of [[24, 'port4-g3.jsonl', 'port4-g3 '], [25, 'port4-g3r.jsonl', 'port4-g3r ']]) {
  const started = performance.now();
  const { status, out } = call(encoder.encode(readFileSync(path.join(vectors, file), 'utf8')), kind);
  const ms = performance.now() - started;
  const want = readFileSync(path.join(vectors, 'records-digest.txt'), 'utf8').split('\n').find(l => l.startsWith(key))?.slice(key.length);
  if (status !== 0 || decoder.decode(out) !== want) fail(`${file}: status ${status}: ${decoder.decode(out).slice(0, 600)}, expected ${want}`);
  else replayed.push(`${file} ${want} (identical, better, both stop, deferred) in ${ms.toFixed(0)} ms`);
}

// PORT4 G4's vectors: the capture's and the referee's calls (`kind` 26) and the calls recorded while TypeScript solved
// the saved problems (`kind` 27); identical, better, both stop.
for (const [kind, file, key] of [[26, 'port4-g4.jsonl', 'port4-g4 '], [27, 'port4-g4r.jsonl', 'port4-g4r ']]) {
  const started = performance.now();
  const { status, out } = call(encoder.encode(readFileSync(path.join(vectors, file), 'utf8')), kind);
  const ms = performance.now() - started;
  const want = readFileSync(path.join(vectors, 'records-digest.txt'), 'utf8').split('\n').find(l => l.startsWith(key))?.slice(key.length);
  if (status !== 0 || decoder.decode(out) !== want) fail(`${file}: status ${status}: ${decoder.decode(out).slice(0, 600)}, expected ${want}`);
  else replayed.push(`${file} ${want} (identical, better, both stop) in ${ms.toFixed(0)} ms`);
}

// PORT4 G5's vectors: Cantor's and the balanced divisor arithmetic (`kind` 28) and the bounded Pell solver (`kind` 29);
// PORT4 G7's over finite fields, with the class orders (`kind` 30); PORT4 G8's function fields over Q(x) (`kind` 31,
// the recorded ones `kind` 32); PORT4 G9's curves over their exact constants (`kind` 33, the recorded ones `kind` 34);
// PORT4 G10's places, divisors, Riemann–Roch and hyperelliptic classes (`kind` 35, the recorded ones `kind` 36);
// PORT4 G11's differentials, reductions, residues, primitives and genus-zero route (`kind` 37, the recorded ones
// `kind` 38); PORT4 G12's divisor specialization and torsion (`kind` 39, the recorded ones `kind` 40); PORT4 G13's
// algebraic decision (`kind` 41, the recorded ones `kind` 42); identical, better, both stop. PORT4 G15a's proof round
// trips over G13's files (`kind` 43 and 44, keys `port4-g15a` and `port4-g15ar`); PORT4 G15b's residue divisors
// (`kind` 45 and 46, keys `port4-g15b` and `port4-g15br`); PORT4 G15c's non-torsion proofs (`kind` 47 and 48, keys
// `port4-g15c` and `port4-g15cr`); PORT4 G15d's route C (`kind` 49 and 50, keys `port4-g15d` and `port4-g15dr`);
// PORT4 G15e's route D and the default route C at its prime (`kind` 51 and 52, keys `port4-g15e` and `port4-g15er`);
// PORT4 G17's canonical records (`kind` 53, key `port4-g17`: the problems, elementary, not elementary, the digest).
for (const [kind, file, key] of [[28, 'port4-g5.jsonl', 'port4-g5 '], [29, 'port4-g5b.jsonl', 'port4-g5b '], [30, 'port4-g7.jsonl', 'port4-g7 '],
  [31, 'port4-g8.jsonl', 'port4-g8 '], [32, 'port4-g8r.jsonl', 'port4-g8r '], [33, 'port4-g9.jsonl', 'port4-g9 '],
  [34, 'port4-g9r.jsonl', 'port4-g9r '], [35, 'port4-g10.jsonl', 'port4-g10 '], [36, 'port4-g10r.jsonl', 'port4-g10r '],
  [37, 'port4-g11.jsonl', 'port4-g11 '], [38, 'port4-g11r.jsonl', 'port4-g11r '], [39, 'port4-g12.jsonl', 'port4-g12 '],
  [40, 'port4-g12r.jsonl', 'port4-g12r '], [41, 'port4-g13.jsonl', 'port4-g13 '], [42, 'port4-g13r.jsonl', 'port4-g13r '],
  [43, 'port4-g13.jsonl', 'port4-g15a '], [44, 'port4-g13r.jsonl', 'port4-g15ar '],
  [45, 'port4-g13.jsonl', 'port4-g15b '], [46, 'port4-g13r.jsonl', 'port4-g15br '],
  [47, 'port4-g13.jsonl', 'port4-g15c '], [48, 'port4-g13r.jsonl', 'port4-g15cr '],
  [49, 'port4-g13.jsonl', 'port4-g15d '], [50, 'port4-g13r.jsonl', 'port4-g15dr '],
  [51, 'port4-g13.jsonl', 'port4-g15e '], [52, 'port4-g13r.jsonl', 'port4-g15er '],
  [53, 'records-alg.jsonl', 'port4-g17 ']]) {
  const started = performance.now();
  const { status, out } = call(encoder.encode(readFileSync(path.join(vectors, file), 'utf8')), kind);
  const ms = performance.now() - started;
  const want = readFileSync(path.join(vectors, 'records-digest.txt'), 'utf8').split('\n').find(l => l.startsWith(key))?.slice(key.length);
  if (status !== 0 || decoder.decode(out) !== want) fail(`${file}: status ${status}: ${decoder.decode(out).slice(0, 600)}, expected ${want}`);
  else replayed.push(`${file} ${want} (${kind >= 53 ? 'problems, elementary, not elementary, digest' : kind >= 51 ? 'problems, route D, default route C, pairings' : kind >= 49 ? 'problems, route C' : kind >= 47 ? 'problems, two primes, bound' : kind >= 45 ? 'problems, components, divisors' : kind >= 43 ? 'elementary, holomorphic, infinity, non-torsion' : 'identical, better, both stop'}) in ${ms.toFixed(0)} ms`);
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
if (ex.rint_build() !== 0 || !decoder.decode(new Uint8Array(memory.buffer, ex.rint_out_ptr(), ex.rint_out_len()).slice()).startsWith('rezanova-integration ')) fail('the build identity');
if (ex.rint_out_of_memory() !== 0) fail('an allocation failed');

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
