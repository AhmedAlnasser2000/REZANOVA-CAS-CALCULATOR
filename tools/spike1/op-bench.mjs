#!/usr/bin/env node
// W0A-2 SPIKE1 digit-size breakdown: one big-integer operation (multiply, floor divide 2b by b bits, gcd) at fixed
// sizes, in V8's BigInt (gcd as TypeScript's engine does it: Euclid with %), in rezanova-bigint on WebAssembly
// (32-bit digits) and natively (64-bit digits). Same operand stream everywhere (xorshift64, seed 0x9e3779b97f4a7c15
// xor bits). `mul16` multiplies a sixteen-times-longer operand (CAD's long-by-short shape). Writes
// benchmarks/spike1/results-ops[-SUFFIX].json. Needs `node tools/spike1/build.mjs` first.
// Usage: node tools/spike1/op-bench.mjs [SUFFIX]
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const M64 = (1n << 64n) - 1n;
const SIZES = [64, 256, 1024, 4096, 16384, 65536];
const OPS = ['mul', 'div', 'gcd', 'mul16'];
const suffix = process.argv[2] ? `-${process.argv[2]}` : '';

function operand(stateRef, bits) {
  let v = 1n;
  let have = 1;
  while (have < bits) {
    let s = stateRef.s;
    s ^= (s << 13n) & M64; s ^= s >> 7n; s ^= (s << 17n) & M64;
    stateRef.s = s;
    const take = Math.min(bits - have, 32);
    v = (v << BigInt(take)) + (s >> BigInt(64 - take));
    have += take;
  }
  return v;
}
const operands = (op, bits) => {
  const st = { s: 0x9e3779b97f4a7c15n ^ BigInt(bits) };
  const a = operand(st, op === 'div' ? 2 * bits : op === 'mul16' ? 16 * bits : bits);
  return [a, operand(st, bits)];
};
const floorDiv = (a, b) => { const q = a / b; return (a % b !== 0n && (a < 0n) !== (b < 0n)) ? q - 1n : q; };
const gcd = (a, b) => { while (b !== 0n) { const r = a % b; a = b; b = r; } return a; };
const js = { mul: (a, b) => a * b, mul16: (a, b) => a * b, div: floorDiv, gcd };

/** Median of five batches of ns/op, with reps doubled until a batch takes 50 ms. */
function time(batch) {
  let reps = 1;
  for (;;) { const t = performance.now(); batch(reps); if (performance.now() - t >= 50) break; reps *= 2; }
  const per = [];
  for (let i = 0; i < 5; i++) { const t = performance.now(); batch(reps); per.push(((performance.now() - t) * 1e6) / reps); }
  return per.sort((x, y) => x - y)[2];
}

const { instance } = await WebAssembly.instantiate(readFileSync(path.join(root, 'benchmarks/spike1/build/rezanova_spike.wasm')), {});
const ex = instance.exports;
const native = execFileSync(path.join(root, 'crates/target/release/spike-native'), ['--op-bench']).toString().trim().split('\n').map((l) => JSON.parse(l));
const rows = [];
for (const [code, op] of OPS.entries()) {
  for (const bits of SIZES) {
    const [a, b] = operands(op, bits);
    let sink = 0;
    const v8 = time((reps) => { for (let i = 0; i < reps; i++) sink ^= Number(js[op](a, b) & 1n); });
    if (ex.sp_op_prepare(code, bits) !== 0) throw new Error('prepare failed');
    const wasm = time((reps) => { sink ^= ex.sp_op_run(reps); });
    const nat = native.find((r) => r.op === op && r.bits === bits).nsPerOp;
    rows.push({ op, bits, v8NsPerOp: v8, wasmNsPerOp: wasm, nativeNsPerOp: nat });
    console.log(`${op.padEnd(4)} ${String(bits).padStart(6)} bits  V8 ${v8.toFixed(0).padStart(9)} ns  WASM ${wasm.toFixed(0).padStart(9)} ns (${(v8 / wasm).toFixed(2)}×)  native ${nat.toFixed(0).padStart(9)} ns (${(v8 / nat).toFixed(2)}×)${sink === 2 ? '' : ''}`);
  }
}
writeFileSync(path.join(root, `benchmarks/spike1/results-ops${suffix}.json`), `${JSON.stringify({ version: 1, kind: 'ops', node: process.version, v8: process.versions.v8, rows }, null, 1)}\n`);
console.log(`Wrote benchmarks/spike1/results-ops${suffix}.json`);
