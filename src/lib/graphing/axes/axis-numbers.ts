// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  fixedText, fullText, grouped, linesBetween, nicePiStep, niceStep, piText, powerText, stepSize,
  type AxisLine, type AxisStep,
} from './exact-lines';
import type { AxisUnit } from './units';

// Which lines of an axis carry a number, and how it is written (GRAPH-TRUTH1 T3). Every number decides for itself, from
// its own value and the zoom, and never from the others in view: so moving the graph changes nothing about it. While
// zooming in, a number that is shown stays (the wish D1 of Been, Daiches and Yap 2006); only the steps 1, 2, 5 make an
// exception, because 5 is no multiple of 2.

/** The width of a character of the axis numbers: IBM Plex Mono at 12 px. */
export const NUMBER_WIDTH = 7.2;
/** A raised digit is drawn at 9.5 px. */
export const RAISED_SCALE = 9.5 / 12;
/** The least space between two numbers beside each other. */
const GAP = 12;
/** The least distance between numbered lines, in CSS pixels. */
export const LEAST_ACROSS = 60;
export const LEAST_UP = 44;

const RAISED = /[⁻⁰¹²³⁴⁵⁶⁷⁸⁹]/u;
export const textWidth = (text: string) => [...text].reduce((width, character) => (
  width + NUMBER_WIDTH * (RAISED.test(character) ? RAISED_SCALE : character === '\u202f' ? 0.5 : 1)), 0);

export type AxisNumber = AxisLine & {
  /** The same line at every step. */
  readonly key: string;
  readonly text: string;
  /** How many characters at the front it shares with the number before it, on the side of zero: they are drawn fainter. */
  readonly faint: number;
};
export type NumberedAxis = { readonly step: AxisStep; readonly lines: readonly AxisLine[]; readonly numbers: readonly AxisNumber[] };

const size = (digits: bigint) => (digits < 0n ? -digits : digits);
/** From seven digits on, a number keeps every decimal of its step, so that it can be compared with its neighbours. */
const isLong = (digits: bigint, step: AxisStep) => step.e < 0 && String(size(digits)).length > 6;
const inPowers = (value: number, step: number) => step >= 1e6 || (step <= 1e-6 && Math.abs(value) < 1e-3);

/** A line's number as text. */
export function lineText({ digits, value }: AxisLine, step: AxisStep): string {
  if (step.pi) return piText(digits, step);
  if (digits === 0n) return '0';
  if (inPowers(value, stepSize(step))) return powerText(digits, step.e);
  return grouped(isLong(digits, step) ? fixedText(digits, step.e) : fullText(digits, step.e));
}

/** The width of a number with its minus, whether it has one or not: so both sides of zero show the same numbers. */
const fullWidth = (line: AxisLine, step: AxisStep) => textWidth(lineText(line, step)) + (line.digits < 0n ? 0 : NUMBER_WIDTH);

/**
 * The smallest step of 1, 2, 5 that falls on lines and leaves this number, and the next one outwards, their room: beside
 * each other, or as `room` says for a number of this width.
 */
export function plainOwnStep(line: AxisLine, step: AxisStep, per: number, room = (width: number) => width + GAP): bigint {
  const apart = stepSize(step) / per; const least = room(fullWidth(line, step));
  for (let ten = 1; ; ten *= 10) for (const n of [1, 2, 5]) {
    const own = n * ten; if (own % step.m !== 0 || apart * own / step.m < least) continue;
    const digits = line.digits < 0n ? line.digits - BigInt(own) : line.digits + BigInt(own);
    if (apart * own / step.m >= room(fullWidth({ digits, value: Number(`${digits}e${step.e}`) }, step))) return BigInt(own);
  }
}

const PI_CHAIN = [1800, 900, 180, 36, 12, 6, 2];
/** The widest `count`·π/q, before it is reduced, and the space beside it. Room for a minus is always left. */
export const piRoom = (count: bigint, q: number) => (
  textWidth(grouped(String(count))) + NUMBER_WIDTH * (2 + (q > 1 ? 1 + String(q).length : 0)) + GAP);
/** The same for a multiple of π: first the coarser parts of π, then whole multiples in steps of 1, 2, 5. */
function piOwnStep(digits: bigint, step: AxisStep, per: number): bigint {
  const apart = stepSize(step) / per / step.m; const outer = size(digits);
  for (const q of PI_CHAIN) {
    const own = step.q / q;
    if (step.q % q === 0 && apart * own >= piRoom(outer / BigInt(own) + 1n, q)) return BigInt(own);
  }
  const powers = Number(`${step.m}e${step.e}`) >= 1e6;
  for (let ten = 1; ; ten *= 10) for (const n of [1, 2, 5]) {
    const own = n * ten * step.q; if (own % step.m !== 0) continue;
    const next = outer + BigInt(own); const kept = String(next / BigInt(ten)).length;
    const room = powers ? NUMBER_WIDTH * (kept + (kept > 1 ? 6 : 5) + 0.8 * String(String(next).length + step.e).length) + GAP
      : piRoom(next * 10n ** BigInt(step.e) / BigInt(step.q), 1);
    if (apart * own >= room) return BigInt(own);
  }
}

function sharedWithTheOneBefore(digits: bigint, by: bigint, step: AxisStep): number {
  if (step.pi || !isLong(digits, step)) return 0;
  const own = grouped(fixedText(digits, step.e)); const before = grouped(fixedText(digits > 0n ? digits - by : digits + by, step.e));
  if (own.length !== before.length) return 0;
  let shared = 0; while (own[shared] === before[shared]) shared += 1;
  return shared >= 3 ? shared : 0;
}

/** The step of an axis whose numbers stand beside each other (`across`) or above each other. The zoom alone decides. */
export function axisStep(per: number, unit: AxisUnit, across: boolean): AxisStep {
  const least = across ? LEAST_ACROSS : LEAST_UP;
  if (unit === 'plain') return niceStep(per * least);
  // Beside each other, there is room for every number of one turn, such as 179π/180.
  return nicePiStep((q) => per * (across && q > 1 ? Math.max(least, piRoom(BigInt(2 * q), q)) : least));
}

/** The lines and numbers of one axis from `min` to `max`, at `per` units for each CSS pixel. */
export function numberedAxis(min: number, max: number, per: number, unit: AxisUnit, across: boolean): NumberedAxis {
  const step = axisStep(per, unit, across); const lines = linesBetween(min, max, step, 200);
  const numbers = lines.flatMap((line) => {
    const by = !across ? BigInt(step.m) : step.pi ? piOwnStep(line.digits, step, per) : plainOwnStep(line, step, per);
    if (line.digits % by !== 0n) return [];
    const text = lineText(line, step);
    return [{ ...line, key: step.pi ? piText(line.digits, step) : fullText(line.digits, step.e), text, faint: sharedWithTheOneBefore(line.digits, by, step) }];
  });
  return { step, lines, numbers };
}

/** The shares of the zoom, in hundredths of e, at which the fade looks whether a number is shown. */
const FADE_ZOOMS = [-7, -5, -3, -1, 1, 3, 5, 7];
/** While zooming: how strong each number is, as the share of the zooms within 7% at which it is shown. */
export function fadedNumbers(axis: NumberedAxis, min: number, max: number, per: number, unit: AxisUnit, across: boolean) {
  const all = new Map(axis.numbers.map((number) => [number.key, { number, shown: true, share: 0 }]));
  for (const part of FADE_ZOOMS) {
    for (const number of numberedAxis(min, max, per * Math.exp(part / 100), unit, across).numbers) {
      const known = all.get(number.key) ?? { number, shown: false, share: 0 };
      known.share += 1 / FADE_ZOOMS.length; all.set(number.key, known);
    }
  }
  return [...all.values()];
}
