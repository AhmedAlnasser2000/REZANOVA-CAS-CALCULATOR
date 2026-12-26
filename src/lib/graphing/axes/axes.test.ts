// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';

import type { GraphAxisNumberV3, GraphGridPolicyV1, GraphViewportV1 } from '../contracts';
import { AxisNumberFade, layOutAxes, placeAxisNumber, steadyScale, type AxisScale, type AxisUnits } from '.';

const SIZE = { width: 900, height: 500 };
const POLICY: GraphGridPolicyV1 = { kind: 'cartesian', major: true, minor: true, axisNumbers: true, angleLabels: true, unitCircle: false };
const PLAIN: AxisUnits = { x: 'plain', y: 'plain' };
const PI: AxisUnits = { x: 'pi', y: 'pi' };

/** The same numbers on every run. */
function randomFrom(seed: number) { let state = seed; return () => { state = (state * 1_103_515_245 + 12_345) % 2_147_483_648; return state / 2_147_483_648; }; }
/** The view with its middle at (x, y) and `per` units for each pixel. */
const viewAt = (x: number, y: number, per: number, size = SIZE): GraphViewportV1 => ({ coordinateSystem: 'cartesian',
  xMin: x - size.width / 2 * per, xMax: x + size.width / 2 * per, yMin: y - size.height / 2 * per, yMax: y + size.height / 2 * per });
const lay = (viewport: GraphViewportV1, units = PLAIN, scale: AxisScale = steadyScale(null, viewport, SIZE), size = SIZE, policy = POLICY) => (
  layOutAxes({ viewport, size, policy, units, scale }));
const on = (numbers: readonly GraphAxisNumberV3[], axis: 'x' | 'y') => numbers.filter((number) => number.stands === axis);
const texts = (numbers: readonly GraphAxisNumberV3[]) => numbers.map((number) => number.text);

// An independent reading of a number's text, as a fraction of whole numbers. π is taken to 80 decimals.
type Fraction = readonly [up: bigint, down: bigint];
const PI_80 = 314159265358979323846264338327950288419716939937510582097494459230781640628620899n;
function read(text: string): Fraction | null {
  const plain = text.replaceAll('\u202f', '').replaceAll('−', '-').replace(/×10([⁻⁰¹²³⁴⁵⁶⁷⁸⁹]+)/u, (_, raised: string) => `e${raised.normalize('NFKC').replace('−', '-')}`);
  const match = /^(-?)(\d*)(?:\.(\d+))?(?:e(-?\d+))?(π)?(?:\/(\d+))?$/u.exec(plain); if (!match) return null;
  const [, minus, whole, decimals = '', power = '0', pi, parts = '1'] = match;
  let up = BigInt(`${whole}${decimals}` || '1') * (minus ? -1n : 1n); let down = BigInt(parts); const ten = Number(power) - decimals.length;
  if (ten >= 0) up *= 10n ** BigInt(ten); else down *= 10n ** BigInt(-ten);
  return pi ? [up * PI_80, down * 10n ** 80n] : [up, down];
}
/** A double as a fraction. */
function fraction(value: number): Fraction {
  const bits = new DataView(new ArrayBuffer(8)); bits.setFloat64(0, value); const raw = bits.getBigUint64(0); const biased = Number((raw >> 52n) & 0x7ffn);
  const up = ((raw & 0xfffffffffffffn) | (biased ? 1n << 52n : 0n)) * (value < 0 ? -1n : 1n); const two = Math.max(biased, 1) - 1075;
  return two >= 0 ? [up << BigInt(two), 1n] : [up, 1n << BigInt(-two)];
}
const nextDouble = (value: number) => 2 ** (Math.floor(Math.log2(Math.abs(value))) - 52);
/** The text's value and the line's double differ by half a step between doubles at most: the line is drawn where its number says. */
function isTheNumberOf(text: string, value: number) {
  const said = read(text); if (!said) return false; if (value === 0) return said[0] === 0n;
  const drawn = fraction(value); const [stepUp, stepDown] = fraction(nextDouble(value));
  let off = said[0] * drawn[1] - drawn[0] * said[1]; if (off < 0n) off = -off;
  return 1000n * 2n * off * stepDown <= 1001n * stepUp * said[1] * drawn[1];
}

describe('the numbers of the axes', () => {
  it('are exactly the numbers of their lines, at every zoom, never twice and never over each other', () => {
    for (const units of [PLAIN, PI]) {
      const random = randomFrom(11); let count = 0; const wrong: string[] = [];
      for (let view = 0; view < 2500; view += 1) {
        const per = 10 ** (random() * 20 - 12); const x = (random() - 0.5) * 2 * 10 ** (random() * 9 - 3); if (Math.abs(x) / per > 1e14) continue;
        const viewport = viewAt(x, x / 3, per); const { numbers } = lay(viewport, units);
        for (const axis of ['x', 'y'] as const) {
          const shown = on(numbers, axis); count += shown.length;
          for (const { text, value } of shown) if (!isTheNumberOf(text, value)) wrong.push(`${axis} ${text} at ${value}`);
          if (new Set(texts(shown)).size !== shown.length) wrong.push(`twice: ${texts(shown).join(' ')}`);
          const places = shown.map((number) => ({ ...placeAxisNumber(number, viewport, SIZE), number })).sort((a, b) => (axis === 'x' ? a.left - b.left : a.base - b.base));
          places.forEach((place, index) => {
            const before = places[index - 1]; if (!before) return;
            if (axis === 'x' ? before.left + before.number.width + 4 > place.left : place.base - before.base < 14) wrong.push(`over each other: ${before.number.text} ${place.number.text}`);
          });
        }
      }
      expect(wrong.slice(0, 5)).toEqual([]); expect(count).toBeGreaterThan(20_000);
    }
  });

  it('writes long numbers in full, below zero too', () => {
    const { numbers } = lay(viewAt(-7460.4125, 0, 0.0001 / 60));
    expect(texts(on(numbers, 'x'))).toContain('−7460.4126');
    expect(on(numbers, 'x').every(({ text }) => /^−7460\.41\d\d$/u.test(text))).toBe(true);
    // The digits a number shares with the one nearer to zero are fainter.
    expect(on(numbers, 'x').find(({ text }) => text === '−7460.4126')?.faint).toBe('−7460.41'.length + 1);
    // The next one outwards shares one digit more, and that does not count.
    expect(on(numbers, 'x').find(({ text }) => text === '−7460.4130')?.faint).toBe('−7460.41'.length);
  });

  it('never changes while the view only moves', () => {
    for (const units of [PLAIN, PI]) {
      const random = randomFrom(7); const changed: string[] = []; let moves = 0; let compared = 0;
      for (let move = 0; move < 5000; move += 1) {
        const per = 10 ** (random() * 13 - 7); const middle = (random() - 0.5) * 2 * 10 ** (random() * 9 - 2); if (Math.abs(middle) / per > 1e13) continue;
        const [dx, dy] = [(random() - 0.5) * 300 * per, (random() - 0.5) * 200 * per]; const up = (random() - 0.5) * 900 * per;
        const from = viewAt(middle, up, per); const to = viewAt(middle + dx, up + dy, per);
        const scale = steadyScale(null, from, SIZE); expect(steadyScale(scale, to, SIZE)).toBe(scale);
        expect(steadyScale(scale, viewAt(middle, up, per * 1.01), SIZE)).not.toBe(scale);
        const before = lay(from, units, scale); const after = lay(to, units, scale); moves += 1;
        if (before.mark !== after.mark) changed.push(`step ${before.mark} ${after.mark}`);
        const row = placeAxisNumber({ stands: 'x', value: 0, width: 0 }, to, SIZE).base; const rowBefore = placeAxisNumber({ stands: 'x', value: 0, width: 0 }, from, SIZE).base;
        for (const axis of ['x', 'y'] as const) {
          const now = new Map(on(after.numbers, axis).map((number) => [number.key, number]));
          for (const number of on(before.numbers, axis)) {
            const at = axis === 'x' ? (number.value - to.xMin) / per : (to.yMax - number.value) / per;
            if (axis === 'x' ? at < 90 || at > SIZE.width - 90 : at < 20 || at > SIZE.height - 20 || Math.abs(at + 4 - row) < 25 || Math.abs(at + 4 - rowBefore) < 25) continue;
            // The 0 of one axis is the 0 of both where they meet.
            if (number.value === 0) continue;
            const same = now.get(number.key); compared += 1;
            if (!same || same.text !== number.text || same.faint !== number.faint) changed.push(`${axis} ${number.text} -> ${same?.text ?? 'gone'}`);
          }
        }
      }
      expect(changed.slice(0, 5)).toEqual([]); expect(moves).toBeGreaterThan(3000); expect(compared).toBeGreaterThan(20_000);
    }
  });

  it('come back after vanishing while zooming in only as fives', () => {
    const back = (middle: number, units = PLAIN) => {
      const seen = new Map<string, { on: boolean; runs: number }>();
      for (let step = 0; step <= 3000; step += 1) {
        const per = 10 ** (-step / 3000 * 7) / 60; const now = new Set(on(lay(viewAt(middle, 0, per), units).numbers, 'x').filter(({ value }) => Math.abs(value - middle) / per < 370).map(({ key }) => key));
        now.forEach((key) => { const known = seen.get(key) ?? { on: false, runs: 0 }; if (!known.on) { known.on = true; known.runs += 1; } seen.set(key, known); });
        seen.forEach((known, key) => { if (!now.has(key)) known.on = false; });
      }
      return [...seen].filter(([, { runs }]) => runs > 1).map(([key]) => key);
    };
    for (const middle of [3.99999, 1 / 3, 1234.567]) for (const key of back(middle)) expect(key).toMatch(/5$/u);
    // In π the steps contain one another all the way down.
    for (const middle of [3.99999, 1 / 3]) expect(back(middle, PI).filter((key) => key.includes('π'))).toEqual([]);
  });

  it('are written the way people read them', () => {
    const xs = (viewport: GraphViewportV1, units = PLAIN) => texts(on(lay(viewport, units).numbers, 'x'));
    expect(xs(viewAt(0, 0, 1 / 60))).toEqual(['−7', '−6', '−5', '−4', '−3', '−2', '−1', '1', '2', '3', '4', '5', '6', '7']);
    expect(xs(viewAt(0, 0, 0.5 / 61))).toEqual(expect.arrayContaining(['−1', '−0.5', '0.5', '1', '1.5', '2']));
    expect(xs(viewAt(0, 0, 1000 / 61))).toContain('5000'); expect(xs(viewAt(0, 0, 10_000 / 61))).toContain('50\u202f000');
    expect(xs(viewAt(0, 0, 2e6 / 61))).toContain('4×10⁶'); expect(xs(viewAt(0, 0, 2e-7 / 61))).toContain('−4×10⁻⁷');
    const pi = (step: number) => xs(viewAt(0, 0, step / 63), PI);
    expect(pi(Math.PI)).toEqual(['−7π', '−6π', '−5π', '−4π', '−3π', '−2π', '−π', 'π', '2π', '3π', '4π', '5π', '6π', '7π']);
    expect(pi(Math.PI / 2)).toEqual(expect.arrayContaining(['−3π/2', 'π/2', 'π', '3π'])); expect(pi(Math.PI / 6)).toEqual(expect.arrayContaining(['π/6', 'π/3', 'π/2', '2π/3', '5π/6', 'π']));
    expect(pi(Math.PI / 12)).toEqual(expect.arrayContaining(['π/12', '5π/12'])); expect(pi(2 * Math.PI)).toContain('6π'); expect(pi(2e6 * Math.PI)).toContain('4×10⁶π');
    // Finer than π/1800, plain numbers go on.
    expect(pi(1e-6).some((text) => text.includes('π'))).toBe(false); expect(pi(1e-6).length).toBeGreaterThan(5);
  });

  it('have one 0: where the axes meet, or on the axis that is in view', () => {
    const zeros = (x: number, y: number) => lay(viewAt(x, y, 1 / 60)).numbers.filter(({ text }) => text === '0').map(({ key }) => key);
    expect(zeros(0, 0)).toEqual(['origin']); expect(zeros(8.5, 0.2)).toEqual(['y:0']); expect(zeros(0.2, 9)).toEqual(['x:0']); expect(zeros(9, 9)).toEqual([]);
  });

  it('are the same ones on both sides of zero, at every zoom', () => {
    const uneven: string[] = [];
    for (const units of [PLAIN, PI]) for (let step = 0; step < 2400; step += 1) {
      // At the very edge a number may have no room for its minus.
      const per = 10 ** (step / 100 - 12); const shown = texts(on(lay(viewAt(0, 0, per), units).numbers, 'x').filter(({ value }) => Math.abs(value) / per < 370)); const below = shown.filter((text) => text.startsWith('−')).map((text) => text.slice(1)).reverse();
      if (below.join(' ') !== shown.filter((text) => !text.startsWith('−')).join(' ')) uneven.push(shown.join(' '));
    }
    expect(uneven.slice(0, 3)).toEqual([]);
  });

  it('keep their step at round views, whatever rounding adds while the graph moves', () => {
    // 15 units on 900 pixels ask for a step of exactly 1.
    for (const off of [0, 1, -1, 400, -400]) expect(texts(on(lay(viewAt(0, 0, 1 / 60 * (1 + off * 2 ** -52))).numbers, 'x'))).toEqual(['−7', '−6', '−5', '−4', '−3', '−2', '−1', '1', '2', '3', '4', '5', '6', '7']);
  });

  it('are at least the ones of the view at rest while zooming, with fading ones between', () => {
    const random = randomFrom(21); let fading = 0;
    for (let view = 0; view < 1500; view += 1) {
      const per = 10 ** (random() * 6 - 3); const viewport = viewAt((random() - 0.5) * 3000 * per, (random() - 0.5) * 900 * per, per); const scale = steadyScale(null, viewport, SIZE);
      const input = { viewport, size: SIZE, policy: POLICY, units: view % 2 ? PLAIN : PI, scale }; const zooming = layOutAxes({ ...input, zooming: true }).numbers; fading += zooming.filter(({ shown }) => !shown).length;
      expect(zooming.filter(({ shown }) => shown).map(({ key }) => key).sort()).toEqual(layOutAxes(input).numbers.map(({ key }) => key).sort());
    }
    expect(fading).toBeGreaterThan(500);
  });

  it('come to an end for any view that can be stored', () => {
    const most = Number.MAX_VALUE; const sides: [number, number][] = [[-1e308, 1e308], [-most, most], [0, most], [0, 5e-324], [-5e-324, 5e-324], [1e-310, 2e-310], [1, 1 + 2 ** -52], [-1e300, 1e300], [most / 2, most], [-10, 10]];
    for (const [xMin, xMax] of sides) for (const [yMin, yMax] of sides) for (const units of [PLAIN, PI]) for (const kind of ['cartesian', 'polar'] as const) {
      const viewport: GraphViewportV1 = { coordinateSystem: 'cartesian', xMin, xMax, yMin, yMax };
      expect(lay(viewport, units, undefined, SIZE, { ...POLICY, kind }).numbers.length).toBeLessThan(500);
    }
  });

  it('follow the choice for each axis by itself', () => {
    const { numbers } = lay(viewAt(0, 0, Math.PI / 60), { x: 'plain', y: 'pi' });
    expect(texts(on(numbers, 'x')).some((text) => text.includes('π'))).toBe(false); expect(texts(on(numbers, 'y'))).toContain('π');
  });

  it('wait at the nearest edge for an axis out of view, inside the picture, and never on the row of the other axis', () => {
    const random = randomFrom(5);
    for (let view = 0; view < 1500; view += 1) {
      const per = 10 ** (view % 3 ? random() * 4 - 3 : random() * 20 - 10); const viewport = viewAt((random() - 0.5) * 1500 * per, (random() - 0.5) * 900 * per, per); const { numbers } = lay(viewport);
      const boxes = numbers.map((number) => { const { left, base } = placeAxisNumber(number, viewport, SIZE); return { number, left, right: left + number.width, top: base - (/×/u.test(number.text) ? 12 : 9), bottom: base + 1 }; });
      for (const { left, right, top, bottom } of boxes) { expect(left).toBeGreaterThanOrEqual(6 - 1e-9); expect(right).toBeLessThanOrEqual(SIZE.width - 6 + 1e-9); expect(top).toBeGreaterThan(0); expect(bottom).toBeLessThan(SIZE.height); }
      expect(numbers.filter(({ text }) => text === '0').length).toBeLessThanOrEqual(viewport.xMin < 0 && viewport.xMax > 0 && viewport.yMin < 0 && viewport.yMax > 0 ? 1 : 2);
      for (const a of boxes) for (const b of boxes) if (a !== b) expect(a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom, `${a.number.key} over ${b.number.key}`).toBe(false);
    }
  });

  it('keep clear of what stands on the graph', () => {
    const viewport = viewAt(0, 0, 1 / 60); const all = lay(viewport).numbers; const button = { left: 560, top: 255, right: 640, bottom: 275 };
    const left = layOutAxes({ viewport, size: SIZE, policy: POLICY, units: PLAIN, scale: { x: 1 / 60, y: 1 / 60 }, covered: [button] }).numbers;
    expect(all.filter((number) => !left.some(({ key }) => key === number.key)).map(({ key }) => key)).toEqual(['x:2', 'x:3']);
  });

  it('leave the grid out where it is switched off', () => {
    const viewport = viewAt(0, 0, 1 / 60); const roles = (policy: Partial<GraphGridPolicyV1>) => new Set(lay(viewport, PLAIN, undefined, SIZE, { ...POLICY, ...policy }).strokes.map((stroke) => stroke.role));
    expect(roles({})).toEqual(new Set(['minor', 'major', 'axis'])); expect(roles({ minor: false })).toEqual(new Set(['major', 'axis'])); expect(roles({ major: false })).toEqual(new Set(['minor']));
    expect(lay(viewport, PLAIN, undefined, SIZE, { ...POLICY, axisNumbers: false }).numbers).toEqual([]); expect(roles({ kind: 'none' })).toEqual(new Set());
    // A step of 1 is divided by five, a step of 2 by four: the fine lines pass through the whole numbers.
    const fine = (per: number) => { const { strokes } = lay(viewAt(0, 0, per), PLAIN); const at = strokes.filter(({ role, points }) => role === 'minor' && points[0] === points[2]).map(({ points }) => Math.round((points[0]! - 450) * per * 100) / 100); return at.filter((value) => value > 0).slice(0, 4); };
    expect(fine(1 / 60)).toEqual([0.2, 0.4, 0.6, 0.8]); expect(fine(2 / 60)).toEqual([0.5, 1, 1.5, 2.5]);
  });
});

describe('the polar grid', () => {
  const polar = (viewport: GraphViewportV1) => lay(viewport, PLAIN, undefined, SIZE, { ...POLICY, kind: 'polar' });
  it('writes angles as parts of π at the edge, and distances on the axis to the right', () => {
    const { numbers } = polar(viewAt(0, 0, 1 / 60)); const named = (start: string) => numbers.filter(({ key }) => key.startsWith(start));
    expect(texts(named('angle:'))).toEqual(expect.arrayContaining(['0', 'π/6', 'π/3', 'π/2', '2π/3', '5π/6', 'π', '7π/6', '3π/2', '11π/6']));
    expect(texts(named('distance:'))).toEqual(expect.arrayContaining(['1', '2', '3', '4', '5', '6']));
    for (const { stands, width } of named('angle:')) {
      if (typeof stands !== 'object') throw new Error('an angle has its own place');
      expect(Math.min(stands.x, SIZE.width - stands.x - width, stands.y - 9, SIZE.height - stands.y)).toBeLessThan(16);
    }
  });
  it('keeps its distances when the pole is near an edge', () => {
    // The pole at x = 0, 2, … 900 and y = 0, 2, … 500 of the picture.
    const distances = (x: number, y: number) => { const viewport = viewAt((450 - x) / 60, (y - 250) / 60, 1 / 60); return polar(viewport).numbers.filter(({ key }) => key.startsWith('distance:')).map((number) => placeAxisNumber(number, viewport, SIZE)); };
    for (let x = 0; x <= 900; x += 2) expect(distances(x, 250).length, `pole at ${x}`).toBeGreaterThan(1);
    for (let y = 0; y <= 500; y += 2) expect(distances(450, y).length, `pole down at ${y}`).toBeGreaterThan(1);
    // Beside the pole on the right, and on the left only where the right side is short.
    expect(distances(700, 250).every(({ left }) => left > 700)).toBe(true); expect(distances(880, 250).every(({ left }) => left < 880)).toBe(true);
  });
  it('draws every ring within a fortieth of a pixel of its circle, near the pole and far from it', () => {
    let rings = 0; let worst = 0;
    for (const [x, y] of [[0, 0], [2, 1], [-11, 0.45], [40, 60], [900, -3]] as const) for (let zoom = -3; zoom <= 6; zoom += 0.5) {
      const per = 10 ** -zoom; const viewport = viewAt(x, y, per); const middle = [-viewport.xMin / per, viewport.yMax / per] as const;
      for (const { curved, points } of polar(viewport).strokes) {
        if (!curved) continue; rings += 1; const away = (px: number, py: number) => Math.hypot(px - middle[0], py - middle[1]); const radius = away(points[0]!, points[1]!);
        for (let at = 0; at + 7 < points.length; at += 6) for (let t = 0; t <= 1; t += 0.05) {
          const part = (axis: 0 | 1) => (1 - t) ** 3 * points[at + axis]! + 3 * (1 - t) ** 2 * t * points[at + 2 + axis]! + 3 * (1 - t) * t * t * points[at + 4 + axis]! + t ** 3 * points[at + 6 + axis]!;
          const [px, py] = [part(0), part(1)]; if (px < 0 || px > SIZE.width || py < 0 || py > SIZE.height) continue;
          worst = Math.max(worst, Math.abs(away(px, py) - radius));
        }
      }
    }
    expect(rings).toBeGreaterThan(500); expect(worst).toBeLessThan(1 / 40);
  });
  it('writes no number over another one', () => {
    const random = randomFrom(9);
    for (let view = 0; view < 600; view += 1) {
      const per = 10 ** (random() * 8 - 5); const viewport = viewAt((random() - 0.5) * 1400 * per, (random() - 0.5) * 800 * per, per);
      const boxes = polar(viewport).numbers.map((number) => { const { left, base } = placeAxisNumber(number, viewport, SIZE); return { key: number.key, left, right: left + number.width, top: base - 9, bottom: base + 1 }; });
      for (const a of boxes) for (const b of boxes) if (a !== b) expect(a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom, `${a.key} over ${b.key}`).toBe(false);
    }
  });
  it('changes no number while the view only moves, near the pole and far in', () => {
    const random = randomFrom(17); let compared = 0; const changed: string[] = [];
    for (let move = 0; move < 3000; move += 1) {
      const per = 10 ** (-random() * 11 - 1); const away = 10 ** (random() * 4 - 1); const turn = random() * 2 * Math.PI; const [x, y] = [away * Math.cos(turn), away * Math.sin(turn)]; if (away / per > 1e14) continue;
      const scale = { x: per, y: per }; const at = (dx: number, dy: number) => { const viewport = viewAt(x + dx * per, y + dy * per, per); return { viewport, scene: layOutAxes({ viewport, size: SIZE, policy: { ...POLICY, kind: 'polar', angleLabels: false }, units: PLAIN, scale }) }; };
      const from = at(0, 0); const [dx, dy] = [Math.round((random() - 0.5) * 60), Math.round((random() - 0.5) * 60)]; const to = at(dx, dy); if (from.scene.mark !== to.scene.mark) continue;
      const now = new Map(to.scene.numbers.map((number) => [number.key, number]));
      for (const number of from.scene.numbers) {
        // What is inside the picture before and after, also right beside one that is held at the edge.
        if (typeof number.stands !== 'object') continue; const clear = 75;
        if (number.stands.x < clear || number.stands.x + number.width > SIZE.width - clear || number.stands.y < clear + 15 || number.stands.y > SIZE.height - clear) continue;
        const same = now.get(number.key); compared += 1; if (!same || same.text !== number.text) changed.push(`${number.text} at ${per}: ${same?.text ?? 'gone'}`);
      }
    }
    expect(changed.slice(0, 5)).toEqual([]); expect(compared).toBeGreaterThan(3000);
  });
  it('writes an angle where its kind has room, whichever other angles are in view', () => {
    // Far from the pole, upwards: every line leaves through the upper edge, and moving aside takes some away and brings others.
    const per = 1 / 60; let compared = 0;
    for (const up of [60, 200, 900, 2900, 3100, 4000, 30_000]) for (let step = 0; step < 40; step += 1) {
      const angles = (x: number) => new Map(polar(viewAt(x, up, per)).numbers.filter(({ key }) => key.startsWith('angle:')).map((number) => [number.key, number]));
      const [from, to] = [angles(step * 0.4), angles(step * 0.4 + 0.4)];
      for (const [key, { stands, width }] of from) { if (typeof stands !== 'object' || stands.y > 20 || stands.x < 150 || stands.x + width > SIZE.width - 150) continue; compared += 1; expect(to.has(key), `${key} at ${up}`).toBe(true); }
    }
    expect(compared).toBeGreaterThan(200);
  });
  it('keeps its lines and rings while the view only moves, and shows distances with the pole out of view', () => {
    const random = randomFrom(3); let compared = 0;
    /** Where each line of an angle begins, seen from the pole; at the edge of a picture that does not show the pole it is cut. */
    const begins = (viewport: GraphViewportV1, per: number) => {
      const near = Math.hypot(Math.max(viewport.xMin, -viewport.xMax, 0), Math.max(viewport.yMin, -viewport.yMax, 0));
      return new Map(polar(viewport).strokes.filter(({ curved }) => !curved).map(({ points: [sx, sy, ex, ey] }) => {
        const start = [viewport.xMin + sx! * per, viewport.yMax - sy! * per] as const; const from = Math.hypot(...start);
        const angle = Math.atan2(sy! - ey!, ex! - sx!); return [(angle < 0 ? angle + 2 * Math.PI : angle).toFixed(5), { from, cut: from <= near + 3 * per }];
      }));
    };
    for (let move = 0; move < 400; move += 1) {
      const per = 1 / (40 + random() * 200); const [x, y] = [(random() - 0.5) * 20, (random() - 0.5) * 20]; const from = polar(viewAt(x, y, per)); const to = polar(viewAt(x + 200 * per, y + 90 * per, per));
      expect(to.mark.split('|')[0]).toBe(from.mark.split('|')[0]);
      const after = begins(viewAt(x + 200 * per, y + 90 * per, per), per);
      for (const [angle, line] of begins(viewAt(x, y, per), per)) { const same = after.get(angle); if (!same || line.cut || same.cut) continue; compared += 1; expect(Math.abs(same.from - line.from) / per).toBeLessThan(0.01); }
    }
    expect(compared).toBeGreaterThan(1000);
    const away = polar(viewAt(-11, 0.45, 1 / 150)); expect(away.mark).toContain('middle'); expect(away.numbers.filter(({ key }) => key.startsWith('distance:')).length).toBeGreaterThan(2);
  });
});

describe('the fade of the numbers', () => {
  const scene = (per: number, zooming: boolean) => { const viewport = viewAt(0, 0, per); return layOutAxes({ viewport, size: SIZE, policy: POLICY, units: PLAIN, scale: steadyScale(null, viewport, SIZE), zooming }); };
  const strengths = (result: ReturnType<AxisNumberFade['next']>) => new Map(result.numbers.map(({ number, strength }) => [number.key, strength]));

  it('follows the zoom and settles when it stops', () => {
    const fade = new AxisNumberFade(); let time = 0;
    expect(strengths(fade.next(scene(1 / 74, false), time, false)).get('x:3')).toBe(1);
    // Slowly out, to a zoom at which 1, 3 and 5 are about to go.
    let last = fade.next(scene(1 / 74, true), time, false);
    for (let pixels = 74; pixels >= 60.5; pixels -= 0.25) { time += 16; last = fade.next(scene(1 / pixels, true), time, false); }
    const under = strengths(last).get('x:3')!; expect(under).toBeGreaterThan(0.3); expect(under).toBeLessThan(0.9); expect(last.busy).toBe(true); expect(strengths(last).get('x:2')).toBe(1);
    const still = scene(1 / 60.5, false); for (let frame = 0; frame < 30; frame += 1) { time += 16; last = fade.next(still, time, false); }
    expect(strengths(last).get('x:3')).toBe(1); expect(last.busy).toBe(false);
    for (let pixels = 60.5; pixels >= 57; pixels -= 0.25) { time += 16; last = fade.next(scene(1 / pixels, true), time, false); }
    expect(strengths(last).get('x:3')).toBeLessThan(0.7);
    const wide = scene(1 / 57, false); for (let frame = 0; frame < 30; frame += 1) { time += 16; last = fade.next(wide, time, false); }
    // At rest the picture is the one it would be without a past.
    expect([...strengths(last).keys()].sort()).toEqual(wide.numbers.map(({ key }) => key).sort()); expect([...strengths(last).values()].every((strength) => strength === 1)).toBe(true); expect(last.busy).toBe(false);
  });

  it('settles on the last picture of a zoom, and does not jump after a rest', () => {
    const fade = new AxisNumberFade(); fade.next(scene(1 / 74, false), 0, false); let last = fade.next(scene(1 / 64, true), 10_000, false);
    // The rest before counts as one short step.
    expect(strengths(last).get('x:3')).toBeGreaterThan(0.5); expect(strengths(fade.next(scene(1 / 47, true), 20_000, false)).get('x:3')).toBeGreaterThan(0.5);
    const end = scene(1 / 60.5, true); for (let time = 20_016; time < 21_000; time += 16) last = fade.next(end, time, false);
    expect(strengths(last).get('x:3')).toBe(1); expect(last.numbers.every(({ strength }) => strength === 1)).toBe(true); expect(last.busy).toBe(false);
  });

  it('is left out while the view only moves, and for people who asked for less motion', () => {
    const at = (x: number) => { const viewport = viewAt(x, 0, 1 / 60); return layOutAxes({ viewport, size: SIZE, policy: POLICY, units: PLAIN, scale: { x: 1 / 60, y: 1 / 60 } }); };
    const fade = new AxisNumberFade(); fade.next(at(0), 0, false); const moved = fade.next(at(3), 16, false);
    expect(strengths(moved).get('x:10')).toBe(1); expect(strengths(moved).has('x:−7')).toBe(false); expect(moved.busy).toBe(false);
    const calm = new AxisNumberFade(); calm.next(scene(1 / 74, false), 0, true); const out = calm.next(scene(1 / 57, false), 16, true);
    expect(strengths(out).has('x:3')).toBe(false); expect([...strengths(out).values()].every((strength) => strength === 1)).toBe(true); expect(out.busy).toBe(false);
  });
});
