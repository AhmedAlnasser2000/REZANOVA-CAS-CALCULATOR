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

  it('opens above when that is wished, and under the button when only there is room', () => {
    const layer = { width: 200, height: 150 };
    expect(placeAtButton({ button: button(300, 300), gap: 4, layer, prefer: 'above', view })).toMatchObject({ side: 'above', top: 146 });
    expect(placeAtButton({ button: button(300, 100), gap: 4, layer, prefer: 'above', view })).toMatchObject({ side: 'below', top: 134 });
  });

  it('stands beside the button when it is allowed to and fits only there, and not when there is room under or above it', () => {
    const tall = { width: 200, height: 400 }; const low = button(20, 280);
    expect(placeAtButton({ beside: true, button: low, gap: 4, layer: tall, view })).toEqual({ side: 'beside', left: 64, top: 192, maxHeight: 584 });
    expect(placeAtButton({ button: low, gap: 4, layer: tall, view }).side).toBe('below');
    expect(placeAtButton({ beside: true, button: button(20, 20), gap: 4, layer: tall, view }).side).toBe('below');
    expect(placeAtButton({ beside: true, button: button(790, 280), gap: 4, layer: tall, view }).side).toBe('below');
  });

  it('takes the roomier side and scrolls when neither is enough', () => {
    const tall = { width: 200, height: 900 };
    expect(placeAtButton({ button: button(300, 200), gap: 4, layer: tall, view })).toMatchObject({ side: 'below', top: 234, maxHeight: 358 });
    expect(placeAtButton({ button: button(300, 400), gap: 4, layer: tall, view })).toMatchObject({ side: 'above', top: 8, maxHeight: 388 });
  });
});
