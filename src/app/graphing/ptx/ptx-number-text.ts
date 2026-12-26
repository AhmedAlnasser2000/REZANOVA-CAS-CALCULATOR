// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { graphConstantRange, graphRangeValue, ptxNumber, type GraphFeatureValueV1 } from '../../../lib/graphing';
import { nextDown, nextUp } from '../../../lib/numeric/directed-rounding';

// How a number says how well it is known (docs/architecture/graphing/graphing-look.md §2), without a badge:
//   2√3, −1        exactly this value
//   0.347296…      proved; cut, never rounded, and more digits follow
//   −1.00000       proved to be this to every digit shown, not proved to be exactly −1
//   ≈ 0.5          checked numerically, not proved
// The digits are cut from the exact decimal expansion of the two ends of the proved range, so a shown digit is
// never the work of a rounding.

export type PtxShown = {
  value: number;
  /** Exact: the value itself. Proved: within `errorBound` of `value`. Unproved: `errorBound` only limits the digits. */
  status: 'exact' | 'proved' | 'unproved';
  errorBound?: number;
  /** An exact value's own form, such as 2√3, and its MathJSON, from which its digits are proved. */
  text?: string;
  mathJson?: unknown;
};

export const PTX_LABEL_DIGITS = 6;
export const PTX_OPEN_DIGITS = 16;

const MINUS = '−';
const signed = (text: string) => text.replace('-', MINUS);
const SUPERSCRIPT: Record<string, string> = { '-': '⁻', 0: '⁰', 1: '¹', 2: '²', 3: '³', 4: '⁴', 5: '⁵', 6: '⁶', 7: '⁷', 8: '⁸', 9: '⁹' };
const powerOfTen = (exponent: number) => `×10${[...String(exponent)].map((character) => SUPERSCRIPT[character]).join('')}`;
/** The power of ten of a positive number's first digit. */
const magnitude = (value: number) => Number(value.toExponential().split('e')[1]);

/** A positive double times 10^decimals, exactly: its whole part, and the nearest whole number. */
function scaled(value: number, decimals: number) {
  const bits = new DataView(new ArrayBuffer(8)); bits.setFloat64(0, value);
  const raw = bits.getBigUint64(0);
  const biased = Number((raw >> 52n) & 0x7ffn);
  const mantissa = (raw & 0xfffffffffffffn) | (biased === 0 ? 0n : 0x10000000000000n);
  const exponent = Math.max(biased, 1) - 1075;
  let numerator = mantissa; let denominator = 1n;
  if (exponent >= 0) numerator <<= BigInt(exponent); else denominator <<= BigInt(-exponent);
  if (decimals >= 0) numerator *= 10n ** BigInt(decimals); else denominator *= 10n ** BigInt(-decimals);
  const whole = numerator / denominator;
  return { whole, nearest: 2n * (numerator - whole * denominator) >= denominator ? whole + 1n : whole };
}

/** `digits`·10^−decimals as text, in powers of ten when it would be long. */
function placed(digits: bigint, decimals: number, tail: string) {
  const text = digits.toString();
  const exponent = text.length - 1 - decimals;
  if (decimals >= 1 && exponent >= -5) {
    const padded = text.padStart(decimals + 1, '0');
    return `${padded.slice(0, -decimals)}.${padded.slice(-decimals)}${tail}`;
  }
  return `${text[0]}${text.length > 1 ? `.${text.slice(1)}` : ''}${tail}${powerOfTen(exponent)}`;
}

/** A number written plainly, with 1e-7 as 1×10⁻⁷. */
function plain(text: string) {
  const [mantissa, exponent] = text.split('e');
  return signed(mantissa!) + (exponent === undefined ? '' : powerOfTen(Number(exponent)));
}

const unproved = (value: number, errorBound?: number) => {
  const text = ptxNumber(value, errorBound && Number.isFinite(errorBound) ? errorBound : 0);
  return text === 'undefined' ? text : `≈ ${plain(text)}`;
};

function proved(value: number, errorBound: number, digits: number) {
  const low = nextDown(value - errorBound); const high = nextUp(value + errorBound);
  if (!Number.isFinite(low) || !Number.isFinite(high)) return unproved(value, errorBound);
  if (low <= 0 && high >= 0) {
    // The range holds 0: as many zeros as it is narrower than half of the last one's place.
    const reach = Math.max(-low, high);
    for (let decimals = digits - 1; decimals >= 1; decimals -= 1) if (scaled(reach, decimals).nearest === 0n) return `0.${'0'.repeat(decimals)}`;
    return unproved(value, errorBound);
  }
  const near = Math.min(Math.abs(low), Math.abs(high)); const far = Math.max(Math.abs(low), Math.abs(high));
  const sign = value < 0 ? MINUS : '';
  for (let kept = digits; kept >= 1; kept -= 1) {
    const decimals = kept - 1 - magnitude(far);
    const from = scaled(near, decimals); const to = scaled(far, decimals);
    if (from.whole === to.whole && from.whole > 0n) return sign + placed(from.whole, decimals, '…');
    // The ends lie on two sides of a round number: that number, to this many places. One that does not end in
    // a zero would read as exact, so it is cut one digit earlier instead.
    if (kept > 1 && from.nearest === to.nearest && from.nearest % 10n === 0n) return sign + placed(from.nearest, decimals, '');
  }
  return unproved(value, errorBound);
}

/** A value as text, to at most `digits` significant digits. */
export function ptxShownText(shown: PtxShown, digits = PTX_LABEL_DIGITS): string {
  const { value } = shown;
  if (!Number.isFinite(value)) return 'undefined';
  if (shown.status === 'unproved') return unproved(value, shown.errorBound);
  if (shown.status === 'proved') return proved(value, shown.errorBound ?? 0, digits);
  if (shown.text !== undefined) {
    if (digits <= PTX_LABEL_DIGITS) return shown.text;
    const range = graphRangeValue(graphConstantRange(shown.mathJson, {}));
    return range ? `${shown.text} = ${proved(range.value, range.errorBound!, digits)}` : shown.text;
  }
  const text = String(value);
  if (value === 0 || text.replace(/e.*$/u, '').replace(/[-.]/gu, '').replace(/^0+/u, '').replace(/0+$/u, '').length <= digits) return plain(text);
  const decimals = digits - 1 - magnitude(Math.abs(value));
  return (value < 0 ? MINUS : '') + placed(scaled(Math.abs(value), decimals).whole, decimals, '…');
}

/** "x = 2", "x = 0.347296…" or "x ≈ 0.5". */
export function ptxShownEquation(name: string, shown: PtxShown, digits = PTX_LABEL_DIGITS) {
  const text = ptxShownText(shown, digits);
  return text.startsWith('≈') ? `${name} ${text}` : `${name} = ${text}`;
}

/** a + bi, with one ≈ before the whole when either part is not proved. */
export function ptxShownComplex(name: string, re: PtxShown, im: PtxShown, digits = PTX_LABEL_DIGITS) {
  const parts = [re, { ...im, value: Math.abs(im.value), ...(im.text === undefined ? {} : { text: im.text.replace(MINUS, '') }) }];
  const [real, imaginary] = parts.map((part) => ptxShownText(part, digits));
  const approximate = parts.some((_, index) => [real, imaginary][index]!.startsWith('≈'));
  const bare = (text: string) => text.replace('≈ ', '');
  const relation = approximate ? '≈' : '=';
  const imaginaryText = bare(imaginary!);
  if (imaginaryText === '0') return `${name} ${relation} ${bare(real!)}`;
  const i = `${imaginaryText === '1' ? '' : imaginaryText.includes('/') ? `(${imaginaryText})` : imaginaryText}i`;
  if (bare(real!) === '0') return `${name} ${relation} ${im.value < 0 ? MINUS : ''}${i}`;
  return `${name} ${relation} ${bare(real!)} ${im.value < 0 ? MINUS : '+'} ${i}`;
}

/** " · multiplicity 3" for a zero or pole that counts three times; nothing for one that counts once. */
export const ptxMultiplicityText = (multiplicity: number | undefined) => (multiplicity !== undefined && multiplicity > 1 ? ` · multiplicity ${multiplicity}` : '');

/** An exact value as read: \frac{1}{2} → 1/2, 2\sqrt{3} → 2√3 (roots first, so \frac{\sqrt{13}}{2} → √13/2). */
export function ptxExactLatexText(latex: string) {
  return latex.replace(/\\sqrt\{([^{}]*)\}/gu, '√$1').replace(/\\frac\{([^{}]*)\}\{([^{}]*)\}/gu, '$1/$2')
    .replace(/\\(?:left|right)/gu, '').replace(/(?<=.)([+-])/gu, ' $1 ').replaceAll('-', MINUS);
}

/** Longer than this, a fraction or a root is shown by its digits. */
const LONGEST_FORM = 12;

/** An exact value: a decimal when it is one, its own form when that is short, its proved digits otherwise. */
function shownExact(number: number, value: Extract<GraphFeatureValueV1, { kind: 'exact' }>['value'], form: boolean): PtxShown {
  const { mathJson } = value;
  // The digits come from a guaranteed range of the exact form itself, never from an assumed error of the double.
  const range = graphRangeValue(graphConstantRange(mathJson, {}));
  const digits = ptxShownAt(range?.value ?? number, range ? 'interval-proved' : 'numeric-validated', range?.errorBound);
  if (typeof mathJson === 'number') return Number(value.canonicalLatex) === mathJson ? { value: mathJson, status: 'exact' } : digits;
  if (Array.isArray(mathJson) && mathJson[0] === 'Rational') {
    // A fraction is a decimal when 2 and 5 are its denominator's only factors; fifteen digits then read back exactly.
    let rest = Number(mathJson[2]);
    for (const factor of [2, 5]) while (rest % factor === 0) rest /= factor;
    if (rest === 1 && String(number).replace(/e.*$|[-.]/gu, '').replace(/^0+/u, '').length <= 15) return { value: number, status: 'exact' };
  }
  const text = ptxExactLatexText(value.canonicalLatex);
  return form && text.length <= LONGEST_FORM ? { value: number, status: 'exact', text, mathJson } : digits;
}

const PROVED_LEVELS: ReadonlySet<string> = new Set(['exact-proved', 'interval-proved']);

/** A number known only by the level and bound of the point it belongs to. */
export function ptxShownAt(value: number, level: string, errorBound?: number): PtxShown {
  if (level === 'exact-proved' && !errorBound) return { value, status: 'exact' };
  const status = PROVED_LEVELS.has(level) && errorBound !== undefined ? 'proved' : 'unproved';
  return { value, status, ...(errorBound === undefined || Number.isNaN(errorBound) ? {} : { errorBound }) };
}

/**
 * A finding's coordinate as a shown value; `number` is the value as a double. An approximate coordinate of a
 * proved finding is proved only when it carries its own bound. `form` false asks for digits, never a fraction.
 */
export function ptxShownFeature(value: GraphFeatureValueV1, number: number, level: string, form = true): PtxShown {
  return value.kind === 'exact' ? shownExact(number, value.value, form) : ptxShownAt(value.value, level, value.errorBound);
}

/**
 * The shortest decimal within `reach` of `value`, the one nearest to it when several are as short. A traced
 * point's own coordinate is a pixel, not a result: any number inside the pixel is the same place on screen, so
 * the easiest one to read is taken, and the curve is then evaluated exactly there.
 */
export function ptxShortestDecimal(value: number, reach: number) {
  if (!(reach > 0) || !Number.isFinite(value) || !Number.isFinite(reach)) return value;
  for (let decimals = -magnitude(Math.max(Math.abs(value), reach)) - 1; decimals <= 20 - magnitude(reach); decimals += 1) {
    // Through text, so that 0.35 is the double written 0.35 and not 35 times a rounded 0.01.
    const steps = decimals >= 0 ? value * 10 ** decimals : value / 10 ** -decimals;
    const candidate = Number(`${Math.round(steps)}e${-decimals}`) + 0;
    if (Number.isFinite(candidate) && Math.abs(candidate - value) <= reach) return candidate;
  }
  return value;
}
