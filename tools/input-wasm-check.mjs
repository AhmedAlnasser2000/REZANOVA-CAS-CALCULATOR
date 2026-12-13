#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// Checks the input language's WebAssembly module (W0A-4 INPUT1 part 4c-1, rezanova-input-wasm) in Node with
// built-ins only (the rust-core CI job installs no npm packages):
// - every parity-corpus row binds through the module; its bound problem is contract version 2, and every position
//   (readings, diagnostics, fixes, tree nodes) lies inside the row in UTF-16 code units;
// - the module's output equals the native output byte for byte: the FNV-1a digest of all rows' contracts and the
//   row counts match crates/rezanova-input/tests/data/corpus-contract.txt, which a native test pins;
// - nesting at the bound (ri_max_depth, never a literal) binds, one level more is the typed error too-deep, and the
//   module still binds the next row;
// - malformed input, a wrong version and bytes that are not UTF-8 give their statuses, and the module goes on;
// - the meanings document (ri_meanings, W0A-8) lists the registry with its conventional symbols;
// - the rules document (ri_rules, W0B-1 1b) lists every rule with its level and title.
// - the build identity (ri_build, W0B-2 CONTRACT1) is the input crate's version and the FNV-1a 64 hash of today's
//   sources, as crates/rezanova-input-wasm/fingerprint.rs computes it (its source list is read from that file), so a
//   module built from other sources fails.
//
// Usage: node tools/input-wasm-check.mjs <rezanova_input_wasm.wasm>
import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = process.argv[2] ?? path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_input_wasm.wasm');
const corpus = JSON.parse(readFileSync(path.join(root, 'tools/equation-parity/corpus.json'), 'utf8'));
const pinned = Object.fromEntries(
  readFileSync(path.join(root, 'crates/rezanova-input/tests/data/corpus-contract.txt'), 'utf8')
    .trim()
    .split('\n')
    .map(line => line.split(' ')),
);

const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const ex = instance.exports;
const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

/** Binds raw bytes: the status and the output's bytes. */
function bindBytes(bytes) {
  const ptr = ex.ri_alloc(bytes.length);
  new Uint8Array(ex.memory.buffer, ptr, bytes.length).set(bytes);
  const status = ex.ri_bind(ptr, bytes.length);
  ex.ri_free(ptr, bytes.length);
  const out = new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()).slice();
  return { status, out };
}

const rowsDoc = rows => JSON.stringify({ contract: 'rezanova-input/rows', version: 2, rows });
const bindRows = rows => bindBytes(encoder.encode(rowsDoc(rows)));

const failures = [];
const fail = message => {
  failures.push(message);
};

/** Every position in a one-row bound problem lies inside the row (UTF-16 units). */
function checkPositions(doc, latex) {
  const len = latex.length;
  const at = (a, where) => {
    if (a.row !== 0 || a.field !== 'main' || !(a.start >= 0 && a.start <= a.end && a.end <= len)) {
      fail(`${JSON.stringify(latex)}: ${where} at ${JSON.stringify(a)} outside 0..${len}`);
    }
  };
  for (const r of doc.readings) {
    at(r.at, `reading ${r.rule}`);
    for (const f of r.switches) for (const e of f.edits) at(e.at, `switch of ${r.rule}`);
  }
  for (const d of doc.diagnostics) {
    at(d.at, `diagnostic ${d.rule}`);
    for (const f of d.fixes) {
      for (const e of f.edits) at(e.at, `fix of ${d.rule}`);
      if (f.jump) at(f.jump, `jump of ${d.rule}`);
    }
  }
  const stack = doc.rows.map(r => r.tree).filter(Boolean);
  while (stack.length > 0) {
    const node = stack.pop();
    if (Array.isArray(node)) {
      stack.push(...node);
    } else if (node && typeof node === 'object') {
      if (typeof node.k === 'string' && Array.isArray(node.at)) {
        const [s, e] = node.at;
        if (!(s >= 0 && s <= e && e <= len)) fail(`${JSON.stringify(latex)}: node ${node.k} at [${s},${e}] outside 0..${len}`);
      }
      stack.push(...Object.values(node));
    }
  }
}

// The corpus, and the digest the native test pins.
let hash = 0xcbf29ce484222325n;
const fnv = bytes => {
  for (const b of bytes) {
    hash ^= BigInt(b);
    hash = (hash * 0x100000001b3n) & 0xffffffffffffffffn;
  }
};
let rows = 0;
let math = 0;
let blocked = 0;
const started = performance.now();
for (const c of corpus.cases) {
  const { status, out } = bindRows([{ math: c.latex }]);
  if (status !== 0) {
    fail(`${c.id}: status ${status}: ${decoder.decode(out)}`);
    continue;
  }
  fnv(out);
  fnv([0x0a]);
  const doc = JSON.parse(decoder.decode(out));
  if (doc.contract !== 'rezanova-input/bound-problem' || doc.version !== 2 || doc.rows.length !== 1) {
    fail(`${c.id}: not a version 2 bound problem of one row`);
    continue;
  }
  checkPositions(doc, c.latex);
  rows += 1;
  math += doc.rows[0].kind === 'math' ? 1 : 0;
  blocked += doc.blocked ? 1 : 0;
}
const elapsed = performance.now() - started;
const digest = hash.toString(16).padStart(16, '0');
if (digest !== pinned.fnv1a64) fail(`the corpus contracts' digest ${digest} is not the native ${pinned.fnv1a64}`);
for (const [key, value] of [['rows', rows], ['math', math], ['blocked', blocked]]) {
  if (String(value) !== pinned[key]) fail(`${key} ${value}, native ${pinned[key]}`);
}

// Nesting at the bound, one level past it, and the next row.
const max = ex.ri_max_depth();
const kinds = {
  brackets: n => '('.repeat(n) + 'x' + ')'.repeat(n),
  sized: n => '\\left('.repeat(n) + 'x' + '\\right)'.repeat(n),
  fractions: n => '\\frac{'.repeat(n) + 'x' + '}{2}'.repeat(n),
  signs: n => '-'.repeat(n) + 'x',
  superscripts: n => 'x^{'.repeat(n) + '2' + '}'.repeat(n),
  factorials: n => 'x' + '!'.repeat(n),
  negations: n => '\\lnot '.repeat(n) + 'P',
  sums: n => '\\sum_{k}'.repeat(n) + 'a',
};
const firstRow = latex => {
  const { status, out } = bindRows([{ math: latex }]);
  return { status, doc: status === 0 ? JSON.parse(decoder.decode(out)) : null };
};
for (const [name, make] of Object.entries(kinds)) {
  const fits = firstRow(make(max));
  if (fits.status !== 0 || fits.doc.rows[0].kind !== 'math') fail(`${name} at ${max} levels does not bind`);
  const deeper = firstRow(make(max + 1));
  const tooDeep = deeper.doc?.diagnostics.some(d => d.rule === 'unreadable' && /nested more than/.test(d.message));
  if (deeper.status !== 0 || deeper.doc.rows[0].kind !== 'unreadable' || !tooDeep) fail(`${name} at ${max + 1} levels is not too-deep`);
  const next = firstRow('x+1=2');
  if (next.status !== 0 || next.doc.rows[0].kind !== 'math') fail(`after ${name}, the next row does not bind`);
}

// Refusals, and the module still binds afterwards.
const refusals = [
  ['malformed JSON', encoder.encode('{"contract":'), 2, /^not JSON: /],
  ['a wrong version', encoder.encode('{"contract":"rezanova-input/rows","version":1,"rows":[]}'), 2, /^the version is not 2$/],
  ['bytes that are not UTF-8', new Uint8Array([0xff, 0xfe]), 1, /^the input is not UTF-8$/],
];
for (const [what, bytes, want, reason] of refusals) {
  const { status, out } = bindBytes(bytes);
  if (status !== want || !reason.test(decoder.decode(out))) fail(`${what}: status ${status}, ${decoder.decode(out)}`);
}
if (firstRow('x+1=2').status !== 0) fail('after the refusals, the module does not bind');
if (ex.ri_version() !== 2) fail(`version ${ex.ri_version()}`);
// The meanings document.
if (ex.ri_meanings() !== 0) fail('ri_meanings did not return OK');
const meaningsDoc = JSON.parse(decoder.decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()).slice()));
const charge = meaningsDoc.meanings?.find(m => m.id === 'elementary-charge');
if (meaningsDoc.contract !== 'rezanova-input/meanings' || meaningsDoc.version !== 2 || charge?.symbols.join() !== 'e,q,q_e' || charge.constant !== true) {
  fail(`meanings document: ${JSON.stringify(meaningsDoc).slice(0, 200)}`);
}
if (firstRow('x+1=2').status !== 0) fail('after the meanings document, the module does not bind');
// The rules document (ri_rules, W0B-1 1b): every rule with its level and a plain-words title.
if (ex.ri_rules() !== 0) fail('ri_rules did not return OK');
const rulesDoc = JSON.parse(decoder.decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()).slice()));
const caseOnly = rulesDoc.rules?.find(r => r.id === 'case-only');
if (rulesDoc.contract !== 'rezanova-input/rules' || rulesDoc.version !== 2 || caseOnly?.level !== 'warning' || !rulesDoc.rules.every(r => r.title)) {
  fail(`rules document: ${JSON.stringify(rulesDoc).slice(0, 200)}`);
}
if (firstRow('x+1=2').status !== 0) fail('after the rules document, the module does not bind');
// The build identity (ri_build, W0B-2 CONTRACT1): the hash of today's sources, as fingerprint.rs computes it.
if (ex.ri_build() !== 0) fail('ri_build did not return OK');
const build = decoder.decode(new Uint8Array(ex.memory.buffer, ex.ri_out_ptr(), ex.ri_out_len()).slice());
const crates = path.join(root, 'crates');
const fingerprintRs = readFileSync(path.join(crates, 'rezanova-input-wasm/fingerprint.rs'), 'utf8');
const sources = [...fingerprintRs.slice(fingerprintRs.indexOf('pub const SOURCES'), fingerprintRs.indexOf('];')).matchAll(/"([^"]+)"/g)].map(m => m[1]);
const files = [];
const walk = (dir, rel) => {
  for (const name of readdirSync(dir)) {
    const full = path.join(dir, name);
    if (statSync(full).isDirectory()) walk(full, `${rel}/${name}`);
    else if (name.endsWith('.rs')) files.push([`${rel}/${name}`, readFileSync(full)]);
  }
};
for (const source of sources) {
  const full = path.join(crates, source);
  if (statSync(full).isDirectory()) walk(full, source); else files.push([source, readFileSync(full)]);
}
files.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
let sourceHash = 0xcbf29ce484222325n;
const mask = (1n << 64n) - 1n;
const fnvByte = b => { sourceHash ^= BigInt(b); sourceHash = (sourceHash * 0x100000001b3n) & mask; };
for (const [name, bytes] of files) {
  for (const b of encoder.encode(name)) fnvByte(b);
  fnvByte(0);
  for (let i = 0; i < bytes.length; i++) if (!(bytes[i] === 13 && bytes[i + 1] === 10)) fnvByte(bytes[i]);
  fnvByte(0);
}
const version = /^version = "([^"]+)"/m.exec(readFileSync(path.join(crates, 'rezanova-input/Cargo.toml'), 'utf8'))?.[1];
const expectedBuild = `rezanova-input ${version} fnv1a64:${sourceHash.toString(16).padStart(16, '0')}`;
if (sources.length < 8 || build !== expectedBuild) fail(`build identity: the module says ${build}, today's sources give ${expectedBuild}`);
if (firstRow('x+1=2').status !== 0) fail('after the build identity, the module does not bind');

if (failures.length > 0) {
  for (const f of failures.slice(0, 20)) console.error(f);
  console.error(`input language module: ${failures.length} failure(s)`);
  process.exitCode = 1;
} else {
  console.log(
    `input language module: ${rows} corpus rows bind as native (${math} read, ${blocked} blocked; ${(elapsed / rows).toFixed(3)} ms per row), ` +
      `nesting bounded at ${max} levels, refusals typed.`,
  );
}
