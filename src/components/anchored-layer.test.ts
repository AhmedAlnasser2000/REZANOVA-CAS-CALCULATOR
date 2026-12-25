// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { placeAtButton } from './anchored-layer';

const view = { width: 1000, height: 600 };
const button = (left: number, top: number) => ({ left, right: left + 40, top, bottom: top + 30 });

describe('placeAtButton (APP-FRAME1)', () => {
  it('opens right under the button, at its left or its right edge', () => {
    const layer = { width: 200, height: 150 };
    expect(placeAtButton({ button: button(300, 10), gap: 4, layer, view })).toEqual({ left: 300, top: 44, maxHeight: 548, side: 'below' });
    expect(placeAtButton({ align: 'end', button: button(300, 10), gap: 4, layer, view }).left).toBe(140);
  });

  it('stays inside the window at both sides', () => {
    const layer = { width: 200, height: 150 };
    expect(placeAtButton({ button: button(950, 10), gap: 4, layer, view }).left).toBe(792);
    expect(placeAtButton({ align: 'end', button: button(20, 10), gap: 4, layer, view }).left).toBe(8);
    expect(placeAtButton({ button: button(2, 10), gap: 4, layer: { width: 1200, height: 10 }, view }).left).toBe(8);
  });

  it('opens above when the room below is too small and there is more above, touching the button', () => {
    expect(placeAtButton({ button: button(300, 500), gap: 4, layer: { width: 200, height: 150 }, view })).toEqual({ left: 300, top: 346, maxHeight: 488, side: 'above' });
  });

  it('takes the roomier side and scrolls when neither is enough', () => {
    const tall = { width: 200, height: 900 };
    expect(placeAtButton({ button: button(300, 200), gap: 4, layer: tall, view })).toMatchObject({ side: 'below', top: 234, maxHeight: 358 });
    expect(placeAtButton({ button: button(300, 400), gap: 4, layer: tall, view })).toMatchObject({ side: 'above', top: 8, maxHeight: 388 });
  });
});
