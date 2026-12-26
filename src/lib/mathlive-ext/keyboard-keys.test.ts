// @vitest-environment jsdom
// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, beforeAll, expect, it, vi } from 'vitest';
import type { VirtualKeyboardLayout } from 'mathlive';
import { numberKeyboardKeys } from './adapter';

beforeAll(async () => {
  // What MathLive's keyboard asks of a browser and jsdom does not have.
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
  // The browser's build: outside a browser the package's own name stands for a build without the keyboard.
  // @ts-expect-error -- this file of the package has no types of its own.
  await import('../../../node_modules/mathlive/mathlive.min.mjs');
});
afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); });

const layout = (id: string): VirtualKeyboardLayout => ({ label: id, layers: [{ id, rows: [['7', '4', '='].map((label) => ({ label, insert: label }))] }] });
/** Builds the real keyboard while every random number is the same, and reads what its keys show. */
function shown(id: string) {
  vi.useFakeTimers({ now: 0 }); vi.spyOn(Math, 'random').mockReturnValue(0.5);
  const board = window.mathVirtualKeyboard; board.layouts = [layout(id)]; board.show();
  vi.advanceTimersByTime(100); // An open keyboard is built again in a later frame.
  const keys = [...document.querySelectorAll(`#${id} .MLK__row > div`)];
  return { symbols: keys.map((key) => key.textContent), names: new Set(keys.map((key) => key.id)).size };
}

it('gives every key of the on-screen keyboard its own symbol, also where MathLive draws the same number twice', () => {
  // MathLive alone still has the fault. Once this line fails, `numberKeyboardKeys` can go.
  expect(shown('drawn')).toEqual({ symbols: ['=', '=', '='], names: 1 });
  numberKeyboardKeys();
  expect(shown('counted')).toEqual({ symbols: ['7', '4', '='], names: 3 });
});

it('does nothing where there is no keyboard, or one that names its keys another way', () => {
  expect(() => { numberKeyboardKeys(null); numberKeyboardKeys({}); }).not.toThrow();
});
