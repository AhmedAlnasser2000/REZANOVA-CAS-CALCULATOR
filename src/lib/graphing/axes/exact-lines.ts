// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// The lines of an axis, exactly (GRAPH-TRUTH1 T3). A line is `digits`·10^e, or `digits`·10^e·π/q, with whole `digits`:
// it is counted, never reached by adding rounded steps, and its text is written from its digits. So a number always is
// the number of its line, at every zoom.

/** The distance between two lines: m·10^e, and of π/q when `pi` is set. */
export type AxisStep = { readonly m: number; readonly e: number; readonly q: number; readonly pi: boolean };
/** One line: its whole number of 10^e (·π/q), and the nearest double. */
export type AxisLine = { readonly digits: bigint; readonly value: number };

export const plainStep = (m: number, e: number): AxisStep => ({ m, e, q: 1, pi: false });
const piStep = (m: number, e: number, q = 1): AxisStep => ({ m, e, q, pi: true });

/** π to 62 decimals, so that a multiple of it is right to the last bit of a double. */
const PI_DIGITS = 314159265358979323846264338327950288419716939937510582097494459n;
const PI_DECIMALS = 62;
/** Below π/1800 fractions of π tell nobody anything, and the axis goes on with plain numbers. */
const PI_PARTS = [1800, 900, 180, 36, 12, 6, 2, 1];

export const stepSize = ({ m, e, q, pi }: AxisStep) => (pi ? Number(`${m}e${e}`) * Math.PI / q : Number(`${m}e${e}`));

/**
 * The smallest of 1, 2, 5 times a power of ten that is at least `least`. Round views, such as 20 units on 1200 pixels, ask
 * for exactly such a step, and what rounding adds to it while the graph moves must not lead to the next one.
 */
export function niceStep(least: number): AxisStep {
  for (let e = Math.floor(Math.log10(least)) - 1; ; e += 1) {
    for (const m of [1, 2, 5]) if (Number(`${m}e${e}`) >= least * (1 - 1e-9)) return plainStep(m, e);
  }
}

/** The smallest step in multiples of π that is at least `least(q)` wide; plain once it would be finer than π/1800. */
export function nicePiStep(least: (q: number) => number): AxisStep {
  if (Math.PI / 9000 >= least(9000)) return niceStep(least(1));
  const parts = PI_PARTS.find((q) => Math.PI / q >= least(q));
  if (parts !== undefined) return piStep(1, 0, parts);
  const { m, e } = niceStep(least(1) / Math.PI); return piStep(m, e);
}

/** The step of the fine lines between: a 2 in four parts and a 1 or 5 in five, so that they pass through round numbers. */
export function finerStep(step: AxisStep): AxisStep {
  const { m, e, q, pi } = step;
  if (pi && m === 1 && e === 0) return piStep(1, 0, q === 1 ? 6 : PI_PARTS[PI_PARTS.indexOf(q) - 1] ?? 9000);
  if (pi && m === 2 && e === 0) return piStep(1, 0, 2);
  const [finer, by] = m === 2 ? [5, e - 1] : m === 5 ? [1, e] : [2, e - 1];
  return { m: finer, e: by, q, pi };
}

/** ⌈v / (10^e·m·unit)⌉, exactly. */
function firstCount(v: number, { m, e, q, pi }: AxisStep): bigint {
  const bits = new DataView(new ArrayBuffer(8)); bits.setFloat64(0, v);
  const raw = bits.getBigUint64(0); const biased = Number((raw >> 52n) & 0x7ffn);
  let up = ((raw & 0xfffffffffffffn) | (biased ? 1n << 52n : 0n)) * BigInt(q); if (v < 0) up = -up;
  let down = BigInt(m) * (pi ? PI_DIGITS : 1n);
  const two = Math.max(biased, 1) - 1075; if (two >= 0) up <<= BigInt(two); else down <<= BigInt(-two);
  const ten = e - (pi ? PI_DECIMALS : 0); if (ten >= 0) down *= 10n ** BigInt(ten); else up *= 10n ** BigInt(-ten);
  const count = up / down; return up > 0n && count * down !== up ? count + 1n : count;
}

/** The double nearest to digits·10^e (·π/q). */
export function lineValue(digits: bigint, { e, q, pi }: AxisStep): number {
  // Twenty digits more than a division by q can lose.
  return pi ? Number(`${digits * PI_DIGITS * 10n ** 20n / BigInt(q)}e${e - PI_DECIMALS - 20}`) : Number(`${digits}e${e}`);
}

/** Every line from `min` to `max`, at most `limit` of them. */
export function linesBetween(min: number, max: number, step: AxisStep, limit: number): AxisLine[] {
  const lines: AxisLine[] = [];
  for (let count = firstCount(min, step); lines.length < limit; count += 1n) {
    const digits = count * BigInt(step.m); const value = lineValue(digits, step);
    if (value > max) break;
    lines.push({ digits, value });
  }
  return lines;
}

const RAISED: Record<string, string> = { '-': '⁻', 0: '⁰', 1: '¹', 2: '²', 3: '³', 4: '⁴', 5: '⁵', 6: '⁶', 7: '⁷', 8: '⁸', 9: '⁹' };
const size = (digits: bigint) => (digits < 0n ? -digits : digits);
const sign = (digits: bigint) => (digits < 0n ? '−' : '');

/** The whole part in groups of three, with a thin space that does not break, from five digits on. */
export function grouped(text: string): string {
  const [, minus = '', whole = '', rest = ''] = /^(−?)(\d+)(.*)$/u.exec(text) ?? [];
  return minus + (whole.length > 4 ? whole.replace(/\B(?=(\d{3})+$)/gu, '\u202f') : whole) + rest;
}

/** digits·10^e in full, without zeros at the end after the point. */
export function fullText(digits: bigint, e: number): string {
  if (digits === 0n) return '0';
  if (e >= 0) return `${sign(digits)}${size(digits)}${'0'.repeat(e)}`;
  const text = String(size(digits)).padStart(1 - e, '0');
  return `${sign(digits)}${text.slice(0, e)}.${text.slice(e)}`.replace(/\.?0+$/u, '');
}

/** digits·10^e with every decimal of 10^e, zeros at the end included. */
export function fixedText(digits: bigint, e: number): string {
  const text = String(size(digits)).padStart(1 - e, '0');
  return e < 0 ? `${sign(digits)}${text.slice(0, e)}.${text.slice(e)}` : fullText(digits, e);
}

/** digits·10^e as 2.5×10⁶. */
export function powerText(digits: bigint, e: number): string {
  if (digits === 0n) return '0';
  const text = String(size(digits)); const top = text.length - 1 + e; const kept = text.replace(/0+$/u, '');
  return `${sign(digits)}${kept[0]}${kept.length > 1 ? `.${kept.slice(1)}` : ''}×10${[...String(top)].map((digit) => RAISED[digit]).join('')}`;
}

/** digits·10^e·π/q in lowest terms: 3π/4, 20 000π, 2×10⁶π. */
export function piText(digits: bigint, { m, e, q }: AxisStep): string {
  if (digits === 0n) return '0';
  if (Number(`${m}e${e}`) >= 1e6) return `${powerText(digits, e)}π`;
  let up = size(digits) * 10n ** BigInt(Math.max(0, e)); let down = BigInt(q);
  let [a, b] = [up, down]; while (b > 0n) [a, b] = [b, a % b];
  up /= a; down /= a;
  return `${sign(digits)}${up === 1n ? '' : grouped(String(up))}π${down === 1n ? '' : `/${down}`}`;
}
