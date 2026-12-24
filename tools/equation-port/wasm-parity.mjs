#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// W0C-1 PORT1: checks Equation's WebAssembly module (rezanova-equation-wasm) in Node with built-ins only (the rust-core
// CI job installs no npm packages); docs/architecture/equation/w0c1-port-spec.md §5–§6.
// - Harness module (built with the test-only `harness` feature): every parity vector in
//   crates/rezanova-equation/tests/vectors/base.tsv, polynomial.tsv (PORT2a), responses.tsv and routes.tsv (PORT2b)
//   (not responses-slow.tsv: the slow runs run nowhere until their gate, spec §13; `--slow` checks that file alone, for
//   the one-time check when runs join it and for the gate)
//   replays with the same tally as natively
//   (<file>-tally.txt), and the vectors' total work and allocation and the digest of every output with its usage equal
//   the native ones (<file>-outputs.txt), so 32-bit WebAssembly gives the same answers and counts work as 64-bit native does; a module given a small memory maximum traps out of memory as the typed memory stop
//   (`req_out_of_memory` = 1), and a deliberate panic traps as a crash (flag 0).
// - With --product: the module the app will load exports exactly the product functions, imports only its memory and
//   the preview listener (`env.req_preview`, PORT2b), holds none of the harness's text, answers a request (its preview
//   first), answers a refusal (no unknown chosen) as recorded, without a preview, and reports its build identity.
//
// Usage: node tools/equation-port/wasm-parity.mjs [--product | --slow] <rezanova_equation_wasm.wasm>
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const args = process.argv.slice(2);
const product = args.includes('--product');
const slowOnly = args.includes('--slow');
const file = args.find(a => !a.startsWith('--'));
if (!file) throw new Error('usage: wasm-parity.mjs [--product | --slow] <module.wasm>');
const bytes = readFileSync(file);
const vectors = path.join(root, 'crates/rezanova-equation/tests/vectors');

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

const module = new WebAssembly.Module(bytes);
const minimum = memoryMinimum(bytes);
function instance(maximumPages) {
  const memory = new WebAssembly.Memory({ initial: minimum, maximum: maximumPages });
  /** The previews handed over during the current call, in order (the bytes are valid only during the import). */
  let previews = [];
  const req_preview = (ptr, len) => { previews.push(new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len).slice())); };
  const x = new WebAssembly.Instance(module, { env: { memory, req_preview } }).exports;
  const call = (name, input) => {
    previews = [];
    let status;
    if (input === undefined) status = x[name]();
    else {
      const data = new TextEncoder().encode(input), ptr = x.req_alloc(data.length);
      new Uint8Array(memory.buffer, ptr, data.length).set(data);
      status = x[name](ptr, data.length);
      x.req_free(ptr, data.length);
    }
    return { status, text: new TextDecoder().decode(new Uint8Array(memory.buffer, x.req_out_ptr(), x.req_out_len())), previews };
  };
  return { x, call, memory };
}
const fail = message => { console.error(`FAIL ${message}`); process.exit(1); };
const PRODUCT = ['memory?', 'req_alloc', 'req_build', 'req_free', 'req_out_len', 'req_out_of_memory', 'req_out_ptr', 'req_solve', 'req_version'];

const imports = WebAssembly.Module.imports(module).map(i => `${i.module}.${i.name}:${i.kind}`);
if (imports.join() !== 'env.memory:memory,env.req_preview:function') fail(`imports ${imports.join()}`);

if (product) {
  const exports = WebAssembly.Module.exports(module).map(e => e.name).filter(n => n !== 'memory' && !n.startsWith('__')).sort();
  const expected = PRODUCT.filter(n => n !== 'memory?');
  if (exports.join() !== expected.join()) fail(`exports ${exports.join()} (expected ${expected.join()})`);
  // Text only the harness has (the engine's own messages say "differs" too, since PORT2b's verifier joined the module).
  for (const text of ['deliberate crash', 'with the recorded floats', 'by meaning']) if (bytes.includes(Buffer.from(text))) fail(`the product module holds harness text "${text}"`);
  const { call } = instance(16_384);
  const build = call('req_build');
  if (!/^rezanova-equation \d+\.\d+\.\d+ fnv1a64:[0-9a-f]{16}$/u.test(build.text)) fail(`build identity ${build.text}`);
  const request = (targets) => `{"rows":[{"kind":"relation","json":["Equal",["Power","x",2],4],"symbols":["x"],"signs":["eq"],"source":0}],"input":[{"math":"x^2=4"}],"targets":${targets},"domain":"real","limits":{"work":20000000000,"allocation":1000000000000},"digits":6}`;
  const answer = call('req_solve', request('["x"]'));
  if (answer.status !== 0) fail(`req_solve gave ${answer.status} ${answer.text}`);
  const response = JSON.parse(answer.text);
  if (response.document.outcomeKind !== 'success' || !/x = -2/u.test(response.presentations.exact.plainText)) fail(`req_solve gave ${answer.text.slice(0, 400)}`);
  if (answer.previews.length !== 1) fail(`${answer.previews.length} previews`);
  const preview = JSON.parse(answer.previews[0]);
  if (Object.keys(preview).join() !== 'request,presentations,rowNotes,assumptionsComplete' || JSON.stringify(preview.presentations) !== JSON.stringify(response.presentations)) fail(`the preview ${answer.previews[0].slice(0, 400)}`);
  // No unknown chosen (x is a parameter): the systems gate refuses, as recorded, and a refusal has no preview.
  const parametric = call('req_solve', request('[]'));
  const refused = parametric.status === 0 ? JSON.parse(parametric.text) : undefined;
  const outcome = refused?.document?.primary?.outcome;
  if (!outcome || outcome.kind !== 'incomplete' || outcome.reason !== 'several target variables' || refused.document.error !== 'No answer (incomplete).' || parametric.previews.length) fail(`a refusal gave ${parametric.text.slice(0, 400)}`);
  if (call('req_solve', '[1]').status !== 2) fail('a non-object request is not refused');
  // A solve that runs out of memory on its way is the typed memory stop: a recorded problem that needs about 7 MiB, with
  // room for half a MiB. The input is taken in first, so the trap can only come from the solve.
  const heavy = readFileSync(path.join(root, 'benchmarks/equation/requests.jsonl'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).find(l => l.id === 'grpA-L474');
  const { x: tight, memory } = instance(minimum + 8), bytesIn = new TextEncoder().encode(JSON.stringify(heavy.request));
  const at = tight.req_alloc(bytesIn.length);
  new Uint8Array(memory.buffer, at, bytesIn.length).set(bytesIn);
  try { tight.req_solve(at, bytesIn.length); fail('a solve without enough memory returned'); } catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e;
    if (tight.req_out_of_memory() !== 1) fail('the out-of-memory flag is not set after a solve ran out');
  }
  console.log(`product module: exports ${expected.length} functions, imports its memory and the preview listener, no harness text, answers with its preview first, ${build.text}`);
  process.exit(0);
}

// The base layers' vectors (PORT1), the polynomial decision's (PORT2a), the responses and the routes (PORT2b): the same
// tally, and the same work, allocation and outputs' digest, as natively (routes have no outputs file: no work is
// counted, the route is the output).
for (const file of slowOnly ? ['responses-slow'] : ['base', 'polynomial', 'responses', 'routes']) {
  const text = readFileSync(path.join(vectors, `${file}.tsv`), 'utf8');
  const started = Date.now();
  const { call } = instance(65_536);
  const replay = call('req_vectors', text);
  const tally = readFileSync(path.join(vectors, `${file}-tally.txt`), 'utf8').trim();
  if (replay.status !== 0) fail(`${file} vectors: ${replay.text.slice(0, 2000)}`);
  if (replay.text !== tally) fail(`${file} tally ${replay.text} (native ${tally})`);
  if (file === 'routes') {
    console.log(`${file} vectors: ${replay.text}, as native (${Math.round((Date.now() - started) / 1000)} s)`);
    continue;
  }
  const outputs = call('req_outputs', text);
  const nativeOutputs = readFileSync(path.join(vectors, `${file}-outputs.txt`), 'utf8').trim();
  if (outputs.status !== 0 || outputs.text !== nativeOutputs) fail(`${file}: work, allocation and outputs ${outputs.text} (native ${nativeOutputs})`);
  console.log(`${file} vectors: ${replay.text}; work, allocation and the outputs' digest ${outputs.text}, as native (${Math.round((Date.now() - started) / 1000)} s)`);
}

// The typed memory stop: a small maximum, then allocation until it fails, by large blocks and by small ones (the pool's).
for (const kind of ['memory', 'small-memory']) {
  const small = instance(minimum + 64);
  try { small.call('req_test', kind); fail('allocating forever returned'); } catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e;
    if (small.x.req_out_of_memory() !== 1) fail('the out-of-memory flag is not set after the memory trap');
  }
}
// A crash: a panic traps with the flag clear.
{
  const crash = instance(minimum + 64);
  try { crash.call('req_test', 'panic'); fail('the deliberate panic returned'); } catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e;
    if (crash.x.req_out_of_memory() !== 0) fail('a crash reads as the memory stop');
  }
}
console.log('memory stop and crash: typed as expected');
