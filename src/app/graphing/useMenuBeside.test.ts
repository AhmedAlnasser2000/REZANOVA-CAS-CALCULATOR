// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { placeMenu } from './useMenuBeside';

const box = (left: number, top: number) => ({ left, top, right: left + 30, bottom: top + 30 });
const ROOM = { width: 400, height: 800 };

describe('the place of a menu beside its button', () => {
  it('is under the button, in line with its start or its end', () => {
    expect(placeMenu(box(20, 100), { width: 200, height: 300 }, ROOM, 'start')).toEqual({ left: 20, top: 136 });
    expect(placeMenu(box(300, 100), { width: 200, height: 300 }, ROOM, 'end')).toEqual({ left: 130, top: 136 });
  });
  it('is above the button when that is wished, and under it when only there is room', () => {
    expect(placeMenu(box(20, 700), { width: 200, height: 40 }, ROOM, 'start', 'above')).toEqual({ left: 20, top: 654 });
    expect(placeMenu(box(20, 100), { width: 200, height: 300 }, ROOM, 'start', 'above')).toEqual({ left: 20, top: 136 });
  });
  it('is above the button when only there is room, and inside the window in every case', () => {
    expect(placeMenu(box(20, 700), { width: 200, height: 300 }, ROOM, 'start')).toEqual({ left: 20, top: 394 });
    expect(placeMenu(box(20, 400), { width: 200, height: 700 }, ROOM, 'start')).toEqual({ left: 20, top: 92 });
    for (const left of [-50, 0, 180, 390]) for (const top of [-40, 0, 400, 790]) for (const align of ['start', 'end'] as const) for (const side of ['under', 'above'] as const) for (const height of [40, 300, 780]) {
      const at = placeMenu(box(left, top), { width: 292, height }, ROOM, align, side);
      expect(at.left).toBeGreaterThanOrEqual(8); expect(at.left + 292).toBeLessThanOrEqual(392); expect(at.top).toBeGreaterThanOrEqual(8); expect(at.top + height).toBeLessThanOrEqual(792);
    }
  });
});
