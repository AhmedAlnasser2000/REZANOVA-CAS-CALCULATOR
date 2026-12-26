#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Checks rezanova-bigint's real WebAssembly build (32-bit digits) against JavaScript's BigInt (W0A-1 BIGINT1).
// Oracles: BigInt's own + − * / % << >> toString() BigInt(string) Number(); for floor and Euclidean division, gcd,
// the extended GCD (exactly Euclid's pair), roots, perfect powers, modular powers and inverses, plain reference
// functions built from BigInt operations here.
// Fixed seeds only; no outside libraries. Usage: node tools/bigint-wasm-check.mjs [path/to/rezanova_bigint_check.wasm]
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const wasmPath = process.argv[2]
  ?? path.join(root, 'crates/target/wasm32-unknown-unknown/release/rezanova_bigint_check.wasm');

// ---------- the thin interface ----------
const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
const ex = instance.exports;

// Through hexadecimal text, so encoding and decoding stay linear for the multi-megabit products of the tier checks.
function encodeInt(v) {
  const neg = v < 0n;
  const m = neg ? -v : v;
  const bytes = [neg ? 1 : 0];
  if (m > 0n) {
    let hex = m.toString(16);
    if (hex.length % 2) hex = `0${hex}`;
    for (let i = hex.length - 2; i >= 0; i -= 2) bytes.push(parseInt(hex.slice(i, i + 2), 16));
  }
  return [0, bytes];
}
const encodeU64 = (v) => { const b = new Uint8Array(8); new DataView(b.buffer).setBigUint64(0, BigInt(v), true); return [1, [...b]]; };
const encodeText = (s) => [2, [...new TextEncoder().encode(s)]];
const encodeF64 = (x) => { const b = new Uint8Array(8); new DataView(b.buffer).setFloat64(0, x, true); return [3, [...b]]; };

function call(op, ...args) {
  const parts = [];
  for (const [tag, body] of args) {
    parts.push(tag, body.length & 0xff, (body.length >> 8) & 0xff, (body.length >> 16) & 0xff, (body.length >>> 24) & 0xff);
    for (const byte of body) parts.push(byte);
  }
  const len = parts.length;
  const ptr = ex.rb_alloc(len);
  new Uint8Array(ex.memory.buffer, ptr, len).set(parts);
  const status = ex.rb_run(op, ptr, len);
  ex.rb_free(ptr, len);
  if (status !== 0) return { status };
  const out = new Uint8Array(ex.memory.buffer, ex.rb_out_ptr(), ex.rb_out_len()).slice();
  const values = [];
  let i = 0;
  while (i < out.length) {
    const tag = out[i];
    const n = out[i + 1] | (out[i + 2] << 8) | (out[i + 3] << 16) | (out[i + 4] << 24);
    const body = out.subarray(i + 5, i + 5 + n);
    i += 5 + n;
    if (tag === 0) {
      let hex = '';
      for (let k = body.length - 1; k >= 1; k--) hex += body[k].toString(16).padStart(2, '0');
      const m = hex ? BigInt(`0x${hex}`) : 0n;
      values.push(body[0] === 1 ? -m : m);
    } else if (tag === 1) values.push(new DataView(body.buffer, body.byteOffset, 8).getBigUint64(0, true));
    else if (tag === 2) values.push(new TextDecoder().decode(body));
    else values.push(new DataView(body.buffer, body.byteOffset, 8).getFloat64(0, true));
  }
  return { status: 0, values };
}

// ---------- fixed-seed generator (SplitMix64) ----------
const M64 = (1n << 64n) - 1n;
let state = 0x5eedn;
function next64() {
  state = (state + 0x9E3779B97F4A7C15n) & M64;
  let z = state;
  z = ((z ^ (z >> 30n)) * 0xBF58476D1CE4E5B9n) & M64;
  z = ((z ^ (z >> 27n)) * 0x94D049BB133111EBn) & M64;
  return z ^ (z >> 31n);
}
const below = (n) => Number(next64() % BigInt(n));
const coin = () => (next64() & 1n) === 1n;
const BOUNDARY = [0, 1, 2, 31, 32, 33, 52, 53, 54, 63, 64, 65, 95, 96, 97, 127, 128, 129, 255, 256, 257];

function withBits(bits) {
  if (bits === 0) return 0n;
  const b = BigInt(bits);
  switch (below(5)) {
    case 0: return 1n << (b - 1n);
    case 1: return (1n << b) - 1n;
    case 2: return bits > 1 ? (1n << (b - 1n)) + 1n : 1n;
    default: {
      let v = 0n;
      for (let k = 0n; k < b; k += 64n) v = (v << 64n) | next64();
      v &= (1n << b) - 1n;
      return v | (1n << (b - 1n));
    }
  }
}
function randomBits(max) {
  switch (below(3)) {
    case 0: return Math.min(BOUNDARY[below(BOUNDARY.length)], max);
    case 1: return below(Math.min(140, max) + 1);
    default: return below(max + 1);
  }
}
const randomInt = (max) => { const v = withBits(randomBits(max)); return coin() ? -v : v; };
const randomNonzero = (max) => { for (;;) { const v = randomInt(max); if (v !== 0n) return v; } };
const EDGES = [0n, 1n, 2n, 3n, (1n << 31n) - 1n, 1n << 31n, (1n << 32n) - 1n, 1n << 32n, (1n << 32n) + 1n,
  (1n << 63n) - 1n, 1n << 63n, (1n << 64n) - 1n, 1n << 64n, (1n << 64n) + 1n, (1n << 127n) - 1n, 1n << 128n,
  (1n << 256n) - 1n, 10n ** 9n, 10n ** 19n, 10n ** 38n];
const SIGNED_EDGES = EDGES.flatMap((v) => (v === 0n ? [v] : [v, -v]));

// ---------- references ----------
const abs = (v) => (v < 0n ? -v : v);
const bitLen = (v) => (v === 0n ? 0n : BigInt(abs(v).toString(2).length));
function floorDivRem(a, b) { let q = a / b; let r = a % b; if (r !== 0n && (r < 0n) !== (b < 0n)) { q -= 1n; r += b; } return [q, r]; }
function euclidDivRem(a, b) { const m = abs(b); const r = ((a % m) + m) % m; return [(a - r) / b, r]; }
function gcd(a, b) { a = abs(a); b = abs(b); while (b !== 0n) [a, b] = [b, a % b]; return a; }
/** Step 1's extended Euclid on |a|, |b|, signs applied after: the exact triple `ext_gcd` must return. */
function extEuclid(a, b) {
  let [r0, r1, s0, s1, t0, t1] = [abs(a), abs(b), 1n, 0n, 0n, 1n];
  while (r1 !== 0n) {
    const q = r0 / r1;
    [r0, r1] = [r1, r0 - q * r1];
    [s0, s1] = [s1, s0 - q * s1];
    [t0, t1] = [t1, t0 - q * t1];
  }
  return [r0, a < 0n ? -s0 : s0, b < 0n ? -t0 : t0];
}
function iroot(n, k) {
  if (n < 2n) return n;
  let x = 1n << ((bitLen(n) + k - 1n) / k);
  for (;;) { const y = ((k - 1n) * x + n / x ** (k - 1n)) / k; if (y >= x) return x; x = y; }
}
function modPow(b, e, m) {
  let acc = 1n % m; let base = ((b % m) + m) % m;
  while (e > 0n) { if (e & 1n) acc = (acc * base) % m; base = (base * base) % m; e >>= 1n; }
  return acc;
}
function modInverse(a, m) {
  if (m <= 0n) return null;
  if (m === 1n) return 0n;
  let [r0, r1, s0, s1] = [((a % m) + m) % m, m, 1n, 0n];
  while (r1 !== 0n) { const q = r0 / r1; [r0, r1] = [r1, r0 - q * r1]; [s0, s1] = [s1, s0 - q * s1]; }
  return r0 === 1n ? ((s0 % m) + m) % m : null;
}
function perfectPower(n) {
  for (let k = bitLen(n); k >= 2n; k--) { const r = iroot(n, k); if (r >= 2n && r ** k === n) return [r, k]; }
  return [n, 1n];
}

// ---------- checks ----------
let checks = 0;
let failed = 0;
const failures = [];
function expect(name, input, got, want) {
  checks++;
  const same = JSON.stringify(got, (_, v) => (typeof v === 'bigint' ? `${v}n` : Object.is(v, -0) ? '-0' : v))
    === JSON.stringify(want, (_, v) => (typeof v === 'bigint' ? `${v}n` : Object.is(v, -0) ? '-0' : v));
  if (!same) failed++;
  if (!same && failures.length < 20) failures.push({ name, input: input.map(String), got: String(got), want: String(want) });
}
const I = encodeInt;
const U = encodeU64;
const r = (res) => (res.status === 0 ? res.values : `status ${res.status}`);

function binaryCase(a, b) {
  expect('add', [a, b], r(call(1, I(a), I(b))), [a + b]);
  expect('sub', [a, b], r(call(2, I(a), I(b))), [a - b]);
  expect('mul', [a, b], r(call(3, I(a), I(b))), [a * b]);
  expect('cmp', [a, b], r(call(21, I(a), I(b))), [a < b ? 0n : a === b ? 1n : 2n]);
  if (b === 0n) {
    expect('div-zero', [a], r(call(4, I(a), I(b))), 'status 1');
    expect('div_trunc_cmp-zero', [a], r(call(57, I(a), I(b))), 'status 1');
    return;
  }
  expect('div_rem_trunc', [a, b], r(call(4, I(a), I(b))), [a / b, a % b]);
  // The exact a/b against a/b rounded toward zero: the sign of (a mod b)/b.
  expect('div_trunc_cmp', [a, b], r(call(57, I(a), I(b))), [a / b, a % b === 0n ? 0n : (a % b > 0n) === (b > 0n) ? 1n : -1n]);
  expect('div_rem_floor', [a, b], r(call(5, I(a), I(b))), floorDivRem(a, b));
  expect('div_rem_euclid', [a, b], r(call(6, I(a), I(b))), euclidDivRem(a, b));
  expect('div_exact', [a * b, b], r(call(24, I(a * b), I(b))), [a]);
  expect('gcd', [a, b], r(call(7, I(a), I(b))), [gcd(a, b)]);
  expect('ext_gcd', [a, b], r(call(8, I(a), I(b))), extEuclid(a, b));
}

for (const a of SIGNED_EDGES) for (const b of SIGNED_EDGES) binaryCase(a, b);
for (let i = 0; i < 6000; i++) binaryCase(randomInt(i % 10 === 0 ? 2500 : 400), i % 4 === 0 ? randomNonzero(70) : randomInt(400));

for (let i = 0; i < 4000; i++) {
  const a = i < SIGNED_EDGES.length ? SIGNED_EDGES[i] : randomInt(i % 8 === 0 ? 3000 : 300);
  expect('square', [a], r(call(25, I(a))), [a * a]);
  expect('to_decimal', [a], r(call(15, I(a))), [a.toString()]);
  expect('from_decimal', [a], r(call(16, encodeText(a.toString()))), [a]);
  expect('to_f64', [a], r(call(17, I(a))), [Number(a)]);
  expect('bit_len', [a], r(call(22, I(a))), [bitLen(a)]);
  const k = BigInt(below(300));
  expect('shl', [a, k], r(call(19, I(a), encodeU64(k))), [a << k]);
  expect('shr_floor', [a, k], r(call(20, I(a), encodeU64(k))), [a >> k]);
  const m = i % 3 === 0 ? BigInt(below(1 << 30) + 1) : (next64() >> BigInt(below(64))) || 1n;
  expect('rem_euclid_u64', [a, m], r(call(23, I(a), encodeU64(m))), [((a % m) + m) % m]);
  const e = BigInt(below(12));
  if (bitLen(a) < 400n) expect('pow', [a, e], r(call(10, I(a), encodeU64(e))), [a ** e]);
  const n = abs(a);
  expect('isqrt', [n], r(call(11, I(n))), [iroot(n, 2n)]);
  const kk = BigInt(1 + below(9));
  expect('nth_root', [n, kk], r(call(12, I(n), encodeU64(kk))), [iroot(n, kk)]);
  if (a < 0n) expect('isqrt-negative', [a], r(call(11, I(a))), 'status 1');
}

for (const s of ['', '-', '+', ' 1', '1 ', '12a', '0x10', '1_0', '--1', '+-1', '١٢']) {
  expect('from_decimal-invalid', [s], r(call(16, encodeText(s))), 'status 1');
}
for (const s of ['007', '-0', '+5', '-0000123', '9'.repeat(100)]) {
  expect('from_decimal-valid', [s], r(call(16, encodeText(s))), [BigInt(s)]);
}

const f64 = new DataView(new ArrayBuffer(8));
for (let i = 0; i < 20000; i++) {
  f64.setBigUint64(0, next64());
  let x = f64.getFloat64(0);
  if (i % 3 === 0) x = Math.trunc(x);
  const want = Number.isInteger(x) ? [BigInt(x)] : 'status 1';
  expect('from_f64', [x], r(call(18, encodeF64(x))), want);
}
for (const x of [0, -0, 0.5, -1, 2 ** 53, 2 ** 53 + 2, Number.MAX_VALUE, -Number.MAX_VALUE, Infinity, NaN, Number.MIN_VALUE]) {
  expect('from_f64-edge', [x], r(call(18, encodeF64(x))), Number.isInteger(x) ? [BigInt(x)] : 'status 1');
}
for (let k = 1020n; k <= 1026n; k++) {
  for (const v of [(1n << k) - 1n, 1n << k, (1n << 1024n) - (1n << 970n), (1n << 1024n) - (1n << 970n) - 1n]) {
    expect('to_f64-edge', [v], r(call(17, I(v))), [Number(v)]);
    expect('to_f64-edge', [-v], r(call(17, I(-v))), [Number(-v)]);
  }
}
for (const k of [53n, 54n, 80n]) {
  for (let d = 0n; d < 9n; d++) expect('to_f64-ties', [(1n << k) + d], r(call(17, I((1n << k) + d))), [Number((1n << k) + d)]);
}

for (let i = 0; i < 1500; i++) {
  const m = i < 40 ? BigInt(i) - 5n : randomInt(i % 10 === 0 ? 1100 : 300);
  const b = randomInt(400);
  const e = abs(randomInt(i % 10 === 0 ? 500 : 80));
  expect('mod_pow', [b, e, m], r(call(14, I(b), I(e), I(m))), m > 0n ? [modPow(b, e, m)] : 'status 1');
  const inv = modInverse(b, m);
  expect('mod_inverse', [b, m], r(call(9, I(b), I(m))), inv === null ? 'status 1' : [inv]);
  const c = randomInt(400);
  const odd = m > 1n && (m & 1n) === 1n;
  expect('montgomery_mod_mul', [b, c, m], r(call(26, I(b), I(c), I(m))), odd ? [((b * c) % m + m) % m] : 'status 1');
}

for (let i = 0; i < 400; i++) {
  const base = withBits(2 + below(40)) || 3n;
  const n = (base < 2n ? 3n : base) ** BigInt(1 + below(6));
  expect('perfect_power', [n], r(call(13, I(n))), bitLen(n) <= 200n ? perfectPower(n) : r(call(13, I(n))));
  const res = call(13, I(n));
  expect('perfect_power-reconstructs', [n], res.status === 0 && res.values[0] ** res.values[1] === n, true);
}
for (let v = -3n; v < 2n; v++) expect('perfect_power-small', [v], r(call(13, I(v))), 'status 1');

// ---------- the fast multiplication tiers (W0A-3 BIGINT2 part 2a) ----------
// Every tier forced at the top (ops 28 and 29) and the dispatcher (ops 3 and 25), at each of this build's crossovers
// and one digit either side, across the shapes the dispatcher distinguishes, against BigInt's own product.
const THRESHOLD_NAMES = ['MUL_KARATSUBA', 'SQR_KARATSUBA', 'MUL_TOOM3', 'SQR_TOOM3', 'MUL_BLOCK', 'MUL_TOOM32', 'MUL_TOOM42', 'MUL_NTT', 'SQR_NTT'];
const THRESHOLD_NAMES_2B = ['DIV_BZ', 'DIV_NEWTON', 'GCD_HGCD', 'GCDEXT_HGCD', 'CONV_DC_OUT', 'CONV_DC_IN'];
const thresholdValues = r(call(30)).map(Number);
const THRESHOLD_NAMES_3 = ['MUL_TOOM4', 'SQR_TOOM4', 'TFT_FILL'];
const T = Object.fromEntries([...THRESHOLD_NAMES, ...THRESHOLD_NAMES_2B, ...THRESHOLD_NAMES_3].map((n, i) => [n, thresholdValues[i]]));
// The build (W0A-3 part 2c): the SIMD build's four-lane transform is a tier only it accepts.
const [simdBuild, tierCount] = r(call(36)).map(Number);
const digitBits = Number(r(call(27))[0]);
const ofDigits = (n, style) => {
  const bits = BigInt(n * digitBits);
  if (style === 1) return (1n << bits) - 1n;
  let v = 0n;
  for (let k = 0n; k < bits; k += 64n) v = (v << 64n) | next64();
  v &= (1n << bits) - 1n;
  if (style === 2) v &= ~(((1n << (bits / 2n)) - 1n) << (bits / 4n));
  return v | (1n << (bits - 1n));
};
let tierChecks = 0;
// Toom-4's crossovers (W0A-7 BIGINT3) are checked at 401 digits where the tier is never chosen.
const NEVER_AT = 2 ** 53;
for (const name of [...THRESHOLD_NAMES, 'MUL_TOOM4', 'SQR_TOOM4']) {
  const at = name.endsWith('TOOM4') && T[name] >= NEVER_AT ? 401 : T[name];
  for (const bn of [at - 1, at, at + 1].filter((n) => n >= 1)) {
    const square = name.startsWith('SQR');
    for (const ratio of square ? [1] : [1, 4 / 3, 1.5, 1.75, 2, 2.5, 3, 10]) {
      const an = Math.round(bn * ratio);
      if (an * digitBits > (1 << 21)) continue;
      const style = tierChecks % 3;
      const a = ofDigits(an, style) * (coin() ? -1n : 1n);
      const b = ofDigits(bn, (style + 1) % 3) * (coin() ? -1n : 1n);
      if (square) {
        expect('square-dispatch', [a], r(call(25, I(a))), [a * a]);
        for (let t = 0; t < tierCount; t++) {
          const res = call(29, U(t), I(a));
          if (res.status === 0) expect(`square-tier-${t}`, [a], res.values, [a * a]);
        }
      } else {
        expect('mul-dispatch', [a, b], r(call(3, I(a), I(b))), [a * b]);
        for (let t = 0; t < tierCount; t++) {
          const res = call(28, U(t), I(a), I(b));
          if (res.status === 0) expect(`mul-tier-${t}`, [a, b], res.values, [a * b]);
        }
      }
      tierChecks++;
    }
  }
}

// ---------- division, GCD and decimal conversion tiers (W0A-3 BIGINT2 part 2b) ----------
// Every tier forced at the top (ops 31–35; Burnikel–Ziegler and the half-GCD split there even below their crossovers)
// and the dispatcher (ops 4, 7, 8, 15, 16), at each of this build's crossovers and one digit either side.
const MAX_BITS = 1 << 21;
const sign = () => (coin() ? -1n : 1n);
for (const name of ['DIV_BZ', 'DIV_NEWTON']) {
  for (const bn of [T[name] - 1, T[name], T[name] + 1]) {
    for (const qn of [1, Math.ceil(bn / 2), bn, 3 * bn]) {
      if ((bn + qn + 3) * digitBits > MAX_BITS) continue;
      const style = tierChecks % 3;
      const a = ofDigits(bn + qn, style) * sign();
      // Every other divisor carries three zero digits at the bottom (dyadic divisors, set aside before dividing).
      const b = ofDigits(bn, (style + 1) % 3) * sign() << BigInt(qn % 2 === 0 ? 3 * digitBits : 0);
      expect('div-dispatch', [a, b], r(call(4, I(a), I(b))), [a / b, a % b]);
      for (let t = 0; t < 3; t++) expect(`div-tier-${t}`, [a, b], r(call(31, U(t), I(a), I(b))), [abs(a) / abs(b), abs(a) % abs(b)]);
      tierChecks++;
    }
  }
}
const fibonacciNear = (bits) => { let [x, y] = [1n, 1n]; while (bitLen(y) < BigInt(bits)) [x, y] = [y, x + y]; return [y, x]; };
for (const name of ['GCD_HGCD', 'GCDEXT_HGCD']) {
  for (const n of [T[name] - 1, T[name], T[name] + 1]) {
    if (n * digitBits > MAX_BITS / 8) continue;
    const g = ofDigits(Math.max(1, n >> 2), 0);
    const shapes = [
      [ofDigits(n, 0), ofDigits(n, 2)],
      [ofDigits(n, 2), ofDigits(Math.max(1, n >> 1), 0)],
      [ofDigits(n - (n >> 2), 0) * g, ofDigits(n - (n >> 2), 2) * g],
      fibonacciNear(n * digitBits),
    ];
    for (const [x, y] of shapes) {
      const [a, b] = [x * sign(), y * sign()];
      const want = extEuclid(a, b);
      expect('gcd-dispatch', [a, b], r(call(7, I(a), I(b))), [want[0]]);
      expect('ext_gcd-dispatch', [a, b], r(call(8, I(a), I(b))), want);
      for (let t = 0; t < 3; t++) {
        expect(`gcd-tier-${t}`, [a, b], r(call(32, U(t), I(a), I(b))), [want[0]]);
        expect(`ext_gcd-tier-${t}`, [a, b], r(call(33, U(t), I(a), I(b))), want);
      }
      tierChecks++;
    }
  }
}
const chunkDigits = digitBits === 64 ? 19 : 9;
for (const n of [T.CONV_DC_OUT - 1, T.CONV_DC_OUT, T.CONV_DC_OUT + 1, 4 * T.CONV_DC_OUT, 16 * T.CONV_DC_OUT]) {
  if (n * digitBits > MAX_BITS) continue;
  const x = ofDigits(n, tierChecks % 3);
  // Values around the powers of ten the splits use, and a long run of zero decimal digits.
  const k = BigInt(Math.floor((n * digitBits) / 3.33));
  const p = 10n ** k;
  for (const v of [x, -x, p - 1n, p, p + 1n, p * 10n ** (k / 2n) + 7n]) {
    expect('to_decimal-dispatch', [v], r(call(15, I(v))), [v.toString()]);
    for (let t = 0; t < 2; t++) expect(`to_decimal-tier-${t}`, [v], r(call(34, U(t), I(v))), [abs(v).toString()]);
  }
  tierChecks++;
}
for (const m of [T.CONV_DC_IN - 1, T.CONV_DC_IN, T.CONV_DC_IN + 1, 4 * T.CONV_DC_IN, 16 * T.CONV_DC_IN]) {
  if (m * chunkDigits * 3.33 > MAX_BITS) continue;
  let text = '';
  while (text.length < m * chunkDigits) text += next64().toString().padStart(20, '0');
  text = text.slice(0, m * chunkDigits);
  for (const s of [text, `000${text.slice(3)}`, `9${'0'.repeat(m * chunkDigits - 1)}`]) {
    expect('from_decimal-dispatch', [s.length], r(call(16, encodeText(s))), [BigInt(s)]);
    for (let t = 0; t < 2; t++) expect(`from_decimal-tier-${t}`, [s.length], r(call(35, U(t), encodeText(s))), [BigInt(s)]);
  }
  tierChecks++;
}

// ---------- the SIMD build's transform (W0A-3 BIGINT2 part 2c) ----------
// The last tier code is the SIMD build's (the four-lane transform): forced at the top, from the smallest sizes to
// those it serves, against BigInt in the SIMD build; refused (status 1) in the plain build.
for (let t = tierCount - 1; t < tierCount; t++) {
  for (const [an, bn] of [[1, 1], [3, 2], [5, 5], [16, 9], [33, 33], [64, 8], [200, 200], [3000, 2999], [9000, 4000]]) {
    const a = ofDigits(an, tierChecks % 3) * sign();
    const b = ofDigits(bn, (tierChecks + 1) % 3) * sign();
    const product = call(28, U(t), I(a), I(b));
    const square = call(29, U(t), I(a));
    if (simdBuild) {
      expect(`simd-mul-tier-${t}`, [an, bn], r(product), [a * b]);
      expect(`simd-square-tier-${t}`, [an], r(square), [a * a]);
    } else {
      expect(`simd-tier-${t}-refused`, [an, bn], [product.status, square.status], [1, 1]);
    }
    tierChecks++;
  }
}

// ---------- the truncated transform (W0A-7 BIGINT3) ----------
// The transform (scalar, and the four-lane one where this build has it) forced at the top of products and squares
// whose lengths in 32-bit pieces lie just below, at and just past powers of two.
{
  const per = digitBits / 32;
  for (const k of [5, 9, 12, 14]) {
    const half = 2 ** (k - 1) / per;
    for (const [an, bn] of [[half, half], [half + 1, half], [half + 1, half + 1], [half + 3, half - 5]]) {
      const a = ofDigits(an, tierChecks % 3) * sign();
      const b = ofDigits(bn, (tierChecks + 1) % 3) * sign();
      for (const t of [tierCount - 2, tierCount - 1]) {
        const product = call(28, U(t), I(a), I(b));
        if (product.status === 0) expect(`transform-${t}-mul`, [an, bn], product.values, [a * b]);
        const square = call(29, U(t), I(a));
        if (square.status === 0) expect(`transform-${t}-square`, [an], square.values, [a * a]);
      }
      tierChecks++;
    }
  }
}

// ---------- directed rounding and the early-stopping extended GCD (W0A-9 BIGINT4) ----------
// Directions: 0 Down, 1 Up, 2 TowardZero, 3 Nearest. shr_round and ext_gcd_until against exact BigInt references;
// to_f64_scaled by exact checks on the decoded doubles, and against Number(bigint) for integers to nearest.
function shrRef(a, k, d) {
  const p = 1n << k;
  const [q, rem] = floorDivRem(a, p);
  let out = q;
  if (d === 1 && rem !== 0n) out = q + 1n;
  if (d === 2) out = a / p;
  if (d === 3 && (2n * rem > p || (2n * rem === p && (q & 1n) === 1n))) out = q + 1n;
  return [out, rem !== 0n ? 1n : 0n];
}
for (let i = 0; i < 6000; i++) {
  const a = i < SIGNED_EDGES.length ? SIGNED_EDGES[i] : randomInt(i % 10 === 0 ? 2500 : 300);
  const k = BigInt(i % 5 === 0 ? BOUNDARY[below(BOUNDARY.length)] : below(i % 7 === 0 ? 2600 : 320));
  for (let d = 0; d < 4; d++) expect('shr_round', [a, k, d], r(call(37, I(a), U(k), U(d))), shrRef(a, k, d));
}

function euclidUntil(a, b, bound) {
  if (bound <= 0n) return 'status 1';
  let [r0, r1, s0, s1, t0, t1] = [abs(a), abs(b), 1n, 0n, 0n, 1n];
  while (r1 >= bound) {
    const q = r0 / r1;
    [r0, r1] = [r1, r0 - q * r1];
    [s0, s1] = [s1, s0 - q * s1];
    [t0, t1] = [t1, t0 - q * t1];
  }
  return [r0, r1, a < 0n ? -s1 : s1, b < 0n ? -t1 : t1];
}
for (let i = 0; i < 3000; i++) {
  const a = randomInt(i % 10 === 0 ? 3000 : 500);
  const b = randomInt(i % 10 === 0 ? 3000 : 500);
  const top = Number(bitLen(abs(a) > abs(b) ? a : b)) + 2;
  const bound = i % 50 === 0 ? BigInt(below(3)) - 1n : withBits(below(top) + 1);
  const want = euclidUntil(a, b, bound);
  expect('ext_gcd_until', [a, b, bound], r(call(39, I(a), I(b), I(bound))), want);
  if (i % 3 === 0) for (let t = 0; t < 3; t++) expect(`ext_gcd_until-tier-${t}`, [a, b, bound], r(call(40, U(t), I(a), I(b), I(bound))), want);
}

const F = new DataView(new ArrayBuffer(8));
const bitsOf = (x) => { F.setFloat64(0, x); return F.getBigUint64(0); };
const ofBits = (b) => { F.setBigUint64(0, b); return F.getFloat64(0); };
const nextUp = (x) => ofBits(bitsOf(x) + 1n);
const nextDown = (x) => (x === 0 ? 0 : ofBits(bitsOf(x) - 1n));
/** A non-negative double as [mantissa, exponent]; +∞ as 2^1024 (the step after the largest finite). */
function decodePos(x) {
  if (x === Infinity) return [1n, 1024n];
  const b = bitsOf(x);
  const e = (b >> 52n) & 0x7FFn;
  const f = b & ((1n << 52n) - 1n);
  return e === 0n ? [f, -1074n] : [f | (1n << 52n), e - 1075n];
}
function cmpD([a, ea], [b, eb]) {
  const e = ea < eb ? ea : eb;
  const x = a << (ea - e);
  const y = b << (eb - e);
  return x < y ? -1 : x > y ? 1 : 0;
}
function refusedRef(m, e, sticky, d) {
  if (!sticky) return false;
  const l = bitLen(m);
  if (l === 0n) return true;
  const top = l - 1n + e;
  if (top >= 1024n) return false;
  const p = top >= -1022n ? 53n : top + 1075n;
  return l < p || (l === p && d === 3);
}
const scaled = (m, e, sticky, d) => call(38, I(m), I(e), U(sticky ? 1 : 0), U(d));
function checkScaled(m, e, sticky) {
  const res = [0, 1, 2, 3].map((d) => scaled(m, e, sticky, d));
  res.forEach((x, d) => expect('to_f64_scaled-refusal', [m, e, sticky, d], x.status === 1, refusedRef(m, e, sticky, d)));
  if (res[0].status !== 0) return;
  const [down, up, toward, nearest] = res.map((x) => (x.status === 0 ? x.values[0] : null));
  const lo = [m, e];
  const hi = [m + 1n, e];
  let ok = Number.isFinite(down) && down >= 0 && cmpD(decodePos(down), lo) <= 0;
  if (Number.isFinite(nextUp(down))) ok &&= sticky ? cmpD(decodePos(nextUp(down)), hi) >= 0 : cmpD(decodePos(nextUp(down)), lo) > 0;
  ok &&= Object.is(toward, down);
  ok &&= up === Infinity || cmpD(decodePos(up), sticky ? hi : lo) >= 0;
  if (up > 0) ok &&= sticky ? cmpD(decodePos(nextDown(up)), lo) <= 0 : cmpD(decodePos(nextDown(up)), lo) < 0;
  const exact = Object.is(down, up);
  ok &&= (exact && !sticky) || Object.is(nextUp(down), up);
  if (nearest !== null) {
    const [dm, de] = decodePos(down);
    const [um, ue] = decodePos(up);
    const em = (de < ue ? de : ue) - 1n;
    const mid = [(dm << (de - em - 1n)) + (um << (ue - em - 1n)), em];
    let want;
    if (exact) want = down;
    else if (sticky) want = cmpD(hi, mid) <= 0 ? down : up;
    else {
      const c = cmpD(lo, mid);
      want = c < 0 ? down : c > 0 ? up : (up === Infinity || (bitsOf(up) & 1n) === 0n ? up : down);
    }
    ok &&= Object.is(nearest, want);
    if (e === 0n && !sticky) ok &&= Object.is(nearest, Number(m));
  }
  expect('to_f64_scaled', [m, e, sticky], ok, true);
  if (m === 0n) return;
  // Negative values mirror positive ones.
  for (const [nd, pd] of [[0, 1], [1, 0], [2, 2], [3, 3]]) {
    const neg = scaled(-m, e, sticky, nd);
    const pos = res[pd];
    expect('to_f64_scaled-mirror', [m, e, sticky, nd], neg.status === 0 ? neg.values : `status ${neg.status}`,
      pos.status === 0 ? [-pos.values[0]] : `status ${pos.status}`);
  }
}
const SCALE_EDGES = [-1200n, -1130n, -1076n, -1075n, -1074n, -1073n, -1023n, -1022n, -1021n, -53n, 0n, 1n, 970n, 971n, 1023n, 1024n];
for (const m of [1n, 3n, (1n << 53n) - 1n, 1n << 53n, (1n << 53n) + 1n, (1n << 54n) + 1n, (1n << 64n) - 1n, (1n << 200n) - 1n]) {
  for (const e of SCALE_EDGES) for (const sticky of [false, true]) checkScaled(m, e, sticky);
}
checkScaled(0n, 5n, false);
checkScaled(0n, 5n, true);
for (let i = 0; i < 4000; i++) {
  const m = withBits(below(i % 9 === 0 ? 400 : 120));
  checkScaled(m, BigInt(below(2400)) - 1250n, coin());
}

// ---------- numbers of a fixed size (BIGINT8): 1 to 25 words, products of up to 8 by 8 ----------
const mod = (v, bits) => ((v % (1n << bits)) + (1n << bits)) % (1n << bits);
const signedValue = (v, bits) => (v >> (bits - 1n) === 1n ? v - (1n << bits) : v);
const sized = (words) => { const v = abs(randomInt(64 * words)); return below(6) === 0 ? (1n << BigInt(64 * words)) - 1n - v : v; };
function lowestBit(v) { let k = 0n; if (v === 0n) return -1n; while (((v >> k) & 1n) === 0n) k += 1n; return k; }
for (let words = 1; words <= 25; words++) {
  const bits = 64n * BigInt(words);
  for (let i = 0; i < 250; i++) {
    const [a, b] = [sized(words), i % 10 === 0 ? 0n : sized(words)];
    const shift = i % 7 === 0 ? bits + BigInt(below(70)) : BigInt(below(64 * words + 1));
    const low = lowestBit(a);
    expect('fixed', [words, a, b, shift], r(call(42, U(words), U(shift), I(a), I(b))), [
      mod(a + b, bits), a + b >> bits === 0n ? 0n : 1n,
      mod(a - b, bits), a < b ? 1n : 0n,
      a < b ? 0n : a === b ? 1n : 2n,
      mod(a << shift, bits), a << shift >> bits === 0n ? 0n : 1n,
      a >> shift, a >> shift << shift === a ? 0n : 1n,
      a === 0n ? 0n : bitLen(a), low === -1n ? bits : low,
      signedValue(a, bits), mod(-a, bits),
      a >> 64n === 0n ? 1n : 0n, a >> 64n === 0n ? a : 0n, a, a >> 128n === 0n ? 1n : 0n,
    ]);
  }
}
// Sums that go on through all the products, wrapping and changing sign.
const FIXED_PAIRS = [[1, 1], [2, 2], [3, 3], [4, 4], [5, 5], [6, 6], [7, 7], [8, 8], [1, 8], [8, 1], [3, 4], [6, 8]];
for (const [wa, wb] of FIXED_PAIRS) {
  const bits = 64n * BigInt(wa + wb + 1);
  let acc = 0n;
  for (let i = 0; i < 500; i++) {
    const [a, b] = [sized(wa), sized(wb)];
    const shift = i % 9 === 0 ? BigInt(below(2 * Number(bits))) : BigInt(below(100));
    const plus = mod(acc + (a * b << shift), bits);
    const minus = mod(acc - (a * b << shift), bits);
    expect('fixed-products', [wa, wb, shift, acc, a, b], r(call(41, U(wa), U(wb), U(shift), I(acc), I(a), I(b))), [
      a * b, plus, minus, signedValue(minus, bits), mod(acc + (a << shift), bits), mod(acc - (a << shift), bits),
    ]);
    acc = coin() ? plus : minus;
  }
}
// The size alone, whatever the sign, up to the last bit that fits.
for (let words = 1; words <= 25; words++) {
  const limit = 1n << BigInt(64 * words);
  const values = [0n, 1n, 1n << 63n, limit - 1n, limit, limit + 1n, limit << 40n, ...Array.from({ length: 30 }, () => abs(randomInt(64 * words + 40)))];
  for (const v of values) {
    for (const a of [v, -v]) expect('fixed-from-abs', [words, a], r(call(55, U(words), I(a))), v < limit ? [v] : 'status 1');
  }
}
expect('fixed-too-long', [], r(call(42, U(1), U(0), I(1n << 64n), I(0n))), 'status 2');
expect('fixed-no-such-size', [], r(call(42, U(26), U(0), I(1n), I(0n))), 'status 2');

// ---------- the standard functions (BIGINT9 part B) ----------
const yes = (b) => (b ? 1n : 0n);
const ones = (v) => BigInt(v.toString(2).replaceAll('0', '').length);
/** The highest 64 bits, and whether anything below them is lost. */
function topBits(v) {
  const m = abs(v);
  const n = bitLen(m);
  return n <= 64n ? [m << (64n - n) & M64, 0n] : [m >> (n - 64n), yes((m & ((1n << (n - 64n)) - 1n)) !== 0n)];
}
/** The fewest bytes of two's complement. */
function signedBytes(v) { let n = 1; while (BigInt.asIntN(8 * n, v) !== v) n += 1; return n; }
function standardPair(a, b, k) {
  const g = gcd(a, b);
  expect('standard-pair', [a, b, k], r(call(43, I(a), I(b), U(k))), [
    g === 0n || a === 0n || b === 0n ? 0n : abs(a * b) / g, yes(b === 0n ? a === 0n : a % b === 0n), abs(a - b),
    a & b, a | b, a ^ b, a + (b << k), a - (b << k), a + b, a - b, a * b, a + b, a - b, a - b,
  ]);
  const [q, rest] = b === 0n ? [] : floorDivRem(a, b);
  expect('standard-division', [a, b], r(call(44, I(a), I(b))), b === 0n ? 'status 1' : [rest === 0n ? q : q + 1n, a / b, a % b]);
}
function standardOne(a, k) {
  const bit = 1n << k;
  expect('standard-one', [a, k], r(call(45, I(a), U(k))), [
    ~a, a >> k & 1n, BigInt.asUintN(Number(k), a), a | bit, a & ~bit, a << k, a >> k,
    a < 0n ? -1n : ones(a), yes(a > 0n && ones(a) === 1n), ...topBits(a),
  ]);
  const [sign, m] = [a < 0n ? '-' : '', abs(a)];
  const hex = m.toString(16);
  expect('standard-formats', [a], r(call(48, I(a))), [
    `${sign}${hex} ${sign}${hex.toUpperCase()} ${sign}${m.toString(8)} ${sign}${m.toString(2)} ${sign}0x${hex}`,
    `${sign || '+'}${hex} ${sign}0x${hex.toUpperCase().padStart(10 - sign.length, '0')} ${`${sign}${m.toString(2)}`.padStart(9)}`,
  ]);
  const n = signedBytes(a);
  const image = BigInt.asUintN(8 * n, a);
  expect('standard-bytes', [a], r(call(49, I(a))), [image, BigInt(n), image, BigInt(n), a, a, a]);
  expect('standard-types', [a], r(call(50, I(a))),
    [8, 16, 32, 64, 128, 32].flatMap((w) => [yes(BigInt.asUintN(w, a) === a), yes(BigInt.asIntN(w, a) === a)]));
  const words = [];
  for (let x = m; x > 0n; x >>= 64n) words.push(x & M64);
  expect('standard-hash', [a], r(call(53, I(a))), [yes(a < 0n), BigInt(words.length), ...words]);
}
function standardText(a, radix) {
  const text = a.toString(radix);
  expect('to_string_radix', [a, radix], r(call(46, I(a), U(radix))), [text]);
  expect('from_str_radix', [text, radix], r(call(47, encodeText(text), U(radix))), [a]);
  expect('from_str_radix-upper', [text, radix], r(call(47, encodeText(text.toUpperCase()), U(radix))), [a]);
}
for (const a of SIGNED_EDGES) {
  for (const b of SIGNED_EDGES) for (const k of [0n, 1n, 32n, 63n]) standardPair(a, b, k);
  for (let k = 0n; k < 140n; k++) standardOne(a, k);
  for (let radix = 2; radix <= 36; radix++) standardText(a, radix);
}
for (let i = 0; i < 4000; i++) {
  const max = i % 10 === 0 ? 2500 : 300;
  standardPair(randomInt(max), i % 5 === 0 ? randomInt(70) : randomInt(max), BigInt(below(200)));
  standardOne(randomInt(max), BigInt(below(330)));
  standardText(randomInt(max), 2 + below(35));
}
// Text long enough for the divide and conquer, in every base.
for (let radix = 2; radix <= 36; radix++) for (const bits of [5000, 20000]) standardText(randomInt(bits) + (1n << BigInt(bits)), radix);
for (const [s, radix] of [['', 16], ['-', 2], ['12', 2], ['fg', 16], ['0x1f', 16], ['1 0', 8], ['9z', 35], ['7é', 9], ['--1', 3], ['1_0', 36]]) {
  expect('from_str_radix-invalid', [s, radix], r(call(47, encodeText(s), U(radix))), 'status 1');
}
for (let i = 0; i < 400; i++) {
  const all = Array.from({ length: below(40) }, () => (i % 9 === 0 ? randomInt(100) : randomNonzero(i % 3 === 0 ? 900 : 90)));
  expect('sum-and-product', [all.length], r(call(51, ...all.map(I))), [all.reduce((s, x) => s + x, 0n), all.reduce((p, x) => p * x, 1n)]);
}
// Random numbers: the words that are taken, lowest first, and when a number is drawn again.
for (let i = 0; i < 3000; i++) {
  const [bits, seed] = [below(400), next64()];
  const bound = i % 50 === 0 ? -randomInt(80) : abs(randomInt(300));
  const kept = state;
  state = seed;
  let given = 0n;
  const draw = (n) => {
    let v = 0n;
    for (let k = 0n; k < n; k += 64n) { v |= next64() << k; given += 1n; }
    return BigInt.asUintN(Number(n), v);
  };
  const number = draw(BigInt(bits));
  const after = given;
  let small = bound;
  while (bound >= 1n && small >= bound) small = draw(bitLen(bound - 1n));
  state = kept;
  expect('random', [bits, bound, seed], r(call(52, U(bits), I(bound), U(seed))), bound < 1n ? 'status 1' : [number, after, small, given]);
}

// ---------- residues that stay in Montgomery form (BIGINT11 part A) ----------
const modP = (v, m) => ((v % m) + m) % m;
function residueCase(m, a, b, k, e) {
  const [x, y] = [modP(a, m), modP(b, m)];
  const g = gcd(x, m);
  const inv = g === 1n ? modInverse(x, m) : `gcd ${g}`;
  const flags = BigInt(x === 0n) | BigInt(x === 1n % m) << 1n | BigInt(x === m - 1n) << 2n | BigInt(x === y) << 3n;
  expect('residues', [m, a, b, k, e], r(call(56, I(m), I(a), I(b), I(k), I(e))), [
    x, modP(x * y, m), modP(x * x, m), modP(x + y, m), modP(x - y, m), modP(-x, m), modP(2n * x, m),
    x % 2n === 0n ? x / 2n : (x + m) / 2n, modP(x * k, m), e < 0n ? m - 1n : modPow(x, e, m),
    e < 0n ? 'negative' : modPow(2n, e, m), inv, flags, modP(a * b, m),
  ]);
}
const RESIDUE_MODULI = [3n, 5n, 7n, (1n << 31n) - 1n, (1n << 32n) - 1n, (1n << 32n) + 1n, (1n << 61n) - 1n, (1n << 64n) - 1n,
  (1n << 64n) + 1n, (1n << 128n) + 1n, (1n << 128n) + (1n << 64n) + 1n, (1n << 255n) - 19n, (1n << 521n) - 1n];
const KS = [0n, 1n, -1n, 2n, -3n, 13n, (1n << 31n), -(1n << 32n), (1n << 40n), (1n << 63n) - 1n, -(1n << 63n)];
for (const m of RESIDUE_MODULI) {
  for (const a of [0n, 1n, m - 1n, m, -1n, m * 3n + 2n, m >> 1n]) {
    for (const b of [0n, 1n, m - 1n, 2n]) residueCase(m, a, b, KS[below(KS.length)], BigInt(below(3 * Number(bitLen(m)) + 5)) - 1n);
  }
}
for (let i = 0; i < 1500; i++) {
  const m = abs(randomInt(i % 10 === 0 ? 3000 : 600)) * 2n + 3n;
  const e = i % 50 === 0 ? -1n : coin() ? BigInt(below(70)) : abs(randomInt(Number(bitLen(m))));
  residueCase(m, randomInt(Number(bitLen(m)) + 20), randomInt(Number(bitLen(m))), BigInt.asIntN(64, KS[below(KS.length)] + BigInt(below(1000))), e);
}
for (const m of [1n, 2n, 0n, -7n, 100n]) expect('residues-refused', [m], r(call(56, I(m), I(1n), I(1n), I(1n), I(1n))), 'status 1');

const digits = r(call(27));
expect('digit_bits', [], digits, [32n]);
expect('unknown-op', [], r(call(99)), 'status 3');
expect('bad-shape', [], r(call(1, I(1n))), 'status 2');

// ---------- shifts longer than memory (BIGINT8): in WebAssembly the number of whole digits does not fit 32 bits ----------
const FAR = [1n << 36n, (1n << 37n) - 1n, 1n << 37n, (1n << 37n) + 1n, (1n << 37n) + 33n, 1n << 40n, (1n << 64n) - 1n];
for (const k of FAR) {
  for (const a of [1n, -1n, 2n, -6n, (1n << 63n), -(1n << 64n), (1n << 200n) - 1n, -((1n << 200n) + 1n)]) {
    expect('far-shr', [a, k], r(call(20, I(a), U(k))), [a < 0n ? -1n : 0n]);
    [a < 0n ? -1n : 0n, a > 0n ? 1n : 0n, 0n, 0n].forEach((q, d) =>
      expect('far-shr-round', [a, k, d], r(call(37, I(a), U(k), U(d))), [q, 1n]));
  }
}
// The standard functions with the same shifts, where the answer is short.
const far = (which, a, b, k) => call(54, U(which), I(a), I(b), U(k));
for (const k of FAR) {
  for (const a of [0n, 1n, -1n, 100n, (1n << 63n), -(1n << 64n), (1n << 200n) - 1n, -((1n << 200n) + 1n)]) {
    expect('far-add-nothing', [a, k], r(far(0, a, 0n, k)), [a]);
    expect('far-sub-nothing', [a, k], r(far(1, a, 0n, k)), [a]);
    expect('far-bit', [a, k], r(far(5, a, 0n, k)), [a < 0n ? 1n : 0n]);
    expect('far-bit-as-it-is', [a, k], r(far(a < 0n ? 2 : 3, a, 0n, k)), [a]);
    expect('far-shr-operator', [a, k], r(far(7, a, 0n, k)), [a < 0n ? -1n : 0n]);
    if (a >= 0n) expect('far-low-bits', [a, k], r(far(4, a, 0n, k)), [a]);
  }
}
// A result that cannot fit stops the module instead of answering wrongly. These calls come last: they end with a trap.
function stops(name, input, run) {
  let got = 'stopped';
  try { got = `a number of ${bitLen(run().values[0])} bits`; } catch (e) { if (!(e instanceof WebAssembly.RuntimeError)) throw e; }
  expect(name, input, got, 'stopped');
}
for (const k of FAR) {
  stops('far-shl', [k], () => call(19, I(1n), U(k)));
  for (const a of [5n, -5n, 1n << 100n, -(1n << 100n)]) {
    for (const b of [1n, -(1n << 90n)]) {
      stops('far-add-shl', [a, b, k], () => far(0, a, b, k));
      stops('far-sub-shl', [a, b, k], () => far(1, a, b, k));
    }
    stops('far-set-bit', [a, k], () => far(a < 0n ? 3 : 2, a, 0n, k));
    stops('far-shl-operator', [a, k], () => far(6, a, 0n, k));
    if (a < 0n) stops('far-low-bits', [a, k], () => far(4, a, 0n, k));
  }
}

if (failed > 0) {
  console.error(`BigInt check FAILED: ${failed} of ${checks} checks failed (first ${failures.length} shown)`);
  for (const f of failures) console.error(JSON.stringify(f));
  process.exitCode = 1;
} else {
  console.log(`BigInt check passed: ${checks} checks of the ${simdBuild ? 'SIMD' : 'plain'} WebAssembly build (${digits[0]}-bit digits) against JavaScript BigInt.`);
}
